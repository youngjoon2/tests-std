# FX-WIZ 보고
- rev: 16 | package: FX-WIZ | status: done
- branch: pkg/FX-WIZ | commit: b46c2c32dce856e245f6e7baa343c78c654d0d0f | gate: PASS

(하위 에이전트가 조율 폴더에 쓰지 못해 주도 세션이 에이전트의 마지막 메시지에 든 보고 본문을 옮겼다.)

## 변경 요약

지적마다 한 일:

- **FR-UXB-20 고침.**
  - (1) 패널의 [탐색]은 탐색만 한다.
    - 레지스트리의 벤치 드라이버 × 선언된 전송을 고르는 찾기 창을 띄우고, 고른 줄로 station의 `BenchRequest::Discover`를 하나 보낸다.
    - 마법사는 [벤치 설정]만 연다.
    - 시험: `hbstudio`의 `fx_wiz::the_panels_discover_finds_addresses_and_only_setup_opens_the_wizard`, `hbs_view_bench`의 `tests::the_panel_shows_a_discovery_under_its_query_and_says_why_a_button_is_off`.
  - (3) DUT나 벤치 없이 [사전 점검 시작]·[연결]을 누르면 고르는 창이 뜨고, 고른 뒤 누른 일이 이어 간다.
    - 이어 갈 때도 처음과 같은 확인을 거친다: `BenchAction::enabled`, 같은 사전 점검, [연결]이면 같은 연결 확인 창.
    - 둘 다 없으면 DUT 다음에 벤치를 묻는다.
    - 창을 닫으면 아무것도 하지 않고, 뒤의 선택에도 반응하지 않는다.
    - 시험: `fx_wiz::a_press_without_a_dut_or_bench_goes_on_after_the_choice_with_its_confirmation`.
  - 변이(돌려서 실패를 확인함):
    - [탐색]을 전처럼 마법사로 되돌림 → `fx_wiz` 시험 둘이 실패(`dialog hbstudio.setup`).
    - 고른 뒤 잇지 않음(고치기 전 동작) → `fx_wiz` 시험 둘이 실패.
    - 닫은 창의 누름을 남겨 둠 → 이어 가기 시험이 실패.
- **FR-UXA-46 고침.**
  - 벤치 쪽(벤치 파일의 설정 항목 보기)에 [탐색]·[신원 확인]·[연결]을 더했다. 패널의 `Discover`·`Preflight`·`Connect`와 같은 요청을 같은 처리로 낸다(새 길 없음). 꺼질 때는 패널과 같은 이유를 보인다.
  - 보이는 관찰의 장비마다 신원 행을 둔다(사전 점검의 것이면 ` · 사전 점검`). 그 아래 탐색 행이 있다.
  - 시험: `hbs_view_bench`의 `tests::the_bench_page_asks_for_the_panels_actions_and_shows_identities_and_discovery`와 `found::tests::a_preflight_identity_says_its_stage_and_the_connection_wins`, `hbstudio`의 `fx_wiz::the_bench_page_asks_for_the_panels_requests_by_the_panels_way`.
  - 고치기 전 코드에서는 단추와 `BenchPageAction`이 없어 이 시험들이 컴파일되지 않는다.
- **FR-UXB-21 고침. 안전 위치 목록만 요청으로 남김.**
  - 마법사를 다섯 단계로 나눴다(`SetupStep`): 타입 → 드라이버 → 탐색한 주소 → 기대 신원 → 역할과 한계.
  - 칸은 키트 콤보박스다. 앞 단계가 고른 선언과 탐색 결과에서 고르고, 검색과 키보드를 쓴다.
  - 목록 밖 값은 [다음]이나 [역할 적용]에서 그 단계에 이유와 함께 거부된다. 앞 단계로 가도 값이 남는다.
  - 시험: `tests/setup`의 `wizard_saves_only_declared_limits_and_stable_wiring_after_read_only_discovery`(다시 씀), `a_step_is_picked_with_the_keyboard_and_only_its_fields_are_drawn`.
  - 변이: 탐색하지 않은 주소를 받게 함 → 마법사 시험이 실패(단계가 `Identity`로 넘어감).
  - 안전 위치는 선언 목록을 지을 수 없어 글 칸으로 남겼다(리드에게 요청 1).
