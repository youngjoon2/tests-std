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
- 키트가 목록을 거절하면(후보의 글에 줄바꿈) 패널의 알림 줄이 `이름 목록을 보일 수 없음 · 후보 <번호> · <종류>` / `List of names not shown · Candidate <n> · <kind>`이다.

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

### 화면 언어 (S7-LANG3)

수동 조작 폼의 거절 이유(`StationError::reason_in`), 벤치 상태(`BenchSnapshot::status_in`), 벤치 오류(`BenchFault::description_in`), 요청 거절(`StationError::message_in`)은 화면 언어로 보인다.

한국어를 고르던 기본을 지운 뒤(S7-LANG4): 마지막 수동 기록 줄의 결과 낱말은 `manual_outcome_in(창의 언어, …)`이다(전에는 언제나 한국어였다). 한계 수량의 읽기 실패는 `QuantityParseError::message_in`, 입력 거절은 `InputError::message_in`의 창의 언어다.

### FX-UI2b · 벤치 상태의 아이콘 (판정 96, FR-UXB-10)

수동 조작 폼의 벤치 상태 줄은 키트의 상태 라벨이고 아이콘은 `BenchSnapshot::status_severity`(계약 37)를 따른다. 시험: `tests/form/controls.rs`의 `the_form_bench_state_has_the_icon_of_its_state`.

### FX-UI2d · 보낼 수 없는 값 (판정 96 9절, FX-UI1b 요청 3)

통신이 실을 수 없는 값(`manual_argument`의 `hbs_wire::WireError`. 그 `Display`는 영어뿐이다)은 창의 언어로 `<인자> · 보낼 수 없는 값(<코덱의 철자>)` / `<argument> · Value cannot be sent (<spelling>)`이다. 직접 고른 끝점의 한계는 `한계 수량 <글> · 보낼 수 없는 값(…)`이다. 철자는 그 고장의 `Debug`다. 시험: `tests/form/controls.rs`의 `a_value_the_wire_cannot_carry_is_said_in_the_windows_language`.
