# hbs_view_monitor · 모니터

station이 발행한 역할별 읽기와 콘솔을 받는다. 고정 높이 가상 목록의 각 행은 값·출처·원천·시계·나이를 가진다. 기록의 누락은 띠의 끊김이다. 수동 요청은 현재 연결과 역할을 고르고 엔진이 답한 때의 결과를 표시한다.

끝점의 입력 폼과 읽기 목록은 현재 레지스트리의 타입 판과 멤버 선언을 사용한다. 타입이 레벨로 선언한 읽기만 띠로 그리며 단위·원천·시계가 달라지거나 같은 연결의 배치가 유실되면 두 값을 잇지 않는다. 나이는 기준 관찰 시각과 시계 이름을 함께 표시한다. 요청은 사람이 고른 종류와 멤버, 타입으로 읽은 인자, 연결 관찰 판, 정지 토큰 또는 기록 폴더를 가진다. 직접 고른 끝점은 승인된 세션 바인딩을 그대로 쓴다. [수동 세션 손 대화록](../../fixtures/s5/control/manual-scope.transcript)

### FX-MON · 고르는 칸과 효과 등급 (판정 96, FR-UXB-18)

수동 조작 폼의 대상 칸은 키트의 콤보박스(`hbs_ui.md` T068)다. 칸에 글을 치면 그 글을 품은 이름만 원래 차례로 남고(ASCII 글자의 대소문자는 가리지 않는다) 찾은 부분이 표시된다. 위·아래 키와 Enter, 또는 누름으로 고른 이름이 칸의 글이 된다. 목록에 없는 이름도 칠 수 있다. 폼은 그 이름을 지금처럼 이유와 함께 거부한다(`쓸 수 없음(이유)`). 목록이 비면 키트의 `후보 없음`이다.

| 칸 | 목록의 이름 | 곁의 글 |
|---|---|---|
| 역할 | 현재 연결의 관찰이 타입을 준 역할(`role_type` 증거)을 그 차례로, 그다음 그 채널이 적은 다른 역할 | `타입 <이름>` / `Type <name>` |
| 멤버 | 그 역할의 타입(레지스트리)이 선언한 것. 읽기는 파생이 아닌 레벨 읽기, 동사는 모든 동사 | `효과 등급 · <등급>` / `Effect class · <class>` |
| 벤치 파일의 장비 | 고른 파일의 마지막 사전 점검이 읽은 장비, 그다음 마지막 연결의 관찰이 본 장비 | 벤치 파일이 적은 드라이버: `드라이버 <id>` / `Driver <id>` |
| 끝점 | 마지막 사전 점검과 마지막 연결의 관찰이 본 채널의 끝점. 장비 칸이 채널이 관찰된 장비를 적으면 그 장비의 것만 | `장비 <이름>` / `Device <name>` |
| 채널 | 같은 관찰의 채널. 장비 칸과 끝점 칸이 관찰된 것을 적으면 그것으로 좁힌다 | `<장비>.<끝점>`, 배선된 역할이 있으면 뒤에 ` · 역할 <이름>` / ` · Role <name>` |
| 타입@판 | 레지스트리의 타입 판, 레지스트리의 차례 | 없음 |
| 안전 위치 | 타입@판 칸이 적은 등록된 판이 선언한 안전 위치(`[safe.position.<word>]`). 안전 상태가 하나로 고정되었거나 없는 타입, 등록되지 않은 판은 빈 목록 | 기본 위치에 `기본` / `Default` |

- 직접 선택의 세션 역할은 새 이름이라 목록이 없다.
- 목록은 선언과 관찰이 준 이름뿐이다. 이름에서 다른 이름을 짓지 않는다. 예: 배선 글의 마디를 끝점이나 채널로 가르지 않는다(그 가름은 열린 장비가 정한다).
- 목록은 폼을 다시 지을 때(station 사건, 새 입력, 칸의 글이 바뀜) 짓고 render 안에서 짓지 않는다. 같은 글에 같은 목록이면 다시 주지 않아 키보드 강조가 남는다. 고른 이름이 칸에 들어가며 생긴 변화는 목록을 다시 열지 않는다.
- 키트가 목록을 거절하면(후보의 글에 줄바꿈) 패널의 알림 줄이 `이름 목록을 보일 수 없음 · 후보 <번호> · <원인>` / `List of names not shown · Candidate <n> · <cause>`이다. 원인은 키트의 `ComboBoxCandidateErrorKind::message_in(lang)`의 창 언어 글이다(예: `표시 글에 줄바꿈이 있음`). 꾸러미 UXR-L2가 바꿨다: 전에는 종류의 `Debug` 이름(`Multiline`)이었다(`ux.md` 13.2). 벤치 설정 마법사와 새 프로젝트 마법사의 같은 줄도 같은 원인 글이다(전에는 영어 한 벌).

