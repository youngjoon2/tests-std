# S7-LANG3 보고
- rev: 16 | package: S7-LANG3 | status: done
- branch: pkg/S7-LANG3 | commit: 0f16d8a3ede00198cd05020c413c3a619fca141e | gate: PASS

(하위 에이전트가 조율 폴더에 쓰지 못해 주도 세션이 에이전트의 마지막 메시지에 든 보고 본문을 옮겼다. 낱말 목록은 줄였다.)

## 변경 요약

- **장치**(`crates/hbstudio/tests/surface/one_language.rs`): `SCANNED`를 화면 글을 만드는 크레이트 23개(gpui를 제품 의존으로 가진 모든 크레이트, 곧 모델·UI 계층과 조립)로 넓혔다. 새 시험 `the_scanned_crates_are_the_crates_that_depend_on_gpui`가 각 `Cargo.toml`의 `[dependencies]`를 읽어 gpui를 가진 크레이트 집합이 `SCANNED`와 같은지 본다. 짝의 규칙에 `LocalizedText { english, korean }` 꼴을 더했다. 지금 0건, 예외 표시 없음. 파일·전송·기록에 쓰는 철자는 ASCII라 한글 리터럴이 없고, 그 바이트가 화면 언어를 따르지 않음은 자리마다의 바이트 시험이 지킨다.
- **새로 든 크레이트의 한국어 전용 글을 두 언어로**: `hbs_workspace`(폼 도움말 원인 11, 마법사 저장 상태와 원인 `SetupWrite::states_in(Language)`, 예제 폴더 거절, 층 이유, 저장소 형식 오류, `ProjectError`의 한국어 `Display` 제거, `PLAN_POSITION`·`PLAN_CLOCK`, `AuthorField::range`, 화면이 더 쓰지 않는 한국어 기본 함수 제거), `hbs_station`(`StationError::reason_in`·`message_in`, `ManualUnavailable(LocalizedText)`, `BenchFault::description_in`, 한국어 `Display`와 기본 함수 제거), `hbs_runs`(모르는 거절 단계, `debug_action`의 `skipping-cleanup` 행), `hbs_view_diagram`(`TIMELINE` (종류, 영어, 한국어), `PlanInterval::position/clock(lang)`, `PlanAnchor::text(lang)`, `painted_text`, `DiagramError` `Display` 제거), `hbs_view_problems`(`LAYERS`·`OPEN_DOCUMENTS` 짝, `SEVERITIES`는 선언된 `StatusWord`, 상태 줄 아이콘을 글이 아니라 `MessageKind`로, `ProblemsError` `Display` 제거), `hbs_view_command`·`steps`·`results`·`review`(`쓸 수 없음(이유)`를 선언된 짝으로, 한국어 `Display` 제거, 키트 입력 오류 `message_in(lang)`).
- **한국어 기본을 지우자 컴파일러가 찾아낸 화면 경로**(영어 화면에서 한국어가 나오던 자리): 모니터 수동 폼의 거절 이유와 벤치 상태 줄, 벤치 패널·설정 마법사·승인 대화상자의 station 오류, 팩 관리자의 세션 시작 실패와 팩 작업 실패, 결과 보기의 기록 걷기 알림, 조립의 벤치 닫기 실패, 벤치·DUT 편집기의 저장 실패, 명령 패널의 입력 거절.
- **디버그 띠의 Stop(판정 93의 3)**: 계약 54에 행 `skipping-cleanup`(칸 여섯, 표는 48칸), 이유 `stop-already-requested`, 거울 입력 `LiveInput::SecondStopAccepted`. 새 값은 `ALL`의 끝(앞 42칸과 판별값은 그대로). 이유 글 `Stop already requested`/`정지가 이미 요청됨`. `hbs_cli`의 표·엔진 관문 대조 시험에 새 행.
- **문서**: `hbs_debug.md`, `hbs_runs.md`, `hbs_view_run.md`, `hbs_workspace.md`, `hbs_station.md`, `hbs_view_diagram.md`, `hbs_view_problems.md`, `hbs_view_command.md`, `hbs_view_steps.md`, `hbs_view_results.md`, `hbs_view_bench.md`, `hbs_view_monitor.md`.

## 수용 기준별 근거

