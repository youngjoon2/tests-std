# UXR-FLOW 보고
- rev: 24 | package: UXR-FLOW | status: done
- branch: pkg/UXR-FLOW | commit: 077577843f616d0e158b8a28816ea331fed176bf | gate: PASS

## 변경 요약

- **U3, P2 (목표 1). 한 일:** 이유 → 다음 동작을 만들었다.
  - `hbstudio::NextAction`에 넷이 있다: DUT 프로필 찾기, 설정 항목, 파일 탭, 벤치 패널. `Assembly::next_action`이 한다. 값을 고르거나, 허용하거나, 답하지 않는다.
  - 붙인 자리는 아래 「수용 기준별 근거」의 표다.
  - `저장 안 됨 · 벤치 또는 DUT 프로필`은 이제 `저장 안 됨 · {파일 이름들}`이고, 첫 파일의 탭을 여는 다음 동작이 있다.
- **U11, G13 (목표 2). 한 일:** 알림 목록을 만들었다(`notice_list.rs`).
  - 여는 곳은 메시지 항목의 누름과 팔레트 `보기: 알림 목록`이다.
  - 머리 줄은 `알림 {n}건 · 기록 상한 100건`이고, 버린 것이 있으면 `· 버린 알림 {d}건`이 붙는다.
  - 여러 줄 알림은 줄마다 한 행이다. 행마다 [복사]가 있고, 다음 동작이 있으면 그 단추가 있다.
  - 열면 모든 알림이 본 것이 된다. `ux.md` 1절의 [요구] "누르면 … 다음 알림"을 판정 8대로 고쳤다.
- **U4, U5, G14 (목표 3). 한 일:** 상태 표시줄에 넷째 항목 「신호」를 더했다(`hbstudio.status.signals`). 셋 뒤에 등록하고 `STATUS_ITEMS`에는 넣지 않았다.
  - 무장 유휴 한계 줄은 벤치 패널의 글 그대로다. 60초 아래로 내려오면 알림 한 번을 내고, 다음 동작은 벤치 패널이다.
  - 벤치 일시 정지는 전원 경고와 한계 줄을 함께 보인다.
  - 사람의 답을 기다림은 `사람의 답을 기다림 · {n}건`이다. 판정 3의 모든 상태를 센다. 툴팁에 기다림마다 한 줄이 있다.
  - 줄을 누르면 그 패널로 간다. 신호는 답하지 않는다.
  - 남은 시간은 모델이 주는 엔진 시계 표본(deadline, observed, 받은 때)으로 패널이 이미 세던 값을 그대로 읽는다(`BenchPanel::countdown`, `idle_left`). 화면에서 새로 지은 시간은 없다.
- **ADR 0070 A.3 (목표 4). 한 일:** 작업 표시줄 깜박임을 구현했다.
  - `FlashWindowEx`(`FLASHW_TRAY|FLASHW_TIMERNOFG`)를 쓴다. 주 창이 활성이 아닐 때만 부른다.
  - 때는 둘이다: 지켜본 실행의 끝, 그리고 기다림의 수가 오를 때다.
  - 창이 활성이 되면 Windows가 멈춘다. 소리, 설정, 토스트는 없다.
  - `crates/hbstudio/Cargo.toml`의 `windows`에 `Win32_UI_WindowsAndMessaging` 기능 하나만 더했다. 이 기능은 dev 의존에 이미 있던 것이다.
- **U28, U29 (목표 5). 한 일:**
  - 환영 쪽에 `화면 언어` 줄을 두었다. `English`와 `한국어`를 자기 이름으로 보이고, 설정 10을 쓰며, 창은 곧 그 언어가 된다.
  - 예제를 열면 `다음 걸음` 안내가 선다. [실행…]은 실행 설정을 열고, [결과 보기]는 결과 패널을 열고, [디버그…]는 디버그를 켠 실행 설정을 연다. [안내 닫기]가 있다.
  - 도움말 메뉴 첫 행 `설명서`는 앱 폴더(엔진 폴더)의 `manual\README.md`를 탭으로 연다. 없으면 `쓸 수 없음(앱 폴더에 설명서 없음)`이고, 엔진 자리가 없으면 `쓸 수 없음(앱 폴더를 모름)`이다. 소스 트리의 설명서는 열지 않는다.
- **L8 나머지, P12 (목표 6). 한 일:**
  - 문제 패널의 프로젝트 범위 행을 파일(0, 접힘) → 층 요약(1) → 자기 층 아래 진단(2)으로 바꿨다. 0건인 층과 쓸 수 없는 층은 그대로 보인다.
  - 두 범위 위에 거름 줄을 두었다. 글 칸으로 메시지와 종류를 글자 그대로 거르고(대소문자를 바꾸지 않음), 심각도 단추 넷이 있다.
  - 거름이 켜진 동안 `거름 켬 · 숨은 진단 {n}건`(0도)이 보인다. 층 요약의 수는 거르기 전의 수다.

