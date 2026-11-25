# FX-MON 보고
- rev: 16 | package: FX-MON | status: done
- branch: pkg/FX-MON | commit: 8c13646d2a6d42053c7819b9580a986f38ed548b | gate: PASS

(하위 에이전트가 조율 폴더에 쓰지 못해 주도 세션이 에이전트의 마지막 메시지에 든 보고 본문을 옮겼다.)

## 변경 요약

지적마다 한 일:

- **FR-UXB-18 고침.**
  - 고르는 칸: `tests/form/pickers.rs`의 `the_role_and_member_pickers_list_the_observed_roles_and_the_declared_members`, `the_direct_selection_picks_from_the_bench_files_the_last_bench_and_the_registry`, `a_name_is_chosen_with_the_keyboard`, `crates/hbstudio/tests/fx_mon`의 `the_monitor_picks_role_and_verb_and_shows_the_effect_class_before_sending`.
  - 효과 등급: `the_effect_class_is_seen_before_sending_and_warns_when_dangerous_or_unknown`, 그리고 `tests/form/names.rs`의 순수 시험 8개.
  - 고치기 전 코드에서는 이 시험들이 컴파일되지 않는다. `MonitorPick`, `MonitorPanel::picker`, `manual_form`이 없다. 동작으로 보면 칸은 그냥 `TextInput`이라 목록이 없다. 요약 줄은 `동사 set_speed, start, stop`처럼 효과 등급이 없다. 보내기 전 효과 등급 줄도 없다.
  - 변이 확인(시험을 돌려 실패를 봄):
    - 안전 쪽을 모를 때 `toward_safe`로 짐작: 시험 4개가 실패한다.
    - 고른 뒤 목록을 닫지 않음: 키보드 시험이 실패한다.
    - 요약 줄에서 등급을 뺌: 시험 2개가 실패한다.
    - 검색이 거르지 않음: 시험 4개가 실패한다.

바꾼 것:

- `hbs_view_monitor`
  - `src/form/names.rs`(새 파일): 고르는 칸의 이름과 효과 등급. 관찰의 역할, 타입, 안전 위치, 벤치 파일의 장비, 열린 벤치의 끝점과 채널, 레지스트리의 멤버, 타입 판, 안전 위치, 대소문자를 가리지 않는 부분 일치 검색.
  - `src/form.rs`:
    - 역할과 멤버 칸을 키트의 `ComboBox`로 바꿨다.
    - 폼을 다시 지을 때 목록을 준다. 같은 글에 같은 목록이면 다시 주지 않는다.
    - 고른 이름은 칸에 넣고 목록을 닫는다.
    - 요약 줄은 동사마다 `(<등급>)`을 붙인다.
    - [수동 요청] 앞에 상태 라벨 `효과 등급 · <등급>`을 둔다.
    - 공개 표면: `MonitorPick`, `picker`, `manual_form`/`ManualFormFrame`.
  - `src/form/direct.rs`: 장비, 끝점, 채널, 타입@판, 안전 위치를 고르는 칸으로 바꿨다. 세션 역할은 새 이름이라 글 칸 그대로다.
  - `src/lib.rs`: 다시 내보내기를 더했다.
- 시험: `crates/hbs_view_monitor/tests/form/{names,pickers}.rs`, `crates/hbstudio/tests/fx_mon/mod.rs`. `tests/hbstudio.rs`에는 `mod fx_mon;`을 `mod run;` 바로 앞에 더했다. rustfmt가 모듈을 정렬하므로 빈 줄로 묶음을 나눴다.
- 계약: `docs/interfaces/hbs_view_monitor.md`. 첫 절 바로 뒤에 하위 절 「FX-MON · 고르는 칸과 효과 등급」을 더했다. 파일 끝에 붙이지 않았다.
- 바꾸지 않은 것:
  - 가드, 한계, 확인, 무장의 길: `ManualRequest`, `manual_available`, `submit`, `request_bench`.
  - `hbs_station`, `hbs_ui`(콤보박스), `hbs_station.md`, `hbs_ui.md`. 기존 표면으로 충분했다.

## 수용 기준별 근거

1. **칸마다 관찰·레지스트리의 이름 목록.** 창 없는 gpui 시험이 연 목록의 그린 행(`ComboBox::frame`)을 읽는다. 장비 없이 station의 고정 bench 상대(`BenchBarrier`)를 쓴다.
   - 역할: 관찰의 `role_type` 증거를 그 타입과 함께. 멤버: 레지스트리 타입의 레벨 읽기 또는 동사.
   - 직접 선택:
     - 장비: 사전 점검이 읽은 벤치 파일의 장비와 드라이버.
     - 끝점, 채널: 마지막 연결이 본 것. 다른 칸으로 좁힌다.
     - 타입@판: 레지스트리의 전부.
     - 안전 위치: 고른 타입이 선언한 것.
   - 키보드: 치면 목록이 열리고 Down, Enter로 고른다.
   - 조립(`fx_mon`)에서는 std 팩 레지스트리로 `psu`(supply)를 키보드로 고르고, 동사 목록의 `on`에 `효과 등급 · energize`가 보인다.
