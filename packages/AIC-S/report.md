# AIC-S 보고
(하위 에이전트가 조율 폴더에 쓰지 못해 주도 세션이 에이전트의 마지막 메시지에 든 보고 본문을 옮겼다.)
- rev: 18 | package: AIC-S | status: done
- branch: pkg/AIC-S | commit: b6dbece940c2493cdecc4241750c59f61085ff4c | gate: PASS

## 변경 요약

- **`hbs_workspace` (설정 모델).**
  - 새 키와 값: `SettingKey::AgentOperationsWithoutApproval`(index 9). `SETTING_KEYS`는 열이고 끝에 `("agent_operations_without_approval", 11)`이 있다. 값은 `SettingValue::Flag(bool)`이다.
  - 읽기: TOML 참·거짓만 `Set(Flag)`이다. 글 `"true"`, 정수, 표, 배열은 `Invalid { raw, WrongType }`이다.
  - 쓰기: 토큰은 `TomlScalar::Bool`이다. `refuse_kind`는 설정 11에 `Flag`만 받고, 다른 키의 `Flag`는 `WrongKind`다.
  - 스냅샷 배열과 내부 배열을 열로 늘렸다.
  - `SettingsSnapshot::agent_operations_without_approval() -> bool`은 값이 `Set(Flag(true))`일 때만 참이다.
  - fixture:
    - `SETTINGS_ALL_KEYS`에 `agent_operations_without_approval = true` 한 줄을 더했다.
    - 스냅샷 배열마다 열째 칸을 더했다.
    - `set_cases()`에 설정 11의 쓰기 다섯을 더했다(22 → 27).
- **`hbs_view_settings` (설정 창).**
  - `SettingsControl::Toggle`을 더했고 `SETTINGS_ITEMS`는 열이다.
  - 설정 11은 "에이전트"의 마지막 항목이다. 이름은 `AI 조작을 승인 없이 진행` / `Proceed with AI operations without approval`이고, 설명은 `ux.md` 11의 두 언어 글이다.
  - 토글은 키트의 `Button`이다. 켜짐이면 `selected`, 글은 `☑ …`/`☐ …`이고 누르기·`Enter`·`Space`로 바꾼다.
  - 값을 모르면 `FieldFrame::Hidden`이다: 표시 없는 이름, 꺼진 컨트롤.
  - 줄 둘을 더했다: `WithoutApproval` `승인 없이 진행`(Warning), `TreatedAsOff` `꺼짐으로 다룸`(Info, `기본값으로 그리는 중`의 자리).
  - 뷰 안의 컨트롤을 `Widget { Field, Toggle }`로 나눴다.
- **나눈 입력 검사(J7, `set_setting`).**
  - `prepare::parse_text`를 나눠 다음을 공개했다:
    - `AppearanceSetting`(넷, `APPEARANCE_SETTINGS`, `key`, `of`, `item`)
    - `SettingChange`
    - `appearance_change(setting, text)`
    - `field_refusal(&SettingsError)`
    - `controls_unavailable_in(lang, &SettingsFile)`
  - 창의 칸도 같은 함수를 부른다(`field_change` → `appearance_change`).
- **문서.**
  - `quality-rules.md` 2장: 번호 칸 `11(계약 59)` → `11`, 그 설명 문장.
  - `ux.md` 11절: 설정 11 설명(판단 2에 맞춰 건너뛰지 않는 것을 모두 듦)과 `꺼짐으로 다룸`의 영어 짝.
  - `hbs_workspace.md`: 27.2 표면, 27.7 표와 8·13, 27.20, fixture 표, 「AI 조작의 승인」.
  - `hbs_view_settings.md`: 49.1~49.5, 49.8, 49.14, 「설정 11」.
- **시험.** 새 모듈 `hbs_workspace/tests/settings/approval.rs`, `hbs_view_settings/tests/settings/approval.rs`를 더했다. 근거 시험과 사본 시험을 열로 고쳤다.
- `crates/hbstudio/**`는 고치지 않았다. 조립 시험은 그대로 통과했다.

## 수용 기준별 근거