## 수용 기준별 근거

1. **목표 1.** 이유마다 다음 동작과 시험은 아래 표다.

| 이유 | 자리 | 다음 동작 | 시험 |
|---|---|---|---|
| `DUT 프로필과 벤치: 쓸 수 없음(DUT 프로필을 고르지 않음)` | 문제 패널의 층 요약(두 범위). 툴팁 끝에 `· 다음 할 일: DUT 프로필 고르기(Enter)` | Enter, 두 번 누르기 → DUT 프로필 찾기(상태 표시줄의 것) | `hbs_view_problems` `flow::enter_on_a_layer_without_a_dut_profile_asks_for_the_finder`. `hbstudio` `flow::actions::the_layer_without_a_dut_profile_opens_the_finder_and_picks_nothing`: 프로필이 하나뿐인 예제에서도 고르지 않음 |
| `에이전트 경로가 비어 있음` / `에이전트 파일이 없음` / `에이전트 경로가 파일이 아님` | 대화 패널의 에이전트 단추 아래 이유 줄 | [설정 열기] → 설정 창의 그 경로 항목(범주와 찾기 칸) | `flow::actions::a_path_reason_and_setting_11_open_their_setting` |
| `AI 조작 · 승인 없이 진행(설정 11)` | 대화 머리 아래 줄 | [설정 열기] → 설정 11. 값은 바꾸지 않음 | 같은 시험 |
| `저장 안 됨 · {파일}`(전에는 `· 벤치 또는 DUT 프로필`) | 사전 점검·연결의 알림 | 알림 목록의 [{파일} 열기] → 그 탭 | `flow::actions::the_notice_lists_action_opens_the_file`: 알림을 손으로 넣어 본다. 아래 「확인하지 못한 것」 |
| 유휴 한계 60초 전 | 알림 | [벤치 패널로 가기] | `flow::signals::the_idle_limit_stays_in_the_status_bar_with_the_bench_panel_closed` |
| 실행 설정 창의 [시작] `쓸 수 없음(DUT 프로필을 고르지 않음)` | 실행 설정 창 | 다음 동작 없음(새로 붙이지 않음). 같은 창의 DUT 프로필 행이 이미 한 걸음이다 | 없음 |
| `마지막 실행 다시 · DUT 프로필 또는 대상이 다름` | 실행 머리 단추 툴팁, 더 보기, 팔레트 | 다음 동작 없음(새로 붙이지 않음). 같은 도구 줄의 [실행…]이 지금 문맥으로 실행 설정을 연다 | 없음 |
| 선택한 폴더의 검사 결과 필요 | 팩 관리자 | 다음 동작 없음(새로 붙이지 않음). 같은 줄의 [폴더 검사]가 한 걸음이다 | 없음 |
| 프로젝트에서 고정하지 않은 팩 | 팩 관리자의 레지스트리 행 | 다음 동작 없음. 고정은 `hbstudio.toml`을 고치는 일인데, 팩 관리자에서 그 파일을 여는 사건이 없다. 이번에 만들지 않았다 | 없음 |
| 벤치 `낡음`(오류로) | 상태 표시줄의 벤치, 벤치 패널 단추 | 다음 동작 없음. 엔진의 새 관찰로만 풀리고, 사람이 관찰을 부르는 동작이 없다 | 없음 |
| 설명서 없음 | 도움말 메뉴 | 다음 동작 없음. 바깥의 일(앱 폴더에 싣기)이다 | `flow::welcome::the_manual_opens_from_the_app_folder_or_says_why_not` |

2. **목표 2.** `flow::notices::the_list_reads_every_kept_notice_line_by_line_and_copies_it_whole`가 본다: 알림 셋이 새것부터, 세 줄 알림이 세 행, 상한 + 3이면 `버린 알림 3건`과 행 100, [복사]가 세 줄 전체를 클립보드에 넣음, 다음 동작.
   - `start::status::pressing_the_message_item_opens_the_notice_list_and_marks_all_seen`가 본다: 항목 누름 → 목록, 모두 본 것, Escape, 명령으로 다시 열기.