2. **효과 등급이 요약 줄과 보내기 전에 보인다. 선언이 없는 동사는 「알 수 없음」.**
   - `the_effect_class_is_seen_before_sending_and_warns_when_dangerous_or_unknown`가 보는 것:
     - `close`(energize)는 그린 선택자 `status:triangle-alert.svg:효과 등급 · energize`.
     - `open`은 `status:info.svg:효과 등급 · de_energize`.
     - 관찰이 안전 위치를 주지 않은 릴레이 역할의 `close`는 `효과 등급 · 알 수 없음`이고 경고 아이콘이다. 요약은 `동사 close (알 수 없음), open (알 수 없음), pulse (energize)`.
     - 읽기는 `observe`.
     - 영어는 `Effect class · energize`.
   - 순수 시험: `an_effect_by_safe_side_is_known_only_with_the_roles_safe_word`, `the_effect_class_is_its_spelling_and_unknown_is_the_fixed_word`, `the_members_are_the_declared_ones_with_their_effect_classes`.
3. **목록에 없는 이름은 이유와 함께 거부.** `a_name_in_no_list_is_refused_with_its_reason`.
   - `ghost`는 목록이 `후보 없음`이고 `쓸 수 없음(이 연결에서 역할의 타입 선언을 찾을 수 없음)`이다.
   - `fly`는 `쓸 수 없음(선언된 동사 없음)`이고 효과 등급 줄이 없다.
   - 칸에는 친 글이 그대로 남는다.
4. **가드를 지나는 길은 그대로.**
   - 기존 `form::tests::typed_verb_uses_the_current_revision_and_an_old_button_cannot_send`와 `the_form_bench_state_has_the_icon_of_its_state`를 고치지 않았고 그대로 통과한다(필드 이름 `edit`, `kind`, `request`, `submit`을 지켰다).
   - 새 시험 둘(`pickers`의 효과 등급 시험, 조립의 `fx_mon`)도 보낸 요청이 station의 `BenchCall::Manual` 하나뿐인 것을 확인한다.
5. **새 화면 라벨은 두 언어. 새 상태 낱말은 없다.**
   - 아래 라벨은 모두 `ui_format!`/`label`의 짝이다. 조립의 한 언어 검출 시험(`surface::one_language`)이 gate에서 통과했다.
   - 상태 낱말은 고정 어휘 `알 수 없음`/`Unknown`과 키트의 `후보 없음`/`찾는 중`만 쓴다.

새 화면 라벨(영어 / 한국어):
- `Effect class · <class>` / `효과 등급 · <등급>`. 등급은 설계의 철자(`energize` 등)를 두 언어에 그대로 쓴다.
- `Type <name>` / `타입 <이름>`(역할 곁)
- `Driver <id>` / `드라이버 <id>`(장비 곁)
- `Device <name>` / `장비 <이름>`(끝점 곁)
- `<device>.<endpoint> · Role <name>` / `<장비>.<끝점> · 역할 <이름>`(채널 곁)
- `Default` / `기본`(기본 안전 위치 곁)
- `List of names not shown · Candidate <n> · <kind>` / `이름 목록을 보일 수 없음 · 후보 <번호> · <종류>`(키트가 목록을 거절할 때의 알림 줄)
- 요약 줄의 동사 꼬리 ` (<class>)`(두 언어 같음)

## 설계 결정과 이유

1. **이름을 짓는 곳.**
   - `hbs_view_monitor`의 `form/names.rs`가 짓는다. 폼을 다시 지을 때(station 사건, `set_inputs`, 칸의 글이 바뀜) 짓고 render에서는 짓지 않는다.
   - `hbs_station`은 `hbs_catalog`에 의존하지 않는다. `Cargo.toml`은 보호 경로다. 그래서 레지스트리 몫은 뷰에 둘 수밖에 없다. 관찰 몫도 같은 곳에 두어 한 번에 짓는다.
2. **벤치 파일의 장비, 끝점, 채널의 출처.**
   - 직접 선택은 연결이 없을 때만 쓴다. 그래서 장비는 고른 파일의 마지막 사전 점검(엔진이 벤치 파일을 읽은 관찰)과 마지막 연결의 관찰에서 가져온다.
   - 끝점과 채널은 열린 장비가 보고한 `BenchChannel`의 명시 필드에서만 가져온다. 사전 점검의 배선 글(`device.a.b`)의 마디를 끝점이나 채널로 가르는 것은 열린 장비가 정할 일이므로 하지 않는다(이름에서 뜻을 짓지 않는다).
