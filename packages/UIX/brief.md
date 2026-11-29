# UIX 화면 다듬기 (소유자 지시, Codex 세션 하나가 통째로, 끝에 한 번 리뷰, G)

## 문제

소유자가 소스 빌드의 앱(`ops\build-app.ps1`이 꾸린 `target\app\hbstudio.exe`)을 처음 띄워 보고 말했다(2026-11-29, 말 그대로): "GUI가 너무 허접한데? 이게 완성된거야?" 지적은 넷이다(말 그대로).

1. "일단 최상단 메유에 File, Edit, ... 등 이런 버튼이 가로로 나열되고 누르면 아래로선택지가 나오게끔 zed 를 참고해서 구현해야지. Preference 이런거. 지금 아에 안되어있잖아."
2. "left side 에도 열린 프로젝트의 트리를 보여주는것처럼 프로젝트에 포함된 TC나 명령어같은걸 보여줘야지. 지금은 Bench Setup, Choose bench file 이런게 정렬도 안되어 있고 옆으로만 쭉 나열되어있는데 이게 허접하다는거야."
3. "그리고 각 버튼이 그냥 zed gui를 참고한 느낌이 전혀 보이지않아. 그냥 console 프로그램 느낌이 나고 모더한 느낌이 안나 예를들어 지금떠있는 .hbt, CSV, step, Diagram 이런것도 해당 버튼 칸에 알맞게 뜨지않고 글씨체도 별로고 버튼간 구분도 세련되지않고, 그리고 짤린부분도 많고 그냥 초등학생 수준인거같아."
4. "각 버튼들에 대해서 입체감이 부족해. 입체감이 떨어져서 세련된 느낌이 안나고 옛날 구식 콘솔 느낌이나. 개선이 필요할듯."

까닭: 지금까지 화면은 창 없는 gpui 시험으로만 확인했고, 실제 창을 눈으로 보고 다듬은 사람이 없었다. 소유자는 주도 세션의 설계안을 승인하고 이 일을 지금 떠 있는 Codex 세션에 통째로 맡겼다. 결정은 `D:\hbstudio\docs\adr\0051-ui-overhaul-in-one-codex-session.md`(누가, 어떻게, GUI 실물 확인)와 `D:\hbstudio\docs\adr\0052-screen-design-menu-bar-tree-and-depth.md`(화면 설계)다. 확정 설계안은 `D:\hbstudio-wt\coord\packages\UIX\design.md`다.

## 목표

1. 확정 설계안(`design.md`)을 구현한다: 메뉴 막대, 종류별 프로젝트 트리, 영역마다 패널 하나와 상태 표시줄 아이콘, 입체감 있는 단추와 층, 공통 모양(단추 네 가지, 나뉜 고르기, 잘림 없음, 실은 글꼴, Zed 밀도), 쓰임새 UC-1~UC-14의 화면.
2. 영어가 기본이다(소유자 지시 "사용 언어는 영어를 기본으로 진행해줘."). 앱의 기본 화면 언어는 지금처럼 `en`이다. 화면마다 영어 판을 먼저 맞추고(글 길이, 잘림, 정렬), 한국어 판도 같은 기준으로 맞춘다. 설계안 그림의 글은 한국어 판이고, 영어 글은 `docs/spec/ux.md`와 설명서의 화면 글 대조표의 짝이다.
3. 실물로 확인하는 길을 만든다(아래 「GUI 실물 확인」). 화면마다 상태를 꾸며 여는 개발용 장면 창과, 그 창을 찍는 명령 하나. 리뷰가 같은 명령으로 같은 그림을 다시 얻을 수 있어야 한다.
4. 문서를 바뀐 화면에 맞춘다: `docs/spec/ux.md`(2절의 영역과 제목 표시줄, 3절의 낱말은 그대로, 7.1절의 키는 그대로, 9절의 글꼴과 모양), `docs/design/10-ui.md`, 계약 문서(`hbs_ui.md`, `hbs_shell.md`, 바뀐 뷰의 `hbs_view_*.md`, `hbstudio.md`, 모델을 고쳤다면 그 문서), 사용자 설명서(`docs/manual/README.md`의 바뀐 화면 절. 사진 `docs/manual/images/`는 고치지 않는다), 코드 지도(`docs/architecture/code-map/`), 기능 사양서(`docs/spec/functional-spec.md`), `docs/architecture/dependencies.md`(글꼴 자산과 OFL 1.1), `crates/hbs_ui/NOTICE.md`.