1. **읽기의 켜짐·꺼짐.**
   - 작업공간 `settings::approval::only_the_boolean_true_turns_setting_11_on`: `true`는 켜짐, `false`와 키 없음은 꺼짐. 글 `"true"`, 정수 `1`, 표, 배열은 원문과 `WrongType`을 가진 `Invalid`이고 꺼짐이다.
   - `a_file_that_cannot_be_used_leaves_setting_11_off`: 다음이 모두 꺼짐이고 값은 `Unknown`이다.
     - 깨진 파일(같은 키 둘, 둘 다 `true`), 잠긴 파일, 너무 큰 파일, 첫 읽기 전, 폴더 모름.
     - 같은 바이트를 읽을 수 있게 되면 켜짐이 된다.
   - 창 쪽 `settings::approval::setting_11_is_the_last_agent_item_with_its_state_and_lines`: `"true"` 글의 줄 `잘못된 값 "true": 값의 종류가 맞지 않음`.
2. **토글이 그 키만 쓰고 `기본값으로`가 지움.**
   - 창 `settings::writes::every_write_case_through_its_control_gives_the_bytes_of_the_case`: 설정 11 사례 다섯의 파일 바이트가 손으로 쓴 "뒤"와 같다.
     - 주석과 모르는 키 옆에서 `false` → `true`
     - CRLF 파일에서 끔
     - 글 `"true"` 위에서 켬
     - 마지막 줄 뒤에 넣기
     - `기본값으로`로 지움
   - 창 `settings::approval::the_toggle_writes_only_its_key_and_reset_removes_it`:
     - `Space`·`Enter`로 켬·끔·켬.
     - 쓰는 동안 `저장 중`.
     - 주석·차례·모르는 키 바이트가 그대로다.
     - `기본값으로`가 그 줄을 지운다.
     - 잘못된 값에서 누르면 켠다.
   - 작업공간 쪽: `settings_write::cases::each_write_case_gives_its_bytes`, `fixture::contract27a2::*`(패치 규칙 모형과 견줌), `settings::approval::setting_11_follows_its_writes`.
3. **창의 항목.**
   - 항목이 열이고 설정 11이 에이전트 여섯의 끝: `settings::approval::setting_11_is_the_last_agent_item_with_its_state_and_lines`, `surface::items::the_items_equal_their_hand_written_copy`, `the_items_are_in_the_order_ux_11_lists_them`.
   - 켜진 동안 `승인 없이 진행`과 `Icon::Warning`: 같은 시험과 `surface::view::every_banner_and_line_kind_has_its_icon`.
   - 잘못된 값의 줄, `꺼짐으로 다룸`, 배너 `잘못된 설정: AI 조작을 승인 없이 진행`: 같은 시험.
   - 설명이 ux 11의 글:
     - `surface::items::the_toggle_of_setting_11_has_the_words_of_ux_11`: 두 언어가 글자 그대로 같다.
     - `every_note_says_what_quality_rules_2_says_when_the_setting_is_empty`: 적용 칸의 `무장 확인`, `AI 벤치 실행마다의 확인`, `변경 검토의 수락과 실행 전 확인`, `사람만의 동작`이 설명에 있다.
   - 영어 창: `setting_11_speaks_the_language_of_the_window`.
4. **나눈 입력 검사.**
   - `settings::approval::the_appearance_check_gives_the_reason_the_field_gives`: 모양 설정 넷의 입력 열넷(받는 값, 빈 글, 뷰의 거부, 작업공간의 거부)마다 두 길의 결과가 이유·값·파일 바이트까지 같다. 거부는 여덟이다.
     - 창의 칸으로 친 결과
     - `appearance_change` → `Settings::set`/`reset` → `field_refusal` → `refused_text_in`
   - 설정 11과 경로 다섯은 타입에 갈래가 없다. `surface::items::the_appearance_settings_are_the_four_items_of_the_category_appearance`가 그 여섯의 `of`가 `None`임을 본다.
   - 꺼진 이유가 같음: `the_toggle_is_off_while_the_file_cannot_be_used`에서 `controls_unavailable_in`이 그 항목의 `disabled`와 같다.