**효과 등급.** 멤버 칸이 그 타입이 선언한 멤버를 적으면 [수동 요청] 바로 앞에 `효과 등급 · <등급>` / `Effect class · <class>`가 키트의 상태 라벨로 보인다.

- 등급의 글은 설계 2·3장의 철자다: `observe`, `setpoint`, `stimulate`, `energize`, `de_energize`, `destructive`, `unguarded`.
- 읽기는 `observe`다(`hbs_engine.md` 16.11: 읽기 호출은 등급 `observe`).
- 동사는 타입의 선언이다(`DeviceType::effect_of`). 안전 쪽에 따라 달라지는 동사(`effect = { toward_safe, otherwise }`)는 관찰이 그 역할의 안전 위치(`safe_position` 증거)를 줄 때만 정한다. 관찰이 말하지 않거나, 값을 얻지 못했거나, 타입이 그 쪽을 정할 수 없으면 `알 수 없음` / `Unknown`(고정 어휘)이다. 안전한 쪽으로 다루지 않는다.
- `energize`, `destructive`, `unguarded`와 `알 수 없음`은 아이콘 `Warning`과 색조 `Warning`, 그 밖은 `Info`와 `Info`다.
- 역할의 요약 줄은 동사마다 `<동사> (<등급>)`을 붙인다.

**가드는 그대로다.** 이 절은 무엇을 보낼지 고르는 화면만 바꾼다. 보내는 요청(`ManualRequest`), 가용성 검사(`BenchSnapshot::manual_available`), 가드, 한계, 확인, 무장의 규칙과 길은 바꾸지 않는다. 엔진이 제품이 정의하지 않은 타입의 동작을 무장에서 `energize`로 다루는 규칙(설계 3장, 가드의 `bench_effect`)은 아래 FX-UI3 절대로 화면이 선언 등급 곁에 보인다.

#### FX-UI3 · 가드의 등급 (판정 96, FX-MON 요청 2)

```rust
pub fn guard_effect(declared: EffectClass, product_type: bool) -> EffectClass;   // 새것
```

- **규칙.** 벤치에서 가드는 제품 팩이 아닌 타입의 동작을 무장 시 `energize`로 다룬다. 다만 선언이 이미 `energize`, `destructive`, `unguarded`이면 그대로다(설계 3장). 수동 요청의 가드가 쓰는 엔진의 규칙(`hbs_engine` `guard::bench_effect(declared, !product_type)`, `manual.rs`)이고, 타입이 제품 팩의 것인지는 레지스트리의 팩 상태다(`Registry::pack_of_type`의 `PackState::Product`. 팩이 없는 타입은 아니다). 읽기는 `observe`이고 올리지 않는다.
- **보임.** 가드가 등급을 올리면 등급의 글이 선언 등급 곁에 가드의 등급을 단다: `효과 등급 · setpoint · 가드 energize` / `Effect class · setpoint · Guard energize`. [수동 요청] 앞의 줄, 멤버 칸의 목록, 요약 줄(`set_speed (setpoint · 가드 energize)`)이 같은 글이다. 경고는 실제로 다뤄질 등급, 곧 가드의 등급으로 정한다(`energize`면 `Warning`). 가드가 올리지 않으면 지금처럼 선언 등급뿐이다. `ManualFormFrame::effect`는 그 글과 경고 여부다.
- **같은 규칙인지.** 모니터는 엔진에 의존할 수 없다(`layers.json`). `hbstudio`의 시험 `fx_ui3::monitor::the_guard_class_is_the_engines_bench_effect`가 엔진 원문의 `bench_effect`, `power_effect`, 수동 요청의 호출, 타입의 신뢰를 실행 때 읽어 모든 등급에서 `guard_effect`와 견준다. 엔진의 줄이 바뀌면 이 시험이 모니터가 따를 때까지 실패한다.
- 시험: `tests/form/names.rs`의 `the_guards_class_stands_beside_a_class_it_raises`(규칙의 표, 데모 레지스트리의 `demo.fan`(팩 `demo`, 허용 안 됨)과 std 타입, 두 언어), `tests/form/pickers.rs`의 `the_effect_line_says_the_guards_class_beside_the_declared_one`(창 없는 패널), 바꾼 `the_role_and_member_pickers_list_the_observed_roles_and_the_declared_members`(`demo.fan`의 동사 목록과 요약 줄).

