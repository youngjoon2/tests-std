# 벤치 패널과 벤치 쪽

## 38.1 관찰과 표시

`BenchPanel`은 작업공간의 `Station` 하나를 구독한다. 접속점 아래에 장비, 장비 아래에 채널을 둔다. 접속점, 장비, 채널의 이름과 배선은 호스트가 보낸 값이다. 역할이 없는 채널도 행을 갖는다. 장비를 대응시킬 수 없는 채널은 장비·끝점 이름을 포함해 독립 행으로 남는다. 장비의 연결 상태와 신원, 채널의 끝 상태는 [고정 어휘](../spec/ux.md)의 해당 축으로 표시한다. 이전 관찰에서 온 값이면 패널에 `낡음`이 붙는다.

행 준비는 백그라운드에서 하고 가장 최근에 요청한 투영만 게시한다. 행의 식별자는 관찰 순서와 독립적이다. 선택과 펼침·접힘은 키트의 트리 계약 46.18을 사용한다. 시험의 `frame()`은 마지막으로 그린 행 범위다.

### FX-WIZ · 패널의 [탐색]과 꺼진 단추의 이유 (판정 96, FR-UXB-20)

- **[탐색]은 탐색만 한다.** 조립이 레지스트리의 벤치 드라이버마다 그 선언된 전송마다 한 줄인 찾기 창(`{드라이버} · {전송}`, 세부는 드라이버·팩·팩 상태)을 띄우고, 고른 줄로 station의 `BenchRequest::Discover`를 보낸다. 엔진 세션이 없으면 마법사처럼 세션을 열고 준비되면 보낸다. 허용되지 않은 팩의 드라이버는 상태와 함께 보이고 고르면 `탐색 · 쓸 수 없음(<팩 상태>)`이다. 장비를 열지 않는다. [벤치 설정]만 마법사를 연다.
- **탐색의 행.** 트리에 마지막 탐색이 행으로 보인다: `탐색 · {드라이버} · {전송}`(세부는 상태: `찾는 중`, `탐색된 주소 {n}개`, `탐색된 주소 없음`과 탐색 문제, 답이 없으면 그 결함의 `쓸 수 없음(<결함>)`, 결함도 남지 않았으면 `알 수 없음`), 그 아래 주소마다 한 행(세부는 탐색 단서, 운영체제가 주지 않은 값은 `알 수 없음`). 질의와 답은 station의 `BenchSnapshot::discovery`와 `candidates`(계약 37의 FX-WIZ 절)다.
- **꺼진 단추의 이유.** 꺼진 단추(안전 상태로 밖)는 `BenchAction::unavailable`의 이유를 `쓸 수 없음(이유)`로 툴팁과 선택자 `<id>-unavailable:<글>`에 단다. 팔레트가 같은 상태에 주는 이유와 같은 글이다(벤치 쪽도 같은 함수를 쓴다).
  - **FX-WIZ2 · 한 함수(판정 96의 FX-WIZ 요청 3).** 이유를 짓는 함수는 `BenchAction::unavailable` 하나다. 패널의 단추(`안전 상태로`의 라벨 `안전 상태로 · 쓸 수 없음(이유)` 포함), 벤치 쪽의 단추, 팔레트의 벤치 행(`hbstudio`의 가용성)이 모두 그것을 부른다. 조립에 따로 짓던 `bench_reason`은 없다. 시험: `hbstudio`의 `fx_wiz::reasons::the_palette_the_panel_and_the_page_give_the_bench_panels_one_reason`(연결 안 됨, 응답 대기, 상태 모름, 연결됨, 안전 요청 중, 읽지 못한 기록부의 여섯 상태에서 셋의 글이 이 함수의 글과 같고, 함수의 일곱 이유를 모두 만난다). 뒤에 바뀜: AI 조작의 가용성을 위해 `hbstudio`의 `src/assembly_operate.rs`에 같은 이름의 비공개 메서드 `Assembly::bench_reason`이 다시 생겼다. 그것은 `BenchAction::unavailable`의 답을 조작의 두 언어 글(`Words`)로 감쌀 뿐이라 이유를 짓는 함수는 여전히 `BenchAction::unavailable` 하나다(main `15fa57c`).
  - **FX-SAFE3 · 이유의 꼴(수정 회차 1의 F1).** `BenchAction::unavailable`은 `Option<ActionReason>`(`english`, `korean`의 `SharedString`, `text(UiLanguage) -> &str`)을 낸다(전에는 `UiPhrase`). 다른 동작의 이유는 전과 같은 고정 글이고(`From<UiPhrase>`), `안전 상태로`의 이유는 실행 때 짓는 Station의 한 판단(`make_safe_unavailable`)이라 저장소의 글을 담을 수 있다. 팔레트의 행은 그 두 언어로 `hbs_shell::OneLine::bilingual_shared`를 짓는다(`hbs_shell.md`).
- 시험: `tests/panel`의 `the_panel_shows_a_discovery_under_its_query_and_says_why_a_button_is_off`, `hbstudio`의 `fx_wiz::the_panels_discover_finds_addresses_and_only_setup_opens_the_wizard`.

### FX-WIZ · 고른 뒤 이어 가기 (판정 96, FR-UXB-20)

DUT나 벤치를 고르지 않고 [사전 점검 시작]이나 [연결](모니터의 직접 선택의 [연결] 포함)을 누르면 조립이 빠진 것의 찾기 창을 띄우고 누른 일을 기다리게 둔다. 그 창에서 고른 것이 적용되면 누른 일이 이어 간다: 누를 때와 같은 확인(`BenchAction::enabled`), 같은 사전 점검, [연결]이면 같은 연결 확인 창. 둘 다 빠졌으면 DUT 다음에 벤치를 묻는다. 창을 닫거나, 다른 창이 답하거나, 고른 것이 적용되지 않으면(배선 변경을 받아들이지 않음 등) 아무것도 하지 않는다. 창이 뜨지 않으면 기다리는 일도 남지 않는다. 시험: `hbstudio`의 `fx_wiz::a_press_without_a_dut_or_bench_goes_on_after_the_choice_with_its_confirmation`.

## 38.2 설정과 무장

벤치 설정과 무장은 서로 다른 사용자 동작이다. 설정은 선택한 DUT, 벤치, 모든 역할의 배선으로 두 TOML 문서의 편집안을 만든다. 확인한 뒤 문서 서비스의 명시적 저장을 쓴다. 설정 스키마에 선언된 컨트롤만 만들고, 모르는 키와 값은 원문을 보존한다.

무장 내용은 [설계 7장](../design/07-engine.md)과 [UX](../spec/ux.md) 2.2절의 행을 따르며 취소가 기본이다. 보호 요청 및 되읽기, 안전 기한, 능력별 검증 수준과 근거, 이미지·Job·팩 상태의 원천을 독립적으로 보인다. 되읽기가 없는 장비와 확인되지 않은 안전 동작의 승인은 각 장비에 명시한다. 긍정 동작은 동일 세션과 안전 지문의 승인을 Station으로 보낸다. 요청의 접수, 무장 관찰, 채널별 안전 확인은 각각 별도 상태다. 현재 상태가 확정되지 않으면 전원을 넣는 컨트롤을 사용할 수 없다.

**FX-UI2d · 근거 행의 복사(FR-UXB-13).** 무장 대화상자의 근거 트리는 키트의 트리라 Ctrl+C가 고른 행의 글(`<글> · <세부>`: 근거의 종류와 이름, 출처, 요청값과 관찰)을 복사한다. 시험: `tests/approval`의 `ctrl_c_copies_the_chosen_evidence_row`.

### FX-WIZ · 설정 마법사의 단계 (판정 96, FR-UXB-21)

`BenchSetupWizard`는 설계 10장의 차례대로 한 단계씩 보인다: 장비 타입 → 드라이버 → 탐색한 주소 → 기대 신원 → 역할과 한계(`SetupStep`). 맨 위의 단계 줄(`{n} {단계}`)은 앞 단계로만 가고, 뒤 단계는 `쓸 수 없음(앞 단계를 먼저 마쳐야 함)`이다. 앞으로는 [다음]만 간다.

- **고르는 칸.** 타입, 드라이버, 전송, 주소, 기대 신원 값, 그룹, 한계 종류는 키트의 콤보박스다(`SetupField::picks`). 목록은 앞 단계가 고른 선언에서 짓는다: 레지스트리의 타입, 그 타입을 구현하는 벤치 드라이버(허용되지 않은 팩은 팩 상태를 이유로 꺼짐), 드라이버의 전송과 그룹, 타입의 한계 종류, 고른 드라이버와 친 전송의 탐색 답의 주소(세부는 탐색 단서), 고른 주소의 탐색 단서 값(세부 `탐색 단서 · <항목>`). 이름에서 뜻을 짓지 않는다. 칸의 글로 찾고(ASCII 대소문자 무시, 찾은 부분 표시), Down·Enter로 고른다. 그룹은 쉼표 뒤 마지막 이름을 찾고 바꾼다. 목록은 칸의 글이나 고른 값이 바뀔 때 짓고 render에서 짓지 않는다.
- **그 단계에서 거부.** [다음]이 그 단계의 칸을 앞 단계의 선택에 대어 본다. 목록에 없는 값은 `{칸} · 쓸 수 없음({이유})`로 거부되고 단계에 남는다(레지스트리가 선언한 타입이 아님, 이 타입을 구현한다고 선언한 드라이버가 아님, 팩 상태, 드라이버에 선언되지 않은 전송, 이 드라이버와 전송으로 탐색한 주소가 아님). 전송 `tcp`의 주소는 전처럼 직접 적는다(표준 드라이버는 TCP를 열거하지 않는다, `hbs_driver_std`). 탐색 목록에 없어도 받고, 그 단계에서 쓰기 함수 `BenchSetup::compose`가 그 장비 하나와 자리표시 역할로 꼴을 본다(남기지 않는다). [역할 적용]은 그룹(드라이버가 선언하지 않은 그룹 {g})과 한계 종류(타입이 선언하지 않은 한계 종류 {k})를 먼저 대어 본다.
- **뒤로 가도 값이 남는다.** 칸마다 입력 하나를 마법사가 쥐고 있어서 앞 단계로 가도 친 글이 그대로다. 앞 단계의 선택은 다시 [다음]을 지날 때 새로 대어 본다. 레지스트리가 바뀌면 처음 단계로 돌아가고 글은 남는다.
- **목록이 없던 칸.** FX-WIZ 판에서 끝점·채널, 기대 신원 항목, 안전 위치는 글로 쳤다. FX-WIZ2가 셋을 고르는 칸으로 바꿨다(아래 절).
- **쓰는 바이트.** 두 파일은 `BenchSetup::compose`의 바이트 그대로다. 손 기준: `fixtures/s9/bench_wizard/board.dut.toml`, `desk.bench.toml`. 뒤에 바뀜(꾸러미 UXR-W3H): 걸음의 차례, 두 층으로 쓰기, 쓸 파일과 손 기준 `fixtures/s16/bench_wizard/`는 끝의 「꾸러미 UXR-W3H」다.
- Escape는 목록이 닫힌 칸에서도 마법사를 닫는다(목록이 열렸으면 목록만 닫는다).
- 시험: `tests/setup`의 `wizard_saves_only_declared_limits_and_stable_wiring_after_read_only_discovery`, `a_step_is_picked_with_the_keyboard_and_only_its_fields_are_drawn`.