3. **목표 3.** `flow::signals`의 시험 넷이 본다.
   - 무장한 벤치에서 왼쪽 영역을 닫아도 줄이 남고, 누르면 벤치 패널이다. 60초 전 알림은 한 번이다.
   - 일시 정지 줄을 누르면 실행 패널이다.
   - `ask`를 기다리면 수가 1이고, 누르면 실행 패널이며, 기다림과 `answering: None`이 그대로다(답하지 않음).
   - `each_wait_for_a_person_is_a_signal_with_its_panel`이 일곱 상태와 그 수 7건을 본다.
4. **목표 4.** 같은 시험이 부르는 자리를 센다(`Assembly::taskbar_flashes`): 활성 창은 0, 비활성 창에서 새 기다림 1, 실행 끝 2. 실제 깜박임은 소유자 확인이다.
5. **목표 5.** `flow::welcome`의 셋이 본다.
   - 언어가 설정 10을 쓰고 창이 곧 따른다.
   - 예제 뒤 안내의 세 걸음이 각 창이나 패널을 열고, 아무 실행도 시작되지 않으며, 안내를 닫을 수 있다.
   - 설명서의 두 이유와, 있을 때 여는 것.
6. **목표 6.** `hbs_view_problems` `tests/problems/flow.rs`의 둘과 `src/filter.rs`의 단위 시험이 본다: 깊이 0/1/2, 자기 층, 0건 층과 쓸 수 없는 층, 두 범위의 거름 결과와 숨은 수, 대소문자, 거름이 꺼지면 줄 없음.
7. **정직성.**
   - 지운 이유, 낱말, 확인 창은 없다.
   - 바뀐 글은 저장 안 됨 알림 하나다(파일 이름을 더 말한다).
   - 메시지 항목은 누르면 목록이 열린다. 알림은 사라지지 않고 목록에 남는다.
   - 다음 동작은 모두 창, 항목, 파일, 패널을 열 뿐이다. 무장, 허용, 답, 시작은 사람이 그 창에서 누른다.
8. **핵심 gate.** PASS(아래).

## 설계 결정과 이유

- **신호를 넷째 항목으로 둔 것.** `STATUS_ITEMS` 셋은 계약 49의 fixture라 그대로 두었다. 항목의 줄마다 누를 자리가 있게 `ItemActivated { line }`로 바꿨다.
- **다음 동작이 없는 이유는 짓지 않았다.** 위 표에 까닭을 적었다.
- **설명서의 자리.** 앱 폴더(= 엔진 폴더)의 `manual\README.md`로 정했다. 확정은 리드가 한다(요청 2).
- **안내를 보이는 방법.** 예제를 연 뒤 환영 쪽을 앞으로 가져오면 예제 탭이 뒤로 가서 `실행: 실행 시작`이 예제를 못 집는다. 기존 시험 `run::real::welcome_creates_a_benchless_example…`이 이것을 잡았다. 그래서 예제 탭은 앞에 두고 안내는 환영 쪽에 세웠다. 소유자가 보고 바꾸자고 할 수 있다.
- **거름 글.** "글자 그대로"는 부분 문자열이고, 대소문자를 바꾸지 않으며, 패턴이 아니다. 탐색의 태그 거르기와 같은 읽기다.
- **유휴 한계 알림의 문턱.** 60초 코드 상수(`IDLE_LIMIT_WARNING`)다.
- **유휴 한계 알림의 언어.** 패널의 그때 언어 글이다. 창의 언어를 바꿔도 그 알림은 바뀌지 않는다.
- **`HostMessage::setting`의 꼴.** `Option<u8>`로 두었다. `usize`면 `Refused`의 오류 크기 lint에 걸린다.

## gate 출력
```
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 2659 file(s) from 80 dep-info file(s); all among the files the scans cover, every .rs file scanned with its crate; 555 compile-time read(s) of files outside their crate, each named in its source (not checked for the unresolved readers [hbs_bench])
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, links, vendor, layers, scans, dependencies, clippy, tests)
```

## 계약과 다른 점, 남은 것

- **새 명령 둘의 키 정책.** `hbstudio.view.notices`와 `hbstudio.help.manual`(정책 `자유`, 키 없음)을 `COMMAND_KEY_POLICIES`와 손 사본 `src/fixtures/keys.rs`의 `FREE`에 더했다. 원본 `docs/interfaces/hbs_keymap.md` 12.2는 범위 밖이라 고치지 않았다(요청 1).
- **메뉴 fixture.** `src/fixtures/part1.rs`의 도움말 메뉴에 `설명서` 행을 더했다(목표 5c). `보기: 알림 목록`은 팔레트에만 있고 메뉴 행은 없다.
- **`ux.md`의 [요구]로 남긴 줄.**
  - 1절 "2단계의 조립은 상태 표시줄 항목 셋을 둔다": 넷째 「신호」는 [출발점]으로만 적었다.
  - 2.2절 무장 상태 행.
  - 2.1 대응표의 문제 행과 첫 실행 행: 거름, 다음 걸음, 언어 줄을 반영하지 않았다.
  - 어느 줄도 바꾸지 않았다(요청 3).