5. **표와 근거 시험.**
   - `hbs_workspace` `setting_keys_are_the_rows_of_the_quality_rules_table`: 번호 행 1~11, 1은 없앰. 11의 칸은 `` `true` / `false` ``, `` `false`. 꺼짐 ``, `즉시`.
   - 같은 크레이트의 `setting_keys_are_the_ten_settings_in_row_order`, 새 `the_file_keys_are_those_of_the_quality_rules_and_ux`.
   - `hbs_view_settings` `every_label_is_the_setting_name_of_quality_rules_2`.
6. **핵심 gate PASS.** 아래 출력.
7. **변이.** 아래 표. 여섯(M1~M6)은 실제로 넣어 실패를 확인하고 되돌렸다.
8. **화면의 모양.** 창 없는 시험이 기록까지 닫는다: `FieldFrame::Toggle`, 줄의 종류·글·아이콘, `disabled`. 눈으로 볼 것은 "소유자 확인 필요"에 적었다.

**시험마다 잡는 변이** (ws는 `hbs_workspace`, vs는 `hbs_view_settings`)

| 시험 | 잡는 변이 |
|---|---|
| ws `settings::approval::only_the_boolean_true_turns_setting_11_on` | 잘못된 값을 켜짐으로 침(M1, 확인), 글 `"true"`를 `Flag(true)`로 읽음(M2, 확인) |
| ws `…::a_file_that_cannot_be_used_leaves_setting_11_off` | 쓸 수 없는 파일이나 읽기 전의 `Unknown`을 켜짐으로 침 |
| ws `…::setting_11_follows_its_writes` | 뜻이 보인 값을 따르지 않음, `Flag`를 글 토큰으로 씀 |
| ws `surface::contract27::settings::setting_keys_are_the_ten_settings_in_row_order` | 키의 철자·번호·차례·`is_path`가 바뀜 |
| ws `…::setting_keys_are_the_rows_of_the_quality_rules_table`(고침) | 표의 11행이 `SETTING_KEYS`에 없음, 11의 칸이 달라짐 |
| ws `…::the_file_keys_are_those_of_the_quality_rules_and_ux` | 파일 키가 `quality-rules.md`·`ux.md`와 다름 |
| ws `settings_write::refusals::refusals_come_in_their_order_and_change_nothing`(더함) | `refuse_kind`가 다른 키에 `Flag`를, 설정 11에 다른 값을 받음 |
| ws `fixture::contract27a2::*`, `settings_write::cases::*`(사례 다섯) | 토큰이 `true`/`false`가 아님, 주석·모르는 키 바이트가 바뀜 |
| vs `settings::approval::setting_11_is_the_last_agent_item_with_its_state_and_lines` | `승인 없이 진행` 줄이나 아이콘이 빠짐, `꺼짐으로 다룸`이 빠짐, 배너에서 빠짐, 마지막이 아님 |
| vs `…::setting_11_speaks_the_language_of_the_window` | 영어 창에 한국어 글 |
| vs `…::the_toggle_writes_only_its_key_and_reset_removes_it` | 토글이 다른 상태로 바꾸지 않음(M4, 확인), 다른 키를 씀, `저장 중`이 없음 |
| vs `…::the_toggle_is_off_while_the_file_cannot_be_used` | 값을 모를 때 꺼짐을 보임(M6, 확인), 쓸 수 없는 파일에 씀, `controls_unavailable_in`이 칸과 다름 |
| vs `…::the_appearance_check_gives_the_reason_the_field_gives` | 창의 칸이 `appearance_change`와 다르게 검사함(글을 다듬음, M3, 확인), `field_refusal`을 거치지 않은 이유 |
| vs `surface::items::the_toggle_of_setting_11_has_the_words_of_ux_11` | 설명·이름이 `ux.md` 11·계약과 다름 |
| vs `surface::items::the_appearance_settings_are_the_four_items_of_the_category_appearance` | 입력 타입이 경로나 설정 11을 받음, 모양 설정 하나를 빠뜨림 |
| vs `surface::text::the_words_of_setting_11_are_those_of_ux_3_and_11` | 낱말의 철자, 토글 글의 꼴 |
| vs `surface::view::every_banner_and_line_kind_has_its_icon`, `settings::document::*`(더함) | 새 줄 종류의 아이콘, 문서 표와 상수의 어긋남 |
| vs `settings::writes::every_write_case_…`(사례 다섯), `files`·`search`·`unusable`(기대값 고침) | 토글의 쓰기 바이트, 각 파일 상태의 토글 기록, 검색 결과에서 빠짐 |
| vs `prepare::search_language_tests`(고침) | 두 언어 검색이 한 언어만 봄. 설정 11의 영어 설명이 `Language`의 글자를 차례로 담아 함께 나오므로 기대값을 고쳤다 |