#### FX-WIZ2 · 기대 신원 항목, 끝점·채널, 안전 위치의 고르는 칸 (판정 96의 FX-WIZ 요청 1·2)

세 칸도 키트의 콤보박스다(`SetupField::picks`). 목록은 선언에서만 짓고 이름에서 뜻을 짓지 않는다. 쓰는 바이트(`BenchSetup::compose`)는 그대로다.

- **기대 신원 항목.** 고른 드라이버의 기술 파일이 `identify`의 답에서 캡처하는 필드 이름이다(`RegistryReady::bench_driver_identity`, 답의 차례, 한 번씩). 세부는 `신원 항목 · {드라이버}`. 항목을 적었는데 목록에 없으면 기대 신원 단계의 [다음]이 `기대 신원 항목 · 쓸 수 없음(드라이버가 선언하지 않은 신원 항목 {k})`로 거부한다. `identify = "none"`인 드라이버는 목록이 비고, 항목을 적으면 `기대 신원 항목 · 쓸 수 없음(드라이버가 신원 질의를 선언하지 않음)`이다. 기대 신원 값의 칸은 전처럼 탐색 단서 값을 내놓고 사람이 친 값을 받는다.
- **끝점·채널.** 고른 드라이버의 기술 파일이 선언한 채널(`channels = { first, count }`, `RegistryReady::bench_driver_channels`)의 이름, 곧 `first`부터 `first + count - 1`까지의 십진수다(설계 14의 `relay1.3`). 세부는 `채널 · {드라이버}`. 끝점은 레지스트리가 선언하는 값이 없어 목록에 없다. [역할 적용]이 목록 밖의 글(채널을 선언하지 않은 드라이버면 비지 않은 모든 글)을 `끝점·채널 · 선택 · 쓸 수 없음(드라이버가 선언하지 않은 끝점·채널 {r})`로 거부한다. 비면 장비 이름만으로 배선한다(전과 같다).
- **안전 위치.** 고른 타입이 역할에게 고르게 한 위치(`hbs_catalog::SafeDecl::ByRole`, 파일 차례)다. 기본 위치의 세부는 `기본`이다. 고정된 안전 상태 하나(`Fixed`)나 없음(`None`)인 타입은 목록이 빈다. [역할 적용]이 목록 밖의 낱말을 `안전 위치 · 선택 · 쓸 수 없음(타입이 선언하지 않은 안전 위치 {s})`로 거부한다.
- **거부의 차례.** [역할 적용]은 칸의 차례대로 대어 본다: 역할 이름, 끝점·채널, 그룹, 안전 위치, 한계 종류.
- 의존: 이 크레이트가 `hbs_catalog`에 의존한다(뷰 → 순수, `layers.json`).
- 시험: `tests/setup`의 `wizard_saves_only_declared_limits_and_stable_wiring_after_read_only_discovery`(데모 드라이버의 `serial`과 거부, 빈 채널·안전 위치 목록과 거부의 차례), `declared_channels_and_safe_positions_are_picked_and_an_identity_without_a_query_is_refused`(`acme.relay8`의 채널 1~8과 `relay@1`의 `open`·`closed`, `identify = "none"`의 거부, 쓴 배선 `relay1.3`과 `safe = "open"`), `the_safe_positions_are_offered_with_the_default_marked`.

#### ONB-2 · 디버거 팩이 없을 때의 안내 (IMP-003)

드라이버 단계는 고른 타입이 제품의 디버거 팩 템플릿이 구현하는 타입이고 그 타입의 드라이버가 없으면 그 사실과 설치 길을 보인다.

- **조건.** 고른 타입이 `DEBUGGER_TYPE`(`debugger@1`, `src/setup.rs`의 상수)이다. 이 상수는 선언이다: 제품의 두 디버거 드라이버(`hbs-driver-gdb`, `hbs-driver-t32`)가 시작할 때 받는 타입이고, 두 템플릿의 `implements`다. 이름이 비슷한 다른 타입에는 쓰지 않는다. 그리고 레지스트리의 선택된 팩 어느 것도(`Registry::packs`의 `selected`) 그 타입을 구현하는 드라이버를 선언하지 않는다. 기술 파일 드라이버와 실행 드라이버를 모두 센다(`PackEntry::drivers`). 마법사의 드라이버 목록(`RegistryReady::bench_drivers`)은 기술 파일 드라이버만 담으므로 그 목록으로는 정하지 않는다. 그 타입의 드라이버를 선언한 팩이 있으면(이 PC에서 허용하지 않았어도) 안내는 없다.
- **보이는 것.** 칸 아래에 키트의 상태 부품으로 `Warning` 아이콘과 고정 낱말 `디버거 팩 없음` / `No debugger pack`(`StatusWord::NoDebuggerPack`, `ux.md` 3), 그 아래에 보조 크기의 흐린 글로 설치 길: `설치: 앱 폴더의 템플릿 하나를 프로젝트의 .hbstudio\packs\ 아래 팩 id의 폴더로 복사하고({템플릿}), target.toml에 타깃을 적고 팩 관리자에서 허용하세요. 그 드라이버의 장비는 이 마법사가 고르지 않으니 벤치 파일에 적으세요(설명서 「디버거 팩」)` / `To install: copy a template of the app folder to the folder of its pack id below the project's .hbstudio\packs\ ({templates}), declare the target in target.toml and allow the pack in the pack manager; then write the device of its driver in the bench file, which this wizard does not offer (manual, "Debugger packs")`. `{템플릿}`은 `DEBUGGER_TEMPLATES`(폴더, 팩 id, 상대의 두 언어 이름)에서 `templates\<폴더>\ → <팩 id>\ · <상대>`를 쉼표로 이은 것이다(`rsp_debugger` · `example.rsp_debugger` · GDB 원격 서버, `t32_debugger` · `example.t32_debugger` · TRACE32).
- **[다음].** 안내가 있는 동안 드라이버 단계의 [다음]은 칸의 글과 상관없이 `드라이버 · 쓸 수 없음(디버거 팩 없음)`으로 거부하고 그 단계에 남는다.
- **만드는 때.** 안내는 단계의 목록을 지을 때(`offer_all`: 단계를 보일 때, 레지스트리가 바뀔 때, 화면 언어가 바뀔 때) 짓고 render는 그린다. 그려진 자리의 디버그 선택자는 `bench-setup-debugger-pack`이다.
- 시험: `tests/setup`의 `the_driver_step_says_no_debugger_pack_and_how_to_install_one`(frozen std의 `debugger@1`: 빈 목록, 두 언어의 낱말과 설치 길, 그려짐, 빈 글과 친 이름의 거부, `relay@1`에는 없음, 언어를 바꾸면 곧바로 따름), `a_copied_debugger_template_ends_the_missing_pack_guidance`(템플릿을 프로젝트 팩 자리에 복사하면 허용 전에도 안내가 없고, 목록은 비고 [다음]은 `드라이버 선택 필요`), `the_guidance_names_the_shipped_debugger_templates`(표의 폴더와 id와 타입이 `templates/`의 두 매니페스트와 같다).

## 38.3 벤치 문서

벤치 쪽은 선택한 문서와 레지스트리 판에 맞춰 현재 장비의 설정 스키마를 읽는다. 장비와 키마다 선언된 타입·범위·기본값, 실제 문서 값과 원문을 구별한다. 같은 이름의 드라이버가 여럿이거나 스키마가 없으면 그 사실을 표시한다. 선언 없는 키에는 원문과 파일 열기를 제공한다.

편집은 그 판의 값 하나를 바꾸는 패치다. 잘못된 타입·단위·범위는 거부하고 입력과 이유를 남긴다. 설정을 추가할 때 기존 표의 삽입 또는 새 설정 표의 추가가 가능한 위치만 쓴다. 되돌리기와 명시적 저장은 같은 Documents 문서에 적용한다. 문서 판 또는 레지스트리 세대가 달라지면 옛 컨트롤로 값을 확정할 수 없다.

**꾸러미 FX-UI1b (물결 2): 벤치 파일의 설정 항목 보기.** `src/editor.rs`의 몫이다. 시험은 `hbstudio`의 `fx_ui1b::fields`다.

- **창의 언어**(FR-UXA-25). 언어가 바뀌면 행, 메뉴, 이유를 그 언어로 다시 짓는다.
- **행을 비우지 않음**(FR-UXA-42). 값을 쓰면 행과 고른 항목이 남는다.
- **고칠 수 없는 행과 단추의 이유**(FR-UXA-18). 고칠 값이 없는 행을 고르면 `쓸 수 없음(고칠 값이 없는 행)`이다. [되돌리기], [다시 하기], [저장]은 DUT 쪽과 같은 이유로 꺼진 모양이다. 읽기 전용이면 `읽기 전용` 줄이 보인다.
- **레지스트리**(FR-UXA-26). `쓸 수 없음(레지스트리 준비 중)`(전에는 `찾는 중`).
- `selected()`와 `message(cx)`, 「이 PC」 구역의 `local_message(cx)`: 창의 언어로 된 지금의 메시지. 사건(누름, 편집과 저장의 거절)이 남긴 메시지는 두 언어로 쥐고, 언어를 바꿔도 지워지지 않고 새 언어로 보인다(리뷰 I9, ACC-7.25). 벤치 설정 마법사의 상태 줄과 승인 대화상자의 이유도 그렇다.

#### FX-WIZ · 벤치 쪽의 탐색, 신원 확인, 연결 (판정 96, FR-UXA-46)

