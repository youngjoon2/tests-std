# 사용자 키맵과 키 정책 (`hbs_keymap`, 계약 변경 KEY-C)

키보드 키를 데이터로 다루는 계약이다: 키 차례의 글자와 정규형, 키 문맥의 닫힌 목록, 동작과 그 키 정책, 카탈로그와 잠긴 묶음, 사용자 키 파일 `keymap.toml`의 행, 행의 판정, 유효 표와 충돌. 결정은 [ADR 0064](../adr/0064-user-keymap-and-key-editor.md)(사용자 키맵과 키 편집기)와 [ADR 0065](../adr/0065-keys-and-bench-safety.md)(키와 장비 안전)다.

- **상태.** 구현됨(KEY-N1). 타입, 상수, 철자, 단순한 생성자는 KEY-C가, 규칙이 필요한 함수(`KeySequence::parse`, `Catalog::new`, `decode_keymap`, `effective`, `check_candidate`, `continuations`)와 표의 읽기 둘(`EffectiveTable::shown_key`, `EffectiveTable::composition_bindings`)은 KEY-N1이 넣었다. 「이 단계에 없음」은 남지 않았다(11.2절). 계약이 정하지 않아 KEY-N1이 정한 것은 11.3절이다. 이 크레이트를 쓰는 쪽은 작업공간, 셸, 조립이다(KEY-G1). KEY-G1은 KEY-N1 검토의 F1·F2(J144)를 `properties`의 `a_candidate_is_judged_as_a_bind_row`, `the_rules_hold_with_fixed_keys_that_are_no_component_keys`로 더했고, 바이트부터 잇는 시험(J140)은 `hbs_workspace`의 `tests/keymap`에 있다. KEY-G3이 편집기·찾기 막대·완성의 키를 유효 표로 옮겼다: 그 기본 묶음은 고정이 아니고(12.3), 문맥 넷이 요소에 달렸고(4절), 등록 차례가 같은 요소의 두 문맥을 가른다(9.1), 16절의 3이 답해졌다.
- **계약 변경 UXR-C2**([ADR 0071](../adr/0071-ui-review-wave-2.md)). 기본 표와 명령의 키 정책 표가 바뀐다: `f5`의 동작, 새 기본 묶음 스물셋, 새 명령 스물셋과 명령이 아닌 동작 하나, 꾸러미 UXR-FLOW가 더한 명령 둘의 줄. 바뀐 것은 12절이고 12.5절이 모아 적는다. 문법, 문맥의 닫힌 목록, 카탈로그의 규칙, 잠긴 묶음, 키 파일, 행의 판정, 유효 표, 충돌(3~10절)은 그대로다. 코드의 기본 표와 그 손 사본(`hbstudio`의 `src/fixtures/keys.rs`)은 꾸러미 UXR-RUN이 12절대로 바꿨다. 물결 3의 명령은 12.6절~12.11절이다.
- **구현 꾸러미.** KEY-N1(이 크레이트의 몸, 별도 검토: 입력 검증), KEY-N2(`hbs_files`의 행 패치, [hbs_files.md](hbs_files.md) 42절), KEY-G1(작업공간의 `Keymap`, 셸의 등록과 대기 표시, 키트의 보호 다시 만들기, 조립의 적용 함수, 기본 chord, 키를 보이는 모든 자리. 별도 검토: 안전 렌즈), KEY-G2(설정 창의 키보드 범주: 키 편집기와 녹화. 별도 검토: 안전 렌즈), KEY-G3(편집기·찾기 막대·완성의 키를 유효 표로). 차례는 KEY-N1·KEY-N2(나란히) → KEY-G1 → KEY-G2, KEY-G3이다.
- **계층.** 순수 크레이트, 셋째 층(`hbs_text`, `hbs_schema`에만 의존한다). IO, 시계, 스레드, gpui가 없다. 파일을 읽고 쓰는 것은 `hbs_files`와 `hbs_workspace`, 묶음을 gpui에 등록하는 것은 `hbs_shell`, `hbs_ui`, `hbstudio`다.

## 1. 근거

| 근거 | 내용 |
|---|---|
| 소유자 요구 J125(IMP-014) | 키보드 단축키(키 조합 포함)를 Zed와 비슷한 사용성으로, 단축키 설정을 사용자에게 제공 |
| 소유자 결정 J126 | 1. 확인 창을 여는 동작(무장 열기, 연결 같은 것)만 키를 받는다. 확인에 답하기, 허가 주기, 무장 늘리기는 키 없음. 2. 편집기·찾기 막대·완성의 키도 이번에 바꿀 수 있다. 부품의 이동 키(목록의 위·아래, 메뉴, 모달의 Enter·Escape, Tab 순환)는 고정. 3. 키 파일은 TOML `keymap.toml`. 4. `ctrl-shift-f12`는 완전히 잠근다 |
| 판정 J133 | 안전 검토(KEY-C의 별도 검토) 뒤의 판정: 벤치를 대상으로 한 다시 실행은 언제나 사람의 확인 창을 연다(`확인이 뒤따름`), 적용 뒤의 사후 확인은 키트의 `NoAction` 보호까지 본다, 녹화 창은 설정 창의 대화 상자 층에 뜬다, 잠긴 키의 다섯 경우마다 자동 시험, 적용 실패의 차례, 행 이유 `key-missing`의 낱말 |
| 설계 초안 | 조율 가지의 `packages/DRAFT/DRAFT-KEY.md`(Fable 5.2) |
| Zed 문서의 사실 | 참고서 [zed-reference.md](../spec/zed-reference.md) 27절(KEY-R): 사용자 키 파일, 여러 키 차례, 대기 표시, 키맵 편집기 |
| gpui(Apache-2.0, 고정 커밋) | `vendor/gpui-0.2.2`: `KeyBinding::new`/`load`가 빈칸으로 나뉜 키 차례를 받는다. 대기와 다시 보내기(`pending_input`, `replay_pending_input`), 대기 시한 1초(`PENDING_INPUT_TIMEOUT`, 바꿀 수 없는 상수), 깊은 문맥이 이기고 같은 깊이에서는 나중에 더한 묶음이 이긴다(`keymap.rs`), `Keystroke::parse`의 꼴(`[ctrl-][alt-][shift-][cmd-][fn-]key`) |

## 2. 낱말

| 낱말 | 뜻 |
|---|---|
| 동작(action) | 키가 돌릴 수 있는 것. 팔레트 명령(`shell.run.start`)이거나 명령이 아닌 동작(`shell.region.next`, `editor.move.left`)이다 |
| 동작 id | 동작의 이름. 키 파일의 낱말이고 KEY-C부터 계약이다(5.1절) |
| 문맥 | 묶음이 도는 자리(4절). 닫힌 목록이다 |
| 키 차례 | 차례로 누르는 키 하나나 둘(`ctrl-k ctrl-s`). 둘이면 chord라고도 한다 |
| 묶음 | 키 차례, 동작, 문맥 하나씩 |
| 기본 표 | 제품이 언제나 깔아 두는 묶음(12.3절). 실패했을 때 대신 세우는 것이 아니다(ADR 0064) |
| 사용자 층 | 키 파일의 행. 기본 표 위의 차이만 적는다 |
| 잠긴 묶음 | `ctrl-shift-f12` → 안전 상태로(6절). 어떤 행도 닿지 못한다 |
| 고정 묶음 | 기본 표의 묶음 가운데 어떤 행도 없애지 못하고, 같은 키·같은 문맥의 묶음으로 가리지도 못하는 것(확인 창의 Escape) |
| 유효 표 | 기본 표 − `unbind` 행 + `bind` 행, 그 뒤에 잠긴 묶음(9절). 등록과 화면의 유일한 원천이다 |

## 3. 키의 글자

### 3.1 문법과 정규형

- 키 차례는 키 하나나 둘이고(`KEY_SEQUENCE_MAX` = 2), 사이에 빈칸 하나다. 앞뒤 빈칸과 빈칸 둘은 받지 않는다.
- 키 하나는 수식키와 키 이름을 `-`로 잇는다. 수식키는 `ctrl`, `shift`, `alt` 셋뿐이다. Windows 키(`win`, `cmd`, `super`), `fn`, `secondary`는 받지 않는다(gpui는 받지만 이 문법은 아니다).
- 수식키와 여러 글자 키 이름은 ASCII 대소문자를 가리지 않는다(`Shift-CTRL-F12`는 `ctrl-shift-f12`다). 한 글자 키의 대문자(`ctrl-A`)는 받지 않는다: gpui는 그것을 `shift`와 `a`로 읽으므로 이 문법은 `ctrl-shift-a`를 쓰게 한다.
- 빼기 키는 `-`다: 마지막 `-` 앞에 `-`가 오면 그것이 키다(`ctrl--`). 키 하나가 `-` 뿐이면 빼기 키다.
- 한 키 안에 같은 수식키 둘, 수식키만 있는 키(`ctrl-shift`)는 받지 않는다.
- **정규형**은 하나다: 소문자, 수식키는 `ctrl`, `shift`, `alt`의 차례, 키 사이에 빈칸 하나. 지금의 모든 키 표가 이 차례로 쓰여 있다(`ctrl-shift-f12`, `shift-alt-up`, `ctrl-alt-v`). 비교는 언제나 정규형으로 한다. 화면의 글자는 `hbs_ui::key_label(정규형)`이다(`Ctrl+K Ctrl+S`).
- gpui와의 짝(KEY-G1의 적합성 시험): `KEY_NAMES`의 모든 이름과 수식키 여덟 조합의 정규형이 `gpui::Keystroke::parse`를 지나 같은 수식키와 같은 키가 된다. gpui가 쓰는 글자의 차례(`ctrl-alt-shift-`)와 우리의 차례는 다르다. 글자가 아니라 뜻이 같아야 한다.

### 3.2 키 이름 (`KEY_NAMES`, 87)