- **station(공개 표면은 넓히기만).**
  - `BenchSnapshot::discovery: Option<DiscoveryQuery>`를 더했다.
  - 새 탐색 요청은 앞 질의의 답(`candidates`, `discovery_issues`)을 지운다. 그래서 패널·벤치 쪽·마법사가 답이 어느 드라이버·전송의 것인지 보인다.
  - 시험: `tests/bench`의 `a_discovery_answer_belongs_to_its_query_and_a_new_query_drops_the_old_answer`.
  - 변이: 요청 때 앞 답을 남김 → 이 시험이 실패.

바꾼 파일:
- `crates/hbs_station/src/bench.rs`, `tests/bench/mod.rs`
- `crates/hbs_view_bench/src/{lib,editor,rows,setup}.rs`, `tests/{panel,setup}/mod.rs`
- 새 파일 `crates/hbs_view_bench/src/found.rs`: 탐색 단서·문제·상태의 글, 신원 행, `Seen`
- `crates/hbstudio/src/assembly_bench.rs`, 새 파일 `tests/fx_wiz/mod.rs`
- `crates/hbstudio/tests/hbstudio.rs`: `mod fx_wiz;`를 `mod stage3;` 바로 앞에 두고 빈 줄로 묶음을 나눔
- 새 손 기준 `fixtures/s9/bench_wizard/board.dut.toml`, `desk.bench.toml`: 기존 마법사 시험의 손 문자열을 파일로 옮김. `schema = 1`이 판 필드다.
- 계약 문서(모두 걸린 절 곁이고 파일 끝이 아니다):
  - `docs/interfaces/hbs_view_bench.md`: 38.1 아래에 「패널의 [탐색]과 꺼진 단추의 이유」와 「고른 뒤 이어 가기」. 38.2 아래에 「설정 마법사의 단계」. 38.3의 FX-UI1b 항목 아래에 「벤치 쪽의 탐색, 신원 확인, 연결」.
  - `docs/interfaces/hbs_station.md`: 계약 37 아래에 「탐색의 질의」.
  - `docs/spec/ux.md`: 2.1 표의 벤치 설정 흐름·벤치 쪽·벤치 패널 행, 3절 「라벨의 아이콘」에 탐색 행과 신원 행.

## 수용 기준별 근거

1. **창 없는 gpui 시험.** 시뮬레이션 상대는 station의 `BenchBarrier`이고 장비·포트·프로세스가 없다.
   - 패널의 [탐색]이 탐색만 한다: `fx_wiz::the_panels_discover_finds_addresses_and_only_setup_opens_the_wizard`.
     - 오버레이는 탐색 찾기 창(`hbstudio.bench.discover-pick`)이고 마법사 대화상자가 아니다.
     - `serial`을 고르면 `BenchCall::Discover(demo.fan_ascii, serial)`가 하나 간다.
     - 답이 오면 패널 트리에 `탐색 · demo.fan_ascii · serial`과 주소 행이 보인다.
     - [벤치 설정]은 `dialog hbstudio.setup`을 연다.
   - 벤치 쪽의 세 동작이 패널과 같은 요청을 낸다: `fx_wiz::the_bench_page_asks_for_the_panels_requests_by_the_panels_way`.
     - [탐색]: 같은 찾기 창과 `Discover`.
     - [신원 확인]: 이 파일을 벤치로 고른 뒤 DUT 찾기 창 → `Inspect`. 핀은 패널과 같다(`settings.bench.toml`, `leaf` → `parent`).
     - [연결]: 같은 `Inspect` → 연결 확인 창 → 사람의 확인 → `Connect(같은 핀)`.
     - 연결된 뒤에는 벤치 쪽 셋과 패널 셋이 같은 `-unavailable:쓸 수 없음(벤치가 연결되어 있음)`이고, 누르면 아무것도 보내지 않는다.
     - 단위 시험 `the_bench_page_asks_for_the_panels_actions_and_shows_identities_and_discovery`는 사건이 `BenchPageAction{Discover|Preflight|Connect, document}`인지, 이유가 `BenchAction::unavailable`과 같은지 본다.
   - 고른 뒤 이어 가기(확인 포함): `fx_wiz::a_press_without_a_dut_or_bench_goes_on_after_the_choice_with_its_confirmation`.
     - DUT 찾기 창 → 벤치 찾기 창 → `Inspect` → `prompt hbstudio.bench.connect`. 확인 전에는 아무 요청도 없다. 오른쪽·Enter → `Connect`.
     - 창을 닫은 경우: 나중에 상태 표시줄로 DUT·벤치를 골라도 요청이 없다.