- **단추 셋.** [파일 열기]·[되돌리기]·[다시 하기]·[저장] 뒤에 \[탐색](`bench-page-discover`), \[신원 확인](`bench-page-identify`), \[연결](`bench-page-connect`)이 있다. 누르면 `BenchPageAction { action, document }`를 낸다: 벤치 패널의 `BenchAction::Discover`, `Preflight`, `Connect`와 그 문서다. 조립은 모든 `BenchEditor`가 생길 때(`observe_new`) 이 사건을 구독해 패널의 단추와 같은 처리로 보낸다. 새 길은 없다: [탐색]은 패널의 찾기 창과 탐색 요청, [신원 확인]은 패널의 [사전 점검 시작](저장된 두 파일의 사전 점검), [연결]은 패널의 [연결](사전 점검과 연결 확인 창)이다.
- **이 문서가 벤치다.** [신원 확인]과 [연결]에서 이 문서가 고른 벤치가 아니면, 조립이 상태 표시줄의 벤치 찾기 창과 같은 길(`change_wiring`, 그 확인과 거절)로 이 문서를 벤치로 고른 뒤 누른 일을 잇는다. DUT가 없으면 패널처럼 DUT 찾기 창을 띄우고 고른 뒤 잇는다.
- **꺼진 단추.** 패널의 같은 동작이 꺼지는 상태에서 꺼지고 같은 이유를 `쓸 수 없음(이유)`로 보인다(`BenchAction::unavailable`). 누르면 그 이유를 메시지로 보이고 아무것도 내지 않는다.
- **신원과 탐색의 행.** 필드 행과 드라이버 행 뒤에, 보이는 관찰(열린 연결의 것, 없으면 마지막 사전 점검, 없으면 마지막 관찰)의 장비마다 `{장비} · 신원` 행이 있다. 세부는 `{장비 상태} · {장비 신원}`이고, 사전 점검의 것이면 ` · 사전 점검`(낡았으면 ` · 낡음`)이 붙는다: 연결 전의 신원은 선언의 것(`선언 없음`, `확인할 수 없음`)이고 장비에서 읽은 것이 아니다(ux 2.1의 신원 두 걸음). 그 뒤에 패널과 같은 탐색 행이 있다. 행은 백그라운드에서 짓고 마지막에 요청한 것만 보인다.
- 시험: `tests/panel`의 `the_bench_page_asks_for_the_panels_actions_and_shows_identities_and_discovery`, `hbstudio`의 `fx_wiz::the_bench_page_asks_for_the_panels_requests_by_the_panels_way`.

#### UXR-T2 · 벤치 쪽의 [장비 더하기…] (꾸러미 UXR-T2, `ux.md` 2.3)

- **단추.** \[연결] 뒤에 \[장비 더하기…](`bench-page-add-device`)가 있다. 쪽은 상태 표시줄의 고르기를 모른다: 조립이 `BenchEditor::set_add_device(Result<(), AddDeviceRefusal>)`로 알린 뒤에만 그린다(`add_device()`가 `None`이면 그리지 않는다). 켜져 있으면 누름이 `BenchEditorEvent::AddDevice(문서)`를 낸다. 쪽은 파일을 고치지 않는다.
- **꺼짐.** `AddDeviceRefusal { why, next }`다. 단추의 이유와 누른 뒤의 메시지는 `쓸 수 없음({why})`이고, 누름은 아무것도 청하지 않는다. `next`가 있으면 곁에 그 고르기의 단추(`bench-page-choose`)가 선다: `BenchPageChoice::BenchFile`이면 [벤치 파일 고르기…] / [Choose bench file…], `BenchPageChoice::DutProfile`이면 [DUT 프로필 고르기…] / [Choose DUT profile…]. 누르면 `BenchEditorEvent::Choose(choice)`만 낸다. 상태가 바뀌면 앞 상태의 누름이 남긴 메시지도 지운다. 어느 상태에서 어떤 이유인지는 `hbstudio.md`의 「꾸러미 UXR-W3H」다.
- 시험: `tests/panel/lb_g.rs`의 `the_page_asks_to_add_a_device_only_while_it_can`, 앱 전체는 `hbstudio`의 `uxr_t2::the_bench_pages_add_device_adds_to_the_chosen_bench_only`.

채널 행은 엔진 종료 기록과 열기 응답의 출처를 구별한다. 관찰 시각이 주어지지 않은 행은 나이를 알 수 없다고 보인다. 손 기준은 `channel-rows.txt`의 현재 판에 있다.

접속점·장비·채널에 대응하는 근거에는 시계 이름이 있을 수 있다. 계약 37의 `BenchEvidence`와 `BenchChannel`에는 개별 값을 읽은 시각이 없다. `BenchIdleTime`은 무장 유휴 기한의 기준 표본이다. 이전에 읽은 값이 뒤 관찰에도 반복될 수 있어 이 표본 시각이나 화면의 수신 시각으로 해당 값의 나이를 계산할 수 없다. 모니터의 시각 있는 표본은 모니터 계약을 따른다.

패널을 열거나 사용자가 통전 기록부를 다시 읽으면 백그라운드에서 계약 51의 마지막 저장 내용을 조회한다. 성공한 조회에 남은 통전 의도마다 `통전 가능성 남음`과 벤치·장비·끝점·채널·역할 이름을 보인다. 이미지 변경 의도는 이 목록에 속하지 않는다. 이 조회는 장비 상태를 측정하지 않는다. 읽기가 실패하면 원인을 표시하며 성공한 빈 목록과 구별한다.

#### FX-SAFE · 기록부 행의 안전 상태로와 그 답 (판정 96 물결 3, FR-GAP-12)

- **한 읽기(수정 회차 1의 F2).** 패널의 기록부 행과 줄 `통전 기록부 · 마지막 조회 N채널`(또는 `쓸 수 없음(<이유>)`)은 Station의 마지막 읽기(`BenchSnapshot::ledger`)다. 패널이 처음 만들어질 때와 [통전 기록부 다시 읽기](`BenchPanel::read_ledger`, 공개)의 읽기는 `ledger::reading`으로 Station에 준다. 주는 길은 아래 「읽기의 차례」다: 배경 읽기는 읽기 전에 받은 번호로 준다(`Station::begin_ledger_read`, `Station::note_ledger_read`). `Station::note_ledger`는 곧바로 끝나는 읽기(저장소 위치 자체가 오류)뿐이다(꾸러미 AIC-C, BB-FG 별도 검토 F1). 조립의 읽기도 같은 값을 바꾸므로, 화면의 행과 연결 없는 "안전 상태로"의 가용성과 대상이 같은 읽기다. 패널이 읽는 동안은 `찾는 중`, 저장소 위치가 없으면 `쓸 수 없음(저장소 위치 없음)`이다.
  - **읽기의 차례(꾸러미 BB-FG, BB-X-4).** 패널의 읽기는 읽기 전에 Station에서 번호를 받고(`Station::begin_ledger_read`) 읽은 것을 그 번호로 준다(`Station::note_ledger_read`). 읽기가 끝나면 행, 줄, [안전 상태로]는 패널 자신의 읽기가 아니라 Station의 마지막 읽기다: 그 사이 더 늦게 시작한 읽기(조립의 것)가 먼저 왔으면 Station이 패널의 읽기를 받지 않고, 화면은 그 늦은 읽기 그대로다. 저장소 위치 자체가 오류인 읽기는 곧바로 끝나는 읽기(`note_ledger`)다. [통전 기록부 다시 읽기]를 다시 누르면 끝나지 않은 앞 읽기는 버린다. 시험: `tests/panel/bb_fg.rs`의 `the_panels_read_that_ends_after_a_later_read_changes_nothing`(패널의 다시 읽기가 `찾는 중`인 동안 늦게 시작한 읽기가 채널을 주고, 빈 기록부를 읽은 패널의 읽기가 뒤에 끝남), `an_earlier_read_that_ends_after_the_panels_read_changes_nothing`(앞서 시작한 빈 읽기가 패널의 읽기 뒤에 끝남).
- **행의 동작.** `통전 가능성 남음` 행을 활성화하면(Enter, Space, 두 번 누르기) 패널은 `LedgerSafe { bench }`(그 행의 기록된 벤치 이름)를 낸다. 조립이 그 벤치 파일을 찾아 연결 없이 엔진에 묻는다(`hbstudio.md`의 「연결 없이 안전 상태로」). 패널은 스스로 요청을 보내지 않는다. 행의 글은 그대로다.
- **[안전 상태로].** 단추의 가용성은 지금처럼 `BenchAction::enabled`(곧 Station의 `can_request_safety`)이다: 연결이 없어도 마지막 읽기에 채널이 있으면 켜진다. 이유는 `BenchAction::unavailable`이 주는 Station의 한 판단 `BenchSnapshot::make_safe_unavailable`이다(꾸러미 FX-SAFE3 수정 회차 1의 F1). 상태 표시줄, 설정 창, Ctrl+Shift+F12와 같은 이유이고, 연결 없이 기록부를 읽지 못했으면 `쓸 수 없음(통전 기록부를 읽지 못함: <글>)`이다(전에는 `연결 안 됨`). 시험: `tests/panel/mod.rs`의 `ledger_lists_saved_channel_names_without_connecting_and_keeps_read_failures_visible`(패널의 읽기가 실패하면 단추의 라벨이 그 이유다), `hbstudio`의 `fx_wiz::reasons`(읽지 못한 기록부의 상태)와 `fx_safe::settings`(다섯 곳).
- **답의 행.** Station의 마지막 복구(`BenchSnapshot::recovery`)가 있으면 기록부 행 앞에 행 하나 `연결 없이 안전 상태로`와 세부 `벤치 파일 <경로> · <상태>`를 그린다. 상태는 `요청됨 · 엔진 응답 대기`, `안전(확인됨)`(엔진이 맞은 의도를 모두 확인했고 물은 채널을 모두 불렀다, `LedgerRecovery::confirmed`), `안전 미확인`, `쓸 수 없음(<이유>)`(엔진의 거부, 보내지 못함), `알 수 없음 · 응답을 잃음: <까닭>`이다. 그 아래에 엔진의 답의 채널마다 행 하나(낱말은 끝 상태, 세부는 기록된 이름과 ` · 엔진이 기록부 항목을 지움`, 어댑터의 까닭, 엔진의 까닭; 안전 동작이 없던 채널은 `알 수 없음`과 `쓸 수 없음(<이유>)`), 그다음 물었으나 답이 부르지 않은 채널마다 `알 수 없음`과 `<이름> · 쓸 수 없음(엔진의 답에 이 채널의 결과 없음)`(수정 회차 1의 F1), 버스 열기 의도와 장비 장애마다 행 하나가 있다. 답을 잃었으면 물은 채널마다 `알 수 없음`이다. 아이콘은 채널 끝 상태의 것이다. 글을 짓는 함수는 `ledger`(`reading`, `names`, `channel_names`, `channel_result`, `bus_result`, `recovery_state`, `recovery_lines`) 하나이고 조립의 알림도 그것을 쓴다.
- **답 뒤의 기록부.** 답으로 행을 지우지 않는다: 답 뒤에도 행은 마지막 읽기의 것이고, 답 뒤의 읽기는 조립이 한다(`hbstudio.md`). 그 읽기가 Station에 오면 행이 그 읽기의 것이 된다.
- 의존: 패널은 `hbs_station`의 다시 내보낸 `ClientError`로 잃은 답의 까닭을 짓는다.
- 시험: `tests/panel/fx_safe.rs`의 `a_ledger_row_asks_for_its_bench_and_the_rows_are_the_stations_last_read`(패널의 읽기를 Station에 줌, 답 뒤에도 행이 그대로, 다른 읽기가 오면 그 읽기의 행과 그 행의 벤치), `channels_asked_for_that_the_answer_does_not_name_are_unknown_and_nothing_is_confirmed`(F1), `a_lost_answer_leaves_every_channel_unknown_and_the_ledger_as_it_is`.