3. **안전 쪽에 따라 달라지는 동작.**
   - 등급은 관찰의 `safe_position` 증거가 있을 때만 정한다(`DeviceType::effect_of`).
   - 다음은 모두 `알 수 없음`이다: 증거가 없거나, `unavailable`이 붙었거나, 이름이 아닌 값이거나, 타입이 쪽을 정할 수 없는 경우(예: 기본 위치가 없는 릴레이에 위치가 없을 때).
4. **경고로 보이는 등급.** `energize`, `destructive`, `unguarded`, `알 수 없음`은 아이콘과 색조 모두 `Warning`이다. 그 밖은 `Info`다. 지시가 든 예인 「통전 따위」와 판단 2(모르면 안전한 쪽으로 다루지 않음)를 따랐다.
5. **읽기의 등급.** 읽기는 `observe`다. 근거는 `hbs_engine.md` 16.11(「읽기 호출…은 등급 `observe`다」)이다.
6. **검색.**
   - 칸의 글을 다듬고 ASCII 대소문자를 가리지 않는 부분 일치로 거른다. 원래 차례를 지키고 찾은 부분을 표시한다. 키트는 거르지 않는다(T068).
   - 같은 글에 같은 목록이면 다시 주지 않아 키보드 강조가 남는다.
   - 고른 이름을 넣으며 생긴 `Changed`는 목록을 다시 닫는다. `hbs_view_settings`와 같은 방식이다.
7. **타입@판 목록.** 레지스트리의 타입 판을 모두 차례대로 보인다. 장비 드라이버의 `implements`로 좁히지 않는다. 그 대조는 엔진의 사전 점검이 이유와 함께 거부한다.
8. **시험을 위한 공개 표면.** 더하기만 했다: `MonitorPick`, `picker`, `manual_form`.
   - 요약 줄과 `쓸 수 없음(이유)` 줄은 `painted_text`로 그려 선택자로 확인할 수 있게 했다.
   - `form.rs`의 `manual_outcome_in(lang, v.as_str())` 줄은 조립의 변이 시험이 찾는 원문이라 그대로 두었다.

## gate 출력

```
test result: ok. 255 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 52.19s

     Running unittests examples\studio_measure\main.rs (target\debug\examples\studio_measure-82247985ae5d3dfd.exe)

running 1 test

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 7.29s

   Doc-tests hbs_bench

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests hbs_view_monitor

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests hbstudio

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

## 계약과 다른 점, 남은 것

- 계약 문서는 `hbs_view_monitor.md`의 새 하위 절이 이 동작을 적는다. 다른 계약은 바꾸지 않았다.
- **엔진의 등급 올림은 화면에 없다.** 판단 2대로 화면은 레지스트리가 선언한 등급을 보인다. 한편 엔진 가드의 `bench_effect`는 벤치에서 제품 팩이 아닌 타입의 동작을 무장 시 `energize`로 다룬다(설계 3장). 그래서 그런 타입의 `setpoint` 동사는 화면에 `Info`로 보이지만 가드는 `energize`로 다룬다. 아래 요청 2.
- **소유자 확인 필요.** 아래 dock의 좁은 모니터에서 다음이 어떻게 보이는지는 창 없는 시험이 확인하지 않는다(기록된 그리기만 확인한다):
  - 콤보박스 목록의 자리(위나 아래로 열림)와 겹침
  - 툴바 안 효과 등급 라벨의 배치
  - 실제 한글 입력기로 칠 때의 목록

## 의존성과 lock 변경

없음.

## 리드에게 요청

1. **`docs/spec/ux.md` 3절 「라벨의 아이콘」 표에 행 하나를 더해 달라(범위 밖).** 행: 「모니터 수동 폼의 효과 등급 줄: `energize`, `destructive`, `unguarded`, `알 수 없음`은 `Warning`, 그 밖(`observe`, `setpoint`, `stimulate`, `de_energize`)은 `Info`. 꾸러미 FX-MON, `hbs_view_monitor.md`」.
2. **판단 요청.** 제품 팩이 아닌 타입의 동작에 대해, 화면이 선언 등급 곁에 가드가 벤치 무장에서 쓰는 등급(`energize`로 올림)도 보여야 하는가? 지금은 판단 2대로 선언만 보인다. 필요한 정보(`Registry::pack_of_type`의 `PackState::Product`)는 뷰에서 읽을 수 있다.
3. **판단 요청.** `setpoint`와 `stimulate`도 경고로 보여야 하는가? 지금은 `Info`다.

REPORT FX-MON 8c13646d2a6d42053c7819b9580a986f38ed548b gate=PASS