## 필독

- `D:\hbstudio-wt\g1\AGENTS.md`(Rev 20. 4절의 「GUI 실물 확인」)
- ADR 0051, ADR 0052, 그리고 ADR 0046(각진 모서리)과 ADR 0050(토글 스위치)
- `D:\hbstudio-wt\coord\packages\UIX\design.md` 전체
- `docs/spec/ux.md` 2·3·7·9절, `docs/spec/zed-reference.md`(Zed 본보기의 원천. Zed의 GPL 소스는 열지 않는다, `quality-rules.md` LC-2)
- `docs/interfaces/hbs_ui.md`, `docs/interfaces/hbs_shell.md`, `docs/interfaces/hbstudio.md`
- 코드 지도 색인 `docs/architecture/code-map/README.md`와 `app.md`

## 판단 (주도 세션)

1. **모양과 배치만 바꾼다.** 기능, 상태 낱말(`ux.md` 3절), 꺼진 이유, 「알 수 없음」, 출처와 원천, 계획과 실행의 구분, 키(`ux.md` 7.1절), 안전 제어(안전 상태로와 `Ctrl+Shift+F12`가 늘 닿는 것)는 그대로다. 지금 있는 명령은 메뉴, 팔레트, 키 어디서든 계속 닿는다. 새 기능은 설계안이 [새]로 표시한 것뿐이다.
2. **Help 메뉴.** 키 목록과 hbstudio 정보는 앱 안의 화면이다. 설명서 열기가 다른 프로그램(브라우저 같은 것)을 띄워야 하면 넣지 않고 보고한다(`AGENTS.md` 4절).
3. **프로젝트 트리의 내용**은 이미 있는 분석과 프로젝트 스냅샷에서만 짓는다. 이름에서 뜻을 짐작하지 않는다. 읽지 못한 것, 낡은 것은 지금 규칙의 낱말로 보인다.
4. **글꼴.** IBM Plex Sans KR(화면 글)과 D2Coding(편집기)을 공식 출처에서만 받는다: IBM의 `IBM/plex` 저장소의 배포물이나 Google Fonts, NAVER의 `naver/d2codingfont` 저장소의 배포물. 받는 것은 worktree `target\` 아래에서 하고, 쓰는 파일만 저장소에 넣는다. 무게는 필요한 것만이다. 보고에 출처 URL, 판, 파일마다 sha256과 바이트 수, 실행 파일 크기의 변화, 라이선스 본문을 둔 자리를 적는다. 글꼴 이름이나 글꼴 고르기 설정은 두지 않는다(`quality-rules.md` ST-3). 다른 글꼴이나 다른 출처는 쓰지 않는다.
5. **한 곳에서.** 밀도(행 높이, 여백, 단추 크기), 단추의 종류와 층, 그림자, 모서리(ADR 0046, ADR 0050)는 키트(`hbs_ui`)가 정하고 뷰와 조립은 키트의 부품을 쓴다. 색은 One 테마 토큰에서 온다. 새 색 값이 필요하면 `theme.rs` 한 곳에 두고 까닭을 보고한다.
6. **Zed 본보기.** 배치, 밀도, 단추와 떠 있는 면의 모양은 Zed를 따른다. 원천은 `zed-reference.md`와 Zed의 공개 문서다. Zed의 GPL 크레이트는 의존하지도, 열지도, 옮기지도 않는다(LC-2). gpui(Apache-2.0, 고정 커밋)의 소스와 예제는 읽어도 된다.
7. **차례.** 아래 차례로 하고, 단계마다 커밋 하나 이상을 남긴다(메시지 `UIX: <단계> <요약>`). 단계가 끝나도 멈추지 않고 다음으로 간다. 중간 리뷰는 없다(ADR 0051 결정 2).
   1. V: 개발용 장면 창과 찍는 명령(아래 「GUI 실물 확인」). 지금 화면을 먼저 찍어 기준 그림으로 둔다.
   2. K: 키트의 모양: 단추 네 가지, 나뉜 고르기, 층과 그림자, 입체감, 글꼴, 밀도, 줄임과 툴팁.
   3. T: 제목 표시줄과 메뉴 막대.
   4. D: 영역마다 패널 하나, 패널 머리 줄, 상태 표시줄 아이콘.
   5. P: 프로젝트 트리(종류별과 폴더).
   6. S: UC-4~UC-14 화면별 다듬기.
   7. Doc: 문서.
8. **범위 밖이 필요하면** 멈추지 말고 `status.md`(아래)의 「막힘」에 적고, 그 항목만 미루고 나머지를 계속한다. 끝 보고의 「리드에게 요청」에 모은다.

## GUI 실물 확인

ADR 0051 결정 3과 `AGENTS.md` 4절의 예외다. 이 꾸러미에서 허락한다. 조건은 아래뿐이다.

- **띄우는 것.** 이 worktree(`D:\hbstudio-wt\g1`)에서 지은 개발용 장면 창, 키트 견본 창(`crates/hbs_ui/examples/gallery`), 앱. 다른 프로그램은 띄우지 않는다.
- **앱의 자리.** 앱이 읽고 쓰는 자리(설정, 배치, 최근 폴더, 통전 기록부, 사용자 팩 자리)는 창 없는 시험처럼 worktree `target\` 아래의 자리로 바꿔 쥔다. 소유자의 앱 자료(`%APPDATA%`, `%LOCALAPPDATA%`의 hbstudio 폴더)를 읽거나 쓰지 않는다. 프로젝트는 `fixtures/`의 예제를 `target\` 아래에 복사한 사본이다.
- **실행.** 시뮬레이션만. 실장비, COM, HID, 벤더 DLL, 바깥 네트워크(글꼴 받기의 두 출처는 빼고), 실제 AI 에이전트는 금지다.
- **찍는 것.** 자기가 띄운 창 하나의 그림이다. 데스크톱 전체, 다른 프로그램의 창, 창 목록은 찍거나 읽지 않는다.
- **화면 상태.** 메뉴 펼침, 모달, 멈춘 실행 같은 상태는 앱 안의 명령과 동작으로 만든다. 키보드·마우스 입력 흉내(데스크톱 입력 합성)와 창 활성화는 하지 않는다.
- **그림.** worktree `D:\hbstudio-wt\g1\target\uix\shots\` 아래에 둔다. 커밋하지 않는다. 그림에 사용자 경로나 이름이 나오지 않게 한다.
- **끝.** 찍고 나면 띄운 창을 모두 닫는다. 화면이 잠겨 찍을 수 없으면 그 사실을 `status.md`에 적고 창 없는 시험으로 이어 간다.
- **보는 법.** 찍은 그림을 직접 보고 설계안과 견준다: 정렬, 잘림, 글꼴, 층과 입체감, 두 테마(One Dark, One Light), 두 언어(영어, 한국어).

## 범위

`scope.txt`의 경로다. 크레이트를 새로 들여야 하면(장면 창을 따로 두는 경우 같은 것) 뿌리 `Cargo.toml`, `Cargo.lock`, `tools/policy/layers.json`이 `protected`로 열려 있다(`tools/README.md`의 "Adding a crate"). 새 외부 크레이트는 `docs/architecture/dependencies.md`의 절차대로 허용 라이선스 안에서만 쓰고 보고에 적는다.

## 수용 기준

1. 설계안의 UC-1~UC-14와 공통 모양이 구현되었다. 보고의 표에 UC마다: 구현한 것, 설계안과 다른 점과 까닭, 그 UC를 보는 창 없는 시험, 찍은 그림의 파일 이름(영어·한국어 × One Dark·One Light).
2. 창 없는 시험이 새 구조를 본다: 메뉴 일곱과 그 항목, 키, 꺼진 이유가 팔레트와 같음. 영역마다 패널 하나와 상태 표시줄 아이콘으로 바꾸기. 종류별 트리의 묶음과 항목. 나뉜 고르기의 고른 칸. 단추와 떠 있는 면의 층과 그림자. 새 시험마다 잡을 변이를 보고에 적는다.
3. 잘림이 없다: 기본 글자 크기에서 영어와 한국어로, 주 창의 단추와 탭과 메뉴 글이 잘리지 않음을 시험이 본다. 목록과 트리의 줄임에는 툴팁이 있다.
4. 실은 글꼴로 그린다(시험이 그린 글의 글꼴 이름을 본다). 판단 4의 기록이 보고에 있다.
5. 지금 있는 명령, 키, 상태 낱말, 꺼진 이유, 안전 제어가 그대로다. 바뀐 시험은 무엇을 왜 바꿨는지 적는다.
6. 명령 하나로 장면 창들을 띄우고 찍어 `target\uix\shots\`에 다시 만든다. 그 명령과 걸리는 시간을 보고에 적는다.
7. 목표 4의 문서가 고쳐졌다. 절 제목을 바꿨으면 그 절로 가는 링크도 고쳤다.
8. 끝에 핵심 gate PASS.

## 추측 금지

- 설계안에 없는 기능, 낱말, 키를 더하지 않는다. 설계안과 계약이 다르면 계약(낱말, 키, 정직성)이 이기고, 다른 점을 보고한다.
- Zed의 치수를 GPL 소스에서 읽지 않는다. `zed-reference.md`에 없는 값은 우리가 정한 값으로 적는다([출발점]).
- 실물이 설계안과 맞는지의 최종 판단은 리뷰와 소유자의 몫이다. 보고에는 본 것과 남은 것을 그대로 적는다.

## 진행 기록과 보고

- 진행 기록: `D:\hbstudio-wt\coord\packages\UIX\status.md`. 단계가 끝날 때마다 고친다: 단계, 커밋, 한 것, 「막힘」, 다음 단계. 이 파일과 `report.md`가 이 꾸러미에서 네가 조율 폴더에 쓰는 파일이다.
- 끝 보고: `D:\hbstudio-wt\coord\packages\UIX\report.md`(`AGENTS.md` 8절의 꼴. 수용 기준 1의 표, 6의 명령, 소유자가 실물로 볼 것의 목록을 더한다). 마지막 줄 `REPORT UIX <커밋> gate=PASS|FAIL`.
- 커밋 메시지는 영어로, 핵심 내용만 쓰고 귀속 줄(Co-Authored-By 같은 것)을 넣지 않는다(소유자 지침 2026-11-29).

## 추가 1 (확정 견본, 주도 세션, 2026-11-29)

소유자가 입체감 견본과 화면 전체 견본을 리뷰하고 확정했다: "이걸로 확정하고 구현/개선 진행시켜줘." 결정은 `D:\hbstudio\docs\adr\0053-confirmed-screen-mock-depth-setting-and-defaults.md`다(main `8f8ff0f`. 네 가지는 `f67aa0a`에서 시작했다. 그 기록과 아래 파일을 읽는다). V 단계를 커밋했으면 K 단계부터 끝까지 이어 간다.

1. **확정 견본이 본보기다.** `D:\hbstudio-wt\coord\packages\UIX\ui-mock.html`(6판, 화면 전체)과 `D:\hbstudio-wt\coord\packages\UIX\button-depth.html`(입체감 넷)의 HTML·CSS 원본을 읽고 따른다. `design.md`의 그림과 다르면 견본이 이긴다. 견본은 웹 페이지라 다른 프로그램(브라우저)으로 띄우지 않는다. 원본의 배치, 층, 그림자 값, 구역, 크기 비율(글자 크기에 곱한 배수)을 키트로 옮긴다. 견본의 영어 낱말은 예시다. 앱의 낱말과 꺼진 이유는 `ux.md`의 어휘다.
2. **설정과 기본값(ADR 0053 결정 2).** 새 설정 「단추 입체감」: 설정 파일의 키 `button_depth`, 값 `flat`, `bevel`, `soft_shadow`, `gradient`, 비었을 때 `soft_shadow`, 곧 적용. 설정 창의 모양(Appearance) 범주에 둔다. 테마 모드(`theme_mode`)는 비었을 때 `dark`(One Dark). UI 글꼴 크기는 비었을 때 14. 잘못된 값은 지금의 설정 규칙(`quality-rules.md` ST-6, 2장의 잘못된 모양 설정)대로 원문과 이유를 보이고 기본값으로 그린다. 기본값이 바뀌어 깨지는 시험은 기대를 새 기본값으로 고치고 보고에 적는다.
3. **정보 구역, Details, 글자 세 단계(결정 3·4).** 모든 화면에 적용한다. 견본의 Run setup, Command 패널, Run and debug, Pack manager, 설정 창, 슬롯 보기, 다이어그램, CSV 보기가 그 꼴의 예다.
4. **왼쪽 트리(결정 5), 다이어그램(결정 6), 슬롯 보기(결정 7), CSV 보기(결정 8).** 견본대로다. 트리의 구역 머리 (i)의 글, 벤치 파일은 벤치 패널, 그 밖의 파일은 폴더 보기만. CSV 표는 지금의 변환 결과를 표로 보이는 것이고 변환의 규칙과 거부 낱말은 그대로다.
5. **문서(소유자 지시 "문서들도 같이 업데이트 필요함").** 목표 4의 목록에 더해, 바뀐 화면과 설정을 말하는 모든 문서를 맞춘다.
   - `docs/architecture/quality-rules.md` 2장: 설정 표(6·7의 비었을 때, 새 설정 12와 키 `button_depth`), ST-3의 예외(ADR 0053), 키 표.
   - `docs/spec/ux.md`: 2절(영역, 제목 표시줄과 메뉴 막대, 프로젝트 패널, 단계·다이어그램·CSV 보기), 9절(글꼴, 층과 입체감, 구역, 글자 세 단계, 밀도), 11절(설정).
   - 설계 10장(`docs/design/10-ui.md`, protected): 화면별 표를 새 화면에 맞춘다.
   - 계약 문서: `hbs_ui.md`(단추 네 가지와 입체감, 나뉜 고르기, 떠 있는 면, 구역, 글꼴), `hbs_shell.md`(메뉴 막대, 영역과 상태 표시줄), `hbs_workspace.md`(설정 키와 기본값), 바뀐 뷰의 `hbs_view_*.md`, `hbstudio.md`.
   - 사용자 설명서 `docs/manual/README.md`: 처음 띄우기와 화면 언어, 화면 둘러보기(영역, 패널 바꾸기), 제목 표시줄과 메뉴, 상태 표시줄, 탐색(왼쪽 트리), 단계와 다이어그램(슬롯 보기), CSV 형식으로 보기, 실행 설정, 설정 창, 화면 글 대조표.
   - 기능 사양서 `docs/spec/functional-spec.md`, 코드 지도 `docs/architecture/code-map/`, 저장소 첫 화면 `README.md`와 `README.ko.md`의 화면 설명, 문서 목차 `docs/README.md`·`docs/README.ko.md`.
   - 설명서 사진 `docs/manual/images/`: 커밋하지 않는다. 대신 장면 창으로 같은 자리의 새 후보 그림을 `D:\hbstudio-wt\g1\target\uix\manual\`에 만든다(fixture 사본 프로젝트, 사용자 경로와 이름이 보이지 않게). 사진을 바꿀지는 끝 리뷰에서 소유자가 정한다. 그 목록(사진 파일 이름, 설명서의 자리, 후보 파일)을 보고에 적는다.
   - 결정 기록(`docs/adr/`)과 이어받기 안내(`docs/process/`)는 고치지 않는다(주도 세션).
6. **범위.** `scope.txt`에 `docs/architecture/quality-rules.md`, `README.md`, `README.ko.md`, `docs/README.md`, `docs/README.ko.md`를 더했다.

## 추가 2 (두 세션으로 나눔, 주도 세션, 2026-11-29)

소유자가 Codex 세션 하나를 더 열고 지시했다(말 그대로): "codex 세션 하나 더열었어. astra 6.2 ultra 세션이고, 두개의 codex 세션 사용해서 병렬로 진행할 수 있으면 진행해줘." 화면 다듬기를 둘로 나눈다. 새 꾸러미 UIX-B(다른 Codex 세션, worktree `D:\hbstudio-wt\g2`, 지시 `D:\hbstudio-wt\coord\packages\UIX-B\brief.md`)가 화면의 내용(뷰 크레이트)을 맡고, 이 꾸러미는 뼈대를 맡는다. 경계는 UIX-B 지시의 「맡는 것」 표다.

1. **이 꾸러미가 맡는 것.** 키트 `hbs_ui`, 셸 `hbs_shell`, 조립 `hbstudio`(장면 창 포함), 설정(`hbs_view_settings`, `crates/hbs_workspace/src/settings.rs`와 설정 시험), 환영 `hbs_view_welcome`, 모델 `hbs_station`·`hbs_runs`·`hbs_assist`, 그리고 공통 문서(`ux.md`, 설계 10장, `quality-rules.md`, 설명서, 기능 사양서, 코드 지도, README, 문서 목차)와 맡은 크레이트의 계약 문서. `hbs_workspace.md`는 설정의 절만 고친다.
2. **고치지 않는 것.** UIX-B가 맡은 뷰 크레이트(`hbs_view_explorer`, `source`, `steps`, `diagram`, `command`, `run`, `results`, `monitor`, `bench`, `packs`, `review`, `conversation`, `problems`, `dut`)와 그 계약 문서, `hbs_workspace`의 설정 밖의 파일. V 단계에서 이미 고친 것은 그대로 두고, 그 뒤로는 고치지 않는다. 그쪽이 필요하면 `status.md`의 「막힘」에 적는다.
3. **차례.** K 단계(키트 부품: 단추 네 가지와 입체감 넷, 나뉜 고르기, 떠 있는 면, 구역 부품, 글자 세 단계, 글꼴, 밀도, 줄임과 툴팁)를 먼저 끝내고 커밋한다. 그때 `status.md`에 「K 끝: <커밋>」을 적는다. 주도 세션이 그 커밋을 UIX-B에 합친다. K의 공개 부품과 쓰는 법은 `hbs_ui.md`에 바로 적는다(UIX-B가 그것을 읽고 쓴다). 그다음 T(제목 표시줄과 메뉴 막대), D(영역, 패널 머리, 상태 표시줄), 설정(입체감과 기본값), 환영을 한다.
4. **장면 창.** UIX-B도 이 꾸러미의 장면 창과 찍는 명령을 쓴다. UIX-B의 화면을 찍을 장면이 더 필요하다고 주도 세션이 알리면 장면을 더한다.
5. **문서 단계(Doc)는 마지막에.** 코드 단계를 다 끝내면 커밋하고 `status.md`에 「Doc 기다림」을 적고 턴을 끝낸다. 주도 세션이 UIX-B의 끝 커밋을 이 가지에 합친 뒤 알린다. 그때 UIX-B 보고의 「문서 몫」과 함께 공통 문서를 고친다.

- 범위의 base를 V 커밋 `3ebc42f`로 옮겼다(주도 세션). 경계(추가 2)에 맞춰 범위에서 UIX-B의 뷰 크레이트를 뺐고, `hbs_workspace`는 설정 파일과 설정 시험만 남겼다. V 단계가 고친 `hbs_view_explorer/src/view.rs`는 그 base 아래에 있다.

## 추가 3 (설정 12의 범위, 주도 세션)

- 물음(설정 12를 넣으면 범위 밖의 fixture와 계약 시험이 컴파일되지 않음)의 답: `scope.txt`에 `crates/hbs_workspace/src/fixtures/settings.rs`, `crates/hbs_workspace/tests/surface/contract27/settings.rs`, `crates/hbs_workspace/tests/fixture/contract27.rs`, `crates/hbs_workspace/src/lib.rs`를 더했다. 설정의 몫이라 이 꾸러미가 고친다. `lib.rs`와 `tests/fixture/contract27.rs`는 UIX-B도 고칠 수 있는 파일이라 설정에 필요한 줄만 고친다.
- 설정 표와 대조하는 시험의 문서는 Doc 단계로 미루지 않는다. `docs/architecture/quality-rules.md` 2장의 설정 표와 키 표, `docs/interfaces/hbs_workspace.md`의 설정 절을 코드와 같은 커밋에서 고쳐 시험이 그 자리에서 통과하게 한다(둘 다 범위 안이다).

## 추가 4 (UIX-B가 넘긴 조립의 몫, 주도 세션)

UIX-B의 「막힘」(`D:\hbstudio-wt\coord\packages\UIX-B\status.md`)은 이 꾸러미의 파일이라 여기서 한다. T·D 단계와 함께 한다.

1. **장면.** 장면 창에 더한다: 변환할 수 있는 CSV 표(`fixtures/s7/csv/action-event.hbt`의 사본을 연 `.hbt` 탭의 [CSV]), 변환이 거부된 CSV 목록(예제 `boot.hbt`의 [CSV]), DUT 프로필 폼. 프로젝트 장면은 새 기본 트리(Test scripts, Commands, DUT profiles)에 맞춘다(UIX-B가 고친 탐색기는 프로젝트 상대 경로로 파일을 바로 보인다).
2. **보기 고르기 띠.** 테스트 파일 탭의 형식 띠(.hbt, CSV, Steps, Diagram)는 조립의 것이다. K의 나뉜 고르기로 바꾼다.
3. **고른 프로필.** 고른 DUT 프로필이 바뀌면 조립이 그것을 탐색기에 넘긴다(트리의 DUT profiles 구역의 「고름」 표시). 탐색기 쪽의 받는 자리는 UIX-B가 정한다. 둘의 접점은 `hbs_view_explorer.md`에 UIX-B가 적고, 조립은 그것을 부른다.

`scope.txt`에 `crates/hbs_workspace/tests/fixture/contract27a2.rs`도 더했다(설정 12의 값별 직렬화).

## 추가 5 (UIX-B의 중간 커밋을 합침, 주도 세션)

- 주도 세션이 UIX-B의 커밋 `2a5e28a0`을 이 가지에 합쳤다(merge 커밋 `f4dae03`). 그래서 `scope.txt`에 UIX-B의 경로를 더했다(합쳐 온 파일이 범위 밖으로 걸리지 않게). 그 파일들은 여전히 UIX-B의 몫이라 고치지 않는다.
- 할 일: (1) `ExplorerView::bind_context(&workspace_context, cx)`(UIX-B가 `hbs_view_explorer.md`에 적음)로 고른 DUT 프로필을 탐색기에 연결한다. (2) UIX-B의 장면 요청: 슬롯 보기와 다이어그램 장면에서 주 문서의 유효한 창 줄 하나를, 팩 관리자 장면에서 팩 하나를 앱 안의 명령으로 골라 Timeline, Selected, Details가 찍히게 한다. (3) 그다음 Doc 단계를 지금 시작한다. 네 몫의 문서와 공통 문서를 이 가지의 지금 코드에 맞춘다. UIX-B의 남은 몫은 그 끝 커밋이 합쳐진 뒤 그 보고의 「문서 몫」으로 더한다. (4) 끝 보고는 UIX-B의 끝을 합친 뒤에 쓴다. 그 전까지는 「Doc 진행, UIX-B 끝 기다림」을 `status.md`에 적고 턴을 끝낸다.

## 추가 6 (UIX-B 끝, 남은 것을 이 꾸러미가 마무리, 주도 세션)

UIX-B가 끝 보고를 썼다(`D:\hbstudio-wt\coord\packages\UIX-B\report.md`, 커밋 `53f5d707d2f03873040d20d5d2afac3652d0137a`, 핵심 gate는 이 꾸러미의 조립 시험 여섯으로 실패). UIX-B는 끝났으므로 남은 것은 모두 이 꾸러미가 한다. 그 보고의 「계약과 다른 점, 남은 것」, 「최종 조립 시험 실패」, 「문서 몫」, 「리드에게 요청」을 끝까지 읽는다.

1. **합치기.** 하던 것을 커밋한 뒤 `git merge --no-ff 53f5d707d2f03873040d20d5d2afac3652d0137a`로 이 가지에 합친다(메시지 영어, 귀속 줄 없이). 충돌이 나면 `git merge --abort` 하고 `status.md`의 「막힘」에 적는다. 손으로 풀지 않는다.
2. **조립 시험 여섯.** 그 보고의 표대로, 시험의 기대를 새 화면(기본 Tests 트리와 상대 경로 행, Selected에 든 다이어그램 설명, `TestFormatView::csv_frame`의 실제 CSV 표)에 맞춘다. 무엇을 보고 무엇을 잡는지는 바꾸지 않는다. `assembly.rs`의 글꼴 설치 오류 글은 두 언어 규칙(`one_language` 시험)을 지키게 고친다.
3. **모니터의 열.** 확정 견본(UC-10)대로 값, 출처, 원천, 시계와 구간, 나이를 따로 된 열로 보인다. 글의 낱말은 그대로다. `hbs_station`의 값 글을 조각마다 짓는 함수를 내고, 모니터(`hbs_view_monitor`, UIX-B가 끝나 이 꾸러미가 고친다)가 그것을 쓴다. 목록 값이나 모르는 원문이 열을 깨지 않게 한다.
4. **긴 상태 칩.** 통전 기록부처럼 긴 상태 글은 키트의 `StatusLabel`이 패널 안에서 여러 줄로 감기게 한다(잘림 없음).
5. **장면과 그림.** 남은 장면 요청(추가 4·5)을 마치고, 모든 장면을 영어·한국어 × One Dark·One Light로 다시 찍는다. UIX-B 쪽 화면도 이 가지의 장면으로 찍는다.
6. **문서와 끝 보고.** 이 꾸러미의 몫과 UIX-B 보고의 「문서 몫」으로 공통 문서를 마무리하고(추가 1의 5), 끝 보고를 쓴다. 끝 보고에는 두 꾸러미의 화면 표(수용 기준 1)를 함께 두고, 설명서 사진 후보 목록을 넣는다. 끝에 핵심 gate PASS.