공개 표면(더하기만):

- `MonitorPick`: 역할, 멤버, 장비, 끝점, 채널, 타입@판, 안전 위치.
- `MonitorPanel::picker(MonitorPick) -> Option<Entity<ComboBox>>`. `bind` 전과, 닫힌 직접 선택의 칸은 `None`.
- `MonitorPanel::manual_form() -> Option<ManualFormFrame>`: 요약 줄, 효과 등급 줄과 경고 여부, `쓸 수 없음(이유)`.
- 요약 줄과 요청의 `쓸 수 없음(이유)`는 `painted_text`로 그린다.

시험: `tests/form/names.rs`(이름과 등급), `tests/form/pickers.rs`(창 없는 패널: 칸마다의 목록, 효과 등급 줄, 목록에 없는 이름의 거부, 키보드로 고르기, 직접 선택), `crates/hbstudio/tests/fx_mon`(조립: std 팩의 레지스트리에서 역할과 동사를 키보드로 고르고, 보내기 전에 `energize`를 보고, 보낸다).

### FX-SIMMON · 시뮬레이션 실행의 모니터 (FR 판정 97, FR-GAP-22)

모니터는 station이 보이는 세션(`StationSnapshot::monitor()`, `hbs_station.md`의 같은 이름 절)의 값을 보인다: 벤치 연결의 것, 또는 시뮬레이션 실행의 것. 행과 띠, 나이, 유실 줄은 앞과 같은 코드가 짓는다. 실행의 값에는 원천 `시뮬레이션`과 그 값의 시계(가상)가 붙고 검증 수준은 붙지 않는다(벤치 드라이버의 값에만 붙는다).

```rust
pub struct RunFacts { pub generation: u64, pub run: Arc<str>, pub monitor_from: u64,   // monitor_from: MON-FIX2
    pub roles: Option<Arc<[(Name, TypeId)]>>, pub state: Option<(LocalizedText, Severity)> }
pub struct MonitorHead { pub text: SharedString, pub severity: Severity }
impl MonitorPanel {
    pub fn set_run(&mut self, facts: Option<RunFacts>, w: &mut Window, cx: &mut Context<Self>);   // 새것
    pub fn head(&self) -> Option<&MonitorHead>;                                                   // 새것
}
pub const SIMULATION_SESSION: UiPhrase;                                                          // 새것
// ManualFormFrame::simulation: bool (새 필드)
```