유휴 무장의 남은 시간은 엔진 시계 표본과 그 시계의 기한, 같은 표본을 처음 받은 뒤의 경과 시간으로 표시한다. 연결의 판이 바뀌어도 같은 시계 표본이면 다시 시작하지 않는다. 남은 시간이 끝나면 엔진 관찰을 기다린다. 무장이나 안전 확인 상태를 화면 시계에서 바꿀 수 없다. 표본이 없으면 남은 시간은 알 수 없다.

벤치 편집기와 설정 메뉴는 드라이버 이름과 팩, 그 상태와 선언된 템플릿(미검증)을 함께 보인다. 설정 메뉴에서 허용되지 않은 팩의 드라이버에는 이유가 붙고 선택이 꺼진다.

무장·허가 양식은 셸의 등록 대화상자로 열린다. 처음 초점은 취소에 있다. Tab과 Shift+Tab으로 근거 트리, 허가 입력과 워치독 예외, 확인 및 취소에 닿고 Escape로 닫는다. 확인을 거절한 까닭은 양식 안에 남는다.

#### AIC-TGL · 장비별 승인과 워치독 예외는 키트의 토글이다

판정 「AIC-S」의 요청 3. 두 표시가 글 앞의 `☑`/`☐` 대신 키트의 토글(`hbs_ui.md`의 「꾸러미 AIC-TGL: 토글」)로 켜짐과 꺼짐을 보인다. 누르면 하는 일, 쓸 수 없을 때와 그 이유, Tab 차례, 글(표시 문자를 뺀 이름)은 그대로다.

- **장비별 승인**(무장 대화상자의 근거 트리). 승인이 필요한 예외 행(`{장비} · 설정값을 확인할 수 없음`, `{장비} · 안전·EOF 검증 없음`, 승인을 고를 수 있는 동안)은 트리의 행 토글이다(`TreeSource::toggle`, `hbs_ui.md` 46.18): 사람이 승인했으면 켜짐이다. 행의 세부는 `승인` / `Approved`, `승인 안 함` / `Not approved`이다(그 전에는 `☑ 승인`, `☐ 승인 안 함`). 행을 활성화하면(고른 행의 `Enter`, `Space`, 두 번 누르기, 그리고 스위치의 누르기) 그 예외 하나의 승인이 뒤집힌다. 승인 요건을 모르는 행(`승인 요건 알 수 없음`)과 고를 수 없는 행(`장비별 승인 필요`: 허가 대화상자와 연결 확인 창)에는 토글이 없다. 트리가 Tab 자리 하나인 것은 그대로다.
- **워치독 예외**(허가 대화상자). `워치독 없는 무인 실행 허용` / `Allow unattended operation without a watchdog` 토글이다(id `permit-no-watchdog`, 같은 포커스 handle과 Tab 자리). 누르기, `Enter`, `Space`가 예외를 뒤집고, 보내는 요청의 `without_watchdog`는 그대로 켜짐일 때만 `true`다. 벤치 패널의 허가 줄(` · 워치독 없는 무인 실행 허용`)은 글이고 바뀌지 않았다.
- 시험: `tests/approval`의 `the_device_approvals_and_the_watchdog_exception_are_the_kits_toggles`(세부의 글, 그린 스위치의 상태, 스위치의 누르기가 그 예외만 뒤집음, 워치독 토글의 누르기), 지금의 `keyboard_reaches_device_exception_then_expiry_and_both_form_actions`와 `independent_device_choices_and_cancel_never_send_arming_for_an_unreviewed_device`(키와 활성화, 보내는 승인)가 그대로 통과한다.

### 화면 언어 (S7-LANG3)

벤치 설정 마법사의 두 파일 저장 상태는 `SetupWrite::states_in`의 화면 언어 글이고, 언어를 바꾸면 곧바로 그 언어로 다시 쓴다. 상태 줄은 키트의 그린 글로 그린다. 마법사가 쓰는 두 파일의 바이트는 화면 언어와 상관없다(`BenchSetup::compose`의 두 언어가 같은 바이트). 시험: `tests/setup`의 `wizard_saves_only_declared_limits_and_stable_wiring_after_read_only_discovery`. 엔진 세션의 끝(`SessionEnd::message_in`), 벤치 요청의 거절(`StationError::message_in`), 벤치 오류(`BenchFault::description_in`), 저장 실패(`save_cause_text_in`)는 화면 언어로 보인다.

한국어를 고르던 기본을 지운 뒤(S7-LANG4) 이 크레이트가 그 기본을 부르던 자리도 창의 언어를 준다: 통전 기록부 줄은 저장소의 오류 값(`StoreError`)을 쥐고 그릴 때 `message_in`으로 짓는다(언어를 바꾸면 다시 짓는다). 벤치·DUT 편집기의 입력 거절(`InputError::message_in`), 승인 대화상자의 키트 오류가 그렇다. `ConnectionReview::spec()`은 `Result<ModalSpec, ModalError>`이고 조립이 창의 언어로 글을 짓는다.

### FX-UI2 · 무인 실행 허가의 id와 만료, 남은 통전 (판정 96)

- **허가의 id(FR-GAP-1).** 벤치 패널은 발급한 허가마다(`BenchSnapshot::permits`, 계약 51의 Station 몫) 한 줄을 그린다: `무인 실행 허가 · <id> · 만료 <YYYY-MM-DD HH:MM:SS UTC> · <테스트 묶음 sha256:… | 테스트 묶음 없음> · 명령줄: hbs run … --arm <id>`, 워치독 예외가 있으면 `· 워치독 없는 무인 실행 허용`.
- **만료는 사람이 읽는 시각이다(FR-UXB-8).** 허가 양식의 만료 칸은 `만료 · 지금부터 시간 수`다: 1부터 `PERMIT_HOURS_MAX`(24 × 366)까지의 정수 시간이다. 적은 시간에서 그때의 UTC 시각을 계산해 `만료 시각 · <YYYY-MM-DD HH:MM:SS UTC> · UTC 초 <n>`으로 보이고, 보낸 만료는 보인 그 값이다. 범위 밖이나 정수가 아닌 값은 `만료 · 쓸 수 없음(1부터 8784까지의 정수 시간)`으로 거절한다. 확인할 때 그 시각이 이미 지났으면 다시 적게 한다.
- **테스트 묶음 제안(FR-UXB-8).** 조립은 지금 테스트의 실행 입력 다이제스트(그 테스트의 실행이 내는 묶음, 설계 7장)를 `ApprovalDialog::offer_test_bundle`로 준다. 양식은 `지금 테스트의 입력으로 채우기 · <경로>` 단추로 칸을 채운다(Tab 차례는 묶음 칸 다음). 다이제스트가 없으면 `지금 테스트의 입력 · 쓸 수 없음(<이유>)`이다.

### FX-UI2b · 상태의 아이콘과 탐색 단서 (판정 96)

- **상태의 아이콘(FR-UXB-10).** 벤치 패널의 상태 줄, 유휴 카운트다운, 상세, 통전 기록부 줄은 키트의 상태 라벨(아이콘과 문구)이다. 상태 줄의 아이콘은 `BenchSnapshot::status_severity`(계약 37)를 따르고 사전 점검이 낡았으면 적어도 Warning이다. 카운트다운은 Warning, 상세는 결함이면 Error이고 보고된 이유면 Warning이다. 통전 기록부 줄은 찾는 중 Search, 쓸 수 없음 Warning, 남은 채널이 있으면 Warning, 없으면 Info다. 채널 행의 아이콘은 그 끝 상태의 것이다(`channel_severity`: 확인됨 Success, 실패 Error, 그 밖 Warning). 장비 행에 매이지 않은 채널 행은 적어도 Warning이다. 허가 줄은 지금처럼 글이다.
- **탐색 단서(FR-UXB-22).** 운영체제가 주지 않은 제조사·모델·시리얼·위치는 `알 수 없음`이다(전에는 `없음`). 장비에 그 값이 없다는 뜻이 아니다.
- 시험: `tests/panel`의 `the_panel_state_lines_have_the_icon_of_their_state`, `src/rows.rs`의 `a_channel_row_has_the_icon_of_its_end_state`, `tests/setup`의 `wizard_saves_only_declared_limits_and_stable_wiring_after_read_only_discovery`(탐색 단서).

### FX-UI2c · 거부의 이유 (판정 96, FR-FNB-3의 화면 몫)

벤치 요청의 거부(`BenchSnapshot::error`의 `BenchFault::Client`)는 상세 줄에 엔진의 상세와 함께 호스트의 이유를 그 창의 언어로 보인다(` · 이유 · <이유>`, 계약 33d). `BenchPanel::detail()`은 그 상세 줄의 글이다(`status()`와 같은 읽기). 시험: `hbstudio`의 `fx_ui2c::a_refused_pack_or_bench_request_shows_the_hosts_reason_in_the_window_language`.

### FU-RUN2 · 능력별 검증의 낱말과 증거

화면 글은 바뀌지 않는다.

- **낱말.** 능력별 검증 행(`<장비> · 능력별 검증 · <능력>`, 세부 `… · 관찰 <수준>`)의 수준 철자의 낱말은 `hbs_station::monitor::verification_level_in`이다(`hbs_station.md`의 「FU-RUN2 · 능력의 증거를 찾는 곳과 수준의 낱말」): `선언됨`, `자기 시뮬레이션과 일치`, `이 버전이 모르는 값 <철자>`. 모니터의 행과 실행 패널의 역할 읽기가 쓰는 대응과 같다. 관찰이 없으면 앞과 같이 `알 수 없음`, 글이 아닌 값은 그 값 그대로다.
- **벤치 드라이버의 수준.** 원천이 벤치 드라이버인 근거와 채널·장비 행의 `벤치 드라이버 · <수준> · <출처>`는 그 장비의 `base` 능력의 증거이고, 그 증거는 `hbs_station::monitor::capability_verification`이 찾는다(모니터와 같은 찾기). 증거가 없으면 `알 수 없음`이다.
- 시험: `src/evidence.rs`의 `levels::a_capability_verification_row_keeps_its_words`(두 언어, 손 글: 두 철자, 모르는 철자, 관찰 없음, 글이 아닌 값), `levels::a_bench_drivers_fact_names_its_devices_base_level`(두 언어: 다른 능력의 증거가 앞에 있어도 `base`의 것, `base` 증거 없는 장비는 `알 수 없음`).