1. `the_screen_crates_show_no_text_in_korean_only` 23개 크레이트 0건. `the_detector_lists_a_table_place_put_back_to_korean_only` 변이 23(앞 아홉은 S7-LANG2, 뒤 열넷은 새 크레이트마다 하나). 규칙 줄 15.
2. 조립을 지나: `lang::panels`의 개요 상태 줄, 문제 패널 라벨, 다이어그램 타임라인(한→영→한). 마법사 저장 상태는 `hbs_view_bench`의 실제 마법사 창 시험(`… · 저장됨`/`… · Saved`, 언어 전환), 실패 상태는 두 언어. 디버그 띠 Stop은 `hbs_view_run`의 `run::second_stop::the_debug_strip_stop_is_off_with_its_reason_once_the_second_stop_was_accepted`(재생 상대와 실제 Station 세션, 첫 정지 뒤 켜짐, 두 번째 정지 한 번, 그 뒤 두 언어에서 꺼짐과 이유, 눌러도 아무것도 가지 않음). 모델·크레이트 수준의 시험 여럿.
3. 번역하지 않는 바이트: 마법사가 쓰는 두 파일(영어·한국어로 지은 글이 같은 바이트), 벤치 설정 편집의 패치, `stage6::author::keyboard_authoring_in_the_korean_screen_writes_the_same_bytes`.
4. 핵심 gate PASS.

| 변이 | 실패한 시험 |
|---|---|
| `debug_action`의 `SkippingCleanup` 줄을 지움 | 디버그 띠 시험, `hbs_runs` 통합·단위 시험 |
| 심각도 낱말을 늘 한국어로 | 문제 패널 시험 |
| 타임라인 대기의 영어를 한국어로 | 다이어그램 시험 |
| 마법사 저장 상태를 늘 한국어로 | 마법사 시험 |
| `compose`가 영어에서만 한 줄을 더함 | 마법사 시험의 바이트 대조 |

## 설계 결정과 이유

- 화면 크레이트는 gpui를 제품 의존으로 가진 크레이트다. 목록은 손으로 쓰고 시험이 매니페스트와 대조한다.
- 창의 언어를 모르는 `Display`는 지우고, 컴파일러가 찾은 호출자를 화면 언어로 고쳤다.
- 디버그 표의 새 행: 엔진은 두 번째 정지 뒤에도 `stop-requested`를 알리므로 거울은 엔진의 수락 답(`SecondStopAccepted`)으로만 안다. 그 뒤 `ended` 밖의 모든 보고가 `skipping-cleanup`이다. Stop 밖의 다섯 조작은 `stop-requested` 이유를 그대로 쓴다.
- 계획 구간의 영어를 단계 카드와 같은 꼴 `Plan · Relative · Anchor … · Length …`로.

## gate 출력

```text
[gate] Compiled sources: 2202 file(s) from 80 dep-info file(s); all among the files the scans cover, every .rs file scanned with its crate; 587 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_bench])
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

## 계약과 다른 점, 남은 것

- 어휘 장치가 보지 못하는 한국어 고정 선택: 화면 크레이트 안에 `Language::Korean`이나 `|_, ko| ko`로 한국어를 고정해 고르는 기본 함수와 `Display`가 남아 있다(`hbs_ui`의 키트 오류 `Display` 일곱, `hbs_shell` 넷, `hbstudio::text`의 `*_text`, `hbs_view_settings::text`, `hbs_view_source::strip`/`tables`, `hbs_workspace`의 `document_words::io_text` 등과 `breakpoints.rs`). 대부분은 시험이나 `Display`만 부른다. 화면 크레이트 밖의 한국어 기본도 화면에 닿는다: `hbs_engine_client`의 `ClientError::detail()`(엔진 시작 실패의 세부), `hbs_machine_store`의 `StoreError` `Display`(팩 관리자의 "허용 기록을 읽지 못함 · {이유}").
- 순수·IO 크레이트의 진단·도움말은 두 언어 짝이지만 장치가 그 꼴을 읽지 못한다. `hbs_cli`의 것은 엔진이 쓴 산문이고 판정 91.4의 이름 붙은 한계다.
- 조립을 지나지 못한 자리(마법사 저장 상태, 디버그 띠 Stop, 수동 조작 거절, 명령 패널의 도움말 원인)는 실제 창·Station 세션·모델·하네스 시험으로 확인했다.
- 소유자 확인 필요: 영어로 길어진 글의 배치.

## 의존성과 lock 변경

없음.

## 리드에게 요청

1. 새로 정한 영어 낱말: 수동 조작 거절 넷, 벤치 오류 셋, 폼 도움말 원인 아홉, 마법사 저장 상태 여덟, 예제 폴더 하나, 계획 구간의 꼴(전체 목록은 에이전트 메시지와 코드의 짝).
2. 후속 꾸러미 제안: 장치에 둘째 규칙(고정 한국어 선택)을 더하고, 남은 기본 함수와 `Display`를 정리하고, 화면 밖 크레이트의 `ClientError::detail()`과 `StoreError` `Display`를 고친다.
3. ux 3절 표의 변경은 요청하지 않는다.

REPORT S7-LANG3 0f16d8a3ede00198cd05020c413c3a619fca141e gate=PASS