글자 `a`~`z`, 숫자 `0`~`9`, 미국 배열의 기호 열하나(`` ` `` `-` `=` `[` `]` `\` `;` `'` `,` `.` `/`), 이름 있는 키 열여섯(`space`, `enter`, `escape`, `tab`, `backspace`, `delete`, `insert`, `home`, `end`, `pageup`, `pagedown`, `up`, `down`, `left`, `right`, `menu`), 기능 키 `f1`~`f24`. 이 밖의 이름은 `unknown-key`다.

### 3.3 키 글자의 오류 (`KeyError`)

| 철자 | 뜻 | 예 |
|---|---|---|
| `empty` | 빈 글 | `""` |
| `empty-stroke` | 빈칸 둘, 앞뒤 빈칸으로 생긴 빈 키 | `"ctrl-k  ctrl-r"` |
| `too-long` | 키가 셋 이상 | `"ctrl-k ctrl-r ctrl-s"` |
| `unknown-modifier` | 이 문법이 받지 않는 gpui의 수식키 | `"win-a"` |
| `repeated-modifier` | 한 키에 같은 수식키 둘 | `"ctrl-ctrl-a"` |
| `unknown-key` | 키 이름이 아닌 낱말(빈 키 포함) | `"ctrl-hyper"`, `"f25"` |
| `uppercase-key` | 한 글자 키의 대문자 | `"ctrl-A"` |
| `modifier-only` | 키 없이 수식키만 | `"ctrl-shift"` |

골격의 표지 `not-in-this-stage`는 KEY-N1이 지웠다. 판정의 차례와 수식키 자리의 낱말은 11.3절이다.

## 4. 문맥 (`KeyContext`)

행은 문맥 이름 하나를 쓰거나 아무것도 쓰지 않는다. 술어 식(`&&`, `||`, `>`)은 받지 않는다(Zed와 다른 점, ADR 0064).

| 이름 | 어디인가 | 그 뒤의 gpui 키 문맥 | 위의 문맥(함께 켜진다) | 다는 쪽 |
|---|---|---|---|---|
| `Shell` | 주 창 | `Shell` | 없음 | `hbs_shell`(지금 그대로) |
| `Settings` | 설정 창 | `HbsSettings` | 없음 | `hbs_view_settings`(지금 그대로) |
| `Review` | 변경 검토 패널 | `HbsReview` | `Shell` | `hbs_view_review`(지금 그대로) |
| `Conversation` | 대화 패널 | `HbsConversation` | `Shell` | `hbs_view_conversation`(지금 그대로) |
| `Editor` | 문서 편집기의 글 | `HbsEditor` | `Shell` | `hbs_ui`(지금 그대로. 글 요소가 `HbsTextInput HbsEditor`를 갖는다) |
| `EditorMenu` | 문서 편집기의 글, 메뉴(완성, 빠른 수정, 문맥 메뉴)가 보일 때 | `HbsEditor && menu`(KEY-G3이 글 요소에 `menu`를 단다) | `Editor`, `Shell` | `hbs_ui`(KEY-G3) |
| `FindBar` | 찾기 막대의 두 칸 가운데 하나 | `HbsFindBar`(KEY-G3이 두 칸의 요소에 단다) | `Shell` | `hbs_ui`(KEY-G3) |
| `FindQuery` | 찾기 막대의 검색 칸 | `HbsFindQuery`(KEY-G3이 검색 칸의 요소에 `HbsFindBar`와 함께 단다) | `FindBar`, `Shell` | `hbs_ui`(KEY-G3) |
| `FindReplacement` | 찾기 막대의 바꾸기 칸 | `HbsFindReplacement`(KEY-G3이 바꾸기 칸의 요소에 `HbsFindBar`와 함께 단다) | `FindBar`, `Shell` | `hbs_ui`(KEY-G3) |

- "위의 문맥"은 이 문맥이 켜지면 언제나 함께 켜지는 문맥이다(`KeyContext::ancestors`). 접두부 충돌과 가려짐(10절)이 이것으로 계산된다. 찾기 막대는 편집기의 글과 형제라서 `Editor` 아래가 아니다.
- `EditorMenu`와 `Editor`, `FindQuery`·`FindReplacement`와 `FindBar`는 gpui에서 한 요소의 같은 깊이다(KEY-G3). gpui는 같은 깊이를 등록 차례로 가르므로 "깊은 문맥이 이긴다"는 등록 차례가 지킨다(9.1).
- gpui의 규칙 그대로 깊은 문맥이 이긴다: `Shell`에 `ctrl-a`를 묶어도 글 칸 안에서는 그 칸의 전체 선택이다(키트의 글 칸 보호, [hbs_ui.md](hbs_ui.md) T058).

## 5. 동작, 키 정책, 카탈로그

### 5.1 동작 (`ActionId`, `ActionDecl`)

- **id.** `.`로 이은 둘 이상의 마디이고 마디는 ASCII 소문자, 숫자, `_`, `-`다(`ActionId::new`). 팔레트 명령은 그 명령의 id가 동작 id다. 명령이 아닌 동작의 id는 12.1절이 정한다. id는 KEY-C부터 파일의 계약이다: 바꾸는 것은 계약 변경이고, 옛 id의 행을 조용히 옮기지 않는다(그 행은 `unknown-action`으로 보인다).
- **선언.** 동작의 주인(셸, 키트, 뷰, 조립)이 선언한다: id, 처리기가 닿는 문맥(하나 이상), 키 정책, 조합 중에도 도는지(`passes_composition`), 보이는 키를 빌리는 동작(`shows_key_of`, 9.3절).
- **명령의 키는 팔레트와 같은 길이다.** 명령 id에 묶인 키는 그 명령을 `Shell::run_command`처럼 돌린다: 미룬 실행, 실행 바로 전의 가용성 검사, 겹침 층이 떠 있으면 아무 일도 없음([hbs_shell.md](hbs_shell.md) 46.8, 55.3). 셸이 그 id에 키의 동작을 따로 정한 명령(`shell.finder.file`: 떠 있으면 닫음, `shell.palette.toggle`: 떠 있으면 닫음)은 그 동작이다. 키가 가드나 확인 창을 건너는 길은 없다(ADR 0065).

### 5.2 키 정책 (`KeyPolicy`)

모든 동작이 셋 가운데 하나를 선언한다. 선언이 없는 동작은 카탈로그가 받지 않는다(이름에서 추정하지 않는다).

| 정책 | 철자 | 뜻 |
|---|---|---|
| 자유 | `free` | 8절의 규칙 안에서 어떤 키든. 그 동작은 장비에 닿지 않거나, 안전 쪽으로만 닿거나(정지, 연결 닫기), 사람이 시작한 실행 안에서만 닿고 실행을 새로 시작하지 않으며 무장을 만들거나 늘리지 않고 무장 유휴 기한에 닿지 않는다(디버그의 계속과 한 걸음) |
| 확인이 뒤따름 | `confirmation-follows` | 키를 줄 수 있다. 그 동작은 언제나 사람의 확인 창을 먼저 열고, 사람이 그 창에서 답하기 전에는 아무것도 장비에 닿지 않는다(삭제처럼 장비가 아닌 일도 그 창 뒤에만 한다). 그 명령의 계약이 그렇다고 적는다 |
| 키 없음 | `no-key` | 고칠 수 있는 키가 없다: 기본 키도 사용자 키도 없다. 확인에 답하기, 허가 주기, 무장 늘리기, 그리고 잠긴 키 하나만 갖는 안전 상태로다. 잠긴 묶음과 고정 묶음은 기본 표 밖의 것이라 이 정책과 함께 있을 수 있다(12.1절에 이름으로 적은 둘뿐). 카탈로그가 지킨다: 이 정책의 동작에 붙는 기본 묶음은 확인 창의 취소인 고정 `escape` 하나뿐이고, 안전 상태로에는 그것도 없다(5.3절의 `DefaultForNoKey`) |

- 확인 창 안의 답(무장 대화상자의 [무장], 연결 확인 창의 [연결], 벤치 실행 확인의 [시작], 실행 전 확인)은 동작이 아니다: 그 창의 단추와 고정된 부품 키(포커스와 Enter·Space, Escape는 취소)로만 답한다. 그래서 어떤 키 파일도 그 답에 키를 줄 수 없다.
- "무장 늘리기"의 읽기: 무장을 새로 만들거나 그 기한을 늘리는 일(무장 유지, 무인 실행 허가)이다. 사람이 시작한 실행 안의 일(디버그의 계속과 한 걸음)은 무장을 늘리지 않고 무장 유휴 기한에 닿지 않는다(ADR 0065의 결정 3).
- **벤치의 새 실행은 언제나 사람의 창을 지난다**(판정 J133, J126의 1). 실행 시작은 실행 설정 대화상자를 연다. 마지막 실행 다시는 대상이 벤치이면 언제나 벤치 다시 실행 확인(대상과 무장 상태를 보이는 사람의 창, [hbs_view_run.md](hbs_view_run.md)의 「계약 변경 KEY-C」)을 열고, 사람이 그 창의 [시작]을 누르기 전에는 엔진에 시작 요청이 가지 않는다. 그래서 둘 다 `확인이 뒤따름`이다. 실행이 끝날 때마다 엔진이 무장 유휴 기한을 새로 주므로, 확인 없이 키로 되풀이하는 다시 실행은 무장 늘리기와 같은 효과를 낸다: 그 길을 닫는다. 시뮬레이션의 다시 실행은 장비에 닿지 않아 지금처럼 곧바로 돈다.
- **직행 시작도 같다**(계약 변경 UXR-C2, [ADR 0071](../adr/0071-ui-review-wave-2.md)의 결정 1). 실행 설정 창을 거치지 않고 시작하는 동작(F5의 동작 `hbstudio.debug.start_or_continue`, `hbstudio.debug.start`, `hbstudio.run.start_without_debugging`, 커서의 테스트 둘, `hbstudio.run.rerun_failed`)은 대상이 벤치이면 언제나 사람의 창을 먼저 연다: 그 선택과 대상 벤치를 채운 실행 설정 대화상자이고, 실패한 것만 다시 실행은 벤치 다시 실행 확인이다. 사람이 그 창의 [시작]을 누르기 전에는 엔진에 시작 요청이 가지 않고 연결과 무장의 요건은 그대로다. 시뮬레이션의 시작은 장비에 닿지 않아 창 없이 돈다. 그래서 모두 `확인이 뒤따름`이다([ux.md](../spec/ux.md) 7절의 「직행 시작」). `shell.debug.continue`는 `자유` 그대로다: F5가 시작을 겸하게 된 뒤에도 그 명령 자신은 새 실행을 시작하지 않는다.

### 5.3 카탈로그의 규칙 (`Catalog::new`, `CatalogError`)

조립이 시작할 때 동작의 선언과 기본 묶음으로 한 번 짓는다. 어기면 코드의 결함이고 시작이 실패한다(`hbstudio.md`의 KEY-C 절).

| 오류 | 규칙 |
|---|---|
| `DuplicateAction` | id 하나에 동작 하나 |
| `NoContext` | 동작마다 문맥이 하나 이상 |
| `DuplicateContext` | 한 동작의 문맥에 같은 문맥이 둘 없다. 문맥 없는 `bind` 행이 그 문맥에 같은 묶음을 둘 더하지 않게 한다(KEY-N1 수정 회차 1, 판정 J140) |
| `ShowsUnknown` | `shows_key_of`는 카탈로그의 동작을 가리킨다 |
| `LockedAction` | `shell.safety.make_safe`가 있고, 문맥이 `Shell`, `Settings`이고, 정책이 `no-key`이고, 조합 중에도 돈다 |
| `DefaultKeys` | 기본 묶음의 키는 키 차례다(3절) |
| `DefaultUnknownAction` | 기본 묶음의 동작은 카탈로그에 있다 |
| `DefaultContext` | 기본 묶음의 문맥은 그 동작이 선언한 문맥이다 |
| `DefaultForNoKey` | `no-key` 동작에는 기본 묶음이 없다. 고정 묶음이어도 같다. 예외는 확인 창의 취소인 고정 묶음 하나다: 키 하나짜리 `escape`(J126 1·2, 12.1절의 `review.cancel_confirmation`). `shell.safety.make_safe`에는 그 예외도 없어 그 키는 잠긴 묶음 하나뿐이다(J126 4). 판정 J140 |
| `DefaultLockedKey` | 어떤 기본 묶음도 차례의 어느 자리에도 `ctrl-shift-f12`를 쓰지 않는다 |
| `DuplicateDefault` | 같은 문맥에 같은 키의 기본 묶음 둘은 없다 |

## 6. 잠긴 묶음 (ADR 0065, J126 4)

- 키 `ctrl-shift-f12`(`LOCKED_KEYS`), 동작 `shell.safety.make_safe`(`LOCKED_ACTION`), 문맥 `Shell`과 `Settings`(`LOCKED_CONTEXTS`). 동작은 셸의 gpui 동작 `hbs_shell::MakeSafe`이고, 조립이 앱 전체의 처리기 하나로 받아 지금의 벤치 세션에 안전 요청을 보낸다(연결이 없으면 통전 기록부의 복구, `hbstudio.md`의 「연결 없이 안전 상태로」). 팔레트의 길(`run_command`)을 지나지 않는다: 겹침 층이 떠 있어도 돈다.
- 유효 표 계산은 잠긴 묶음을 기본 표와 사용자 층 바깥에서 **맨 끝에** 더한다. 계산의 결함이 그것을 지울 수 없다.
- 기본 표도 그 동작에 둘째 키를 주지 못한다: 카탈로그는 `shell.safety.make_safe`의 기본 묶음을 고정이든 아니든 받지 않는다(5.3절의 `DefaultForNoKey`, 판정 J140).
- **어느 문맥이든**(문맥을 적지 않은 행, `Shell`이나 `Settings`를 적은 행, `Editor`·`FindQuery`처럼 깊은 문맥을 적은 행 모두) 어떤 행도 그것을 없애지 못하고(`unbind`), 그 키를 다른 동작에 주지 못하고, 그 키로 시작하거나 그 키를 둘째로 쓰는 차례를 묶지 못하고(모두 `locked-key`), 그 동작에 둘째 키를 더하지 못한다(`no-key`). 대소문자와 수식키의 차례가 달라도 정규형으로 견준다. 판정의 규칙: 행의 키가 차례의 어느 자리에든 그 키를 쓰면 행의 종류(`bind`, `unbind`), 동작(그 동작 자신 포함), 문맥과 상관없이 `locked-key`다. 그 키를 쓰지 않고 그 동작에 묶는 `bind`는 `no-key`다(8.1절의 차례). 깊은 문맥의 묶음은 gpui에서 `Shell`의 묶음보다 먼저 돌므로, 그 길도 같은 규칙으로 닫는다.
- 그래서 어떤 묶음도 `ctrl-shift-f12`를 대기로 들이지 않는다: 다른 차례의 대기 중에 그 키를 누르면 gpui가 대기를 풀고(맞는 이어짐이 없다) 잠긴 묶음이 한 번 돈다(KEY-G1이 시험으로 굳힌다, 16절).
- **접두부에 묶음이 있을 때의 차례.** 대기 중인 접두부 자체에도 묶음이 있으면(사용자가 `ctrl-k`에 명령을 묶고 `ctrl-k ctrl-s`도 있음), `ctrl-k` 뒤의 `ctrl-shift-f12`는 gpui가 대기를 풀며 접두부의 묶음을 먼저 한 번 돌리고, 그 뒤 잠긴 묶음을 한 번 돌린다. 그 접두부의 명령도 명령의 길(5.1절: 미룬 실행, 실행 바로 전의 가용성, 겹침 층이 떠 있으면 아무 일도 없음)을 지나고 가드와 확인 창을 건너지 않는다: `확인이 뒤따름`의 명령이면 그 창이 뜰 뿐이고 아무것도 장비에 닿지 않는다. 안전 동작은 그 창과 무관하게 앱 전체의 처리기로 돈다. 정책 `키 없음`의 동작은 접두부가 될 키를 갖지 못한다.
- 잠긴 묶음은 조합 중에도 돈다(9.6절). 키 녹화 중에도 돈다(KEY-G2): 녹화 창은 설정 창의 대화 상자 층에 뜨고, 그동안 포커스 경로에 설정 창의 문맥 `HbsSettings`가 있다. 녹화가 앱의 묶음을 막는 길(`App::intercept_keystrokes`)은 잠긴 키를 막지 않고 녹화하지도 않으며, 그 키는 잠긴 묶음(`Settings`)으로 간다([hbs_view_settings.md](hbs_view_settings.md)의 KEY-C 절).
- 조립의 적용 함수는 등록 뒤에 확인한다: 앱에 등록된 모든 묶음(키트의 `NoAction` 보호 포함) 가운데 차례의 어느 자리에든 `ctrl-shift-f12`를 쓰는 것이 잠긴 묶음(두 문맥의 `MakeSafe`)뿐이어야 한다. 어느 문맥이든 그 키를 가리는 `NoAction`이나 다른 동작이 하나라도 있으면 적용을 거절하고 앞의 표를 다시 등록한다. 다시 등록도 실패하면 앱을 끝낸다(`hbstudio.md`의 KEY-C 절의 2).

## 7. 키 파일 (`keymap.toml`)

### 7.1 자리와 때

- 로밍 앱 폴더(`AppFolders::roaming`, 곧 `%APPDATA%\hbstudio`)의 `keymap.toml`(`KEYMAP_FILE`)이다. `settings.toml`의 곁이고 다른 파일이다. 설정 표(`quality-rules.md` 2장)의 열한 줄은 그대로다: 키 파일의 행은 설정 키가 아니다(ST-8, 새 규칙 ST-9).
- 프로젝트 층은 없다. 층은 기본 표와 이 파일 하나다.
- **읽는 때.** 시작할 때, 키 편집기를 열 때, 그 파일을 문서로 저장한 뒤, 명령 `키: 키 파일 다시 읽기`. 폴링과 파일 감시는 없다(PF-4).
- **쓰는 때.** 키 편집기에서 바꿀 때만. 그 행의 바이트만 고친다([hbs_files.md](hbs_files.md) 42절). 쓰기 전에 파일을 읽어 마지막으로 읽었거나 쓴 바이트와 다르면 쓰지 않는다. 파일이 없으면 첫 쓰기가 `version = 1`과 그 행으로 만든다. 읽기는 아무것도 만들지 않는다. 깨진 파일과 읽지 못한 파일에는 쓰지 않는다. 모두 설정 파일의 규칙 그대로다([hbs_workspace.md](hbs_workspace.md) 27.7, 27.20).
- **AI는 키 파일을 고치지 못한다.** AI 조작 도구에 키 파일이나 키 편집기를 바꾸는 것이 없다(ADR 0065).

### 7.2 꼴 (판 1)

```toml
version = 1

[[bind]]
key = "ctrl-k ctrl-r"
action = "shell.run.start"
# context가 없으면 그 동작이 선언한 모든 문맥이다

[[unbind]]
key = "ctrl-shift-m"
action = "shell.problems.show"
context = "Shell"
```

| 키 | 자리 | 값 | 뜻 |
|---|---|---|---|
| `version` | 뿌리 | 정수 1 | 판. 없거나 1이 아니면 사용자 층 전체를 적용하지 않는다 |
| `bind` | 뿌리 | 표의 배열 | 행마다 묶음 하나를 더한다 |
| `unbind` | 뿌리 | 표의 배열 | 행마다 기본 묶음을 없앤다 |
| `key` | 행 | 글 | 키 차례(3절) |
| `action` | 행 | 글 | 동작 id |
| `context` | 행 | 글(선택) | 문맥 이름 하나. 없으면 `bind`는 그 동작이 선언한 모든 문맥에 묶고, `unbind`는 그 키와 동작의 기본 묶음을 모든 문맥에서 없앤다 |

- 행의 차례는 배열마다의 파일 차례다. `UserKeymap::rows`는 `bind`의 행을 먼저, 그 뒤에 `unbind`의 행을 둔다. 두 배열의 머리가 섞여 있어도 같다.
- `unbind`는 기본 묶음만 없앤다. 사용자 묶음은 그 `bind` 행을 지워서 없앤다.

### 7.3 모르는 것

- 뿌리의 모르는 키는 보존하고 `이 버전이 모르는 항목`과 원문으로 보인다(`UserKeymap::unknown`). 행은 그대로 적용된다.
- 행의 모르는 칸이 있으면 그 행 전체를 적용하지 않는다(`unknown-field`). 뜻을 모르는 칸이 조건일 수 있다. 칸은 보존하고 원문으로 보인다(`Row::unknown`).
- 파일의 바이트는 읽는 쪽이 스스로 고치지 않는다.

### 7.4 파일 오류: 사용자 층 전체를 적용하지 않음

| 철자 | 원인 | 어디서 |
|---|---|---|
| (읽기) | 폴더를 모름, 읽지 못함, `KEYMAP_MAX_BYTES`(1 MiB)를 넘음 | `hbs_workspace::Keymap`(설정 파일과 같은 갈래) |
| `syntax` | TOML 구문 오류, 같은 키 둘, UTF-8이 아님 | `hbs_files::parse_toml`(줄, 칸, 발췌, 해석기의 글) |
| `version-missing` | `version`이 없다(빈 파일 포함) | `decode_keymap` |
| `version-unknown` | `version`이 정수 1이 아니다(`2`, `"1"`). 원문 값을 싣는다 | `decode_keymap` |
| `not-rows` | `bind`나 `unbind`가 표의 배열이 아니다 | `decode_keymap` |
| `too-many-rows` | 행이 `KEYMAP_ROWS_MAX`(2048)보다 많다 | `decode_keymap` |

그동안 유효 표는 기본 표와 잠긴 묶음이다. 화면은 그것을 사용자의 키처럼 보이지 않는다: 키 편집기의 배너와 상태 표시줄 항목이 `쓸 수 없음(키 파일 오류)`과 이유를 보이고, 편집기의 고침은 같은 이유로 꺼진다. 파일이 없는 것은 오류가 아니다(사용자 층이 빈 것이다).

### 7.5 한도 (코드 상수, ST-3)

`KEYMAP_MAX_BYTES` 1 MiB, `KEYMAP_ROWS_MAX` 2048, `KEY_SEQUENCE_MAX` 2.

## 8. 행의 판정

### 8.1 차례

행마다 아래를 차례로 보고 처음 걸린 것이 그 행의 이유다. 이유가 있는 행은 적용하지 않고(`NotApplied`), 다른 행은 적용한다. 행은 파일에 남는다.

1. 모르는 칸(`unknown-field`).
2. `key`가 없음(`key-missing`), `action`이 없음(`action-missing`).
3. `key`, `action`, `context`가 글이 아님(`value-type`).
4. 키 글자(`key:<3.3절의 철자>`).
5. 모르는 동작(`unknown-action`).
6. 모르는 문맥 이름(`unknown-context`), 그 동작이 선언하지 않은 문맥(`context-not-declared`).
7. 잠긴 묶음에 닿음(`locked-key`, 6절의 판정 규칙: 키가 어느 자리에든 `ctrl-shift-f12`를 씀. 행의 종류, 동작, 문맥과 상관없다).
8. `bind`: 정책이 `no-key`인 동작(`no-key`).
9. 고정 묶음(`fixed-key`): `unbind`는 고정 묶음을 맞힘. `bind`는 고정 묶음과 같은 키·같은 문맥의 묶음을 더함(행에 문맥이 없으면 그 동작이 선언한 문맥 가운데 하나라도). 등록에서 뒤의 묶음이 이기므로 그 행은 고정 묶음을 가린다. 그 고정 묶음 자신의 동작이어도 같다(KEY-N1 수정 회차 1, 판정 J140).
10. `bind`: 차례의 어느 자리에든 `SYSTEM_KEYS`의 키(`system-key`), `COMPONENT_KEYS`의 키(`component-key`), 그리고 첫 키에 `ctrl`도 `alt`도 없고 기능 키(`f1`~`f24`, `shift`와 함께도)도 아님(`first-key`). 이 차례로 본다.
11. `unbind`: 맞는 기본 묶음이 없음(`no-default`). 이것만은 적용하지 않은 것이 아니라 효과가 없는 것이다(`NoEffect`).

- `SYSTEM_KEYS`: `alt-f4`, `alt-tab`, `shift-alt-tab`, `alt-escape`, `ctrl-escape`, `ctrl-shift-escape`, `alt-space`, `ctrl-alt-delete`.
- `COMPONENT_KEYS`(수식 없는 키와 `shift-tab`): `enter`, `escape`, `tab`, `shift-tab`, `backspace`, `delete`, `up`, `down`, `left`, `right`. 부품과 확인 창의 키다(J126 2: 고정). 기본 표에 이 키의 묶음이 있으면(편집기의 `left` 같은 것) 사용자는 그것을 없앨 수는 있고 새로 묶을 수는 없다.
- 첫 키의 규칙은 글 입력과 다투는 길을 닫는다. 둘째 키는 글자여도 된다(`ctrl-k s`).
- 기본 표의 묶음은 8절의 10을 지키지 않아도 된다(지금의 `f4`, 편집기의 `left`). 이 규칙은 사용자 행의 것이다.

### 8.2 이유의 낱말

화면의 낱말은 [ux.md](../spec/ux.md) 3절의 「키」 줄이다. 철자는 `RowReason::spelling`이다.

| 철자 | 한국어 | English |
|---|---|---|
| `unknown-field` | 이 버전이 모르는 항목 | Entry unknown to this version |
| `key-missing` | 키 항목 없음 | Key entry missing |
| `action-missing` | 동작 항목 없음 | Action entry missing |
| `value-type` | 글이 아님 | Not text |
| `key:<철자>` | 키를 읽지 못함 · `<까닭>` | Key not read · `<why>` |
| `unknown-action` | 모르는 동작 | Unknown command |
| `unknown-context` | 모르는 문맥 | Unknown context |
| `context-not-declared` | 이 동작이 닿지 않는 문맥 | Context this command does not reach |
| `locked-key` | 잠긴 키 | Locked key |
| `no-key` | 이 동작에는 키를 줄 수 없음 | This command cannot have a key |
| `fixed-key` | 고정 키 | Fixed key |
| `system-key` | 시스템이 쥔 키 | Key held by the system |
| `component-key` | 부품의 키 | Component key |
| `first-key` | 첫 키에 Ctrl이나 Alt가 없음 | First key without Ctrl or Alt |
| `no-default` | 없앨 기본 키 없음 | No default key to remove |

## 9. 유효 표

### 9.1 계산 (`effective`)

`effective(catalog, user)`는 이 차례로 짓는다. 순수 함수이고 창 없이 시험된다.

1. 카탈로그의 기본 묶음을 카탈로그의 차례로 둔다(출처 `default`, 고정 묶음은 `fixed`).
2. 적용한 `unbind` 행이 가리키는 기본 묶음을 뺀다(키와 동작이 같고, 행에 문맥이 있으면 그 문맥만).
3. 적용한 `bind` 행의 묶음을 파일 차례로 더한다(출처 `user`). 문맥이 없는 행은 그 동작이 선언한 문맥마다 하나씩, 선언의 차례로 더한다.
4. 잠긴 묶음을 `LOCKED_CONTEXTS`의 차례로 맨 끝에 더한다(출처 `locked`).

- `user`가 `None`이면(파일이 없거나 7.4절의 오류) 1과 4만이다.
- 등록의 차례는 이 표의 차례다. 같은 문맥·같은 키에서 사용자 묶음이 이기는 것은 gpui의 "나중에 더한 묶음이 이긴다"와 같고 Zed의 문서가 적은 규칙과 같다(참고서 27절).
  - KEY-G3이 정함(수정 회차 1, 판정 J168): **등록되는 것은 도는 것이다.**
    - 진 묶음(10절의 `overridden`·`same-key`의 `second`)은 등록하지 않는다. gpui는 이긴 묶음의 동작이 그 키를 놓아 보내면(`propagate`: 찾기 막대가 숨은 동안의 `Editor` 찾기 넷) 같은 키의 다음 묶음을 돌린다. 진 묶음이 그 뒤에 등록되어 있으면 표와 키 편집기가 `가려짐`으로 보이는 묶음이 돌게 된다.
    - 나머지는 이 표의 차례를 **안정 정렬**해 등록한다. 첫째 열쇠는 키의 수다: 키 하나짜리 묶음이 모두 chord보다 앞이다. gpui는 접두부에 온전히 맞는 묶음이 chord보다 뒤에 등록되어 있으면 그 chord의 대기를 버린다(`keymap.rs`의 `resolve_bindings_for_input`). chord를 모두 뒤에 두면 10절의 `prefix`가 문맥의 깊이와 행의 차례에 상관없이 언제나 대기한다.
    - 둘째 열쇠는 문맥의 위 문맥 수(`ancestors`의 길이)다. 4절의 같은 요소의 두 문맥(`EditorMenu`와 `Editor`, 찾기 칸의 두 이름과 `FindBar`)에서 아래 문맥의 묶음이 뒤에 등록되어, 파일에서 `Editor` 행이 `EditorMenu` 행보다 뒤여도 메뉴가 보이면 메뉴의 묶음이 돈다(10절의 `shadowed`와 같다).
    - 같은 키의 묶음은 키의 수가 같으므로 한 문맥 안의 차례(`overridden`·`same-key`를 정함)는 표의 차례 그대로다. 다른 깊이의 문맥에서 이기는 쪽은 깊이가 가른다.
- gpui의 `NoAction`, `Unbind`, `meta`로 기본 묶음을 가리지 않는다: 없앤 기본 묶음은 등록하지 않는다. 그래서 화면(출처, 충돌)과 등록이 같은 계산을 읽는다.
- **보이는 표는 등록된 표다**(판정 J133의 5). 키를 보이는 모든 자리(9.3절)와 키 편집기는 조립의 적용 함수가 등록에 성공한 표를 읽는다. 작업공간의 `Keymap`이 지은 새 표가 적용에서 거절되면(조립의 사후 확인 등) 그 표는 어디에도 키로 보이지 않고, 키 편집기의 배너에 오류와 원인으로만 보인다. 등록된 키와 보이는 키가 다른 때는 없다(정직성 4).

### 9.2 출처 (`BindingSource`)

`기본`(`default`), `사용자`(`user`), `잠김`(`locked`), `고정`(`fixed`). 키 편집기의 출처 칸이다.

### 9.3 보이는 키

키를 보이는 모든 자리(메뉴의 오른쪽 칸, 팔레트 줄, 툴팁, 상태 표시줄의 패널 아이콘, Help의 키 목록, 키 편집기)는 유효 표 하나에서 읽는다. 묶음과 따로 사는 표시용 키 글자(`Command::key`)는 없다.

- 보이는 것은 그 동작을 실제로 돌리는 묶음뿐이다: 다른 묶음에 진 묶음(10절의 `overridden`, `same-key`의 둘째)은 보이지 않는다. 기본 키를 사용자가 다른 동작에 주었으면 원래 동작의 줄에는 그 키가 없다(정직성 6).
- 한 동작에 키가 여럿이면 메뉴·팔레트·툴팁은 하나를 보인다: 사용자 묶음이 있으면 파일 차례의 첫째, 없으면 기본 표 차례의 첫째. 보이는 문맥은 그 자리의 문맥이다(주 창의 메뉴와 팔레트는 `Shell`). Help의 키 목록과 키 편집기는 모두 보인다.
- 동작 자신의 키가 없고 `shows_key_of`가 있으면 그 동작의 키를 보인다: `hbstudio.bench.safe`는 잠긴 키, 편집기의 팔레트 명령은 편집기 동작의 키, `hbstudio.show.palette`는 `shell.palette.toggle`의 키(12.2절의 "보이는 키" 칸).
- 키가 없어진 동작의 칸은 빈다. 옛 키를 흐리게 남기지 않는다.

### 9.4 대기 (`continuations`)

- 첫 키가 어떤 차례의 접두부이면 gpui가 대기한다. 대기와 다시 보내기, 1초의 시한은 gpui의 것이고 바꾸지 않는다. 시한은 접두부 자체에도 묶음이 있을 때(그리고 글을 받는 칸에서 글자가 되는 키, 수식키만일 때)만 걸린다. 그 밖에는 다음 키까지 기다린다.
- `continuations(table, pending, active)`는 대기 중인 키를 이어 끝낼 수 있는 묶음을 표의 차례로 준다. 대기 표시가 쓴다(KEY-G1, [hbs_shell.md](hbs_shell.md)의 KEY-C 절).
- **대기 표시의 결정**(참고서 27.2절과 견줌).
  - 따른다: 대기하는 동안 상태 표시줄에 대기 중인 키(`다음 키 대기: Ctrl+K`). 포인터를 올리면 아직 맞을 수 있는 묶음의 목록(키, 동작의 제목, 문맥)이 툴팁에 보인다.
  - 다르게 한다: 남은 시간을 세지 않는다. 시계를 다시 그리는 타이머를 두지 않는다(PF-4). 대신 접두부 자체에 묶음이 있으면 툴팁이 `대기 1초 뒤 <그 동작>`을 적는다(정적인 사실).
  - 따르지 않는다: 표시를 숨기는 설정(`status_bar.pending_keystrokes_indicator`), 대기 중 `alt-/`의 목록, `which_key`. 새 설정을 두지 않는다(ST-8).
  - 다음 키가 어느 묶음도 잇지 않으면 그 자리에 `묶인 동작 없음: Ctrl+K Ctrl+Q`를 다음 키 입력까지 보인다. 시한으로 지우지 않는다. gpui는 그 키들을 보통 입력으로 다시 보낸다(글 칸이면 글자가 될 수 있다. Zed와 같다).

### 9.5 녹화 후보 (`check_candidate`)

키 편집기가 녹화한 키를 쓰기 **전에** 같은 판정(8.1절)과 충돌(10절)을 보인다: 받을 수 없으면 그 이유, 받을 수 있으면 지금 표에 대한 충돌의 목록. 손으로 고친 파일만 판정 없이 7.4절이나 8절의 상태에 이른다.

### 9.6 조합 중에도 도는 키

- 키트의 보호(T058)는 조합 중에 앱의 모든 묶음의 키와 그 접두부를 막는다. 예외는 `passes_composition`인 동작에 묶인 **키 하나짜리** 묶음이다: 잠긴 묶음과 `shell.tab.save`의 묶음(지금은 `ctrl-s`). 전용 키는 키 글자가 아니라 동작의 성질이다.
- 저장을 `ctrl-alt-s`로 옮기면 그 키가 지나고 `ctrl-s`는 더는 지나지 않는다. chord로 묶은 저장은 조합 중에 막힌다(접두부가 대기를 만들기 때문이다). 키 편집기가 그 행에 그 사실을 적는다.
- 사용자 chord의 첫 키도 같은 보호로 막힌다: 한글을 조합하는 중의 `ctrl-k`는 대기로 들어가지 않는다.

## 10. 충돌 (`Conflict`, `ConflictKind`)

유효 표에서 계산한다. 적용의 규칙은 gpui의 것이고, 화면은 그 결과를 숨기지 않는다.

| 철자 | 경우 | 실제로 도는 것 | 키 편집기의 상태 |
|---|---|---|---|
| `overridden` | 사용자 묶음과 기본 묶음이 같은 문맥, 같은 키(고정 묶음과는 생기지 않는다: 그 행은 `fixed-key`다) | 사용자 묶음(`first`) | 기본 줄에 `가려짐(사용자 키)` |
| `same-key` | 사용자 묶음 둘이 같은 문맥, 같은 키 | 뒤 행(`first`) | 두 줄에 `키 겹침`, 진 줄에 `가려짐` |
| `prefix` | 한 묶음의 키가 다른 묶음의 키의 접두부이고 두 문맥이 함께 켜진다(같은 문맥이거나 한쪽이 다른 쪽의 위) | 다음 키가 맞으면 긴 쪽, 1초가 지나거나 맞지 않는 키가 오면 짧은 쪽(`first`) | 두 줄에 `키 겹침(대기 1초)` |
| `shadowed` | 위 문맥의 묶음과 아래 문맥의 묶음이 같은 키 | 아래 문맥 안에서는 아래 묶음(`first`) | 정보 줄: 「`<아래 문맥>` 안에서는 그 문맥의 키가 앞선다」 |

- 같은 문맥의 기본 묶음끼리는 충돌이 없다(5.3절이 막는다).
- **화면과 실제가 같다**(KEY-G3 수정 회차 1, 판정 J168). `prefix`의 대기는 두 묶음의 문맥이 같든(뒤 행이 짧은 쪽이어도), 짧은 쪽이 깊든(`Shell`의 chord `ctrl-f ctrl-x`와 `Editor`의 `ctrl-f`), chord가 깊든(`Shell`의 `ctrl-k`와 `Editor`의 `ctrl-k ctrl-d`) 언제나 걸린다. 조립이 chord를 키 하나짜리 묶음 뒤에 등록하기 때문이다(9.1). `overridden`·`same-key`의 진 묶음은 등록되지 않아 이긴 묶음이 키를 놓아 보내도 돌지 않는다. 잠긴 키는 어느 차례의 접두부도 아니다(6절).
- 글 칸이 쥔 편집 키(키트의 `EDIT_KEYS`, `AREA_EDIT_KEYS`)를 `Shell`에 묶으면 글 칸 안에서 가려진다. 그 정보 줄은 KEY-G2가 키트의 목록으로 보인다(이 크레이트는 키트를 모른다).

## 11. 표면

### 11.1 Rust 표면

```rust
// keys
pub const KEY_SEQUENCE_MAX: usize = 2;
pub const KEY_NAMES: [&str; 87];
pub const COMPONENT_KEYS: [&str; 10];
pub const SYSTEM_KEYS: [&str; 8];
pub struct Modifiers { pub ctrl: bool, pub shift: bool, pub alt: bool }
pub struct Keystroke { .. }      // new(modifiers, key) -> Option, modifiers(), key(), is_function_key(), Display(정규형)
pub struct KeySequence { .. }    // from_strokes(Vec) -> Option, parse(&str) -> Result<_, KeyError>,
                                 // strokes(), extends(&prefix), canonical(), Display(정규형)
pub enum KeyError { Empty, EmptyStroke { index }, TooLong { count }, UnknownModifier { word },
    RepeatedModifier { word }, UnknownKey { word }, UppercaseKey { word }, ModifierOnly { index } }
                                 // as_str()
// context
pub enum KeyContext { Shell, Settings, Review, Conversation, Editor, EditorMenu, FindBar, FindQuery,
    FindReplacement }            // ALL, name(), from_name(), ancestors()
// action
pub struct ActionId(..);         // new(&str) -> Option, as_str()
pub enum KeyPolicy { Free, ConfirmationFollows, NoKey }   // ALL, as_str(), from_spelling()
pub struct ActionDecl { pub id, pub contexts: Vec<KeyContext>, pub policy, pub passes_composition: bool,
    pub shows_key_of: Option<ActionId> }
// catalog
pub const LOCKED_KEYS: &str = "ctrl-shift-f12";
pub const LOCKED_ACTION: &str = "shell.safety.make_safe";
pub const LOCKED_CONTEXTS: [KeyContext; 2] = [KeyContext::Shell, KeyContext::Settings];
pub enum BindingSource { Default, User, Locked, Fixed }   // ALL, as_str(), from_spelling()
pub struct DefaultDecl { pub keys: String, pub action: ActionId, pub context: KeyContext, pub fixed: bool }
pub struct Catalog { .. }        // new(actions, defaults) -> Result<_, CatalogError>, actions(), defaults(), action(id)
pub enum CatalogError { DuplicateAction, NoContext, DuplicateContext { action, context }, ShowsUnknown, LockedAction, DefaultKeys,
    DefaultUnknownAction, DefaultContext, DefaultForNoKey, DefaultLockedKey, DuplicateDefault }
// file
pub const KEYMAP_FILE: &str = "keymap.toml";
pub const KEYMAP_VERSION: i128 = 1;
pub const KEYMAP_MAX_BYTES: u64 = 1_048_576;
pub const KEYMAP_ROWS_MAX: usize = 2_048;
pub enum RowKind { Bind, Unbind }                         // as_str(), from_spelling()
pub struct RawField { pub raw: String, pub text: Option<String>, pub range: ByteRange }
pub struct UnknownEntry { pub key: String, pub raw: String, pub range: ByteRange }
pub struct Row { pub kind, pub index, pub range, pub key, pub action, pub context: Option<RawField>,
    pub unknown: Vec<UnknownEntry> }
pub struct UserKeymap { pub rows: Vec<Row>, pub unknown: Vec<UnknownEntry> }
pub enum KeymapFileError { VersionMissing, VersionUnknown { raw, range }, NotRows { kind, raw, range },
    TooManyRows { count, limit } }                       // as_str()
pub fn decode_keymap(tree: &Tree, source: &str) -> Result<UserKeymap, KeymapFileError>;
// reason
pub enum RowReason { UnknownField { field }, KeyMissing, ActionMissing, ValueType { field }, Key(KeyError),
    UnknownAction, UnknownContext, ContextNotDeclared, LockedKey, NoKeyPolicy, FixedKey, SystemKey,
    ComponentKey, FirstKey, NoDefaultToRemove }          // spelling()
// table
pub struct Binding { pub keys: KeySequence, pub action: ActionId, pub context: KeyContext, pub source: BindingSource }
pub struct RowRef { pub kind: RowKind, pub index: usize }
pub enum RowOutcome { Applied(RowRef), NoEffect { row, reason }, NotApplied { row, reason } }
pub enum ConflictKind { Overridden, SameKey, Prefix, Shadowed }   // as_str()
pub struct Conflict { pub kind, pub first: usize, pub second: usize }
pub struct EffectiveTable { .. } // bindings(), rows(), conflicts(),
                                 // shown_key(catalog, &ActionId, KeyContext) -> Option<&KeySequence>,
                                 // composition_bindings(catalog) -> Vec<&Binding>
pub enum Candidate { Refused(RowReason), Accepted(Vec<Conflict>) }
pub fn effective(catalog: &Catalog, user: Option<&UserKeymap>) -> EffectiveTable;
pub fn check_candidate(catalog, table, keys: &KeySequence, action: &ActionId, context: Option<KeyContext>)
    -> Candidate;
pub fn continuations(table, pending: &KeySequence, active: &[KeyContext]) -> Vec<Binding>;
```

- 구현의 최종 서명(KEY-N1): `KeymapError`는 없고 세 함수는 값을 곧바로 준다. 다른 오류 타입에서는 `NotInThisStage` 갈래만 지웠다.
- KEY-N1이 더한 읽기 둘(KEY-C가 이름을 맡겼다).
  - `EffectiveTable::shown_key(catalog, action, context)`: 메뉴·팔레트·툴팁이 그 동작의 줄에 보이는 키 하나(9.3절). 없으면 `None`이고 칸은 빈다. 규칙은 11.3절.
  - `EffectiveTable::composition_bindings(catalog)`: 조합 중에도 도는 묶음(9.6절)을 표의 차례로. `passes_composition`인 동작의, 도는(진 것이 아닌) 키 하나짜리 묶음이다. 잠긴 묶음 둘이 든다.

### 11.2 골격 표

KEY-C의 골격 함수는 모두 KEY-N1이 채웠다. 「이 단계에 없음」의 갈래와 `KeymapError`는 없다.

| 함수 | KEY-C의 답 | 채운 꾸러미 |
|---|---|---|
| `KeySequence::parse` | `Err(KeyError::NotInThisStage)` | KEY-N1 |
| `Catalog::new` | `Err(CatalogError::NotInThisStage)` | KEY-N1 |
| `decode_keymap` | `Err(KeymapFileError::NotInThisStage)` | KEY-N1 |
| `effective`, `check_candidate`, `continuations` | `Err(KeymapError::NotInThisStage)` | KEY-N1 |

### 11.3 KEY-N1이 정한 것

계약이 열어 둔 자리에서 구현이 정한 읽기다. 위의 절과 다르지 않고 그 사이를 메운다. 코드의 문서 주석이 같은 말을 한다.

- **키 글자의 판정 차례**(3.3절). 빈 글 → 빈칸으로 나눈 조각 가운데 빈 조각(`empty-stroke`, 그 자리) → 조각이 셋 이상(`too-long`, 그 수) → 조각마다 차례로. 조각의 키 낱말은 마지막 `-` 뒤의 낱말이고, 조각이 `-`이거나 `--`로 끝나면 빼기 키다. 그 앞의 낱말이 수식키 자리다. 수식키 자리의 낱말은 차례로 본다: `ctrl`·`shift`·`alt`(대소문자 무관)이고 같은 것이 둘이면 `repeated-modifier`, gpui의 다른 수식키(`win`, `cmd`, `super`, `fn`, `secondary`)면 `unknown-modifier`, 그 밖의 낱말(`hyper-a`의 `hyper`, `a-b`의 `a`, `-a`의 빈 낱말)은 `unknown-key`다. 키 낱말은 `ctrl`·`shift`·`alt`면 `modifier-only`, gpui의 다른 수식키면 `unknown-modifier`(`ctrl-win`), ASCII 대문자 한 글자면 `uppercase-key`, `KEY_NAMES`의 이름(대소문자 무관)이면 그 키, 그 밖(빈 낱말 포함)은 `unknown-key`다. 그래서 `unknown-modifier`는 언제나 이 문법이 받지 않는 gpui의 수식키다.
- **카탈로그의 판정 차례**(5.3절). 표의 규칙 차례로, 규칙마다 모든 선언을 본 뒤 다음 규칙으로 간다: 동작의 다섯(같은 id, 문맥 없음, 같은 문맥 둘, `shows_key_of`, 잠긴 동작), 그다음 기본 묶음을 준 차례로 하나씩 표의 여섯 규칙에 비춘다. 기본 묶음의 키는 `KeySequence::parse`로 읽으므로 같은 키는 정규형으로 견준다. 오류에 실리는 `keys`는 쓴 그대로다.
- **행의 판정**(8.1절). 모르는 칸이 여럿이면 파일의 첫째가 이유다. 4의 키 글자는 5의 동작보다 앞이고, 7의 잠긴 키는 5·6 뒤라서 모르는 동작에 잠긴 키를 묶은 행은 `unknown-action`이다(어느 쪽이든 적용되지 않는다). `unbind`는 카탈로그의 기본 묶음에 견준다: 다른 행이 이미 뺀 기본 묶음을 다시 빼는 행도 적용이다. 문맥 없는 `unbind`가 고정 묶음 하나라도 맞히면 행 전체가 `fixed-key`다.
- **파일의 행**(7.2·7.4절). 행은 머리로 쓴 표의 배열(`[[bind]]`)의 원소다: 트리에서는 배열의 범위가 첫 원소의 머리 범위다(`hbs_schema.md` 10절의 규칙 6). 인라인 배열(`bind = [{ … }]`, `bind = []`)과 표(`[bind]`)는 `not-rows`이고 원문이 실린다. 키 편집기가 행 하나만 바꿀 수 없는 꼴이기 때문이다([hbs_files.md](hbs_files.md) 42절). 파일 오류의 차례는 `version-missing`, `version-unknown`, `bind`의 `not-rows`, `unbind`의 `not-rows`, `too-many-rows`다(두 배열의 행을 합쳐 센다). 한 표에 같은 칸이 둘인 트리(`parse_toml`은 만들지 않는다)는 첫째를 칸으로, 뒤의 것을 모르는 칸으로 두어 그 행을 적용하지 않는다. 범위가 `source` 밖인 트리(부르는 쪽의 결함)에서는 그 `raw`가 빈 글이다. 판정은 트리만 읽는다.
- **충돌의 짝**(10절). 같은 문맥·같은 키의 묶음은 한 무리이고 표의 차례로 마지막 것이 돈다. 그 밖의 묶음은 저마다 도는 것과 충돌 하나를 이루고(`first`가 도는 것), 진 것이 사용자 묶음이면 `same-key`, 기본·고정 묶음이면 `overridden`이다. 사용자 행 셋이 기본 하나와 같은 키면 충돌은 셋이다. `shadowed`와 `prefix`는 도는 묶음끼리만 본다: 진 묶음은 어디서도 돌지 않으므로 가리지도 기다리지도 않는다. 그래서 충돌의 수는 묶음의 수에 비례한다(행 2048개의 파일에서도 제곱으로 늘지 않는다). 같은 동작의 묶음끼리도 규칙에 맞으면 충돌로 적는다. 차례는 두 자리의 작은 쪽, 그다음 큰 쪽이다.
- **녹화 후보**(9.5절). `Accepted`의 충돌에서 `first`는 지금 표의 자리, `second`는 후보의 묶음이고 그 자리는 `table.bindings().len()`에 후보 묶음의 차례(준 문맥 하나, 또는 동작이 선언한 문맥의 차례)를 더한 것이다. 후보는 파일의 마지막 행이 되므로 `overridden`·`same-key`에서는 후보가 돈다. 후보 묶음끼리의 충돌은 싣지 않는다.
- **대기**(9.4절). `continuations`는 `active`에 든 문맥의 묶음 가운데 키가 `pending`에 한 키 이상 이어지는 것을, 그 키가 실제로 돌릴 것만 준다: 진 묶음은 빼고, 같은 키가 여러 문맥에 있으면 위의 문맥이 가장 많은(가장 깊은) 문맥의 것, 같은 깊이면 표의 뒤의 것이다.
- **보이는 키**(9.3절). `shown_key`는 도는 묶음만 본다. 그 동작·그 문맥의 사용자 묶음이 있으면 파일 차례의 첫째, 없으면 표 차례의 첫째(기본, 고정, 잠김)다. 없고 `shows_key_of`가 있으면 그 동작의 키를 같은 규칙으로 찾되 먼저 주어진 문맥, 그다음 그 동작이 선언한 문맥의 차례로 찾는다(팔레트의 편집기 명령은 `Editor`의 편집기 동작 키를 보인다). 한 단계만 따른다.

## 12. 표

### 12.1 명령이 아닌 동작

| id | 문맥 | 정책 | 하는 일과 근거 | 지금의 자리 |
|---|---|---|---|---|
| `shell.region.next` | `Shell` | 자유 | 다음 보이는 영역([hbs_shell.md](hbs_shell.md) 「제목·메뉴·포커스」) | `ShellAction::NextRegion` |
| `shell.region.previous` | `Shell` | 자유 | 이전 보이는 영역(같은 절) | `ShellAction::PreviousRegion` |
| `shell.menu.toggle` | `Shell` | 자유 | 앱 메뉴 열기·닫기(같은 절) | `ShellAction::OpenMenu` |
| `shell.palette.toggle` | `Shell` | 자유 | 명령 팔레트를 열고, 떠 있으면 닫는다(46.8) | `ShellAction::TogglePalette` |
| `shell.safety.make_safe` | `Shell`, `Settings` | 키 없음. 잠긴 묶음(6절) | 안전 상태로. 조합 중에도 돈다 | `ShellAction::MakeSafe` |
| `hbstudio.debug.start_or_continue` | `Shell` | 확인이 뒤따름 | 디버그 시작 또는 계속(계약 변경 UXR-C2, 12.5절). `shell.debug.continue`가 걸을 것(진행 중인 실행, 열린 기록 걷기, 패널이 지닌 계획 재생. 결과 패널에 포커스가 있으면 그 기록의 걷기를 연다)이 있으면 그 명령을, 없으면 `hbstudio.debug.start`를 명령의 길(5.1절)로 돌린다. 스스로는 아무것도 시작하지 않는다. 시작할 수 있는 동작이라 정책은 `hbstudio.debug.start`의 것이다(5.2절) | `hbs_shell::DEBUG_START_OR_CONTINUE`. 길은 조립이 `Registry::add_key_route`로 준다(꾸러미 UXR-RUN) |
| `settings.search.focus` | `Settings` | 자유 | 설정 창의 검색 칸으로 포커스([hbs_view_settings.md](hbs_view_settings.md) 49.9) | `SettingsAction::FocusSearch` |
| `settings.window.close` | `Settings` | 자유 | 설정 창을 닫는다(같은 절). 창을 닫는 일이고 장비에 닿지 않는다 | `SettingsAction::Close` |
| `review.accept_current` | `Review` | 자유 | 지금 조각을 수락한다. 수락은 프로젝트 파일만 바꾸고, 전원을 넣거나 설정값을 올리는 줄은 다음 실행 전에 실행 전 확인을 거친다(`quality-rules.md` ST-2의 수락 기록, [hbs_runs.md](hbs_runs.md)의 `keep_reviews_in`, ADR 0021) | `hbs_review::AcceptCurrent` |
| `review.reject_current` | `Review` | 자유 | 지금 조각을 거절한다(파일을 바꾸지 않는다) | `hbs_review::RejectCurrent` |
| `review.accept_all` | `Review` | 자유 | 모두 수락. 근거는 `review.accept_current`와 같다 | `hbs_review::AcceptAll` |
| `review.reject_all` | `Review` | 확인이 뒤따름 | 모두 거절. 곧바로 버리지 않고 버릴 조각과 새 파일의 수를 든 셸의 물음을 연다(처음 포커스와 Escape는 [취소], 계약 변경 UXR-C4, 12.8절). 꾸러미 UXR-W3N 전에는 `자유`였다 | `hbs_review::RejectAll` |
| `review.cancel_confirmation` | `Review` | 키 없음. 고정 묶음 `escape` | 검토의 확인을 취소한다: 확인에 답하기(J126 1). 그 Escape는 확인 창의 Escape라 고정이다(J126 2) | `hbs_review::CancelConfirmation` |
| `conversation.allow_once` | `Conversation` | 자유 | 포커스가 있는 AI 조작 카드의 [허용], 또는 권한 카드의 한 번 허용(`ux.md` 8.1). 승인은 확인이 아니다: 승인된 벤치 조작도 사람의 창(무장 대화상자, 벤치 실행 확인, 연결 확인 창)을 그대로 기다리고, 그 창에는 어떤 키도 AI도 답하지 못한다(ADR 0045의 B-12, `ux.md` 8.1의 「무장과 실행 전 확인」). 에이전트의 권한은 사본 안의 일이다(ADR 0018, 0022) | `hbs_conversation::AllowOnce` |
| `conversation.reject_once` | `Conversation` | 자유 | 거부. 아무것도 하지 않는 쪽의 답이다 | `hbs_conversation::RejectOnce` |
| 편집기의 동작(아래 표) | 그 줄의 문맥 | 자유 | 편집기의 글과 선택, 찾기 막대와 메뉴만 바꾼다. 위젯은 글을 갖지 않고 바꿈은 모두 글의 주인에게 보내는 요청이다([hbs_ui.md](hbs_ui.md) 46.4, 46.6, 28.6) | `EditorAction`, `MenuAction` |

편집기의 동작 id(문맥, 지금의 `EditorAction`이나 `MenuAction`):

| id | 문맥 | 지금 | id | 문맥 | 지금 |
|---|---|---|---|---|---|
| `editor.move.left` | `Editor` | `Move(Left)` | `editor.select.left` | `Editor` | `Select(Left)` |
| `editor.move.right` | `Editor` | `Move(Right)` | `editor.select.right` | `Editor` | `Select(Right)` |
| `editor.move.up` | `Editor` | `Move(Up)` | `editor.select.up` | `Editor` | `Select(Up)` |
| `editor.move.down` | `Editor` | `Move(Down)` | `editor.select.down` | `Editor` | `Select(Down)` |
| `editor.move.previous_word_start` | `Editor` | `Move(PreviousWordStart)` | `editor.select.previous_word_start` | `Editor` | `Select(PreviousWordStart)` |
| `editor.move.next_word_end` | `Editor` | `Move(NextWordEnd)` | `editor.select.next_word_end` | `Editor` | `Select(NextWordEnd)` |
| `editor.move.line_start` | `Editor` | `Move(LineStart)` | `editor.select.line_start` | `Editor` | `Select(LineStart)` |
| `editor.move.line_end` | `Editor` | `Move(LineEnd)` | `editor.select.line_end` | `Editor` | `Select(LineEnd)` |
| `editor.move.page_up` | `Editor` | `Move(PageUp)` | `editor.select.page_up` | `Editor` | `Select(PageUp)` |
| `editor.move.page_down` | `Editor` | `Move(PageDown)` | `editor.select.page_down` | `Editor` | `Select(PageDown)` |
| `editor.move.document_start` | `Editor` | `Move(DocumentStart)` | `editor.select.document_start` | `Editor` | `Select(DocumentStart)` |
| `editor.move.document_end` | `Editor` | `Move(DocumentEnd)` | `editor.select.document_end` | `Editor` | `Select(DocumentEnd)` |
| `editor.select_all` | `Editor` | `SelectAll` | `editor.delete.backward` | `Editor` | `DeleteBackward` |
| `editor.delete.forward` | `Editor` | `DeleteForward` | `editor.delete.previous_word_start` | `Editor` | `DeleteToPreviousWordStart` |
| `editor.delete.next_word_end` | `Editor` | `DeleteToNextWordEnd` | `editor.newline` | `Editor` | `InsertLineBreak` |
| `editor.tab` | `Editor` | `Tab` | `editor.backtab` | `Editor` | `Backtab` |
| `editor.indent` | `Editor` | `Indent` | `editor.outdent` | `Editor` | `Outdent` |
| `editor.toggle_comment` | `Editor` | `ToggleComment` | `editor.lines.move_up` | `Editor` | `MoveLinesUp` |
| `editor.lines.move_down` | `Editor` | `MoveLinesDown` | `editor.lines.duplicate_up` | `Editor` | `DuplicateLinesUp` |
| `editor.lines.duplicate_down` | `Editor` | `DuplicateLinesDown` | `editor.cut` | `Editor` | `Cut` |
| `editor.copy` | `Editor` | `Copy` | `editor.paste` | `Editor` | `Paste` |
| `editor.undo` | `Editor` | `Undo` | `editor.redo` | `Editor` | `Redo` |
| `editor.find.open` | `Editor`, `FindBar` | `OpenFind` | `editor.find.open_replace` | `Editor` | `OpenReplace` |
| `editor.find.toggle_replace` | `FindBar` | `ToggleReplace` | `editor.find.next` | `Editor`, `FindBar`, `FindQuery` | `FindNext` |
| `editor.find.previous` | `Editor`, `FindBar` | `FindPrevious` | `editor.find.toggle_case` | `Editor`, `FindBar` | `ToggleFindCase` |
| `editor.find.replace` | `FindReplacement` | `ReplaceActive` | `editor.find.replace_all` | `FindReplacement` | `ReplaceAll` |
| `editor.find.focus_text` | `FindBar` | `FocusText` | `editor.find.close` | `Editor`, `FindBar` | `CloseFind` |
| `editor.completions.show` | `Editor` | `ShowCompletions` | `editor.quick_fixes.show` | `Editor` | `ShowQuickFixes` |
| `editor.diagnostic.next` | `Editor` | `NextDiagnostic` | `editor.diagnostic.previous` | `Editor` | `PreviousDiagnostic` |
| `editor.context_menu.open` | `Editor` | `OpenContextMenu` | `editor.menu.next` | `EditorMenu` | `MenuAction::Next` |
| `editor.menu.previous` | `EditorMenu` | `MenuAction::Previous` | `editor.menu.first` | `EditorMenu` | `MenuAction::First` |
| `editor.menu.last` | `EditorMenu` | `MenuAction::Last` | `editor.menu.accept` | `EditorMenu` | `MenuAction::Accept` |
| `editor.menu.dismiss` | `EditorMenu` | `MenuAction::Dismiss` | | | |

- `Editor` 문맥의 `editor.find.next`, `editor.find.previous`, `editor.find.toggle_case`, `editor.find.close`는 지금처럼 찾기 막대가 보일 때만 돈다. 막대가 없으면 그 키는 처리되지 않고 다음으로 간다(gpui의 `propagate`, [hbs_ui.md](hbs_ui.md) 46.6).
- 부품의 키(고르기 목록, 트리, 표, 키트의 메뉴, 모달, 콤보 상자, 글 칸의 편집 키, 영역 안의 Tab 순환)는 동작이 아니고 이 표에 없다. 고정이다(J126 2). 키 편집기는 그 키를 보이지 않는다. 목록은 [ux.md](../spec/ux.md)와 [hbs_ui.md](hbs_ui.md)에 있다.

### 12.2 명령의 키 정책 표

등록된 명령 105개(`hbstudio`의 `command_titles()`의 차례와 셸의 명령 넷. 105째 `hbstudio.editor.convert_line_again`은 꾸러미 CSVD-G가 더했다)와 KEY-G1·G2가 더하는 명령 셋, 꾸러미 UXR-FLOW가 더한 명령 둘(`hbstudio.view.notices`, `hbstudio.help.manual`)이다. 계약 변경 UXR-C2가 더하는 명령 스물셋은 12.5절에 따로 있다. 근거는 그 명령의 계약 글이다. 묶음으로 적은 줄의 근거는 그 줄의 모든 id에 맞는 글이고, 한 id에만 맞는 근거는 그 id의 줄로 따로 적는다. 표에 없는 명령을 등록하면 카탈로그가 거절한다(조립의 시험이 이 표의 손 사본과 견준다).

**확인이 뒤따름**

| id | 근거(그 명령의 계약) |
|---|---|
| `shell.run.start` | 실행 설정 대화상자를 연다. 사람이 그 창에서 시작을 누르기 전에는 아무것도 돌지 않고, 벤치 실행에는 같은 DUT·벤치의 현재 연결과 무장이 더 필요하다([hbs_view_run.md](hbs_view_run.md) 「설정과 시작」, [hbs_shell.md](hbs_shell.md) 55.3) |
| `hbstudio.run.bench_setup` | 대상을 벤치로 한 실행 설정 대화상자를 연다. 그 뒤는 위와 같다([hbstudio.md](hbstudio.md)의 메뉴 Run, [hbs_view_run.md](hbs_view_run.md)) |
| `shell.run.rerun` | 마지막 실행 다시. 대상이 벤치이면 언제나 벤치 다시 실행 확인(대상, DUT 프로필, 벤치와 그 무장 상태를 보이는 사람의 창. 처음 포커스와 Escape는 [취소], [시작]은 무장된 동안만 켜지고 키가 없다)을 열고, [시작] 전에는 엔진에 시작 요청이 가지 않는다(판정 J133, [hbs_view_run.md](hbs_view_run.md)의 「계약 변경 KEY-C」. 구현은 KEY-G1). 시뮬레이션의 다시 실행은 장비에 닿지 않고 곧바로 돈다. 기본 키 `ctrl-shift-f5`는 그대로다 |
| `hbstudio.bench.connect` | 사전 점검이 통과하면 벤치 연결 확인 창이 뜨고, 사람이 그 창의 [연결]을 누른 뒤에만 엔진에 연결을 요청한다. 처음 포커스와 Escape는 취소다([hbs_view_bench.md](hbs_view_bench.md) 38.1의 FX-WIZ 두 절과 벤치 쪽의 단추 셋, [hbs_control_mcp.md](hbs_control_mcp.md)의 연결 검토) |
| `hbstudio.bench.arm` | 무장 대화상자를 연다. 기본 단추는 취소이고, 긍정 동작만 무장을 Station에 보낸다([hbs_view_bench.md](hbs_view_bench.md) 38.2, UI-4, [hbs_station.md](hbs_station.md)의 AI 조작 절: 무장은 사람이 무장 대화상자에서 누른 뒤에만 간다) |
| `hbstudio.results.remove` | 삭제 확인(겹침 층)을 연다([hbstudio.md](hbstudio.md) 49.11.1) |
| `hbstudio.breakpoints.remove_all` | 셸의 물음(기본 답 `취소`)을 거친다([hbstudio.md](hbstudio.md) 49.11.3, `ux.md` 7.1의 「중단점 목록」) |

**키 없음**

| id | 근거 |
|---|---|
| `hbstudio.bench.keep` | 무장 유지: 무장의 유휴 기한을 새로 받는다. 무장 늘리기다(J126 1). AI도 하지 못하는 사람만의 동작이다(ADR 0045의 D-21) |
| `hbstudio.bench.permit` | 무인 실행 허가 발급: 허가 주기다(J126 1). 허가 대화상자의 [발급]도 키가 없다(ADR 0045의 결정 2: 허가 발급은 사람만) |
| `hbstudio.bench.safe` | 안전 상태로의 키는 잠긴 `ctrl-shift-f12` 하나다. 둘째 키를 더하지 않는다(J126 4). 메뉴와 팔레트의 줄은 잠긴 키를 보인다(보이는 키: `shell.safety.make_safe`): 같은 안전 요청이다([hbstudio.md](hbstudio.md) 「4단계 창 조립 계약」) |

**자유**

| 묶음 | id | 근거 |
|---|---|---|
| 보기와 이동 | `hbstudio.show.explorer`, `hbstudio.show.outline`, `hbstudio.show.command`, `hbstudio.show.bench`, `hbstudio.show.run`, `hbstudio.show.results`, `hbstudio.panel.monitor`, `hbstudio.panel.packs`, `hbstudio.panel.conversation`, `hbstudio.panel.review`, `hbstudio.area.left`, `hbstudio.area.right`, `hbstudio.area.bottom`, `hbstudio.area.auxiliary`, `hbstudio.area.center`, `hbstudio.editor.view_source`, `hbstudio.editor.view_steps`, `hbstudio.editor.view_diagram`, `hbstudio.view.csv`, `hbstudio.test.switch-format`, `hbstudio.show.palette`, `hbstudio.help.shortcuts`, `hbstudio.help.about`, `hbstudio.view.notices`, `hbstudio.help.manual`, `hbstudio.bench.page`, `shell.problems.show`, `shell.tab.next`, `shell.tab.previous`, `shell.settings.open`, `hbstudio.breakpoints.show`, `hbstudio.breakpoints.go_to` | 패널, 하위 보기, 영역, 탭, 창, 포커스만 바꾼다(`hbstudio.md` 49.11, 49.21, 49.31, 49.11.3, [hbs_shell.md](hbs_shell.md) 46.5, 55.3, 55.6). 패널 안의 상태를 바꾸는 조작은 그 패널의 단추와 확인을 따로 지난다. `hbstudio.view.notices`(`보기: 알림 목록`)는 알림 목록을 대화 상자 층에 띄우고 모든 알림을 본 것으로 할 뿐이다. `hbstudio.help.manual`(`도움말: 설명서`)은 앱 폴더의 설명서를 문서 탭으로 연다. 둘 다 꾸러미 UXR-FLOW가 더했고 기본 키가 없다([ux.md](../spec/ux.md) 1절, `hbstudio.md`의 「꾸러미 UXR-FLOW」) |
| 확대 | `shell.zoom.in`, `shell.zoom.out`, `shell.zoom.reset` | 설정 7·8을 함께 바꾼다(ADR 0054). 문맥은 `Shell`, `Settings` |
| 기록 걷기와 결과 | `hbstudio.results.continue`, `hbstudio.results.step_over`, `hbstudio.results.step_in`, `hbstudio.results.step_out`, `hbstudio.results.end`, `hbstudio.results.source_line`, `hbstudio.results.start`, `hbstudio.results.step_back`, `hbstudio.results.failures_only`, `hbstudio.results.previous_failure`, `hbstudio.results.next_failure` | 저장된 기록의 커서와 보기만 움직인다(`hbstudio.md` 49.11.1, 49.11.1.1, 계약 58) |
| 파일, 문서, 프로젝트 | `hbstudio.project.open_folder`, `hbstudio.project.rescan`, `shell.finder.file`, `hbstudio.file.new_document`, `hbstudio.settings.open_file`, `hbstudio.file.open`, `hbstudio.file.new_test`, `hbstudio.project.open_recent`, `hbstudio.project.new_project`, `hbstudio.test.import`, `hbstudio.test.export`, `hbstudio.results.export_junit`, `hbstudio.results.export_csv`, `hbstudio.results.export_lines`, `hbstudio.problems.check_project`, `shell.tab.save`, `shell.tab.close`, `hbstudio.window.close` | 문서와 프로젝트의 파일을 열고, 짓고, 쓰고, 검사한다. 새 경로는 사람의 경로 창이나 마법사에서 온다. 장비에 닿지 않는다(`hbstudio.md` 49.11, 49.11.2, 49.22.1, 49.31.2). 창 닫기는 벤치가 연결되어 있으면 "안전 상태로 만들고 닫기 / 취소"를 먼저 묻는다(안전 쪽, [hbs_shell.md](hbs_shell.md) 「4단계 안전 제어」). `shell.tab.save`는 조합 중에도 돈다(9.6절) |
| 시나리오 | `hbstudio.scenario.author` | 구조 편집 대화 상자를 연다. 바꾸는 것은 열린 테스트 문서의 원문뿐이고(되돌릴 수 있는 최소 원문 편집), 고른 명령은 글로 들어갈 뿐 돌지 않는다. 장비에 닿지 않는다(`functional-spec.md` FS-EDT-13, `ux.md` 5.1, [ADR 0037](../adr/0037-ui-language-and-typing-free-authoring.md)) |
| 대화 | `hbstudio.conversation.attach` | 첨부를 고르는 목록을 연다. 사람이 고른 파일의 가린 사본을 대화에 붙일 뿐이고 장비에 닿지 않는다([hbs_view_conversation.md](hbs_view_conversation.md)의 칩과 첨부 고르기, [hbs_control_mcp.md](hbs_control_mcp.md): 대화 자신의 명령이라 AI 조작의 표 밖이다) |
| 대화 | `hbstudio.conversation.close` | 대화 세션을 닫는다. 끝나지 않은 AI 조작 카드는 `거부됨(대화 닫힘)`으로 답하고 조작 통로를 닫는다: 남은 조작을 멈추는 쪽이고 새 조작을 시작하지 않는다([hbs_control_mcp.md](hbs_control_mcp.md)의 「대화의 끝」) |
| 중단점 | `hbstudio.breakpoints.remove` | 목록에서 고른 중단점 하나를 문서의 모음에서 뺀다. 실행 중이면 그 바뀜이 F9와 같은 길로 엔진에 가서 그 줄에서 멈추지 않게 될 뿐이고, 실행을 시작하거나 잇지 않는다(계속은 사람의 `shell.debug.continue`). 모두 지우기와 달리 하나만 지우고 물음이 없다([hbs_view_run.md](hbs_view_run.md)의 FX-BRK 절, [hbstudio.md](hbstudio.md) 49.11.3) |
| 편집기의 명령 | `hbstudio.editor.find`, `hbstudio.editor.replace`, `hbstudio.editor.format_document`, `hbstudio.editor.convert_line_again`, `hbstudio.editor.show_completions`, `hbstudio.editor.quick_fix`, `hbstudio.editor.next_diagnostic`, `hbstudio.editor.previous_diagnostic`, `hbstudio.editor.undo`, `hbstudio.editor.redo`, `hbstudio.editor.cut`, `hbstudio.editor.copy`, `hbstudio.editor.paste` | 활성 탭의 편집기에 그 동작을 시킨다(`hbstudio.md` 49.11, 49.21). `hbstudio.editor.convert_line_again`(꾸러미 CSVD-G)은 캐럿 줄의 변환 안 된 줄을 다시 변환하는 편집이고 장비에 닿지 않는다([hbstudio.md](hbstudio.md)의 「꾸러미 CSVD-G」). 보이는 키는 편집기 동작의 키다: 차례대로 `editor.find.open`, `editor.find.open_replace`, 없음, 없음, `editor.completions.show`, `editor.quick_fixes.show`, `editor.diagnostic.next`, `editor.diagnostic.previous`, `editor.undo`, `editor.redo`, `editor.cut`, `editor.copy`, `editor.paste` |
| 작업공간의 고름 | `hbstudio.workspace.pick_dut`, `hbstudio.workspace.pick_bench`, `hbstudio.workspace.pick_target` | 찾기 창에서 사람이 고른다. 실행 중에는 꺼지고, 연결된 벤치의 배선을 바꾸는 고름은 사람의 배선 변경 확인을 거친다. 연결하지 않는다(`hbstudio.md` 49.22, `ux.md` 2.1의 DUT·벤치·대상 고르기) |
| 실행 | `hbstudio.run.simulation_setup` | 대상을 시뮬레이션으로 한 실행 설정 대화상자를 연다. 시뮬레이션은 장비에 닿지 않는다([hbstudio.md](hbstudio.md)의 메뉴 Run) |
| 정지 | `shell.run.stop` | 안전 쪽이다: 정리를 거치고 두 번째 정지는 안전 순서로 간다(`ux.md` 7절, 설계 7장의 Stop). 실행을 시작하지 않는다 |
| 디버그 | `shell.debug.continue`, `shell.debug.over`, `shell.debug.in`, `shell.debug.out` | 사람이 시작한 실행이 멈춘 자리에서 그 실행을 잇거나 한 걸음 나아갈 뿐이다. 새 실행을 시작하지 않고, 무장을 만들거나 늘리지 않으며, 무장 유휴 기한에 닿지 않는다(판정 J133, 5.2절). 가드 토큰을 싣고 모든 호출이 가드를 지난다(`ux.md` 7.1, [hbs_view_run.md](hbs_view_run.md) 「5단계 · 디버그와 패널」) |
| 디버그 | `shell.debug.pause`, `shell.debug.breakpoint` | 일시 정지는 지금 실행을 멈추는 쪽이고 일시 정지 한계가 지난다(설계 7장). 중단점 켜고 끄기는 멈출 자리를 바꿀 뿐이고 실행을 시작하거나 잇지 않는다([hbs_view_run.md](hbs_view_run.md)의 FX-BRK 절의 「실행 중」) |
| 벤치(장비를 여는 확인이 없는 것) | `hbstudio.bench.setup`, `hbstudio.bench.discover`, `hbstudio.bench.preflight`, `hbstudio.bench.close`, `hbstudio.bench.read_ledger` | 마법사는 사람이 확인한 뒤 프로젝트 파일만 쓴다(38.2). 탐색은 장비를 열지 않는다(38.1의 FX-WIZ). 사전 점검의 신원은 사전 점검 단계의 것이고 장비에서 읽은 신원은 연결에서 온다(`ux.md` 2.1의 벤치 쪽). 연결 닫기는 채널을 안전 쪽에서 끝낸다(`hbs_wire.md`의 `bench.close`, 설계 7장의 종료 경로). 통전 기록부 다시 읽기는 이 PC의 기록부만 읽는다 |
| 키(KEY-G1·G2가 더함) | `hbstudio.keymap.open`(`키: 키 편집기 열기`), `hbstudio.keymap.open_file`(`키: 키 파일 열기`), `hbstudio.keymap.reload`(`키: 키 파일 다시 읽기`) | 설정 창의 키보드 범주를 열거나, 키 파일을 문서로 열거나, 다시 읽는다 |

- 위 표의 id는 105 + 3 + 2 = 110이다: 확인이 뒤따름 7, 키 없음 3, 자유 100(보기와 이동 32, 확대 3, 기록 걷기 11, 파일 18, 시나리오 1, 대화 2, 중단점 1, 편집기 13, 고름 3, 실행 1, 정지 1, 디버그 6, 벤치 5, 키 3). 12.5절의 스물셋을 더하면 133이다(확인이 뒤따름 12, 키 없음 3, 자유 118).
- 명령의 문맥은 `Shell`이다. 확대만 `Shell`, `Settings`다.

### 12.3 기본 표

지금의 키 그대로다(동작을 바꾸지 않는다) 그리고 12.4절의 chord 셋. "지금"은 그 묶음이 KEY-C에 사는 상수다. 정규형으로 적는다. 계약 변경 UXR-C2가 `f5`의 줄을 바꾸고 스물세 줄을 더했다(12.5절의 묶음 표가 그 줄들이고 이 표의 일부다).

| 키 | 동작 | 문맥 | 지금 |
|---|---|---|---|
| `ctrl-alt-right` | `shell.region.next` | `Shell` | `hbs_shell::KEYMAP` |
| `ctrl-alt-left` | `shell.region.previous` | `Shell` | `KEYMAP` |
| `ctrl-alt-m` | `shell.menu.toggle` | `Shell` | `KEYMAP` |
| `ctrl-shift-p` | `shell.palette.toggle` | `Shell` | `KEYMAP` |
| `f1` | `shell.palette.toggle` | `Shell` | `KEYMAP` |
| `ctrl-s` | `shell.tab.save` | `Shell` | `KEYMAP` |
| `ctrl-w` | `shell.tab.close` | `Shell` | `KEYMAP` |
| `ctrl-f4` | `shell.tab.close` | `Shell` | `KEYMAP` |
| `ctrl-pagedown` | `shell.tab.next` | `Shell` | `KEYMAP` |
| `ctrl-pageup` | `shell.tab.previous` | `Shell` | `KEYMAP` |
| `ctrl-p` | `shell.finder.file` | `Shell` | `KEYMAP` |
| `ctrl-,` | `shell.settings.open` | `Shell` | `KEYMAP` |
| `f4` | `shell.run.start` | `Shell` | `KEYMAP` |
| `shift-f5` | `shell.run.stop` | `Shell` | `KEYMAP` |
| `ctrl-shift-f5` | `shell.run.rerun` | `Shell` | `KEYMAP` |
| `ctrl-shift-m` | `shell.problems.show` | `Shell` | `KEYMAP` |
| `ctrl-shift-r` | `hbstudio.panel.review` | `Shell` | `KEYMAP`(`CommandKey::OpenReview`) |
| `ctrl-=` | `shell.zoom.in` | `Shell`, `Settings` | `ZOOM_KEYS` |
| `ctrl-shift-=` | `shell.zoom.in` | `Shell`, `Settings` | `ZOOM_KEYS` |
| `ctrl--` | `shell.zoom.out` | `Shell`, `Settings` | `ZOOM_KEYS` |
| `ctrl-0` | `shell.zoom.reset` | `Shell`, `Settings` | `ZOOM_KEYS` |
| `ctrl-alt-v` | `hbstudio.test.switch-format` | `Shell` | `TEST_FORMAT_KEY`(`CommandKey::SwitchTestFormat`) |
| `f5` | `hbstudio.debug.start_or_continue` | `Shell` | `DEBUG_COMMANDS` 첫 줄의 키(꾸러미 UXR-RUN). 그 전에는 `shell.debug.continue` |
| `f6` | `shell.debug.pause` | `Shell` | `DEBUG_COMMANDS` |
| `f9` | `shell.debug.breakpoint` | `Shell` | `DEBUG_COMMANDS` |
| `f10` | `shell.debug.over` | `Shell` | `DEBUG_COMMANDS` |
| `f11` | `shell.debug.in` | `Shell` | `DEBUG_COMMANDS` |
| `shift-f11` | `shell.debug.out` | `Shell` | `DEBUG_COMMANDS` |
| `ctrl-k ctrl-s` | `hbstudio.keymap.open` | `Shell` | 새 chord(12.4절) |
| `ctrl-k ctrl-o` | `hbstudio.project.open_folder` | `Shell` | 새 chord(12.4절) |
| `alt-y` | `review.accept_current` | `Review` | `hbs_view_review::install_keymap` |
| `ctrl-alt-z` | `review.reject_current` | `Review` | 같다 |
| `shift-alt-y` | `review.accept_all` | `Review` | 같다 |
| `shift-alt-z` | `review.reject_all` | `Review` | 같다 |
| `escape` | `review.cancel_confirmation` | `Review` | 같다. 고정 묶음 |
| `shift-alt-a` | `conversation.allow_once` | `Conversation` | `hbs_view_conversation::install_keymap` |
| `shift-alt-x` | `conversation.reject_once` | `Conversation` | 같다 |
| `ctrl-f` | `settings.search.focus` | `Settings` | `SETTINGS_SEARCH_KEYMAP` |
| `escape` | `settings.window.close` | `Settings` | 같다 |
| `ctrl-w` | `settings.window.close` | `Settings` | 같다 |
| 편집기 표 1의 56줄 | 12.1절의 id | `Editor` | `EDITOR_KEYMAP`([hbs_ui.md](hbs_ui.md) 46.6 표 1) |
| 찾기 막대 표 2의 12줄 | 12.1절의 id | `enter`(검색 칸)는 `FindQuery`, `enter`·`ctrl-enter`(바꾸기 칸)는 `FindReplacement`, 나머지 열은 `FindBar` | `FIND_BAR_KEYMAP`(46.6 표 2) |
| 완성의 7줄 | `editor.menu.*` | `EditorMenu` | `COMPLETION_KEYMAP`(28.6 표 1) |
| 언어 도움의 4줄 | `editor.completions.show`, `editor.quick_fixes.show`, `editor.diagnostic.next`, `editor.diagnostic.previous` | `Editor` | `LANGUAGE_KEYMAP`(28.6 표 2) |
| `shift-f10`, `menu` | `editor.context_menu.open` | `Editor` | `CONTEXT_MENU_KEYMAP`(28.18) |
| `ctrl-k ctrl-c` | `editor.toggle_comment` | `Editor` | 새 chord(12.4절) |
| 12.5절의 스물세 줄 | 12.5절의 id | `Shell` | `hbstudio`의 `WAVE2_DEFAULTS`(꾸러미 UXR-RUN) |

- 앱 묶음의 줄(편집기 밖)은 KEY-C 때 39줄이었다. 잠긴 `ctrl-shift-f12`를 빼고 chord 둘을 더하면 40줄이고, 확대의 넷이 두 문맥이라 묶음은 44개다. 편집기 쪽은 81줄에 chord 하나다. 계약 변경 UXR-C2의 스물세 줄을 더하면 앱 묶음은 63줄, 묶음 67개다. 편집기 쪽은 그대로다.
- 편집기 표의 줄과 동작 id의 짝은 12.1절의 "지금" 칸이다(`EDITOR_KEYMAP`의 `("left", A::Move(M::Left))`는 `left` → `editor.move.left`). 한 동작에 키가 여럿인 줄(`backspace`과 `shift-backspace` → `editor.delete.backward`)은 묶음 여럿이다.
- 예약 키(`RESERVED_KEYS`의 수식 없는 `f5 f6 f9 f10 f11`)는 디버그 동작의 기본 키로 남는다(`f5`는 계약 변경 UXR-C2부터 디버그 시작 또는 계속의 동작이다). 사용자는 그 묶음을 없애거나 다른 기능 키를 더할 수 있다(8절의 규칙 안).

### 12.4 기본 chord

참고서의 chord 가운데 hbstudio에 기능이 있는 것이다.

| chord | 동작 | 문맥 | 참고서의 줄 |
|---|---|---|---|
| `ctrl-k ctrl-s` | `hbstudio.keymap.open`(키 편집기 열기) | `Shell` | 3.2절의 Keymap Editor(`zed::OpenKeymap`, 키맵 687행), 27.3절 |
| `ctrl-k ctrl-o` | `hbstudio.project.open_folder`(프로젝트: 폴더 열기) | `Shell` | 9.9절과 17.4절의 `workspace::Open`(문맥 없음, 키맵 28행) |
| `ctrl-k ctrl-c` | `editor.toggle_comment`(주석 켜고 끄기의 둘째 키) | `Editor` | 8.12절의 `editor::ToggleComments`(`Editor`, 키맵 562~563행: `ctrl-/`와 `ctrl-k ctrl-c`) |

- 고르지 않은 chord와 까닭: `ctrl-k ctrl-t`(테마 고르기: 테마 선택이 없다), `ctrl-k ctrl-shift-t`(밝기 모드 전환: 그 명령이 없다. 설정 6은 설정 창에서 바꾼다), `ctrl-k ctrl-p`(닫은 고르기 다시 열기: 없다), `ctrl-k s`(모두 저장: 없다), `ctrl-k ctrl-shift-s`(정리하지 않고 저장: 저장이 정리하지 않으므로 `shell.tab.save`와 같고, chord 저장은 조합 중에 막힌다), `ctrl-k ctrl-w`·`ctrl-k w`·`ctrl-k u`·`ctrl-k e`·`ctrl-k t`(여러 탭 닫기: 없다), `ctrl-k ctrl-f`(선택 정리: hbstudio의 정리는 문서 전체라 뜻이 다르다), `ctrl-k ctrl-d`, `ctrl-k ctrl-/`, `ctrl-k ctrl-z`, `ctrl-k z`, `ctrl-k shift-enter`, pane의 `ctrl-k` 차례(여러 커서, 블록 주석, soft wrap, 탭 고정, pane 분할: 없다), `ctrl-k v`(옆에 미리보기: 하위 보기는 같은 탭이라 뜻이 다르다).
- 세 chord의 접두부 `ctrl-k`에는 묶음이 없다. 그래서 대기에 시한이 없다(9.4절).

### 12.5 물결 2의 동작과 묶음 (계약 변경 UXR-C2)

결정은 [ADR 0071](../adr/0071-ui-review-wave-2.md), 화면의 규칙은 [ux.md](../spec/ux.md) 1절, 2.1.1절, 4.7~4.9절, 7절, 7.1절이다. 근거의 "참고서"는 [zed-reference.md](../spec/zed-reference.md)이고 28절이 이 표의 Zed 쪽 줄을 모았다. 명령의 문맥은 모두 `Shell`이다.

**새 명령과 키 정책.** 12.2절의 표에 더해지는 줄이다. 표에 없는 명령을 등록하면 카탈로그가 거절하는 것은 그대로다.

| id | 제목 | 정책 | 근거(그 명령의 계약) |
|---|---|---|---|
| `hbstudio.debug.start` | `디버그: 디버그 시작` / `Debug: Start debugging` | 확인이 뒤따름 | 직행 시작. 대상이 벤치이면 언제나 그 선택을 채운 실행 설정 대화상자를 열고 사람의 [시작] 전에는 엔진에 시작 요청이 가지 않는다. 시뮬레이션은 장비에 닿지 않고 곧 돈다(`ux.md` 7절의 「직행 시작」, 5.2절). 보이는 키: `hbstudio.debug.start_or_continue` |
| `hbstudio.run.start_without_debugging` | `실행: 디버그 없이 실행` / `Run: Run without debugging` | 확인이 뒤따름 | 위와 같다(디버그 플래그 없이) |
| `hbstudio.run.test_at_cursor` | `실행: 커서의 테스트 실행` / `Run: Run test at cursor` | 확인이 뒤따름 | 위와 같다. 범위는 캐럿이 든 테스트 하나다(`ux.md` 4.8절의 「실행 표지」) |
| `hbstudio.debug.test_at_cursor` | `디버그: 커서의 테스트 디버그` / `Debug: Debug test at cursor` | 확인이 뒤따름 | 위와 같다 |
| `hbstudio.run.rerun_failed` | `실행: 실패한 것만 다시 실행` / `Run: Rerun failed tests` | 확인이 뒤따름 | 마지막 실행의 기록에서 다시 돌릴 것만 다시 돈다. 대상이 벤치이면 언제나 벤치 다시 실행 확인을 연다(`shell.run.rerun`과 같은 창과 같은 규칙, `ux.md` 7절) |
| `hbstudio.debug.plan_replay` | `디버그: 계획 재생` / `Debug: Plan replay` | 자유 | 장비 없이 계획을 걷는 재생을 연다. 엔진에 실행을 시작하지 않고 장비에 닿지 않는다(`ux.md` 7절, `hbs_debug.md`) |
| `hbstudio.area.maximize` | `보기: 영역 최대화 켜고 끄기` / `View: Toggle maximized area` | 자유 | 영역의 그림만 바꾼다(`ux.md` 1절) |
| `hbstudio.panel.move_left`, `hbstudio.panel.move_right`, `hbstudio.panel.move_bottom` | `보기: 패널을 왼쪽으로 옮기기` / `View: Move panel to the left`, `보기: 패널을 오른쪽으로 옮기기` / `View: Move panel to the right`, `보기: 패널을 아래로 옮기기` / `View: Move panel to the bottom` | 자유 | 포커스가 있는 패널의 자리만 바꾼다(`ux.md` 1절) |
| `hbstudio.show.search` | `찾기: 찾기 보기` / `Search: Show search` | 자유 | 「찾기」 패널을 보인다(`ux.md` 4.9절) |
| `hbstudio.editor.go_to_declaration` | `편집기: 선언으로 가기` / `Editor: Go to declaration` | 자유 | 캐럿과 탭만 옮긴다. 글을 바꾸지 않는다(`ux.md` 4.9절) |
| `hbstudio.editor.find_references` | `편집기: 쓰는 곳 찾기` / `Editor: Find references` | 자유 | 프로젝트의 파일을 읽어 목록을 낸다. 쓰지 않는다(같은 절) |
| `hbstudio.project.find` | `프로젝트: 프로젝트에서 찾기` / `Project: Find in project` | 자유 | 위와 같다 |
| `hbstudio.editor.go_to_line` | `편집기: 줄로 가기` / `Editor: Go to line` | 자유 | 캐럿만 옮긴다 |
| `hbstudio.project.go_to_test` | `프로젝트: 테스트로 가기` / `Project: Go to test` | 자유 | 고르기 목록을 열고 고른 테스트의 파일을 연다 |
| `hbstudio.view.back`, `hbstudio.view.forward` | `보기: 뒤로` / `View: Go back`, `보기: 앞으로` / `View: Go forward` | 자유 | 위치 이력의 자리로 간다 |
| `shell.tab.switcher`, `shell.tab.switcher_back` | `탭: 탭 전환기` / `Tab: Tab switcher`, `탭: 탭 전환기(거꾸로)` / `Tab: Tab switcher (backward)` | 자유 | 활성 탭만 바꾼다(`ux.md` 2.1.1절) |
| `hbstudio.tab.reopen_closed` | `탭: 닫은 탭 다시 열기` / `Tab: Reopen closed tab` | 자유 | 디스크의 파일을 다시 연다 |
| `shell.tab.close_others` | `탭: 다른 탭 닫기` / `Tab: Close other tabs` | 자유 | 탭을 닫는다. 저장 안 된 탭이 있으면 앱이 그리는 확인이 먼저 뜬다(`shell.tab.close`와 같은 쪽). 장비에 닿지 않는다 |
| `hbstudio.file.reload` | `파일: 디스크에서 다시 읽기` / `File: Reload from disk` | 자유 | 활성 문서에 디스크에서 바뀐 파일의 물음을 띄운다. 다시 읽기와 덮어쓰기는 그 물음의 답이다(`ux.md` 4.7절) |

- 새 명령은 스물셋이다: 확인이 뒤따름 5, 자유 18. 명령이 아닌 새 동작은 12.1절의 `hbstudio.debug.start_or_continue` 하나다.
- **등록**(구현 꾸러미가 적음). 묶음 A·B(UXR-RUN, UXR-TEST)의 여섯과 묶음 C(UXR-NAV)의 여덟 `hbstudio.show.search`, `hbstudio.editor.go_to_declaration`, `hbstudio.editor.find_references`, `hbstudio.project.find`, `hbstudio.editor.go_to_line`, `hbstudio.project.go_to_test`, `hbstudio.view.back`, `hbstudio.view.forward`는 등록되었다. 묶음 E(UXR-WORK)의 여섯 `hbstudio.area.maximize`, 패널을 옮기는 셋, `hbstudio.tab.reopen_closed`, `hbstudio.file.reload`는 등록되었다(앞의 넷은 셸이 하는 일을 조립이 등록한다, `hbs_shell.md`의 「꾸러미 UXR-WORK」). 마지막 셋 `shell.tab.switcher`, `shell.tab.switcher_back`, `shell.tab.close_others`는 꾸러미 UXR-FIN2가 등록했다: 스물셋 모두 등록되었다.
- id의 `shell.`과 `hbstudio.`은 이름일 뿐이고 정책을 정하지 않는다(5.2절). 어느 크레이트가 그 명령을 등록하는지는 구현 꾸러미가 정한다.
- 문맥 메뉴의 항목(탐색 행의 `실행`, `디버그`, `결과로 가기` 같은 것)은 명령이 아니다. 그 행에 붙은 동작이고 키 편집기에 줄이 없다. 여는 키 `shift-f10`과 `menu`는 트리·목록·표에서 부품의 키다(고정, 8.1절의 뜻. `Editor` 문맥의 `editor.context_menu.open`은 지금처럼 기본 표의 묶음이다).

**새 기본 묶음.** 12.3절의 표에 더해지는 줄이다. 줄마다 동작 id, 키, 문맥, 키 정책, 근거가 있다.

| 키 | 동작 id | 문맥 | 정책 | 근거 |
|---|---|---|---|---|
| `f5` | `hbstudio.debug.start_or_continue` | `Shell` | 확인이 뒤따름 | 소유자의 답(ADR 0070의 A.2), ADR 0071의 결정 1. 줄을 바꿨다: 앞의 동작은 `shell.debug.continue`다. Zed는 `Workspace`의 `f5`가 `debugger::Rerun`이고 `Workspace && debugger_stopped`에서 `debugger::Continue`다(참고서 2.11절, 28.4절). 우리가 정함 |
| `ctrl-f5` | `hbstudio.run.start_without_debugging` | `Shell` | 확인이 뒤따름 | 우리가 정함(ADR 0071의 결정 1, VS Code의 키). 고정 커밋의 Windows 키맵에 `ctrl-f5` 묶음이 없다(참고서 28.4절) |
| `ctrl-b` | `hbstudio.area.left` | `Shell` | 자유 | 참고서 28.3절의 `workspace::ToggleLeftDock`(`Workspace`, 키맵 673행) |
| `ctrl-j` | `hbstudio.area.bottom` | `Shell` | 자유 | 참고서 28.3절의 `workspace::ToggleBottomDock`(`Workspace`, 키맵 674행) |
| `ctrl-alt-b` | `hbstudio.area.right` | `Shell` | 자유 | 참고서 28.3절의 `workspace::ToggleRightDock`(`Workspace`, 키맵 672행) |
| `shift-escape` | `hbstudio.area.maximize` | `Shell` | 자유 | 참고서 9.9절과 28.3절의 `workspace::ToggleZoom`(문맥 없음, 키맵 26행) |
| `ctrl-shift-e` | `hbstudio.show.explorer` | `Shell` | 자유 | 참고서 28.3절의 `project_panel::ToggleFocus`(`Workspace`, 키맵 699행) |
| `ctrl-shift-b` | `hbstudio.show.outline` | `Shell` | 자유 | 참고서 28.3절의 `outline_panel::ToggleFocus`(`Workspace`, 키맵 700행) |
| `ctrl-shift-d` | `hbstudio.show.run` | `Shell` | 자유 | 참고서 20.6절과 28.3절의 `debug_panel::ToggleFocus`(`Workspace`, 키맵 702행) |
| `ctrl-shift-x` | `hbstudio.panel.packs` | `Shell` | 자유 | 참고서 28.3절의 `zed::Extensions`(`Workspace`, 키맵 717행). 팩 관리자의 본보기가 Extensions 쪽이다(`ux.md` 2.1절) |
| `ctrl-shift-/` | `hbstudio.panel.conversation` | `Shell` | 자유 | 참고서 28.3절의 `agent::ToggleFocus`(`Workspace`, 키맵 703행) |
| `f12` | `hbstudio.editor.go_to_declaration` | `Shell` | 자유 | 참고서 28.3절의 `editor::GoToDefinition`(`Editor`, 키맵 569행) |
| `shift-alt-f12` | `hbstudio.editor.find_references` | `Shell` | 자유 | 참고서 28.3절의 `editor::FindAllReferences`(`Editor`, 키맵 572행) |
| `ctrl-shift-f` | `hbstudio.project.find` | `Shell` | 자유 | 참고서 8.7절과 28.3절의 `pane::DeploySearch`(`Workspace`, 키맵 683행) |
| `ctrl-g` | `hbstudio.editor.go_to_line` | `Shell` | 자유 | 참고서 28.3절의 `go_to_line::Toggle`(`Editor && mode == full`, 키맵 630행) |
| `ctrl-t` | `hbstudio.project.go_to_test` | `Shell` | 자유 | 참고서 28.3절의 `project_symbols::Toggle`(`Workspace`, 키맵 691행) |
| `alt-left` | `hbstudio.view.back` | `Shell` | 자유 | 참고서 9.9절의 `pane::GoBack`(`Pane`, 키맵 518행) |
| `alt-right` | `hbstudio.view.forward` | `Shell` | 자유 | 참고서 9.9절의 `pane::GoForward`(`Pane`, 키맵 521행) |
| `ctrl-tab` | `shell.tab.switcher` | `Shell` | 자유 | 참고서 9.9절의 `tab_switcher::Toggle`(`Workspace`, 키맵 694행) |
| `ctrl-shift-tab` | `shell.tab.switcher_back` | `Shell` | 자유 | 참고서 9.9절의 `tab_switcher::Toggle`, 인자 `select_last: true`(`Workspace`, 키맵 693행). 인자 있는 동작이 없어 동작 id가 둘이다(ADR 0064) |
| `ctrl-shift-t` | `hbstudio.tab.reopen_closed` | `Shell` | 자유 | 참고서 9.9절의 `pane::ReopenClosedItem`(`Workspace`, 키맵 685행) |
| `ctrl-shift-alt-t` | `shell.tab.close_others` | `Shell` | 자유 | 참고서 9.9절의 `pane::CloseOtherItems`(`Pane`, 키맵 509행) |
| `alt-f8` | `hbstudio.results.next_failure` | `Shell` | 자유 | 우리가 정함(ADR 0071의 결정 4). 고정 커밋의 키맵에 그 묶음이 없다(참고서 28.4절). `f8`은 `Editor`의 `editor.diagnostic.next`다 |
| `shift-alt-f8` | `hbstudio.results.previous_failure` | `Shell` | 자유 | 위와 같다 |

- 스물네 줄이다: `f5`의 바뀐 줄 하나와 새 줄 스물셋. 스무 줄이 고정 커밋의 Windows 키맵의 줄이고 넷(`f5`, `ctrl-f5`, `alt-f8`, `shift-alt-f8`)은 우리가 정했다.
- **문맥이 Zed와 다른 줄.** Zed가 `Editor`, `Editor && mode == full`, `Pane`에 묶은 줄도 여기서는 `Shell`이다. 명령의 문맥은 `Shell`이고(12.2절) 술어 식이 없다(4절). 그래서 편집기 밖에 포커스가 있어도 돌고, 활성 탭이 원문 보기가 아니면 그 명령의 가용성이 `쓸 수 없음(이유)`로 답한다.
- **겹침.** 새 키 가운데 기본 표의 다른 묶음과 같은 문맥·같은 키인 것은 없다(5.3절의 `DuplicateDefault`). `Editor`, `EditorMenu`, `FindBar`, `Review`, `Conversation`, `Settings`의 기본 묶음과 같은 키도 없어서 아래 문맥에 가려지는(`shadowed`) 줄이 없다. 키 하나짜리 새 묶음 가운데 chord `ctrl-k …`의 접두부인 것도 없다.
- **잠긴 키.** 새 묶음 어느 것도 차례의 어느 자리에도 `ctrl-shift-f12`를 쓰지 않는다(5.3절의 `DefaultLockedKey`). `f12`와 `shift-alt-f12`는 수식키가 다른 다른 키다.
- **부품의 키와 시스템 키.** 8.1절의 10은 사용자 행의 규칙이고 기본 표는 지키지 않아도 된다. 새 묶음은 `SYSTEM_KEYS`의 키를 쓰지 않는다(`alt-tab`이 아니라 `ctrl-tab`, `alt-escape`가 아니라 `shift-escape`). `shift-escape`는 수식 없는 `escape`(부품과 확인 창의 키)와 다른 키이고, 겹침 층이 떠 있으면 명령의 키는 아무 일도 하지 않는다(5.1절).
- **조합 중.** 새 묶음은 조합 중에 돌지 않는다(`passes_composition`이 아니다, 9.6절).
- **기본 키를 비워 둔 새 명령.** `hbstudio.run.test_at_cursor`, `hbstudio.debug.test_at_cursor`, `hbstudio.run.rerun_failed`, `hbstudio.debug.plan_replay`, 패널을 옮기는 셋, `hbstudio.show.search`, `hbstudio.file.reload`. 참고서에서 그 동작의 Windows 키를 확인하지 못했거나 Zed에 그 동작이 없다(참고서 28.4절). 정책이 `키 없음`인 것이 아니다: 사람이 키 파일로 줄 수 있다. `hbstudio.debug.start`는 자기 묶음이 없고 `f5`의 동작의 키를 보인다.
- **보이는 키**(9.3절). `hbstudio.debug.start`와 `shell.debug.continue`는 자기 키가 없으면 `hbstudio.debug.start_or_continue`의 키를 보인다. 사람이 둘 가운데 하나에 자기 키를 주면 그 줄은 그 키를 보인다.
- **키 파일.** `shell.debug.continue`의 `f5`를 `unbind`하던 행은 `no-default`(`없앨 기본 키 없음`)가 된다. 옛 id의 행을 조용히 옮기지 않는다(5.1절). `f5`를 없애려면 `action = "hbstudio.debug.start_or_continue"`의 `unbind`다.
- **fixture.** `fixtures/s12/keymap/`의 작은 카탈로그는 제품의 표가 아니라서 바뀌지 않는다(13.1절).

### 12.6 물결 3 묶음 K의 명령 (꾸러미 UXR-W3K, 계약 변경 UXR-C4)

결정은 [ADR 0072](../adr/0072-ui-review-wave-3.md)의 결정 2, 화면의 규칙은 [ux.md](../spec/ux.md) 7.2절 「기록 걷기」다. 명령의 문맥은 `Shell`이다. 12.2절의 표에 더해지는 줄이고, 표에 없는 명령을 등록하면 카탈로그가 거절하는 것은 그대로다.

| id | 제목 | 정책 | 근거(그 명령의 계약) |
|---|---|---|---|
| `hbstudio.results.walk_from_here` | `결과: 여기서 기록 걷기` / `Results: Walk the record from here` | 자유 | 결과 보기의 고른 행의 줄에서 기록 걷기를 연다. 저장된 기록의 커서만 움직이고 엔진과 장비에 아무것도 보내지 않는다(`ux.md` 7.2절, `hbs_view_results.md`의 「꾸러미 UXR-W3K」). 12.2절의 「기록 걷기와 결과」 줄과 같은 근거다 |

- 새 명령은 하나다(자유). 12.2절과 12.5절을 더한 등록된 명령은 134개다(확인이 뒤따름 12, 키 없음 3, 자유 119).
- **기본 키 없음.** 참고서에 그 동작이 없다(Zed는 기록을 걷지 않는다). 정책이 `키 없음`인 것이 아니다: 사람이 키 파일로 줄 수 있다. 새 기본 묶음은 없다.
- **문맥 메뉴의 항목.** 기록 행의 문맥 메뉴의 `여기서 기록 걷기`는 명령이 아니라 그 행에 붙은 동작이다(12.5절의 마지막 줄과 같은 뜻). 키 편집기에 줄이 없고 팔레트의 명령이 같은 일을 한다.
- **원문 줄로 가기.** 「원문 줄로 가기」(`ux.md` 8.2절, 용어집 9장)는 변경 검토의 고른 조각의 이동이라 묶음 N의 것이다. 결과 보기의 원문 이동은 지금처럼 `hbstudio.results.source_line`(`결과: 기록 위치의 원본 줄`)과 행의 Enter다.
- **걷기를 닫는 키.** 새 명령이 아니다: 진행 중인 실행이 없을 때 `shell.run.stop`(`shift-f5`)이 열린 걷기를 닫는다(`ux.md` 7.2절, `hbstudio.md`의 「꾸러미 UXR-W3K」).

### 12.7 물결 3 묶음 M의 명령 (꾸러미 UXR-W3M, 계약 변경 UXR-C4)

결정은 [ADR 0072](../adr/0072-ui-review-wave-3.md)의 결정 2, 화면의 규칙은 [ux.md](../spec/ux.md) 7.1절의 「중단점 목록」과 7.2절 「중단점의 유지와 켜고 끄기」다. 명령의 문맥은 `Shell`이다. 12.2절의 표에 더해지는 줄이다.

| id | 제목 | 정책 | 근거(그 명령의 계약) |
|---|---|---|---|
| `hbstudio.breakpoints.toggle` | `중단점: 고른 중단점 켜고 끄기` / `Breakpoints: Enable or disable the chosen breakpoint` | 자유 | 목록의 고른 중단점을 그 자리에서 켜거나 끈다(목록의 `Space`와 [켜기] / [끄기]). 지우지 않고 장비에 닿지 않는다. 실행 중에는 F9와 같은 길로 엔진에 가고 받을 때까지 `중단점 확인 대기`다(`hbs_view_run.md`의 「꾸러미 UXR-W3M」). 12.2절의 `hbstudio.breakpoints.remove`(자유)와 같은 근거다 |

- 새 명령은 하나다(자유). 12.2절, 12.5절, 12.6절을 더한 등록된 명령은 135개다(확인이 뒤따름 12, 키 없음 3, 자유 120).
- **기본 키 없음.** 목록 안의 `Space`는 목록의 부품 키이고(참고서 §20.6의 `debugger::ToggleEnableBreakpoint`, 문맥 `BreakpointList`) 명령의 묶음이 아니다: 키 편집기에 줄이 없다. 명령에는 기본 키가 없고 사람이 키 파일로 줄 수 있다. 새 기본 묶음은 없다. `F9`(`shell.debug.breakpoint`)는 그대로 걸고 지운다: 꺼 둔 중단점의 줄에서는 지운다.
- **원문의 문맥 메뉴.** 중단점이 있는 줄의 문맥 메뉴의 `중단점 끄기` / `중단점 켜기`는 명령이 아니라 그 줄에 붙은 동작이다(12.6절의 문맥 메뉴 항목과 같은 뜻).
### 12.8 물결 3 묶음 N의 명령 (꾸러미 UXR-W3N, 계약 변경 UXR-C4)

결정은 [ADR 0072](../adr/0072-ui-review-wave-3.md)의 결정 3, 화면의 규칙은 [ux.md](../spec/ux.md) 8.2절 「검토와 대화의 흐름」이다. 명령의 문맥은 `Shell`이다. 12.2절의 표에 더해지는 줄이다.

| id | 제목 | 정책 | 근거(그 명령의 계약) |
|---|---|---|---|
| `hbstudio.review.go_to_source` | `검토: 원문 줄로 가기` / `Review: Go to source line` | 자유 | 변경 검토의 고른 조각이 바꾸는 첫 줄로 가는 뛰는 이동이다. 문서를 열고 캐럿을 옮길 뿐 제안에 답하지 않는다(`hbs_view_review.md`의 「원문 줄로 가기」). 12.2절의 `hbstudio.results.source_line`과 같은 근거다 |
| `hbstudio.conversation.go_to_waiting_card` | `대화: 기다리는 카드로 가기` / `Conversation: Go to the waiting card` | 자유 | 가장 오래 기다린 카드의 거부 쪽 단추에 포커스를 둔다. 답하지 않는다(`hbs_view_conversation.md`의 「기다리는 카드로 가기」). 패널 보기 명령과 같은 근거다 |
| `hbstudio.conversation.open_closed` | `대화: 닫은 대화 열기` / `Conversation: Open a closed conversation` | 자유 | 이번 앱 실행에서 닫은 대화를 고르기 목록으로 열고 읽기 전용으로 보인다. 통로를 열지 않고 아무것도 보내지 않는다(`hbs_view_conversation.md`의 「닫은 대화」) |

- 새 명령은 셋이다(자유). 12.2절, 12.5절, 12.6절, 12.7절을 더한 등록된 명령은 138개다(확인이 뒤따름 12, 키 없음 3, 자유 123).
- **기본 키 없음.** 참고서에 세 동작의 Windows 키가 없다(Zed의 검토에는 원문 줄로 가는 동작의 키가 없고, 기다리는 카드로 가는 동작과 닫은 대화가 없다). 정책이 `키 없음`인 것이 아니다: 사람이 키 파일로 줄 수 있다. 새 기본 묶음은 없다.
- **`review.reject_all`의 정책.** `확인이 뒤따름`이 되었다(12.1절의 줄). 기본 키 `shift-alt-z`와 문맥 `Review`는 그대로다(12.3절). 조각 하나의 `review.reject_current`는 묻지 않아 `자유` 그대로다.
- **패널의 항목.** 대화 패널 머리 더 보기의 `닫은 대화 열기`와 검토 조각 머리의 [원문 줄로 가기]는 명령이 아니라 그 패널의 단추다(12.6절의 문맥 메뉴 항목과 같은 뜻). 상태 표시줄의 신호 항목이 대화의 카드를 가리킬 때 그 누름은 `대화: 기다리는 카드로 가기`와 같은 길이다.
- **AI 조작.** 세 명령에는 AI 조작 도구가 없다(`hbs_control_mcp.md`의 「계약 변경 UXR-C4」: 화면만 바꾸는 명령).

### 12.9 물결 3 묶음 H의 명령 (꾸러미 UXR-W3H, 계약 변경 UXR-C4)

결정은 [ADR 0072](../adr/0072-ui-review-wave-3.md)의 결정 1, 화면의 규칙은 [ux.md](../spec/ux.md) 2.3절 「있는 벤치에 더하기」다. 명령의 문맥은 `Shell`이다. 12.2절의 표에 더해지는 줄이다.

| id | 제목 | 정책 | 근거(그 명령의 계약) |
|---|---|---|---|
| `hbstudio.bench.add_device` | `벤치: 장비 더하기…` / `Bench: Add device…` | 자유 | 고른 벤치와 DUT 프로필에 장비를 더하는 마법사를 연다. 마법사는 편집안을 지을 뿐이고 사람이 [저장]해야 파일이 바뀐다. 장비를 열거나 무장하지 않는다. 12.2절의 `hbstudio.bench.setup`(자유)과 같은 근거다 |

- 새 명령은 하나다(자유). 12.2절, 12.5절~12.8절을 더한 등록된 명령은 139개다(확인이 뒤따름 12, 키 없음 3, 자유 124).
- **기본 키 없음.** Zed에 그 동작이 없다. 정책이 `키 없음`인 것이 아니다: 사람이 키 파일로 줄 수 있다. 새 기본 묶음은 없다.
- **꺼지는 이유.** 벤치 파일과 DUT 프로필을 고르지 않았으면 `쓸 수 없음(벤치 파일과 DUT 프로필을 먼저 고르세요)`, 벤치가 연결되었거나 실행 중이면 `쓸 수 없음(벤치 연결 또는 실행 중)`이다. 고르지 않아 꺼진 때 키나 메뉴가 낸 알림에는 그 고르기 창을 여는 다음 동작이 붙는다(꾸러미 UXR-T2).
- **자리.** 메뉴 Bench의 `장비 더하기…`, 벤치 패널 머리의 더 보기, 팔레트, 벤치 쪽의 \[장비 더하기…](그 쪽의 파일이 고른 벤치일 때, 꾸러미 UXR-T2)다.
- **AI 조작.** 도구가 없다(벤치 설정 마법사의 사람 몫과 같다).

### 12.10 물결 3 묶음 O의 명령 (꾸러미 UXR-W3O, 계약 변경 UXR-C4)

결정은 [ADR 0072](../adr/0072-ui-review-wave-3.md)의 결정 4, 화면의 규칙은 [ux.md](../spec/ux.md) 2.4절이다. 명령의 문맥은 `Shell`이다. 12.2절의 표에 더해지는 줄이다.

| id | 제목 | 정책 | 근거(그 명령의 계약) |
|---|---|---|---|
| `hbstudio.packs.test` | `팩: 고른 팩의 적합성 시험` / `Packs: Conformance test of the chosen pack` | 자유 | 팩 관리자를 보이고 고른 팩의 [적합성 시험]을 누른 것과 같다. 팩의 독립 시뮬레이터에 대어 보고 실제 장비와 포트를 열지 않는다. 아무것도 허용하지 않는다(`hbs_view_packs.md`의 「[적합성 시험]」) |

- 새 명령은 하나다(자유). 등록된 명령은 141개다(확인이 뒤따름 12, 키 없음 3, 자유 126). 앞의 139개(12.9절)와 12.11절의 하나를 더한 수다.
- **기본 키 없음.** Zed에 그 동작이 없다. 정책이 `키 없음`인 것이 아니다: 사람이 키 파일로 줄 수 있다. 새 기본 묶음은 없다.
- **꺼지는 이유.** 목록에서 고른 팩도 대화상자에서 검사한 폴더도 없으면 `쓸 수 없음(고른 팩 없음)`, 그 밖에는 [적합성 시험]의 이유다. 대화상자의 칸에 친 검사하지 않은 폴더는 고른 팩이 아니다.
- **패널의 항목.** 상세의 [폴더 검사], [다시 허용…]과 더 보기·문맥 메뉴의 `적합성 시험`은 명령이 아니라 그 패널의 단추다(12.6절의 문맥 메뉴 항목과 같은 뜻). 허용하는 명령은 없다.
- **AI 조작.** 도구가 없다(`hbs_control_mcp.md`의 「계약 변경 UXR-C4」).

## 13. fixture (`fixtures/s12/keymap/`)

모두 손으로 썼고 UTF-8, LF, BOM 없음이다([fixtures/README.md](../../fixtures/README.md)의 규칙 5). CRLF와 겹친 키의 입력은 시험 코드가 만든다.

### 13.1 `catalog.lines`(`hbs-keymap-catalog 1`)

사례를 위한 작은 카탈로그다. 제품의 표가 아니다. 줄의 꼴: `action|<id>|<문맥, 쉼표>|<정책>|<passes 또는 ->|<shows_key_of 또는 ->`, `default|<키>|<동작>|<문맥>|<editable 또는 fixed>`, `locked|<키>|<동작>|<문맥>`. 동작 열셋, 기본 묶음 열다섯(고정 하나), 잠긴 묶음 둘. 5.3절의 규칙을 모두 지킨다.

### 13.2 `keymap.cases`(`hbs-keymap-cases 1`)와 키 파일 열여섯

| 파일 | 경우 |
|---|---|
| `empty.keymap.toml` | 0바이트. `version-missing` |
| `version-only.keymap.toml` | 행 없음. 유효 표는 기본 표 |
| `chord.keymap.toml` | chord 하나의 `bind` |
| `unbind.keymap.toml` | `unbind` 하나 |
| `user-overlap.keymap.toml` | 사용자끼리 겹침(`same-key`), 기본을 가림(`overridden`), 아래 문맥에 가려짐(`shadowed`) |
| `prefix.keymap.toml` | 접두부 충돌 둘(같은 문맥, 위 문맥) |
| `unknown-action.keymap.toml` | 모르는 동작의 `bind`와 `unbind` |
| `fields.keymap.toml` | 뿌리의 모르는 키, 행의 모르는 칸, 글이 아닌 `key`, `action` 없음, `key` 없음 |
| `bad-key.keymap.toml` | 키 글자의 오류 여덟 |
| `locked.keymap.toml` | 잠긴 키의 네 꼴과 대소문자·차례가 다른 꼴, 안전 상태로에 둘째 키(두 동작). 판정 J133의 4가 더한 꼴: 깊은 문맥(`Editor`, `Settings`)에서 그 키를 다른 동작에 주는 행, 그 키를 안전 동작 자신에 묶는 행(문맥 없이, `Settings`), 문맥을 적은 `unbind`, 그 키로 다른 동작을 `unbind`하는 행. 모든 행이 적용되지 않는다 |
| `policy.keymap.toml` | `no-key`, `first-key` 둘, `component-key` 둘(첫 자리, 둘째 자리), `system-key`, 모르는 문맥, 닿지 않는 문맥, 받는 행 셋(확인이 뒤따름의 동작, 문맥 없이 두 문맥, 기능 키에 `shift`), 고정 묶음의 `unbind`, 없앨 기본 없음 |
| `syntax.keymap.toml` | 닫히지 않은 글(`parse_toml`의 오류) |
| `version2.keymap.toml`, `version-text.keymap.toml` | 판 2, 글 `"1"` |
| `shape.keymap.toml` | `bind`가 표의 배열이 아님 |
| `mixed.keymap.toml` | 주석, 빈 줄, 줄 끝 주석, 섞인 머리, 문맥이 있는 행. `crlf` 줄이 CRLF판을 시험 코드로 짓게 한다 |

`keymap.cases`의 줄: `case|<파일>`, `file|<오류>|<원문 또는 ->`, `row|<bind|unbind>|<자리>|<머리의 줄>|<applied|no-effect|not-applied>|<이유 또는 ->`, `unknown|root|<키>|<원문>`, `unknown|<bind|unbind>|<자리>|<칸>|<원문>`, `removed|<키>|<동작>|<문맥>`, `added|<키>|<동작>|<문맥>|user`, `conflict|<종류>|<first의 키|동작|문맥>|<second의 키|동작|문맥>`, `crlf|<파일>|<사례>`, `literal|<이름>|<\n이 든 글>|<오류>`. 뜻은 그 파일의 머리 주석에 있다. `file|syntax`와 `literal`의 오류는 `hbs_files::parse_toml`의 것이고 `decode_keymap`에 닿지 않는다.

## 14. 시험

- **KEY-C**(`crates/hbs_keymap/tests/`): 낱말과 철자의 손 표(`words`), 진짜 생성자와 정규형, fixture가 읽히고 손 카탈로그가 5.3절을 지키고 모든 사례가 파일과 카탈로그에 맞는 꼴인지(`fixtures`). 손 기대의 `added` 줄은 잠긴 키를 어느 자리에도 쓰지 못하고, `locked.keymap.toml`의 사례는 모든 행을 거절하며 그 키를 쓰는 행은 종류·동작·문맥과 상관없이 `locked-key`다(`fixtures`의 `the_locked_file_applies_no_row`). 골격의 답을 보던 `skeleton`은 KEY-N1이 지웠다.
- **KEY-N1**(같은 시험 대상의 모듈): 키 글자(`grammar`), 카탈로그(`catalog`), 행의 판정(`rows`), 충돌·후보·대기·보이는 키·조합(`table`), `keymap.cases`의 모든 사례와 CRLF판과 2049행(`cases`, 파일의 트리는 `cases/trees.rs`가 `TreeBuilder`로 손으로 짓는다), 속성 시험(`grammar`의 왕복과 임의의 글, `properties`의 임의의 행 목록과 임의의 트리). 속성 시험의 입력은 시드를 정한 생성기(`support::Rng`)가 뽑는다: 이 크레이트의 dev 의존에 `proptest`가 없다. `file|syntax` 사례와 `literal` 줄은 `parse_toml`의 오류라서 이 크레이트에서 닿지 않고, 시험은 그 둘만 빠졌는지 본다. 바이트에서 `parse_toml`을 거쳐 `decode_keymap`까지 잇는 속성 시험(수용 기준 5의 「`hbs_files`의 해석과 이어서」)은 이 크레이트가 `hbs_files`에 닿지 못해 임의의 트리로 대신 본다. 그 시험과 `syntax` 사례, `literal` 줄은 두 크레이트를 다 아는 KEY-G1의 `hbs_workspace::Keymap` 시험에 둔다(판정 J140). 수정 회차 1(판정 J140)은 카탈로그의 `DuplicateContext`와 넓힌 `DefaultForNoKey`(`catalog`), 고정 묶음을 가리는 `bind`의 `fixed-key`(`rows`), 임의의 행 목록에서 사용자 묶음이 고정 묶음을 가리지 않음(`properties`)을 더했다.
- **KEY-N1의 수용 기준**(별도 검토: 입력 검증).
  1. 키 글자: `parse(canonical(s)) == s`인 왕복(속성 시험), 수식키의 차례와 대소문자가 다른 글이 같은 값, 3.3절의 오류가 저마다의 갈래.
  2. 풀기: `keymap.cases`의 모든 사례(파일의 트리는 손으로 짓거나 `hbs_files` 쪽 시험에서 `parse_toml`로 짓는다), CRLF판이 같은 결과, `too-many-rows`는 시험 코드로 지은 2049행.
  3. 유효 표: 사례마다의 `removed`, `added`, `conflict`. 잠긴 키에 닿는 꼴이 어느 문맥이든 모두 거절되고, **어떤 입력에서도** 결과에 잠긴 묶음이 맨 끝에 그대로 있고 다른 어느 묶음도 그 키를 어느 자리에도 쓰지 않는다(속성 시험: 임의의 행 목록. 행의 문맥과 종류도 임의다).
  4. 8.1절의 차례와 이유가 저마다 나온다.
  5. 어떤 바이트에서도 panic이 없다(속성 시험, `hbs_files`의 해석과 이어서).
  6. 5.3절의 카탈로그 오류가 저마다 나온다.
- **KEY-G1**의 시험은 [hbstudio.md](hbstudio.md)와 [hbs_shell.md](hbs_shell.md)의 KEY-C 절에, **KEY-G2**의 시험(녹화 중의 안전 키 포함)은 [hbs_view_settings.md](hbs_view_settings.md)와 [hbstudio.md](hbstudio.md)의 KEY-C 절에 있다. 잠긴 키의 다섯 경우(chord 대기, 조합, 녹화, 모달, 설정 창)는 저마다 그것이 깨지면 실패하는 자동 시험이 있다(ACC-7.20).

## 15. 보장과 가정하면 안 되는 것

**보장.**

- 순수하다: IO, 시계, 스레드, gpui가 없다.
- 유효 표는 결정적이다: 같은 카탈로그와 같은 행이면 같은 표, 같은 차례, 같은 충돌이다.
- 잠긴 묶음은 언제나 맨 끝에 있고, 다른 묶음은 그 키를 어느 자리에도 쓰지 않는다.
- 행 하나의 오류가 다른 행의 적용을 막지 않는다. 파일 오류는 사용자 층 전체를 막고 그 사실이 보인다.
- 모르는 것은 값이다: 모르는 칸, 모르는 뿌리 키, 모르는 동작은 원문과 함께 남는다.

**가정하면 안 되는 것.**

- 키 파일의 행이 쓰인 그대로 적용된다(판정이 있다).
- 기본 표가 사용자 파일의 대체 경로다(언제나 깔린 제품의 선언이다).
- 화면의 키 글자가 묶음과 따로 있다(유효 표에서 읽는다).
- 키가 명령의 가용성 검사나 확인 창을 건넌다.
- 정규형의 글자가 gpui의 `unparse` 글자와 같다(수식키의 차례가 다르다).

## 16. 확인할 것 (G 차선)

| # | 물음 | 꾸러미 |
|---|---|---|
| 1 | 묶음을 통째로 바꿀 때(`clear_key_bindings` 뒤 다시 등록) 창에 남은 대기 키가 어떻게 되는가. `clear_pending_keystrokes`는 `pub(crate)`다 | KEY-G1 |
| 2 | `ctrl-k` 대기 중에 `ctrl-shift-f12`를 누르면 대기가 풀리고 안전 동작이 정확히 한 번 도는가(6절). 접두부에 묶음이 있으면 그 묶음이 먼저 한 번, 그 뒤 안전 동작이 한 번 도는가. 조합 중, 모달 중, 설정 창에서도 | KEY-G1 |
| 3 | 찾기 막대의 묶음이 칸의 글 칸 보호(`HbsTextInput`의 `NoAction`)보다 먼저 도는 길(같은 깊이의 등록 차례, 또는 칸 요소의 문맥) | KEY-G3. 둘 다다: 칸의 요소가 `HbsTextInput`과 함께 `HbsFindBar`와 제 이름을 갖고, 키트가 글 칸의 편집 키 보호를 앱 묶음보다 **앞에** 등록한다(조합 보호는 뒤). 같은 깊이에서 찾기 막대의 묶음이 이긴다([hbs_ui.md](hbs_ui.md)의 KEY-C 절 1·3). 시험은 키트의 `tests/editor/keys.rs`(표 2의 줄마다)와 `tests/editor/rebind.rs` |
| 4 | 녹화 칸이 앱의 묶음을 막는 길(`App::intercept_keystrokes`)이 잠긴 키를 지나게 하고, 그 키가 설정 창의 대화 상자 층에서 포커스 경로의 `HbsSettings`로 잠긴 묶음에 닿는가(6절) | KEY-G2(별도 검토: 안전 렌즈). 닿는다: 가로채기가 그 키만 멈추지 않고, 녹화 창이 뿌리(`HbsSettings`) 안의 층이다. 시험은 조립의 `key_g2::the_locked_key_runs_once_while_a_key_is_recorded`(`hbs_view_settings.md`의 「꾸러미 KEY-G2」 7) |
| 5 | 실제 키보드에서 녹화 창이 시스템 키(`alt-f4`, `alt-space`, Windows 키)를 받는 모양. 창 없는 시험으로 알 수 없다: 소유자 확인 필요 | KEY-G2 |

### 12.11 물결 3 묶음 I의 명령 (꾸러미 UXR-W3I, 계약 변경 UXR-C4)

결정은 [ADR 0072](../adr/0072-ui-review-wave-3.md)의 결정 1, 화면의 규칙은 [ux.md](../spec/ux.md) 2.3절 「무인 실행 허가의 목록」이다. 명령의 문맥은 `Shell`이다. 12.2절의 표에 더해지는 줄이다.

| id | 제목 | 정책 | 근거(그 명령의 계약) |
|---|---|---|---|
| `hbstudio.bench.permits` | `벤치: 무인 실행 허가 목록` / `Bench: Unattended permits` | 자유 | 이 PC의 무인 실행 허가를 엔진이 읽어 대화 상자에 보인다. 목록을 여는 것은 허가를 주거나 거두지 않고 무장과 실행을 바꾸지 않는다(`hbs_view_bench.md`의 「꾸러미 UXR-W3I」) |

- 새 명령은 하나다(자유). 등록된 명령의 140번째이고 전체는 12.10절의 141개다.
- **기본 키 없음.** Zed에 그 동작이 없다. 정책이 `키 없음`인 것이 아니다: 사람이 키 파일로 줄 수 있다. 새 기본 묶음은 없다.
- **거두기는 명령이 아니다.** 목록의 행 단추 [거두기]이고 셸의 물음을 거친다. 그래서 키 편집기에 줄이 없고 키를 줄 길이 없다(조립의 시험 `no_command_and_so_no_key_revokes_a_permit`, 이름과 상관없이는 `uxr_t2::revoke`). 허가 주기(`벤치: 무인 실행 허가`)의 정책 `키 없음`은 그대로다.
- **자리.** 메뉴 Bench, 벤치 패널 머리의 더 보기, 팔레트다.
- **AI 조작.** 목록에도 거두기에도 도구가 없다(`hbs_control_mcp.md`의 「계약 변경 UXR-C4」).