- **머리.** 목록 위의 상태 라벨이 지금 보이는 값이 누구의 것인지 말한다. 벤치 연결은 `벤치 연결 <세대>` / `Bench connection <n>`, 시뮬레이션 실행은 `시뮬레이션 실행 <실행 id>` / `Simulation run <id>`(단계 낱말 `시뮬레이션 실행`)이고, 조립이 그 실행의 사실을 주었으면 ` · <실행 상태 낱말>`을 붙인다: 도는 동안 `실행 중`, 끝나면 `hbs_runs`의 끝 낱말(`끝남`, `정지 완료`, `끝남 · 제어 상실 · <철자>`, …). 낱말과 아이콘은 실행 패널과 한 대응이다: `hbs_runs`의 `RunView::state_words`와 `RunView::state_tone`(FX-SIMMON 수정 F3. 표는 ux 3절 「라벨의 아이콘」의 모니터 머리 행). 아무 세션도 값을 보내지 않았으면 머리가 없다. 뒤에 바뀜(FU-RUN, main `db033b9`): 닫힌 벤치 연결의 값은 머리가 `벤치 연결 <세대> · 연결 안 됨` / `Bench connection <n> · Disconnected`다(아래 「FU-RUN」 절).
- **실행의 사실.** 조립이 현재 시뮬레이션 실행의 사실을 준다(`set_run`): 엔진 세션과 실행 id, 그 실행 계획의 역할과 타입, 실행 상태 낱말. 보이는 실행 모니터와 세대·id가 같을 때만 쓴다(뒤에 바뀜, MON-FIX2: 그 모니터의 번호가 실행의 시작 번호 이상이어야 한다. 아래 「MON-FIX2」 절). 다른 실행의 사실은 쓰지 않는다(머리는 실행 id뿐, 띠 없음). 보이는 실행의 사실은 다음 실행의 사실이 와도 그 값과 함께 남는다(패널이 그 실행의 마지막 사실을 둔다): 다음 실행이 시작해 아직 배치를 보내지 않은 동안(첫 읽기 전의 중단점 같은 때) 끝난 실행의 머리는 끝 낱말을, 그 값은 띠를 그대로 가진다(수정 F2). 모니터가 다른 세션을 보이면 그 사실은 버린다.
- **띠.** 실행의 레벨 읽기는 그 실행 계획이 역할에 묶은 타입(정확한 판, `Registry::type_by_id`)이 레벨로 선언한 읽기다. 계획을 모르면 값은 보이고 띠는 없다. 세션이 바뀌면 행을 비우고 새로 지으므로 두 세션의 값이 한 띠에 이어지지 않는다. 뒤에 바뀜(MON-FIX): 세션이 바뀌었는지는 세션 이름만이 아니라 엔진 세션과 station의 실행 모니터 번호로 본다(아래 「MON-FIX」 절).
- **끝난 뒤.** 실행이 끝나도, 그 엔진 세션이 끝나도, 다음 실행이 시작해도 그 값과 머리(끝 낱말 포함)와 띠가 남는다. 다른 세션의 첫 배치가 오면 그 세션으로 바뀐다.
- **수동 조작.** 보이는 값이 실행의 것이고 벤치가 연결되어 있지 않으면 [읽기]·[동사] 선택을 숨기고 [보내기]와 [수동 세션 한계 입력]을 비활성화한다. 차단 이유는 `쓸 수 없음(시뮬레이션 세션에는 수동 조작이 없음)` / `Unavailable (no manual operation in a simulation session)`이다. 꺼진 단추의 툴팁과 폼의 `쓸 수 없음` 줄이 그 글이고 누름은 아무것도 하지 않는다. 시뮬레이션의 수동 조작은 열린 결정이다(S5-OD-10). 벤치가 연결되면 벤치의 규칙이 그대로다.
- **화면 라벨(두 언어).** `벤치 연결 <n>` / `Bench connection <n>`, `시뮬레이션 세션에는 수동 조작이 없음` / `No manual operation in a simulation session`. 상태 낱말은 고정 어휘(`시뮬레이션 실행`, 실행 상태 축)뿐이다. 뒤에 바뀜(FU-RUN, main `db033b9`): 닫힌 벤치 연결의 머리에 장비 축의 `연결 안 됨`이 더해졌다.
- **시험.** `tests/session/mod.rs`(창 없는 패널): 실행의 값의 원천·시계·나이, 계획 타입의 띠, 콘솔 줄, 머리의 실행과 상태와 아이콘, 꺼진 컨트롤의 이유(두 언어, 누름이 여는 것 없음), 다음 실행의 사실이 와도 끝난 실행의 머리와 띠가 그 실행의 첫 배치까지 남음(`an_ended_runs_head_and_strips_stay_until_the_next_runs_first_batch`), 보인 적 없는 실행의 사실은 쓰지 않음, 벤치 연결의 머리. 조립의 시험은 `crates/hbstudio/tests/fx_simmon`.

### 화면 언어 (S7-LANG3)

수동 조작 폼의 거절 이유(`StationError::reason_in`), 벤치 상태(`BenchSnapshot::status_in`), 벤치 오류(`BenchFault::description_in`), 요청 거절(`StationError::message_in`)은 화면 언어로 보인다.

한국어를 고르던 기본을 지운 뒤(S7-LANG4): 마지막 수동 기록 줄의 결과 낱말은 `manual_outcome_in(창의 언어, …)`이다(전에는 언제나 한국어였다). 한계 수량의 읽기 실패는 `QuantityParseError::message_in`, 입력 거절은 `InputError::message_in`의 창의 언어다.

### FX-UI2b · 벤치 상태의 아이콘 (판정 96, FR-UXB-10)

수동 조작 폼의 벤치 상태 줄은 키트의 상태 라벨이고 아이콘은 `BenchSnapshot::status_severity`(계약 37)를 따른다. 시험: `tests/form/controls.rs`의 `the_form_bench_state_has_the_icon_of_its_state`.

### FX-UI2d · 보낼 수 없는 값 (판정 96 9절, FX-UI1b 요청 3)