2. **단계마다의 목록과 거부, 뒤로 가도 값 유지.** `wizard_saves_only_declared_limits_and_stable_wiring_after_read_only_discovery`.
   - 목록:
     - 타입: `demo.fan@1`
     - 드라이버: 허용 전에는 `허용 안 됨`으로 꺼지고, 허용 뒤에는 `명시 허용`
     - 전송: `serial`, `tcp`
     - 주소: 탐색 답과 단서(`… 제조사 알 수 없음 … 시리얼 EXAMPLE0001 …`)
     - 기대 신원 값: 단서 값 `EXAMPLE0001`, 세부 `탐색 단서 · 시리얼`
     - 한계 종류: `speed`
     - 그룹: 드라이버 선언이 없어 빈 목록
   - 그 단계에서의 거부:
     - `장비 타입 · 쓸 수 없음(레지스트리가 선언한 타입이 아님)`
     - `드라이버 · 쓸 수 없음(허용 안 됨)`
     - `전송 · 쓸 수 없음(드라이버에 선언되지 않은 전송)`
     - TCP 꼴(주소 단계에서): `장비 주소 · tcp:127.0.0.1:65536 · 포트 번호가 범위 밖`
     - `주소 · 쓸 수 없음(이 드라이버와 전송으로 탐색한 주소가 아님)`
     - `필요한 그룹 · 쉼표 구분 · 쓸 수 없음(드라이버가 선언하지 않은 그룹 protection)`
     - `한계 종류 · 선택 · 쓸 수 없음(타입이 선언하지 않은 한계 종류 torque)`
   - 뒤로 가기: 역할 단계에서 첫 단계로 돌아가도 여섯 칸의 글이 그대로이고, [다음] 넷으로 다시 역할 단계에 닿는다.
   - 키보드: `a_step_is_picked_with_the_keyboard_and_only_its_fields_are_drawn`.
     - `FAN`을 치면 목록이 열리고 `demo.fan@1`의 5..8이 표시된다.
     - Down·Enter로 고르면 목록이 닫힌다.
     - 그 단계의 칸만 그려지고, 뒤 단계 단추는 이유와 함께 꺼진다.
3. **쓴 바이트를 손 기준과 견줌.** 같은 시험이 저장한 두 파일을 `fixtures/s9/bench_wizard/board.dut.toml`, `desk.bench.toml`과 바이트로 견준다. 두 언어로 지은 바이트가 같은지도 본다. 쓰기 함수 `BenchSetup::compose`는 바꾸지 않았다.
4. **두 언어, 새 상태 낱말 없음.**
   - 새 화면 글은 모두 `label`, `ui_format!`, `UiPhrase`의 짝이다. 조립의 한 언어 검출 시험(`surface::one_language`)이 gate에서 통과했다.
   - 상태 낱말은 고정 어휘만 쓴다: `찾는 중`, `알 수 없음`, `쓸 수 없음(이유)`, `사전 점검`, `낡음`, 장비 축과 장비 신원 축.

새 화면 라벨(영어 / 한국어):
- 마법사
  - 단계: `Device type` / `장비 타입`, `Driver` / `드라이버`, `Discovered address` / `탐색한 주소`, `Expected identity` / `기대 신원`, `Roles and limits` / `역할과 한계`
  - 단계 줄 단추 `{n} {단계}`, `Back` / `이전`, `Next` / `다음`
  - 칸: `Device type` / `장비 타입`, `Driver` / `드라이버`, `Transport` / `전송`, `Address` / `주소`
  - `A TCP address is typed: tcp:<host>:<port>` / `TCP 주소는 직접 적음: tcp:<호스트>:<포트>`
  - 거부의 꼴: `{칸} · Unavailable ({이유})` / `{칸} · 쓸 수 없음({이유})`
  - 이유:
    - `No type the registry declares` / `레지스트리가 선언한 타입이 아님`
    - `No driver declared for this type` / `이 타입을 구현한다고 선언한 드라이버가 아님`
    - `Not an address discovered for this driver and transport` / `이 드라이버와 전송으로 탐색한 주소가 아님`
    - `Group {g} is not declared by the driver` / `드라이버가 선언하지 않은 그룹 {g}`
    - `Limit kind {k} is not declared by the type` / `타입이 선언하지 않은 한계 종류 {k}`
    - `Unavailable (finish the steps before it first)` / `쓸 수 없음(앞 단계를 먼저 마쳐야 함)`
    - `No step before` / `앞 단계 없음`
    - `No step after` / `다음 단계 없음`
    - `The two documents are being written` / `두 문서를 쓰는 중`
    - `Apply the role or save` / `역할을 적용하거나 저장하세요`
    - `Expected identity step required` / `기대 신원 단계를 먼저 마쳐야 함`
    - `Invalid name` / `이름 형식`
  - 단서 값의 세부: `Discovery clue · {Manufacturer|Model|Serial|Location}` / `탐색 단서 · {제조사|모델|시리얼|위치}`
  - FX-MON과 같은 꼴: `Input error · {이유}` / `입력 오류 · {이유}`, `List of names not shown · Candidate {n} · {종류}` / `이름 목록을 보일 수 없음 · 후보 {n} · {종류}`