## AI 조작: 벤치 실행 확인 (계약 59, ADR 0045)

사람이 무장한 세션에서 AI가 벤치 실행을 시작할 때마다 사람에게 뜨는 창이다(계약 59의 4.3절, ADR 0045 B의 12). 무장되지 않은 벤치에서는 지금의 무장 대화상자가 그 확인이고 이 창은 뜨지 않는다. 꾸러미 AIC-P가 더했다.

```rust
pub const BENCH_RUN_TITLE: UiPhrase;                 // AI가 시작하는 벤치 실행
pub struct BenchRunRequest { pub bench: SharedString, pub profile: SharedString, pub file: SharedString,
    pub selection: Option<BenchRunSelection>, pub debug: bool, pub agent: SharedString, pub card: u64 }
pub enum BenchRunSelection { Test(SharedString), Tag(SharedString) }   // 고른 테스트나 태그, 조작이 준 이름. None은 파일의 모든 테스트
pub enum BenchRunAnswer { Start, Cancel }            // 사건
pub struct BenchRunConfirmation;                     // + Render, Focusable(처음 포커스 [취소]), EventEmitter<BenchRunAnswer>
impl BenchRunConfirmation {
    pub fn new(station: Entity<Station>, request: BenchRunRequest, look: Entity<UiAppearance>, cx) -> Self;
    pub fn rows(&self) -> Arc<[SharedString]>;       // 창의 언어로, 열 때와 언어·벤치가 바뀔 때 지음
    pub fn start_reason(&self) -> Option<&str>;      // [시작]이 꺼진 까닭(BenchAction::Keep::unavailable, 무장된 신선한 벤치만)
    pub fn request(&self) -> &BenchRunRequest;
    pub fn start_focus(&self) -> &FocusHandle;
    pub fn answer(&mut self, answer: BenchRunAnswer, cx);   // 꺼진 [시작]은 받지 않음
}
```

- 행(창의 언어): `벤치 · <이름> · <상태 낱말>`, `DUT 프로필 · <이름>`, `테스트 파일 · <파일> · <고른 테스트·태그 | 모든 테스트>`, `디버그 · 켬 | 끔`, `에이전트 · <이름> · 조작 <번호>` [출발점].
- 시험(AIC-P): `run_confirm::tests::the_confirmation_shows_the_run_and_gives_only_the_persons_presses`(두 언어의 행, 무장되지 않은 벤치의 꺼진 [시작]이 사건을 내지 않음, 처음 포커스 [취소], Escape의 `Cancel`). 무장이 풀리는 차례와 조립의 차례(`bench-armed.operate`)는 이 판의 시험이 돌지 않았다: 무장된 벤치 세션의 재생 대화록이 없다(보고의 남은 것).
  - 뒤에 바뀜: 조립의 차례는 이제 `hbstudio`의 `tests/aic_p/bench.rs`의 `an_armed_bench_run_waits_for_the_persons_confirmation`이 본다. 손 재생 대본 `bench-armed.script`(`crates/hbstudio/tests/aic_p/`)와 손 기준 `fixtures/s10/control/bench-armed.operate`로, 설정 11이 켜지고 벤치가 무장된 세션에서 카드마다 이 창이 뜨고 행이 그 실행을 이름하며, [시작]이 실행을 시작하고 [취소]와 확인 중의 턴 취소는 시작을 보내지 않는 것을 본다(main `15fa57c`). 창이 떠 있는 동안 무장이 풀리는 차례는 이 시험이 보지 않는다.

- **자리와 모양.** 조립이 셸의 대화 상자 층(`hbs_shell.md` 55.5)에 띄우는 보기다. 제목 `AI가 시작하는 벤치 실행` / `Bench run an AI operation starts`. 행: 벤치 이름과 그 상태 낱말(`무장됨`), DUT 프로필, 테스트 파일과 고른 테스트·태그(없으면 `모든 테스트`), 디버그 여부, 대화의 에이전트와 카드 번호(`조작 <번호>`). 단추 [시작] / [Start]와 [취소] / [Cancel] [출발점].
- **키.** 처음 포커스와 Escape는 [취소]다. [시작]에는 키가 없다: 포커스를 옮겨 Enter나 Space로 누른다. 대화 상자 층이라 "안전 상태로"의 키는 그대로 닿는다(55.5의 2).
- **답.** 보기는 사람의 누름을 사건(`Start`, `Cancel`)으로 낼 뿐이다. 조립이 [시작]에 그 실행을 시작하고(`arming: confirmed_by_person`), [취소]에 카드를 `수행하지 못함(벤치 실행 확인 취소)`로 끝낸다. 어떤 조작, 설정, 늘 허용도 이 창을 대신하지 않는다.
- **창이 떠 있는 동안 벤치가 바뀌면.** 무장이 풀리거나 연결이 끊기면 [시작]은 `쓸 수 없음(<이유>)`로 꺼진다(`BenchAction::unavailable`과 같은 이유). 그 카드가 끝나면(`OperateEvent::Ended`) 조립이 창을 닫는다.
- **render.** 행은 창을 띄울 때 한 번 짓고 render에서 짓지 않는다.
- **탐색의 결과.** AI의 `bench_discover`는 사람의 탐색과 같은 자리에 찾은 것을 보이고, 조작의 결과에는 찾은 수만 싣는다(주소, 신원은 싣지 않는다).
- 시험(꾸러미 P): `run_confirm::tests::the_confirmation_shows_the_run_and_gives_only_the_persons_presses`가 행의 글(두 언어, 고른 테스트·태그도 그 창의 언어: `테스트 …`/`태그 …`, `BenchRunSelection`), 처음 포커스와 Escape, 무장되지 않은 벤치의 꺼진 [시작]을 본다. 조립의 차례는 `hbstudio`의 `tests/aic_p/bench.rs`가 손 기준 `bench-arming.operate`, `bench-armed.operate`와 손 재생 대본으로 본다.

## AI 조작: 관찰의 행 (계약 59, 꾸러미 AIC-F 수정 회차 1)

- `pub fn observed_rows(lang: UiLanguage, observation: &BenchObservation) -> Vec<ObservedRow>`: 벤치 패널의 트리가 그 관찰에서 그리는 행(`Rows::prepare`와 같은 행, 모든 마디가 열린 것, 탐색·복구·통전 기록부의 행은 뺌)을 패널의 차례로 준다. `ObservedRow { kind, subject, label, detail, icon }`, `ObservedRowKind::{Connection, Device, Channel}`(`as_str`: `connection`, `device`, `channel`). `subject`는 행이 가리키는 이름이다(접속점, 장비, 통로는 `장비 · 끝점 · 통로`). 트리의 그리기는 바뀌지 않는다.
- AI 조작 `bench_preflight`의 `problems`는 사전 점검의 관찰의 이 행 가운데 아이콘이 `Warning`이나 `Error`인 행이다(`hbs_control_mcp.md` 3.4절, 판정 G5).
- 시험: `rows::tests::the_observed_rows_are_the_trees_rows_with_their_kind_and_subject`, 조립의 `aic_f::bench::a_preflights_problems_are_the_panels_warned_rows`.

## 내용 화면 배치 (ADR 0054)

Bench 구역은 벤치 파일, 아이콘을 붙인 상태, 통전 기록부 순이다. 기록부 값과 꺼진 안전 상태 단추의 사유는 한 줄에 표시하고 포인터를 올리면 전체를 읽을 수 있다. 탐색·연결·무장 아래에 안전 상태로와 Ctrl+Shift+F12를 둔다. 무장 유지와 유휴 시간은 무장한 동안 보인다. 벤치 설정, 파일 선택, 벤치 쪽, 사전 점검, 연결 닫기, 무장 유지, 무인 실행 허가와 통전 기록부 다시 읽기의 입구는 Bench 메뉴와 패널 머리의 더 보기다.

조립은 패널을 만든 뒤 `BenchPanel::bind_context(&context, &documents, cx)`를 부른다. 선택이 바뀌거나 선택 파일이 저장되면 저장본의 장치와 공통·DUT별 배선을 배경에서 읽는다. 선언 행은 「선언됨」을 표시한다. 관찰 행에는 관찰 상태·출처·나이를 표시한다. 파일을 읽지 못하면 그 이유를 표시한다.

벤치 설정은 왼쪽의 세로 단계 목록, 오른쪽의 현재 단계 입력, 아래쪽 상태와 이동·저장 단추로 구성한다.

장치 구역은 저장된 벤치 파일을 출처로 표시한다. 고른 DUT의 해석된 역할 타입과 벤치 배선을 합쳐 `→ main (supply)`처럼 쓴다. 드라이버와 DUT별 채널은 툴팁에서 확인한다. 타입을 읽지 못하면 모름을 표시하고 파일 오류는 이유를 표시한다.

저장된 벤치의 장치 행은 장치 → 역할 순서로 쓴다. 선택한 DUT 프로필에 그 역할이 선언돼 있으면 역할 뒤 괄호에 타입을 붙인다. 툴팁에는 저장된 배선별 장치 경로, 드라이버와 대응되는 DUT 프로필을 표시한다.

목록 머리의 장치 출처는 작은 흐린 글이며 뒤의 정보 아이콘에 저장된 벤치 파일을 설명하는 툴팁이 있다.

## 꾸러미 FU3-UI: 벤치 패널의 안쪽 여백

확정 견본의 벤치 패널대로다: Bench 구역, 단추, 안전 단추와 그 줄은 `padding: 10px 12px`(UI 14 기준 DIP, 비례), 그 사이 10 DIP 안에 있다. Bench 구역의 키 칸은 84 DIP다(앞은 78). 장치 목록과 그 위의 구분선은 여백 밖에서 패널의 양 끝까지 간다. 시험: `tests/panel/mod.rs`의 `the_bench_panel_keeps_the_mocks_padding_and_its_device_list_runs_to_the_edges`(UI 14와 18).

## 꾸러미 BB3-FIX-UI: 패널과 설정의 막대, 통전 기록부 줄 (BB3-UI F1, F9)