통신이 실을 수 없는 값(`manual_argument`의 `hbs_wire::WireError`. 그 `Display`는 영어뿐이다)은 창의 언어로 `<인자> · 보낼 수 없는 값(<코덱의 철자>)` / `<argument> · Value cannot be sent (<spelling>)`이다. 직접 고른 끝점의 한계는 `한계 수량 <글> · 보낼 수 없는 값(…)`이다. 철자는 그 고장의 `Debug`다. 시험: `tests/form/controls.rs`의 `a_value_the_wire_cannot_carry_is_said_in_the_windows_language`. 뒤에 바뀜(FU-RUN2, main `9b3e1bb`): 괄호 안은 철자가 아니라 그 고장의 글 `WireError::message_in`(꾸러미 FU-LANG)의 창의 언어다: `<인자> · 보낼 수 없는 값(<고장의 글>)` / `<argument> · Value cannot be sent (<fault words>)`, 예 `voltage · 보낼 수 없는 값(쓸 수 없는 값: <세부>)` / `voltage · Value cannot be sent (Unsupported value: <detail>)`. `Debug` 철자는 화면에 오지 않는다. 같은 시험이 고장의 글이 창의 언어로 오는지 본다(이 판의 값은 모두 통신이 실으므로 진짜 고장은 시험에서 만들 수 없고, 고장의 글은 손으로 쓴 그 함수의 꼴이다).

### FU-RUN · 값의 글과 닫힌 연결의 머리 (이어받기 안내 3.4절)

공개 표면은 바뀌지 않는다.

- **값의 글.** 행의 `<값> · <출처> · <원천>`은 `hbs_station::monitor::reading_text_in`이 짓는다(`hbs_station.md`의 「FU-RUN · 값의 글」). 실행 패널의 역할 읽기(`hbs_view_run.md`의 FX-LIVE 절)와 같은 함수이고, 글은 앞과 같다. 벤치 드라이버의 값에 주는 것은 그 읽기의 능력(타입이 선언한 그룹, 없으면 `base`)에 대해 그 역할에 배선된 장비의 `verification` 증거가 관찰한 값이다(앞과 같은 증거). 낱말(`선언됨`, `자기 시뮬레이션과 일치`, `이 버전이 모르는 값 <철자>`, `검증 수준 알 수 없음`)은 그 함수가 고른다. 시뮬레이션 실행의 값에는 증거를 주지 않는다. 그래서 실행의 모니터에 벤치 드라이버를 원천으로 적은 값이 오더라도 `벤치 드라이버 · 검증 수준 알 수 없음`이다(앞에는 수준 자리가 빈 글이었다).
- **닫힌 연결의 머리.** 보이는 값이 벤치 연결 `<n>`의 것이고 station의 열린 연결(`BenchSnapshot::connection`)이 `<n>`이 아니면 머리는 `벤치 연결 <n> · 연결 안 됨` / `Bench connection <n> · Disconnected`다. 엔진의 닫힌 관찰이 연결을 지운 때이고(`closed`), 그 값은 다른 세션의 첫 배치까지 남는다. 낱말은 장비 축의 고정 어휘이고, 벤치 패널의 상태 줄(`BenchSnapshot::status_in`)이 닫힌 연결에 쓰는 낱말과 같다. 아이콘은 그대로 `Info`다(`status_severity`가 닫힌 관찰에 주는 것과 같다). 제어를 잃어 연결이 아직 station에 남은 동안(`낡음`)은 이 낱말을 붙이지 않는다: 닫힘을 관찰하지 않았다.
- 시험: `src/series.rs`의 `a_rows_words_are_the_run_panels_words_with_its_own_capabilitys_level`(행의 글이 `reading_text_in`의 글이고 각 읽기가 제 능력의 수준을 받음, 두 언어, 손 글), `tests/levels/verification.rs`의 `each_reading_uses_its_bound_device_and_its_own_capability`(읽기마다 받는 증거의 값), `tests/session/mod.rs`의 `a_closed_bench_connections_head_says_it_is_disconnected`(열린 연결의 머리, 닫힌 뒤의 머리와 남은 값, 두 언어).

### FU-RUN2 · 증거를 찾는 곳

공개 표면과 화면 글은 바뀌지 않는다.

- 벤치 연결의 읽기마다 그 수준의 증거를 찾는 일(역할 → 배선된 장비 → 그 읽기 능력의 `verification` 증거)은 레지스트리의 몫(관찰의 `role_type` 증거 → `Registry::lookup` → 타입의 읽기와 그 그룹)까지 `hbs_station::monitor::bench_readings` 하나가 한다(`hbs_station.md`의 「FU-RUN2 · 능력의 증거를 찾는 곳과 수준의 낱말」). 실행 패널의 역할 읽기와 같은 찾기이고, 벤치 패널의 벤치 드라이버 수준도 같은 장비의 찾기(`capability_verification`)를 쓴다. 모니터가 그 답에서 더 읽는 것은 읽기가 레벨인지(띠)뿐이다. 한 역할을 두 번 타입한 관찰에서는 앞과 같이 뒤의 타입이다.
- 시험: `tests/levels/verification.rs`의 `each_reading_uses_its_bound_device_and_its_own_capability`가 행의 레벨 여부와 증거가 station의 찾기(`bench_readings`)가 주는 그대로인지도 본다.