- 패널·벤치 쪽
  - `Discovery · {드라이버} · {전송}` / `탐색 · {드라이버} · {전송}`
  - `{장비} · Identity` / `{장비} · 신원`
  - 벤치 쪽 단추: `Discover` / `탐색`, `Identity check` / `신원 확인`, `Connect` / `연결`
- 조립
  - 탐색 찾기 창: `Driver and transport to discover` / `탐색할 드라이버와 전송`, `No driver and transport match` / `맞는 드라이버와 전송 없음`
  - 알림: `Discovery · Unavailable (registry not ready)` / `탐색 · 쓸 수 없음(레지스트리 준비 중)`, `Discovery · Unavailable ({팩 상태})` / `탐색 · 쓸 수 없음({팩 상태})`, `The engine session for discovery has ended` / `탐색의 엔진 세션이 끝남`
- 꺼진 단추의 이유는 팔레트의 기존 글(`벤치가 연결되어 있음` 등)을 `쓸 수 없음(이유)`로 감싸 쓴다.

## 설계 결정과 이유

1. **벤치 쪽 단추의 길.**
   - `assembly_tabs.rs`(범위 밖)의 `BenchEditorEvent` 구독은 사건 값을 보지 않고 원문을 연다. 그래서 그 열거에 갈래를 더하지 않고 새 사건 `BenchPageAction`을 만들었다.
   - `assembly_bench.rs`가 `observe_new::<BenchEditor>`로 새로 생기는 벤치 쪽마다 구독하고, 패널의 `bench_action`으로 보낸다. Zed 작업공간의 등록 방식이다.
   - 주 창은 한 번만 열리므로 이 구독도 한 번이다.
2. **[신원 확인]은 패널의 [사전 점검 시작]과 같다.**
   - 지금 모델에서 신원은 연결의 `device.open`에서만 읽힌다(ux 2.1의 신원 두 걸음).
   - 새 길을 만들지 않으려고 같은 사전 점검 요청을 쓴다. 결과의 신원 행에는 단계 낱말 `사전 점검`을 붙여, 장비에서 읽은 신원처럼 보이지 않게 했다.
   - 연결 뒤에는 연결 관찰의 신원(일치·불일치)이 같은 행에 보인다.
3. **벤치 쪽의 파일이 벤치다.**
   - 고른 벤치가 다른 파일이면, 상태 표시줄 벤치 찾기 창의 선택과 같은 `change_wiring`으로 이 파일을 벤치로 고른 뒤 누른 일을 잇는다. 그 길의 확인과 거절도 그대로다.
   - 사전 점검과 연결은 연결이 없을 때만 켜지므로 배선 변경 질문은 서지 않는다.
4. **패널 [탐색]의 입력.**
   - 탐색에는 드라이버와 전송이 있어야 한다. 그래서 레지스트리의 `bench_drivers()` × `transports`를 셸의 찾기 창(기존 키트)으로 고르게 했다.
   - 허용되지 않은 팩의 드라이버는 숨기지 않는다. 상태와 함께 보이고, 고르면 마법사처럼 그 상태로 거부한다.
   - 엔진 세션이 없으면 마법사처럼 세션을 열고, 준비되면 보낸다.