- **다음 동작을 아직 안 붙인 자리.**
  - 같은 `DUT 프로필을 고르지 않음`을 보이는 원문 뷰 진단 띠, 단계·다이어그램·명령 패널의 빈 상태.
  - 대화 머리의 에이전트 메뉴 항목(꺼진 이유).
  - 팩 관리자의 고정하지 않은 팩.
- **GUI 그림.** 장면 도구로 `uc01-welcome` ko/dark/0을 찍으려 했다. `Capture requires a Size { 1400px × 860px } viewport, got Size { 644px × 492px }`로 멈췄다. UXR-VIS와 같다. 그림은 없고 띄운 창도 남지 않았다. 창 없는 시험으로 닫았다.

## 의존성과 lock 변경

- `crates/hbstudio/Cargo.toml`: `[target.'cfg(windows)'.dependencies] windows`의 features에 `Win32_UI_WindowsAndMessaging`을 더했다(허락된 보호 경로).
- `Cargo.lock`과 `vendor\`는 바뀌지 않았다.

## 문서에 고칠 것

- `docs/interfaces/hbs_keymap.md` 12.2 「보기와 이동」 행: `hbstudio.view.notices`, `hbstudio.help.manual`(자유)을 더한다.
- `docs/interfaces/hbs_station.md` 243줄의 `저장 안 됨 · 벤치 또는 DUT 프로필`은 이제 `저장 안 됨 · {파일 이름들}`이다.
- `docs/spec/functional-spec.md`에 더할 기능: 알림 목록과 복사, 이유의 다음 동작, 상태 표시줄 신호, 작업 표시줄 깜박임, 환영의 언어 줄과 다음 걸음, 도움말 설명서, 문제 패널의 거름과 프로젝트 행의 깊이.
- `docs/architecture/code-map/app.md`에 더할 것:
  - `hbstudio/src/assembly_flow.rs`, `notice_list.rs`, `next_action.rs`
  - `hbs_view_problems/src/filter.rs`
  - `app_window::flash_taskbar`
- `docs/manual/`(설명서): 알림 목록, 신호, 환영의 언어를 적는다.

## 리드에게 요청

1. `hbs_keymap.md` 12.2에 새 명령 둘을 더하는 계약 변경(물결 2의 키 표 꾸러미에 묶어도 된다).
2. 설명서를 앱 폴더에 실을지와 자리. 이 꾸러미는 `<앱 폴더>\manual\README.md`(엔진과 같은 폴더)를 찾는다. 싣는다면 `ops\build-app.*`에서 `docs\manual`을 그 자리로 복사한다.
3. `ux.md`의 [요구] 세 줄(1절 「항목 셋」, 2.2절 무장 상태, 2.1의 문제·첫 실행 행)을 이 동작에 맞춰 고칠지.
4. 새 글의 낱말을 언어 꾸러미가 봐 주기 바란다.
   - `거름 켬 · 숨은 진단 {n}건`
   - `사람의 답을 기다림 · {n}건` / `Awaiting operator answer · {n}`
   - `알림 {n}건 · 기록 상한 {m}건`
   - `벤치 패널로 가기`, `설정 열기`, `다음 걸음`, `안내 닫기`
   - 환영 쪽의 기존 문장 `…디버깅합니다.`는 합쇼체다.
5. 같은 이유를 보이는 남은 자리(원문 뷰 띠, 단계·다이어그램·명령 패널의 빈 상태, 팩 관리자의 고정하지 않은 팩)에 다음 동작을 붙일 꾸러미가 필요한지.

## 확인하지 못한 것

- **저장 안 됨 알림의 실제 경로.** 사전 점검에서 실제로 나는 `저장 안 됨 · {파일}` 알림(파일 이름과 다음 동작)을 그 길로 보는 시험이 없다. 목록에서 동작이 도는 것만 손으로 넣은 알림으로 본다.
- **실제 깜박임.** Win32 창에서는 소유자 확인이다.
- **눈으로 보는 확인.** 그림이 없다. 알림 목록 폭, 거름 줄, 환영 쪽 언어 줄과 안내의 배치는 소유자 확인이다.
- **AI 조작 카드의 실제 기다림.** 대화 모델에서 카드가 실제로 기다리는 장면의 통합 시험은 없다. 순수 함수 `waits_in`으로만 본다.

REPORT UXR-FLOW 077577843f616d0e158b8a28816ea331fed176bf gate=PASS