## 내용 화면 배치 (UIX-B)

관측 목록의 열은 역할.읽기.필드, 값, 출처, 원천, 시계·구간, 나이, 띠 순서다. 값·출처·원천은 `hbs_station::monitor::reading_text_parts_in`이 지은 낱말을 각각 받는다. 목록이나 모르는 원문에 든 ` · `는 같은 칸에 남고, 벤치 드라이버의 검증 수준은 원천 칸에 붙는다. 고정 높이의 행을 가상화한다. 머리와 행은 같은 최소 폭 44rem을 사용하고, 창이 좁으면 같은 가로 막대로 스크롤한다. 값을 고르면 Details에 검증 수준과 보관 제한을 포함한 전체 관측 설명을 표시한다. 수동 요청은 목록 아래에 있다.

## 소유자 리뷰 회차의 표시

관측 표의 값 칸은 코드 글꼴이다. 시각과 나이는 정수로 나타낼 수 있는 초·밀리초·마이크로초 또는 나노초를 쓴다. 전체 증거는 상세와 툴팁에 원래 나노초와 시계 이름으로 남는다.

측정 표 머리는 들여다보기 표와 같은 키트 치수다. 수동 조작 줄에서 읽기·동사를 고르고 요청을 보낸다. 수동 세션 한계 입력은 모니터 패널 머리의 더 보기 메뉴에서 연다. 요청에서 확인된 효과 등급을 표시한다.

수동 요청의 역할과 멤버는 이름표가 들어간 선택 칸으로, 매개변수는 이름과 입력값을 한 줄로 표시한다. 시뮬레이션에서는 수동 송신이 비활성인 이유를 보인다. 벤치에서는 읽기와 동작이 서로 다른 요청이므로 선택을 유지한다.

관측 표의 가로 막대로 Age와 Strip까지 이동한다. 역할·멤버 콤보는 UI 글 크기다. 수동 세션 한계는 패널 머리의 더 보기 항목이다. 조립은 `manual_limit_menu`로 항목을 얻고 `toggle_manual_limit`로 같은 폼을 열고 닫는다. 시뮬레이션에서는 사유와 함께 비활성이다.

## 꾸러미 FU3-UI: 수동 줄의 열

표 아래의 줄(벤치 상태, 수동 줄 `Manual` / `수동 조작`, 요약, 이유)은 표의 글 열에서 시작한다: 머리의 10 DIP와 칸의 안쪽 0.25 rem이다(견본에서 수동 줄과 표의 칸은 같은 10 px 열). 앞은 표 글보다 3~4 DIP 왼쪽이었다. 시험: `tests/form/controls.rs`의 `the_manual_row_starts_at_the_tables_text_column`(UI 14와 18).

## 꾸러미 BB3-FIX-UI: 상세의 막대 (BB3-UI F1)

- 고른 행의 상세는 패널 높이의 30 %까지이고, 글이 더 높으면 상세가 세로로 넘기며 키트의 막대가 상세 위에 보인다(`ux.md` 4절, J57). 고른 행이 없으면 상세도 막대도 없다.
- 관측 목록(가상 목록)도 표의 높이보다 행이 많으면 키트의 세로 막대를 보인다(`VirtualList::set_scrollbar`). 표의 가로 막대는 전부터 있다.
- 시험: `tests/session/mod.rs`의 `details_taller_than_their_place_show_the_kit_bar`(상세의 막대, 낮은 창에서 목록의 막대).

## 꾸러미 MON-FIX: 같은 id의 다음 실행 (판정 J127, LOAD-3)

공개 표면과 화면 글은 바뀌지 않는다. `MonitorPanel::set_snapshot`은 받은 스냅샷을 지금 엔진 세션의, 그 스냅샷이 적은 세션 이름과 번호의 값으로 보인다.