- **패널의 막대.** 패널이 영역보다 높으면(낮은 도크, 큰 UI 크기, 카운트다운·허가·이유 줄) 패널이 세로로 넘기고 키트의 막대가 패널 위에 보인다(`ux.md` 4절, J57). 시험: `tests/panel/mod.rs`의 `a_panel_taller_than_its_region_shows_the_kit_bar`.
- **벤치 설정의 막대.** 마법사의 본문(창 높이의 55 %, 최대 32 rem)보다 단계의 행이 높으면 본문이 세로로 넘기고 키트의 막대가 본문 위에 보인다. 시험: `tests/setup/mod.rs`의 `a_body_lower_than_its_rows_shows_the_kit_bar`.
- **통전 기록부 줄.** 줄의 상태 선택자(`status:<아이콘>:통전 기록부 · <값>`)의 글은 창 없는 시험이 물을 때 값에서 짓는다. 읽는 곳이 없던 필드 `ledger_status`는 지웠다(F9). 그리는 글은 그대로 값(`ledger_value`)이다.

## P2-C · 값의 층과 「이 PC」 구역 (계약 변경 P2-C, ADR 0057)

구현은 꾸러미 LB-G다. 창 없는 시험으로 한다. **상태(LB-G 뒤).** 아래가 모두 구현되었다. 구현이 정한 읽기는 이 절 끝의 「LB-G가 정한 읽기」다.

- **장비 행과 툴팁.** 장비 행의 주소와 신원 칸은 그 값의 층을 낱말로 보인다: 툴팁의 그 칸 줄 끝에 ` · 벤치 파일` 또는 ` · 벤치 로컬 층`(`ux.md` 3절 근거의 출처 축). 두 층 모두 주소가 없으면 그 행의 주소 칸은 `쓸 수 없음(주소 없음)`이고 아이콘은 `Warning`이다.
- **무장 대화상자.** 장비별 줄의 주소와 기대 신원에 같은 층 낱말이 붙는다. 로컬 층의 `expect`가 무장을 풀었으면(지문이 다름) 지금의 지문 다름의 글 그대로다.
- **벤치 문서 탭.** 공용 층은 지금의 편집이다. 로컬 층은 같은 탭의 「이 PC」 / `This PC` 구역에서 따로 편집하고, 그 구역의 저장은 로컬 층 파일에 쓴다(없으면 만든다: 이 PC의 파일이고 커밋하지 않는다는 줄을 구역 머리에 보인다: `이 PC만의 값 · 커밋하지 않음(*.bench.local.toml)` / `Values of this PC only · not committed (*.bench.local.toml)`). 그 구역이 쓸 수 있는 키는 넷뿐이다(`hbs_bench.md` 33.2).
- **새 프로젝트.** 새 프로젝트 마법사가 만드는 `.gitignore`와 `templates\welcome`의 `.gitignore`에 `*.bench.local.toml` 줄이 든다(LB-G). **LB-N이 넣었다**(지시 `brief.md`의 「닿는 곳」): `hbs_workspace`의 `NEW_PROJECT_GITIGNORE`와 예제의 `.gitignore`가 `.hbstudio/runs/` 다음 줄로 `*.bench.local.toml`을 쓴다(`hbs_workspace.md` 27.3.2, FR-FNB-26).

### LB-G가 정한 읽기

- **선언 행(저장본).** 벤치 패널은 고른 벤치의 저장본을 두 층으로 읽는다(`hbs_workspace::saved_bench_declaration`이 `LayeredBench`를 준다). 장비 행의 툴팁은 드라이버 줄 다음에 `주소 · {전송}:{주소} · {층}`, unit이 있으면 `unit · {n} · {층}`, `기대 신원 · {키}={값}, … · {층}`(두 층 모두 없으면 `기대 신원 · 선언 없음`, 로컬 층의 `expect = {}`는 `기대 신원 · 없음 · 벤치 로컬 층`), 설정이 있으면 `설정 · {키}, … · {층}`을 쓰고, 그다음이 배선 줄이다. `{층}`은 근거의 출처 축의 낱말 `벤치 파일` / `벤치 로컬 층`이다. 두 층 모두 주소가 없으면 툴팁의 주소 줄이 `주소 · 쓸 수 없음(주소 없음)`이고, 행의 상세 끝에 ` · 쓸 수 없음(주소 없음)`이 붙고(상세가 비면 그 낱말만), 아이콘은 `Device` 대신 `Warning`이다. 로컬 층이 있는데 읽지 못하거나 복호·합침이 거부하면 장비 행 대신 지금의 `벤치 파일` 이유 행 하나이고 이유는 `벤치 로컬 층 · {원인}`이다: 로컬 층의 값을 벤치 파일의 것으로 보이지 않는다.
- **관찰 행.** 사전 점검과 연결의 관찰에서 장비 행의 툴팁은 엔진이 그 장비에 단 근거 가운데 주소(`address`)와 기대 신원(`identity_field`)을 한 줄씩 `주소 · {요청 값} · {출처}`, `기대 신원 · {이름}={요청 값} · {출처}`로 쓴다(출처는 엔진의 `source`: 엔진의 것이 이긴다). `unavailable` `no_address`인 근거는 `주소 · 쓸 수 없음(주소 없음)`이고, 그 행은 상세 끝에 ` · 쓸 수 없음(주소 없음)`, 아이콘 `Warning`이다. 그래서 AI 조작 `bench_preflight`의 `problems`에 그 장비가 든다.
- **무장 대화상자.** 장비별 근거 행은 이미 출처를 맨 앞에 쓴다(`describe`): 주소 행 `{장비} · 주소`는 `벤치 로컬 층 · 요청 {주소} · 관찰 …`, 기대 신원 행 `{장비} · 장비 신원 · {이름}`도 같다. 주소가 없는 장비의 주소 행은 `벤치 파일 · 관찰 알 수 없음 · 쓸 수 없음(주소 없음)`이다(엔진이 그 근거를 `bench_file`로 쓴다, `hbs_wire.md`의 「P2-C」). 화면은 바뀌지 않았고 시험을 더했다.
- **다시 읽기.** 패널은 고른 벤치 파일이 저장될 때에 더해 어느 로컬 층 문서(`FileKind::BenchLocal`)가 저장될 때도 선언을 다시 읽는다. 벤치 쪽 「이 PC」 구역이 파일에 직접 쓰면 그 편집기가 `BenchEditorEvent::LocalLayerWritten`을 내고, 조립이 `BenchPanel::local_layer_written(cx)`로 다시 읽힌다.
- **「이 PC」 구역(벤치 쪽).** 벤치 문서 탭의 설정 행과 드라이버 행 다음, 관찰의 신원 행과 탐색 행 앞에 머리 행 `이 PC` / `This PC`(상세 `이 PC만의 값 · 커밋하지 않음(*.bench.local.toml)`, 툴팁은 로컬 층의 자리)와 그 아래 장비마다 키 넷의 행(`{장비} · 주소`, `{장비} · unit`, `{장비} · 기대 신원`, `{장비} · 설정`)이 있다. 행의 상세는 두 층을 합친 값과 층(`{값} · 벤치 파일` / `{값} · 벤치 로컬 층`)이고, 두 층 모두 쓰지 않은 키는 주소면 `쓸 수 없음(주소 없음)`(`Warning`), 그 밖은 `설정 안 함`이다. 공용 층은 탭의 지금 글(저장 안 된 편집 포함)로 합친다. 모델은 `hbs_workspace::LocalSection`(`hbs_workspace.md`의 「LB-G」)이다.
  - **고르기와 쓰기.** 행을 고르면(Enter, 두 번 누름) 입력 칸에 그 값이 들고 그 아래에 입력이 받는 꼴(`전송과 주소`, `정수`, `인라인 표 하나: { key = "value" }`)이 보인다. 확정한 값은 곧 로컬 층 파일에 쓴다: 초안과 따로 누를 저장이 없다. 그래서 탭을 닫거나 앱을 끝낼 때 잃을 저장 안 된 값이 없다. 빈 입력은 그 키를 로컬 층에서 지운다(공용 층의 값이 남는다). 파일이 없으면 만든다(`schema = 1`, `bench = "{이름}"`, 빈 줄, `[device.{장비}]`와 그 키). 편집은 범위 패치라서 다른 바이트(주석 포함)는 그대로다. 쓰기 전에 새 바이트를 엔진처럼 복호하고 합쳐 보고(오류 진단이 있으면 그 글로 거부, 아무것도 쓰지 않음), 파일은 읽은 바이트가 디스크에 그대로일 때만 바꾼다(아니면 디스크에서 바뀐 저장 실패의 글). 끝나면 구역이 `벤치 로컬 층 · 저장됨`을 보이고 다시 읽는다.
  - **쓰지 않을 때.** 안전 항목이 읽기 전용일 때(공용 층의 편집과 같은 규칙, FR-UXA-2) `쓸 수 없음(안전 항목 읽기 전용)`, 로컬 층이 저장 안 된 편집이 있는 문서로 열려 있으면 `쓸 수 없음(저장 안 됨 · 벤치 로컬 층)`이다. 확정한 뒤 배경에서 편집을 짓는 사이에 그렇게 되어도 쓰지 않는다. 깨끗한 문서로 열려 있으면 쓴 뒤 그 문서를 다시 읽는다(`Documents::reload`).
  - **깨진 로컬 층.** 읽지 못하거나 복호·합침이 거부한 로컬 층은 행 `벤치 로컬 층`과 `쓸 수 없음({원인})` 하나이고, 고를 행이 없으며 파일은 그대로 둔다. 벤치 파일 이름이 `<이름>.bench.toml`이 아니어도 같은 꼴(이름의 이유)이다.
  - **문서의 안전 잠금.** `Documents`의 안전 잠금(`set_safety_locked`)이 `BenchLocal` 문서에도 걸린다: 무장 동안 원문 탭에서도 로컬 층을 편집하거나 저장할 수 없다(벤치 파일과 같다).
- **시험.** `tests/panel/lb_g.rs`: `declared_rows_say_the_layer_of_each_value_and_warn_without_an_address`(손 두 층의 툴팁 줄, 주소 없는 장비의 `Warning`, 로컬 층이 없을 때, 깨진 로컬 층의 이유 행), `observed_device_rows_say_the_engines_layer_and_warn_without_an_address`(엔진 근거의 출처, `no_address`의 `Warning`, `observed_rows`의 경고 행), `the_this_pc_section_writes_the_local_layer_beside_the_bench`(머리 행과 키 행, 무장 동안 쓰지 않음, 첫 쓰기가 손 바이트의 파일을 만듦, 벤치 파일 그대로, 사건 한 번, 저장 안 된 문서가 열려 있으면 쓰지 않음), `a_broken_local_layer_is_shown_on_the_page_and_left_as_it_is`. `tests/approval/mod.rs`의 `the_arming_dialogs_address_and_identity_rows_say_their_layer`. 조립의 `aic_f::bench::a_preflight_sends_the_local_layer_read_beside_the_bench`(엔진이 받은 사전 점검의 몸에 `bench` 다음 `bench_local`과 손으로 센 다이제스트), `an_unreadable_local_layer_stops_the_preflight_before_the_engine`.
- **새 프로젝트.** 마법사가 따로 쓰는 길은 없다: 마법사는 `hbs_workspace::create_new_project`가 쓰는 `NEW_PROJECT_GITIGNORE`(LB-N)를 쓴다. 시험은 `hbs_workspace`의 `tests/new_project`와 조립의 `fx_newprj`(손 바이트 `fixtures/s9/new_project/.gitignore`)다.