## 설계 결정과 이유

1. **토글은 키트의 `Button`이다.**
   - `hbs_ui`에 토글이 없고 그 크레이트는 범위 밖이다.
   - 허가 대화상자의 토글(`hbs_view_bench`의 `☑ …`/`☐ …` 단추)과 같은 꼴로 했다.
2. **값을 모르면 토글에 표시가 없다.** `Unknown`은 `Hidden`이다. 꺼짐을 그리면 모르는 값을 짐작하는 것이 된다(ux 11 "기본값을 사용자의 값처럼 보이지 않는다").
3. **켜짐의 뜻은 한 함수다.**
   - `SettingsSnapshot::agent_operations_without_approval`이 뜻이고, 뷰의 `toggle_on`도 그것을 부른다.
   - 그 함수는 보인 값을 따른다. `set` 뒤 곧바로 사용자가 고른 값이고, 쓰는 중이나 저장 못 함도 같다. 모양 설정을 보인 값으로 그리는 것과 같은 읽기다(ST-6).
   - 저장 못 함은 `stored`와 `저장하지 못함` 줄이 보인다.
4. **입력 타입은 뷰 크레이트의 `AppearanceSetting`이다.**
   - 뷰는 `hbs_wire`에 닿지 않는다(계층 규칙).
   - 조립이 `LookSetting`을 이 타입으로 옮긴다. 정수는 칸이 쥐는 꼴인 십진 글로 준다. 빈 글은 칸과 같이 `Reset`이다.
5. **계획보다 둘을 더 공개했다.**
   - `field_refusal`: 범위 밖 크기 `40`은 작업공간이 거부하므로, 이것 없이는 칸과 같은 이유가 안 나온다.
   - `controls_unavailable_in`: 첫 읽기 전에는 `Settings::set`이 `NotRead`를 낸다. 그것을 옮기면 `이 버전이 모르는 값 NotRead`가 되지만, 창은 그때 `쓸 수 없음(찾는 중)`을 보인다.
   - 조작이 가용성 → 입력 검사 → 작업공간의 차례로 같은 함수를 부를 수 있게 했다.
6. **줄 종류 둘을 따로 더했다.** `DrawnWithDefault`를 다시 쓰지 않았다. 종류로 가르는 규칙(ER-1) 때문이다.
7. **영어 글.** `승인 없이 진행`은 ux 3 축의 짝 `Proceeded without approval`을 그대로 썼다. `꺼짐으로 다룸`의 영어 `Treated as off`는 [출발점]이고 ux 11에 적었다.
8. **`승인 없이 진행`의 자리.** ux 11의 "항목 옆에"를 다른 상태 줄과 같은 자리인 컨트롤 아래로 읽었다.
9. **fixture.**
   - `SETTINGS_ALL_KEYS`는 "키 모두, 표 차례"라는 성질 시험이 있어 한 줄을 더했다.
   - 설정 11의 쓰기 사례는 창의 쓰기 시험이 컨트롤로 모두 돌리는 `set_cases()`에 손으로 쓴 바이트로 더했다.

## gate 출력