- **결함.** 실행 id는 실행 폴더마다 `00000001`부터이므로 다음 실행이 끝난 실행의 id를 가질 수 있다(다른 엔진 세션에서도, 한 세션의 연달은 실행에서도). 패널은 행을 세션 이름(`MonitorSnapshot::session`)이 바뀔 때만 비웠고, 두 실행의 이름은 같은 `Run("00000001")`이다. 그래서 다음 실행의 첫 배치가 머리를 그 실행의 것(`시뮬레이션 실행 00000001 · 실행 중`)으로 바꾼 뒤, 새 행이 백그라운드에서 지어질 때까지 끝난 실행의 값이 그 머리 아래에 보였다(정직성 4·6).
- **누구의 값인가.** 패널은 행이 누구의 값인지를 셋으로 둔다: 엔진 세션(실행의 것은 `RunMonitor::generation`, 벤치 연결의 것은 station의 `generation`), 세션 이름, station의 실행 모니터 번호(`MonitorSnapshot::opened`, `hbs_station.md`의 「MON-FIX」 절). 셋 중 하나가 바뀌면 같은 갱신 안에서 행을 비우고 목록의 수를 0으로 한 뒤 새 행을 백그라운드에서 짓는다. 머리가 바뀌는 갱신과 같으므로, 다음 실행의 머리 아래에 앞 실행의 행이 보이는 프레임이 없다. 그동안 목록은 키트의 빈 글 `표시할 관측 없음`이다. 백그라운드에서 다 지어진 행은 그때도 같은 셋의 것일 때만 쓴다.
- **같은 것.** 벤치 연결 번호도 엔진 세션마다 1부터다. 패널이 숨은 동안 새 엔진 세션이 같은 번호로 연결하면, 다시 보일 때 앞 연결의 행이 새 행이 지어질 때까지 보였다. 엔진 세션이 셋에 있으므로 이제 보이지 않는다. 같은 셋의 새 배치(같은 실행의 다음 값)는 앞과 같이 행을 비우지 않고 바꾼다.
- **그대로인 것.** 다음 실행이 아직 배치를 보내지 않은 동안 끝난 실행의 머리와 값과 띠가 남는 규칙(FX-SIMMON 수정 F2)은 그대로다.
- **남은 것(범위 밖).** 한 엔진 세션에서 같은 id의 다음 실행이 시작해 첫 배치를 보내기 전에는 조립이 주는 다음 실행의 사실(`RunFacts`)과 끝난 실행의 사실이 엔진 세션과 id가 같아 패널이 둘을 가를 수 없다. 그동안 머리는 다음 실행의 상태를 끝난 실행의 값 위에 단다. 가르려면 사실에 실행을 가르는 값이 있어야 하고 그것은 조립(`crates/hbstudio`)의 몫이다. 뒤에 고침: 아래 「MON-FIX2」 절.
- 시험: `tests/session/mod.rs`의 `the_next_run_of_the_same_id_never_shows_the_ended_runs_rows`(다른 엔진 세션의 같은 id: 첫 배치가 온 갱신에서 머리는 다음 실행의 것이고, 아무 작업도 돌기 전 패널의 행과 창에 그린 칸에 끝난 실행의 값이 없음, 작업이 끝나면 다음 실행의 값), `the_next_run_of_the_id_in_the_same_engine_session_takes_the_rows_off`(같은 엔진 세션, 번호 2의 실행 모니터), `a_connection_of_the_same_number_in_the_next_engine_session_takes_the_rows_off`(숨은 동안 새 엔진 세션의 같은 번호 연결).

## 꾸러미 MON-FIX2: 다음 실행의 첫 배치 전 (판정 J166)