## 꾸러미 UXR-VIS: 시작선과 (i)

- 벤치 구역은 구역 바깥 틈에 서서 머리 글과 키가 단추·줄과 같은 시작선에 선다. (i)는 키트의 `section_with_info`로 구역 머리 글 뒤, 머리 줄의 세로 가운데다(리뷰 L21). 키 칸은 `KeyWidth::Narrow`.
- 시험: `tests/panel/mod.rs`의 `the_bench_panel_keeps_the_mocks_padding_and_its_device_list_runs_to_the_edges`.

## 꾸러미 UXR-FLOW: 유휴 한계를 읽는 문

- `BenchPanel::countdown()`은 패널이 보이는 유휴 한계의 줄을 값 `IdleCountdown`(`Left { seconds }` 카운트다운, `Reached` `유휴 한계 도달 · 엔진 관찰 대기`, `Unknown` `유휴 한계 · 남은 시간 알 수 없음`)으로 주고, 무장되지 않았으면 `None`이다. 글은 `IdleCountdown::text_in(언어)`가 짓는다: 패널은 그릴 때, 조립의 신호 줄과 알림은 저마다의 언어로 지어 언어가 바뀌면 새 언어로 보인다(UXR-L2, 리뷰 I9. 전에는 알림이 그때 언어의 글로 남았고, 시계 표본 없이 무장된 패널의 `남은 시간 알 수 없음` 줄이 언어 전환 때 지워졌다). `idle_left(now)`는 그 카운트다운이 세는 남은 시간(엔진의 시계 표본과 그것이 온 때로 센다)이고 표본이 없으면 `None`이다. 조립의 상태 표시줄 신호가 읽는다. 패널의 줄과 [무장 유지]는 그대로다.

## UXR-L2 · 근거 행의 원문 표지 (꾸러미 UXR-L2, ADR 0070)

- **낱말.** 근거의 종류 셋을 원문 표지 한 꼴로 바꿨다. 표지는 행 제목에서 종류 낱말 뒤에 오고 `hbs_schema::language::RawSource`에서 읽는다: 장비가 보낸 신원(`identity_raw`) `신원 응답 · 장비 원문` / `Identity reply · Device raw text`(앞에는 `신원 원문` / `Raw identity`), 열 때 받은 것(`open_received`) `열 때 받은 글 · 장비 원문` / `Received at open · Device raw text`(앞에는 `열 때 받은 원문` / `Raw input received at open`), 열 때 보낸 것(`open_sent`) `열 때 보낸 글 · 원문` / `Sent at open · Raw text`(앞에는 `열 때 보낸 원문` / `Raw output sent at open`. 드라이버가 보낸 바이트라 낸 쪽을 이름 붙이지 않았다). 값은 그대로다.

## 꾸러미 UXR-RUN2: 벤치 다시 실행 확인의 「다시 돌릴 테스트」 줄 (`ux.md` 7 「실패한 것만 다시 실행」, 7.1 「벤치 다시 실행의 확인」)

- `BenchRunRequest::rerun_line: Option<LocalizedText>`: 실패한 것만 다시 실행이 시작 앞에 말한 줄. `BenchRunSelection::Tests(names)`: 그 다시 실행이 고른 테스트의 이름들(테스트 파일 줄의 선택은 `테스트 {n}개` / `{n} tests`).
- 줄의 차례: `벤치 · …`, `DUT 프로필 · …`, `테스트 파일 · {파일} · 테스트 {n}개`, 그 줄(창의 언어), 이름마다 `테스트 · {이름}` / `Test · {name}`(처음 `RERUN_NAMES_SHOWN`개, 나머지는 `외 {n}개` / `{n} more` 한 줄), `디버그 · …`. 새 줄은 글일 뿐이다: [시작]은 그대로 무장된 벤치에서만 켜지고, 창은 사람의 [시작]과 [취소]·Escape 말고는 답하지 않는다.
- 시험: `run_confirm.rs`의 `a_rerun_of_the_failed_tests_shows_its_line_and_names_and_still_waits`.

## 꾸러미 UXR-W3H: 첫 벤치를 한 흐름으로 (계약 변경 UXR-C4, ADR 0072의 묶음 H)

화면의 규칙은 `ux.md` 2.3절, 쓰는 글의 성질은 `hbs_bench.md`의 「계약 변경 UXR-C4」, 쓰기는 `hbs_workspace.md`의 「꾸러미 UXR-W3H」다. 위 「FX-WIZ」의 걸음 차례와 「쓰는 바이트」를 대신한다. 고르는 칸, 그 단계의 거부, 뒤로 가도 남는 값은 그대로다.

- **걸음.** `SetupStep`은 `Type`(장비 타입) → `Driver`(드라이버) → `Role`(역할과 한계) → `ThisPc`(이 PC 값) → `Files`(쓸 파일)다. 칸의 차례도 그렇다(`SetupField::ALL`): 장비 이름은 역할 걸음의 첫 칸, 전송·주소·기대 신원 항목·값은 `이 PC 값` 걸음이다. `이 PC 값` 걸음의 머리는 `이 PC의 값 · 벤치 로컬 층에 씀` / `Values of this PC · Written to the local bench layer`다.
  - 역할 걸음의 [다음]은 적용한 역할이 있고 장비 이름 칸이 역할을 적용한 장비일 때만 간다(`역할을 먼저 적용하세요`, `장비 이름 · 쓸 수 없음(역할을 적용하지 않은 장비 {이름})`). 그 장비가 `이 PC 값`의 대상이다. 장비가 여럿이면 역할 걸음에서 장비 이름을 바꿔 다시 지난다.
  - `이 PC 값`의 [다음]은 전송·주소(탐색 답의 주소, TCP는 친 주소)·기대 신원을 그 장비의 값으로 두고, 배경 실행기에서 쓸 파일을 짓는다(새 벤치는 `BenchSetup::compose`, 더하기는 `BenchAddition::plan`)와 프로젝트의 `.gitignore`를 읽는다(`gitignore_lists_local_layer`). 둘 다 되면 `쓸 파일`이고, 거부(주소의 꼴, 이 PC 주소 없는 장비, 판독기의 지적)는 그 걸음에 남는다.
- **[역할 적용].** 장비를 드라이버와 함께(주소 없이) 더하고 역할을 묶는다. 같은 이름의 장비가 다른 드라이버면 거부다. 확인은 `BenchSetup::check`(이 PC 값 없이 DUT 프로필과 공용 층을 지어 판독)다. 아무것도 쓰지 않는다.
- **쓸 파일.** `plan()`이 `SetupPlan`이고 미리 보기는 그것으로 한 번 짓는다(`files.rs`의 `Preview`, 두 언어. render는 그리기만 한다). 줄은 차례로: `.gitignore` 경고(줄이 없으면 `.gitignore에 *.bench.local.toml 줄 없음 · 벤치 로컬 층이 커밋될 수 있음`, 읽지 못하면 `.gitignore를 읽지 못함({이유}) · 벤치 로컬 층이 커밋될 수 있음`), 파일마다 머리 `{경로} · {종류} · 새 파일|고치는 파일`, 판을 올리는 벤치면 `이 벤치는 schema = 1 · 새 장비의 주소를 벤치 로컬 층에 쓰려고 schema = 2로 올림`, 새 파일의 글 전체 또는 고치는 파일의 줄 비교(`- {번호}: {글}`, `+ {번호}: {글}`). `preview_lines(언어)`가 그 글이다. [저장]은 `SetupWrite`에 그 편집안을 그대로 준다: 저장한 바이트가 보인 글이다. 마법사는 `.gitignore`를 쓰지 않는다.
- **저장 뒤.** `saved()`가 참이고 걸음은 그 자리에 선다(앞으로 가기는 `쓸 수 없음(앞 단계를 먼저 마쳐야 함)`). 단추는 [벤치로 고르기], [사전 점검 시작], [팩 관리자에서 적합성 시험], [닫기]다. 셋은 사건만 내고 조립이 한다. 닫기는 묻지 않는다.
  - **[사전 점검 시작]은 저장한 벤치의 점검이다**(수정 회차 1, 주도 세션이 정한 규칙). 저장한 공용 층(`saved_bench()`)이 상태 표시줄의 고른 벤치(조립이 `set_chosen_bench`로 처음과 고르기가 바뀔 때마다 준다)가 아니면 `쓸 수 없음(저장한 벤치를 고르지 않음)` / `Unavailable (the saved bench is not chosen)`으로 꺼지고, 다음 동작인 [벤치로 고르기]가 주 단추다. 다른 벤치를 점검하지 않는다. 고른 벤치이면 벤치 패널의 같은 이유로 꺼진다(`BenchAction::Preflight.unavailable`).