```
[gate] Selection: owners of changed files [hbs_view_settings, hbs_workspace]; crate entries [hbstudio]; readers of changed files [hbs_schema (docs/spec/ux.md), hbs_shell (docs/spec/ux.md), hbs_ui (docs/spec/ux.md), hbs_view_diagram (docs/spec/ux.md), hbs_view_explorer (docs/spec/ux.md), hbs_view_problems (docs/spec/ux.md), hbs_view_settings (docs/architecture/quality-rules.md, docs/interfaces/hbs_view_settings.md, docs/spec/ux.md), hbs_view_source (docs/spec/ux.md), hbs_workspace (docs/architecture/quality-rules.md, docs/spec/ux.md), hbstudio (docs/spec/ux.md)]; unresolved readers [hbs_bench]
[gate] Note: unresolved readers [hbs_bench] selected: 4 changed file(s) are not .rs files, and one of them may be a file that their source does not name
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 2125 file(s) from 70 dep-info file(s); all among the files the scans cover, every .rs file scanned with its crate; 445 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_bench])
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

gate는 커밋한 트리 그대로에서 돌았다. 그 뒤 고친 것은 없다. 전체 로그는 `D:\hbstudio-wt\g1\target\aic-s-gate2.log`에 있다.

## 계약과 다른 점, 남은 것

- **`ux.md` 11절의 설명 글을 고쳤다(판단 2).**
  - 옛 글에는 `(무장 대화상자나 벤치 실행 확인)`, `실행 전 확인`, `새 프로젝트 마법사의 사람 몫`이 빠져 있었다.
  - 지금 글: `… 무장 확인, AI 벤치 실행마다의 확인(무장 대화상자나 벤치 실행 확인), 변경 검토의 수락과 실행 전 확인, 새 프로젝트 마법사의 사람 몫, 사람만의 동작은 그대로다.` 영어 짝도 같이 고쳤다.
  - `꺼짐으로 다룸`에 영어 짝을 더했다. 11절 밖은 고치지 않았다.
- **계획에 없던 공개 표면.** `hbs_view_settings.md` 49.2에 모두 적었다.
  - 함수: `field_refusal`, `controls_unavailable_in`, `toggle_text_in`
  - 타입: `SettingChange`, `FieldFrame::Toggle`, `ItemLineKind::{TreatedAsOff, WithoutApproval}`
  - 상수 넷: `SETTINGS_TREATED_AS_OFF`, `SETTINGS_WITHOUT_APPROVAL`, `SETTINGS_TOGGLE_ON`, `SETTINGS_TOGGLE_OFF`
- **상태 표시줄.** 설정 11의 잘못된 값은 조립의 `settings_status_in`이 `SETTINGS_ITEMS`를 도는 그대로 든다. 그것을 따로 보는 조립 시험은 더하지 않았다(`crates/hbstudio/tests/**`는 수를 세는 시험만 고칠 수 있다).
- **`승인 없이 진행`의 자리.** 지금은 이 크레이트의 상수다. AIC-V가 승인 축을 `StatusWord`로 옮기면 그 낱말로 바꿀 자리다.
- **AIC-P 참고.**
  - `LookSetting` → `AppearanceSetting`으로 옮기고, 정수는 십진 글로 준다.
  - 부르는 차례: `controls_unavailable_in` → `appearance_change` → `Settings::set`/`reset` → `field_refusal`.
  - 스냅샷마다 `agent_operations_without_approval()`을 `Assist::set_operations_without_approval`에 준다.
- **Tab 차례.** 열째 항목이 46~49, 배너 단추가 50이다. 항목이 하나 더 늘면 겹친다.
- **소유자 확인 필요.**
  - 토글의 모양: `☑`/`☐`가 UI 글꼴에서 그려지는지, `selected`의 색, 단추 너비.
  - `승인 없이 진행` 줄이 컨트롤 아래에 있는 자리.
  - 영어 창의 `Proceeded without approval`·`Treated as off`가 읽기에 맞는지.
- `NotInThisStage`는 이 범위에 없다.

## 의존성과 lock 변경

없음.

## 리드에게 요청

1. `ux.md` 11절 설명 글의 고침과 `Treated as off`를 받아들일지 정해 달라.
2. 설정 창의 영어 `Proceeded without approval`을 그대로 둘지 정해 달라. 머리 줄의 `Proceeding without approval`이 설정 맥락에 더 맞게 읽힐 수 있으나, 새 짝은 짓지 않았다.
3. 키트에 토글이 생기면(설계 11장) 이 단추를 그것으로 바꿀지 정해 달라. 키트의 계약 변경이 필요하다.
4. 계획보다 더 공개한 `field_refusal`·`controls_unavailable_in`이 AIC-P의 같은 길에 맞는지 확인해 달라.

REPORT AIC-S b6dbece940c2493cdecc4241750c59f61085ff4c gate=PASS