5. **이어 가기.**
   - 기다리는 누름(`Resume`)은 그것이 연 찾기 창이 답할 때만 이어 간다.
   - 다른 창이 답하거나, 창이 닫혔거나, 고른 것이 적용되지 않았으면 버린다.
   - 창이 뜨지 않았으면(폴더 없음 등) 지연된 확인에서 버린다.
   - 이어 갈 때는 처음 누를 때와 같은 `enabled` 검사를 다시 거친다.
6. **꺼진 단추의 이유.**
   - `BenchAction::unavailable`이 팔레트의 `bench_reason`과 같은 판단을 두 언어로 준다.
   - 패널 단추와 벤치 쪽 단추가 이 이유를 툴팁과 선택자(`<id>-unavailable:`)로 단다.
   - `PickDocument`도 "연결이 없어야 하는 동작"에 넣었다. 팔레트에는 없는 동작이라 팔레트의 결과는 같다.
7. **탐색 질의를 station에 둔다.** 패널·벤치 쪽·마법사가 같은 답을 보므로 답의 질의를 스냅샷에 두었다. 새 질의가 앞 답을 지워서, 답이 없는 것과 빈 목록을 가른다.
8. **보기의 행.**
   - `found::Seen`은 스냅샷의 공유 목록과 깃발만 쥐고 포인터로 견준다. 그래서 전경에서 싸다.
   - 글은 행과 함께 백그라운드에서 짓고, 마지막에 요청한 투영만 보인다. render에서는 짓지 않는다.
9. **마법사 내부.**
   - 칸마다 입력 하나를 쥐고, 지금 단계의 칸만 그린다. 그래서 뒤로 가도 값이 남는다.
   - 앞으로는 [다음]으로만 가고, 단계 줄은 뒤로만 간다. 건너뛴 검사가 생기지 않게 하려는 것이다.
   - 레지스트리가 바뀌면 첫 단계로 돌아가고 글은 남긴다.
   - TCP 주소는 전처럼 직접 적는다. 표준 드라이버가 TCP를 열거하지 않기 때문이다.
   - TCP 주소의 꼴은 주소 단계에서 쓰기 함수 `compose`를 장비 하나와 자리표시 역할 하나로 불러 확인한다. 새 검사기를 만들지 않았고, 이 시험 구성은 남기지 않는다.
   - [역할 적용]은 전처럼 DUT·벤치 이름을 요구한다.
   - 그룹 칸은 쉼표 뒤의 마지막 이름을 찾고 바꾼다.
10. **시험 모듈 속성.** clippy의 `allow-unwrap-in-tests`는 `cfg(test)` 그 자체만 시험 모듈로 안다. 그래서 `tests/setup` 모듈의 속성을 `#[cfg(test)] #[cfg(feature = "fixtures")]` 두 개로 나눴다. 뜻은 전과 같다.

## gate 출력

```
[gate] mode=core tree=D:\hbstudio-wt\g1 scope=D:\hbstudio-wt\coord\packages\FX-WIZ\scope.txt base=3f841f50f2d1469571095dfed197c33d00e75d3e; 17 changed path(s)
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc
[gate] Paths: 17 changed path(s) authorized (committed since base, index, working tree, untracked)
[gate] Layers: 50 workspace crate(s) checked against the policy; API rules applied to 50 crate(s); fixture paths checked in 784 file(s) outside tests/ and src/fixtures/
[gate] Selection: owners of changed files [hbs_station, hbs_view_bench, hbstudio]; crate entries [hbstudio]; readers of changed files [hbs_schema (docs/spec/ux.md), hbs_shell (docs/spec/ux.md), hbs_ui (docs/spec/ux.md), hbs_view_bench (fixtures/s9/bench_wizard/board.dut.toml, fixtures/s9/bench_wizard/desk.bench.toml), hbs_view_diagram (docs/spec/ux.md), hbs_view_explorer (docs/spec/ux.md), hbs_view_problems (docs/spec/ux.md), hbs_view_settings (docs/spec/ux.md), hbs_view_source (docs/spec/ux.md), hbs_workspace (docs/spec/ux.md), hbstudio (docs/spec/ux.md)]; unresolved readers [hbs_bench]
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```
커밋 b46c2c32의 트리에서 돌렸다. `hbstudio` 시험 258개가 모두 통과했다. 전체 출력은 `D:\hbstudio-wt\g1\target\fxwiz\gate.txt`에 있다.

## 계약과 다른 점, 남은 것