- **결함.** 한 엔진 세션에서 같은 id의 다음 실행이 시작해 첫 배치를 보내기 전에는 station이 끝난 실행의 모니터를 보이고, 조립이 주는 다음 실행의 사실과 그 모니터의 엔진 세션·id가 같았다. 그래서 머리가 다음 실행의 상태(`실행 중`)를 끝난 실행의 값 위에 달았다(정직성 4·6).
- **실행의 시작 번호.** `RunFacts::monitor_from`은 실행을 시작할 때 station의 다음 실행 모니터 번호다(`hbs_runs::RunView::monitor_from`, `hbs_station.md`의 「MON-FIX2」 절). 사실은 보이는 실행 모니터와 엔진 세션·id가 같고 그 번호(`MonitorSnapshot::opened`)가 `monitor_from` 이상일 때 그 모니터의 것이다(`RunMonitor::is_of`). 번호가 작은 모니터는 앞 실행의 것이므로 다음 실행의 사실은 끝난 실행의 값에 쓰지 않는다: 머리는 끝난 실행의 끝 낱말을, 값은 끝난 실행의 띠를 그대로 가진다(FX-SIMMON 수정 F2의 규칙). 다음 실행의 첫 배치(새 번호)가 오면 머리는 그 실행의 상태이고 행은 MON-FIX의 규칙대로 비워진 뒤 새로 지어진다.
- **남겨 둔 사실의 자리.** 패널이 남겨 두는 앞 실행의 사실은 그때 보이던 실행 모니터의 번호와 함께 둔다. 그 사실은 그 번호의 모니터에만 쓰고, 다른 모니터가 보이면 버린다. 그래서 다음 실행의 사실이 오기 전에 그 첫 배치가 오더라도(시작의 답보다 배치가 먼저 처리된 때) 끝난 실행의 끝 낱말과 띠가 다음 실행의 값에 붙지 않는다: 머리는 실행 id뿐이다.
- **`set_run(None)`.** 조립은 시뮬레이션 실행이 시작을 청했고 아직 엔진의 id가 없는 동안 `None`을 준다(`hbstudio.md`의 「MON-FIX2」 절). 패널은 보이던 실행의 사실을 위의 자리에 남긴다.
- 화면 글과 다른 공개 표면은 그대로다.
- 시험: `tests/session/mod.rs`의 `the_next_run_of_the_id_in_the_same_engine_session_heads_only_its_own_values`(번호 2로 청한 다음 실행의 사실이 와도, 그 갱신과 작업이 끝난 뒤에도 머리·행·띠가 끝난 실행의 것, 첫 배치가 머리를 다음 실행의 것으로 하고 끝난 실행의 행을 지움, 다음 실행의 계획에 따라 띠 없음), `the_ended_runs_facts_stay_with_its_own_run_monitor`(사실 없이 온 다음 실행의 첫 배치에 끝난 실행의 끝 낱말과 띠가 붙지 않음, 사실이 오면 그 상태).

## 꾸러미 UXR-VIS: 치수

- 간격과 높이는 키트의 이름 붙은 단계이고(`hbs_ui.md`의 「꾸러미 UXR-VIS」), 크레이트의 단위 시험 `dimension_literals`가 리터럴이 없음을 본다. 남은 치수는 이름 붙은 상수(폭, 목록·대화상자 높이, 표지의 모양)이고 그 시험의 예외 목록에 이유와 함께 있다.
- 수동 조작 줄은 표의 글 열(시작선 더하기 칸의 Tight)에서 시작한다.

## 꾸러미 UXR-W3L: 수동 결과의 목록 (계약 변경 UXR-C4, `ux.md` 7.2 「수동 결과」, ADR 0072의 묶음 L)

- **자리.** 수동 줄(과 열린 수동 세션 한계의 폼) 아래의 가상 목록이다(`MonitorPanel::manual_list`). 행은 많아야 여섯 줄과 패널 높이의 30 %까지 보이고 나머지는 키트의 세로 막대로 넘긴다. 결과가 없으면 자리가 없다. 앞의 마지막 수동 기록 한 줄을 바꾼다.
- **행**(`ManualRow`, `manual_rows()`). 새 결과가 위다. 열은 측정 표의 열과 같다.
  - 결과의 줄: 요청(`읽기 · main.output`, `동사 · main.set · voltage 12 V`), 값 자리의 결과 낱말(`manual_outcome_in`)과 세부, 마지막 칸의 `사건 {n}`. 기록 폴더는 툴팁에 있다.
  - 읽은 필드의 줄: 값, 출처, 원천(드라이버의 검증 수준), 시계와 구간이다. 측정 표의 행과 같은 함수가 짓는다(`series::reading_parts`, `clock_interval`). 값은 답의 `readings`뿐이다: 값이 없는 답에는 이 줄이 없다.
  - `done`인 읽기의 답에 `readings`가 없으면 `알 수 없음(엔진이 읽은 값을 알리지 않음)` / `Unknown (the engine reported no values read)`, 필드가 없는 읽기면 `읽은 필드 없음` / `No fields read` 한 줄이다.
  - 밀려난 결과가 있으면 마지막 줄이 `앞의 수동 결과 {n}건 · 기록에 있음` / `{n} earlier manual results · in the record`(1이면 단수)다.
- 행의 툴팁과 Ctrl+C는 그 행의 온 글이다. 행이 바뀌면 고른 행이 풀린다.
- **세션.** station의 지금 연결의 목록만 그린다. 시뮬레이션 실행의 값을 보이고 연결이 없으면 그리지 않는다.
- 시험: `tests/results/mod.rs`의 `a_result_shows_its_request_outcome_event_and_only_the_values_it_read`, `the_results_past_the_bound_are_counted_in_one_line`, `the_panel_draws_the_results_of_the_connection_it_has`.