- **있는 벤치에 더하기.** `BenchSetupWizard::with_mode(…, SetupMode::Add { dut, bench }, …)`. 열 때 그 벤치를 읽는다(열린 문서의 글, 아니면 디스크. 저장 안 된 편집이 있으면 `쓸 수 없음(저장 안 된 편집 {파일})`). DUT 프로필·벤치 이름 칸은 없다. [역할 적용]이 거부하는 것: 이미 있는 장비(`쓸 수 없음(이미 있는 장비 {이름})`), 이미 배선된 역할(`쓸 수 없음(이미 배선된 역할 {역할})`), 둘째 장비(`쓸 수 없음(장비는 한 번에 하나만 더함)`). 편집안은 `쓸 파일`에서 그때의 글로 다시 짓는다. 대화상자 제목은 `장비 더하기` / `Add device`다.
- **닫기.** [닫기], Escape(폼과 콤보박스의 닫힌 목록)와 대화상자의 닫기는 `request_close`다: 저장했거나 적용한 역할도 친 값도 없으면 `Cancel`, 아니면 `AskClose { roles }`(조립이 셸의 물음을 연다).
- **드라이버 걸음의 안내(`setup/driver.rs`).** 레지스트리의 선택된 팩에 고른 타입을 구현하는 드라이버(기술 파일 드라이버든 실행 드라이버든)가 없으면: 이유 `드라이버 · 쓸 수 없음(이 타입을 구현하는 드라이버 없음)`, 앱 폴더 템플릿 가운데 매니페스트가 그 타입의 드라이버를 선언한 것의 행 `{팩 id} · {드라이버} · {전송}`, 다음 할 일 `1 프로젝트에 두기 · 2 허용 · 3 드라이버 고르기`. 그 걸음의 [다음]도 같은 이유로 거부한다(디버거 타입은 앞처럼 `디버거 팩 없음`이 먼저다).
  - 템플릿 행: 레지스트리에 그 id의 팩이 있으면 그 팩의 상태 낱말이고, 허용을 기다리는 상태(`허용 안 됨`, `허용 뒤 바뀜`)면 [허용…]이다(폴더는 `Registries::pack_folder`의 프로젝트 자리, 없으면 사용자 자리). 없으면 `실린 템플릿`과 [프로젝트에 두기]이고, 열린 프로젝트가 없으면 `쓸 수 없음(열린 폴더 없음)` 또는 `쓸 수 없음(프로젝트 파일 없음)`이다. 누르면 `PlaceTemplate { folder }`를 내고 행은 `응답 대기 중`(다시 누르면 `쓸 수 없음(응답 대기 중)`), 답은 `template_answer`가 행에 놓는다: 상태 낱말, 또는 `팩 작업 실패 · {이유}`와 다시 누를 단추.
  - 그런 템플릿이 없으면 `이 타입의 실린 템플릿 없음`과 [팩 관리자에서 팩 설치](`OpenPackManager { pack: None }`). 읽지 못한 템플릿은 `읽지 못한 실린 템플릿 · {폴더} · {이유}` 줄이다. 템플릿 자리가 없으면 `실린 템플릿 · 쓸 수 없음(템플릿 자리 없음)`.
  - 드라이버가 있는데 그 팩이 이 PC에서 허용되지 않았으면 `{팩 id} · {드라이버}` 행과 [허용…]이다(드라이버 목록의 행은 앞처럼 팩 상태로 꺼진다).
  - 한 번에 한 요청이다: 한 행이 답을 기다리는 동안 다른 행의 [프로젝트에 두기]도 `쓸 수 없음(응답 대기 중)`으로 꺼진다(수정 회차 1).
  - 템플릿 목록은 `Registries::templates_place`의 자리를 `hbs_workspace::read_templates`가 배경 실행기에서 한 번 읽은 것이다. 행과 그 포커스 핸들은 걸음의 목록을 지을 때 짓고, 레지스트리가 다시 읽히는 동안은 앞 안내를 그대로 둔다.
- **레지스트리가 바뀌면.** 처음 걸음으로 돌아가지 않는다(앞에는 돌아갔다). 고른 타입이 없어졌으면 첫 걸음, 고른 드라이버를 고를 수 없게 됐으면 드라이버 걸음으로 가고, 아니면 그 걸음에 남아 목록을 다시 짓는다. 그래서 허용이 끝나면 드라이버 걸음에 남아 그 드라이버가 목록에 있다.
- **사건(`SetupWizardEvent`).** `Cancel`, `AskClose { roles }`, `Saved { files, dut, bench }`, `PlaceTemplate { folder }`, `Allow { folder }`, `ChooseBench { dut, bench }`, `Preflight`, `OpenPackManager { pack }`. 마법사는 엔진에 아무것도 보내지 않는다(탐색만 앞처럼 스테이션에 묻는다).
- **「이 PC」 구역의 주소(벤치 쪽).** 주소 행을 고르면 입력이 키트의 콤보박스(`BenchEditor`의 `address`)이고 후보는 스테이션의 마지막 탐색 답 가운데 그 장비의 드라이버(`LocalSection::driver_of`)로 물은 것이다(세부는 탐색 단서). 다른 드라이버의 답이면 후보가 없다. 칸은 스스로 탐색하지 않는다. Enter는 친 값과 같이 `apply_local`이다. `address_candidates()`가 그 목록이다.
- **새 글.** 걸음 제목 `이 PC 값` / `Values of this PC`, `쓸 파일` / `Files to write`, 단추 `저장` / `Save`, `벤치로 고르기` / `Choose as bench`, `팩 관리자에서 적합성 시험` / `Conformance test in the pack manager`, `프로젝트에 두기` / `Place in project`, `허용…` / `Allow…`, `팩 관리자에서 팩 설치` / `Install a pack in the pack manager`, 행의 `실린 템플릿` / `Shipped template`, 거부 `역할을 먼저 적용하세요`, `쓸 수 없음(장비는 한 번에 하나만 더함)`, `파일을 쓰는 중`, `쓸 파일 단계를 먼저 마쳐야 함`, 주소 목록의 `주소 목록을 보일 수 없음 · 후보 {n} · {이유}`. 모두 짝으로 지었다(ADR 0070).
- **시험.** `tests/setup`: `wizard_writes_two_layers_in_the_new_order_after_read_only_discovery`(새 차례, 허용 뒤 드라이버 걸음에 남음, 미리 보기와 저장한 바이트, `.gitignore` 경고와 쓰지 않음, 끝 화면), `the_driver_step_lists_the_templates_of_the_type_and_asks_to_place_and_allow`, `a_device_is_added_to_a_bench_with_only_its_lines`, `a_close_asks_only_when_something_would_be_lost`, `declared_channels_and_safe_positions_are_picked_and_an_identity_without_a_query_is_refused`(새 차례), `an_existing_bench_prevents_the_setup_writes_and_preserves_its_bytes`(세 파일). `tests/panel/lb_g.rs`의 `the_this_pc_address_offers_the_last_discovery_of_the_devices_driver`. 수정 회차 1: 주 시험의 끝 화면(고르지 않음과 다른 벤치에서 꺼진 [사전 점검 시작], 고른 뒤 벤치 패널의 이유), 템플릿 시험(기다리는 동안 다른 행이 꺼짐), 조립의 `the_end_screen_checks_only_the_saved_bench_and_a_waiting_wizard_is_kept`.

## 꾸러미 UXR-W3I: 이 PC의 무인 실행 허가 목록과 거두기 (계약 변경 UXR-C4, ADR 0072의 묶음 I)

`ux.md` 2.3절의 「무인 실행 허가의 목록」이다. 목록은 스테이션의 것(`BenchSnapshot::pc_permits`, `hbs_station.md`의 「꾸러미 UXR-W3I」)이고 이 크레이트는 PC 저장소를 읽지 않는다.

- **`PermitListDialog`.** 셸의 대화 상자 층에 두는 뷰다(`PermitListDialog::new(station, look, cx)`). 스테이션의 사건과 창 언어가 바뀔 때만 글을 짓고(render 밖), 행은 고정 높이의 가상 목록(`VirtualList`)이다. 요청을 보내지 않는다: 사건 `PermitListEvent::{Refresh, Revoke { id, line }, Close}`만 낸다. 처음 포커스는 [새로 고침]이고 Escape와 [닫기]는 `Close`다.
  - 머리 `permit_header_in`: `이 PC의 무인 실행 허가 · {n}개 · {YYYY-MM-DD hh:mm:ss} UTC에 읽음`. 엔진이 시각을 주지 않았으면 `· 시각 알 수 없음`, 읽기를 기다리면 `· 요청됨 · 엔진 응답 대기`, 답이 아직 없으면 `· 알 수 없음`이다(빈 목록이 아니다). 엔진 세션이 열리기를 기다리는 동안에는 `· 세션 시작 중`이다(꾸러미 UXR-T2. 셋째 인자 `PermitRead`). 읽은 허가가 없으면 목록이 `이 PC에 무인 실행 허가 없음`이다.
  - 청하지 못한 읽기(꾸러미 UXR-T2): `PermitRead`는 사람이 마지막에 청한 읽기가 엔진에 가지 않은 동안의 자리다: `Asked`(청하지 않았거나 엔진에 갔다), `OpeningSession`(세션이 열리기를 기다린다), `Unavailable(이유)`(청하지 못했다). 엔진 세션을 쥔 조립이 `set_read`로 알린다. `Unavailable`이면 목록 아래에 `쓸 수 없음({이유})` 줄이 서고(`unread()`), 머리의 `알 수 없음`은 그대로다. 다음 목록이 오면 같은 내용이어도 끝난다.
  - 행 `permit_line_in`: `hbs permit list`의 사람용 줄과 낱말 하나하나 같다(`hbs_cli.md`의 FX-CLI2). 만료 여부는 엔진이 준 것이고 없으면 `알 수 없음`이다. 모르는 신원 철자는 `이 버전이 모르는 값 {철자}`다. 거두기를 기다리는 행에는 ` · 요청됨 · 엔진 응답 대기`가 붙고 행은 답이 올 때까지 남는다.
  - 행의 [거두기]: `Revoke { id, line }`(줄은 두 언어)을 낼 뿐이다. 허가 요청이 답을 기다리는 동안 모든 [거두기]와 [새로 고침]은 `쓸 수 없음(엔진 응답 대기)`이다. 명령이 아니어서 키가 없다.
  - 실패 줄 `permit_failure_in`: 엔진이 저장소를 읽거나 쓰지 못했으면(이유가 붙은 거부 가운데 세부가 `permit_unknown`도 `bench_request_refused`도 아닌 것, `hbs_cli.md`의 「꾸러미 UXR-W3I」) `쓸 수 없음(PC 저장소: {이유})`, 그 밖(없는 id, 잃은 답, 다른 거부)은 클라이언트 오류의 글(코드, 종류, 엔진 원문, 이유)이다. 거두기의 실패는 앞에 `{id} · 거두기 · `가 붙는다.
- **벤치 패널.** 이 앱 실행에서 발급한 허가의 줄(무장 중에만 보이는 그 줄)에, 엔진이 그 id를 거뒀다고 답했으면 ` · 거둠` / ` · Revoked`가 붙는다. 줄은 남는다: 발급했다는 사실이다.
- **이름 붙은 너비.** `PERMIT_LIST_HEIGHT_REM`(목록의 높이), `PERMIT_DIALOG_WIDTH`(대화 상자의 너비).
- **시험.** `tests/permits/mod.rs`(`permit_list.rs`의 시험 모듈, 기능 `fixtures`): `a_permits_row_is_the_line_of_hbs_permit_list`(두 언어의 줄이 `hbs_cli`의 손 줄과 같음, 알 수 없는 만료 여부와 신원), `the_list_shows_the_engines_read_and_a_revoke_asks_first`(읽기 전·기다림·답의 머리, [거두기]가 요청 없이 확인만 청함, 기다리는 행과 꺼진 단추, 답의 목록이 행을 바꿈, 빈 답), `a_refusal_and_a_store_fault_are_said_with_their_reason`, `the_panels_issued_permit_says_it_was_revoked`, `a_read_that_could_not_be_asked_for_says_why`(꾸러미 UXR-T2: 그려진 이유 줄, 언어 전환, 다음 읽기가 끝냄).