- **안전 위치의 목록이 없다.**
  - 목록은 타입의 선언(`hbs_catalog::SafeDecl::ByRole`)에 있다. 그러나 `hbs_view_bench`가 `hbs_catalog`에 의존하지 않아 그 갈래를 이름으로 가를 수 없다.
  - `Cargo.toml`은 보호 경로라 고치지 않았다. 이 판에서는 글 칸이고 이름 꼴만 확인한다(요청 1).
- **끝점·채널과 기대 신원 항목도 목록이 없다.**
  - 레지스트리의 `BenchDriverFields`(`hbs_workspace`, 범위 밖)에 그 선언이 없다.
  - 기술 파일의 `channels = { first, count }`와 `identify.reply`의 필드는 `hbs_bench`가 읽지만 작업공간 표면에 나오지 않는다(요청 2).
  - 이름에서 뜻을 짓지 않으려고, 탐색 단서의 이름(`serial` 등)을 신원 항목 후보로 내놓지 않았다. 단서의 값만 기대 값 후보로 낸다.
- **중복 하나.** `hbstudio/src/assembly_register.rs`(범위 밖)의 `bench_reason`과 `BenchAction::unavailable`이 같은 판단을 한다(요청 3).
- **절차 사고(보고).**
  - PowerShell의 `[IO.File]::ReadAllText`/`WriteAllText`에 상대 경로를 한 번 줬다. 그래서 .NET 현재 폴더인 주 worktree(`D:\hbstudio`)의 `crates/hbs_view_bench/src/editor.rs` 한 줄(`let mut rows` → `let rows`)이 바뀌었다.
  - `git diff`로 그 한 줄뿐임을 확인하고, 곧바로 `git checkout -- crates/hbs_view_bench/src/editor.rs`로 되돌렸다.
  - 주 worktree의 `git status`는 비어 있고, 커밋하거나 남긴 것은 없다. 그 뒤로는 절대 경로와 편집 도구만 썼다.
- **소유자 확인 필요.**
  - 마법사: 단계 줄 단추, 콤보박스 목록의 자리와 겹침, 역할 단계의 칸 수와 길이.
  - 벤치 쪽: 단추 일곱이 감기는 모양, 신원 행과 탐색 행의 길이와 잘림.
  - 패널: 탐색 행과 주소 행의 단서 글, 꺼진 단추의 툴팁.
  - 탐색 찾기 창: 줄과 세부(드라이버·팩·상태).
  - 실제 한글 입력기로 칠 때의 목록.

## 의존성과 lock 변경

없음.

## 리드에게 요청

1. **`crates/hbs_view_bench/Cargo.toml`에 `hbs_catalog.workspace = true`.**
   - 계층이 허용한다(뷰 → 순수).
   - 그러면 마법사의 안전 위치 칸이 고른 타입의 `SafeDecl::ByRole` 위치(기본 표시 포함)에서 고르는 콤보박스가 되고, 목록 밖의 단어를 역할 단계에서 거부할 수 있다.
   - FX-MON의 `names::safe_positions`와 같은 꼴이다.
2. **`hbs_workspace::BenchDriverFields`에 드라이버가 선언한 채널(`channels`)과 신원 필드(`identify.reply`의 이름)를 싣는 꾸러미.** 그 뒤 마법사의 끝점·채널과 기대 신원 항목을 고르는 칸으로 바꾼다.
3. **`assembly_register.rs`의 `bench_reason`이 `hbs_view_bench::BenchAction::unavailable`을 부르게.** 팔레트·패널·벤치 쪽의 이유가 한 함수로 모인다. 같은 물결의 FX-UI3 범위나 뒤 꾸러미에서 한다.
4. **문서 2차.** `docs/manual/README.md`에서 다음을 고친다:
   - 벤치 패널 단추 표: [탐색]이 지금 「벤치 설정 마법사를 엽니다」로 적혀 있다.
   - 「사전 점검과 연결의 차례」: 고른 뒤 이어 가기.
   - 설정 항목 보기: 탐색·신원 확인·연결 단추, 신원 행과 탐색 행.
   - 벤치 설정 마법사: 단계, 고르는 칸, 그 단계에서의 거부, TCP 직접 입력.
5. **`fixtures/README.md`(범위 밖)에 행 추가.** `s9/bench_wizard`는 마법사가 쓰는 두 파일의 손 기준이다(FX-WIZ).

REPORT FX-WIZ b46c2c32dce856e245f6e7baa343c78c654d0d0f gate=PASS
