# UIX-B 진행

## fix-6 완료 · 7cb5c6f2

- 최종 커밋 `7cb5c6f2891a256443065d254ee3f369be71c855`. G7②는 주도 세션 지시로 이번 회차에서 제외했다. 이의 아님, 키트 선택지 필요로 남김. 다른 G 항목은 구현했다.
- 뷰·워크스페이스 15개 크레이트 시험 927개와 Clippy, G1의 세 가지 글꼴 크기 화소 시험, 기본·확대 도구 줄 조립 시험 통과. 실제 장면 33장을 촬영했다. [G1~G8 보고](report.md)
- 핵심 gate FAIL. 조립 시험은 379개 통과, 2개 실패다. 대화 칩의 `줄 4–5`와 Inspect의 `테스트`를 찾는 기대 문구를 UIX에서 갱신한다. [최종 gate](../../../g2/target/fix6-core.log)

## fix-6 · G1~G8

- 뷰 첫 커밋 `f0427972`. UIX의 G1·G3 키트 `4a072a67`를 `4868e6ea`에서 충돌 없이 합쳤다. 새 +4 그림에서 Params 전문과 CSV 밑줄, 팩 이름과 진단 수, Steps·다이어그램·팩 상세 막대를 확인했다.
- G7 결과 이력의 남은 빈자리는 공통 Tree가 열린 자식이 없는 평면 목록에도 넣는 펼침 화살표 칸이다. 주도 세션이 G7②를 이번 회차에서 제외했다. 이의 아님, 키트 선택지 필요로 남김. 소유자 확인의 경미 목록으로 넘긴다.

## 마지막 고침 완료 · d98a5b46

- 최종 커밋 `d98a5b46c4125689be363597e1b1b484ea33bc9f`. `dc896ddf`를 합친 뒤 1400 DIP +4에서 폴더·파일·범위와 팩 상태가 함께 보임을 확인했다. [CSV 장면](../../../g2/target/uix/shots/uc04-csv-table-en-dark-zoom+4.png)
- 담당 15개 크레이트 시험 925개, Clippy, 1400·1600 DIP 조립 시험 및 언어 검사 통과. 12개 장면의 서로 다른 그림 57장을 촬영했다. 영어 Results는 준비 조건에서 멈췄고 한국어 두 테마는 촬영했다.
- 핵심 gate FAIL. 조립 시험 376개 통과·4개 실패. DUT 파일 이름, CSV 세부 열, 수동 줄의 예전 아이콘, 영어 `stopped` 기대값이다. UIX가 F17 머리 메뉴를 연결하고 조립에서 다시 확인한다. [보고와 문서 몫](report.md) · [gate 로그](../../../g2/target/fix5-final-core.log)

## 마지막 고침 · 2b559804

- 뷰와 계약 수정 `9aca3641`을 커밋하고 주도 세션이 알린 조립 커밋 `dc896ddf`를 `9c5c436e`에서 충돌 없이 합쳤다. 1400·1600 DIP의 실제 조립 시험 둘이 통과했다. +4 CSV 그림에서 `t… › a… › 1`과 `Product location (unverified)`가 함께 보인다. F19의 새 +4 세 장도 g2에서 촬영했다. [CSV +4](../../../g2/target/uix/shots/uc04-csv-table-en-dark-zoom+4.png) · [조립 시험](../../../g2/target/fix5-crumb3.log)

- 독립 항목 첫 커밋 `4e416105`. 주도 세션이 지정한 키트 `6e81b9d86bb0a2c83d74f6bfdf3ec8487badb2a8`를 `ae78fac5`에서 충돌 없이 병합했다. F1·F2·F13·F16을 연결하고 실제 장면과 함께 검증 중이다.
- F10 촬영 조립 인계. `hbstudio/examples/uix/scenes.rs`의 uc08-results 준비 조건이 영어 `stopped`를 찾고 있어 J61의 `Stopped` 화면에서 시간 초과했다. 한국어 장면 및 뷰 시험은 별도 확인한다.
- F17 조립 인계가 필요하다. 모니터 패널 머리의 기존 더 보기 메뉴는 `hbstudio/src/assembly_register.rs`의 `PanelHeader::more`로 연결한다. UIX-B가 `MonitorPanel::manual_limit_menu(&self, cx: &gpui::App) -> Option<hbs_ui::menu::MenuEntry>`와 `MonitorPanel::toggle_manual_limit(&mut self, window: &mut gpui::Window, cx: &mut gpui::Context<Self>)`를 낸다. UIX 조립에서 반환한 항목을 머리의 더 보기에 등록하고 실행 시 같은 패널의 토글을 부르면 된다. 시뮬레이션의 비활성 이유도 항목에 담는다.


## 세 번째 고침 완료 · 45da6acf

- 추가 키트 `b778af9f`를 `6a97ac6a`에서 충돌 없이 병합했다. 최종 뷰 커밋은 `45da6acf422947f06cfa40ff6a849802a3938446`다. Steps 코드 행과 오른쪽 위치, 두 Problems 트리의 빈 아이콘 칸, Explorer·Bench 설명 머리, Results의 근거 이름·시각 열을 연결했다. 확대 Steps의 상세 설명 높이도 조정했다.
- 담당 15개 크레이트 시험 922개와 Clippy 통과. 영어 확대 CSV 등 조립 시험 3개 통과. 24개 장면의 기본·확대·축소 116장을 확인하고 이 중 Steps·Problems 9장을 최종 소스로 다시 찍었다. [장면 색인](../../../g2/target/uix/shots/index.html)
- 핵심 gate FAIL. 조립 시험 370개 통과·9개 실패. J50 줄 위치 기대값 8개와 J53 프로필 행 표시 기대값 1개다. [결함별 근거와 문서 몫](report.md) · [핵심 gate](../../../g2/target/fix4-final-core.log)

## 추가 트리 키트 연결

- 인계 및 범위 base `b778af9fc52f29c0ba32cb8d2028217e5041ba1c`를 확인했다. `6a97ac6a16e1e9bde9fbaee42797d41d66870134`에서 충돌 없이 병합했다. 네 자리의 연결과 최종 검증을 진행한다.

## 세 번째 고침 · 추가 인계 전 기록

- 가지 `pkg/UIX-B`, 인계 전 커밋 `529d6b2e6afb887b06175e576f80eebe2db3404d`. 키트 `95fe5e16` 병합은 `29f5ad9a`, 뷰의 첫 고침은 `679366ac`, 도구 줄은 `356f5905`와 `320fcced`, 단계·다이어그램은 `fa872992`다. 변경을 모두 커밋했다.
- 주도 세션 통지를 기다리는 네 자리. J48은 Steps Rows의 내용 글꼴·구문 색과 오른쪽 위치 열, D3-N6은 Problems의 빈 아이콘 칸, B12·B3-N4는 Explorer·Bench의 흐린 설명 머리, D13은 Results 근거 이름의 흐린 글이다. Steps의 위치를 오른쪽 열로 옮겼고, 설명 머리의 문구와 근거 행의 일반 정보 아이콘 제거까지 반영했다. 다음 통지에서 지정한 커밋을 `--no-ff`로 합친 뒤 새 트리 자리에 연결한다.
- 담당 15개 크레이트 [시험 922개 통과, 실패·무시 0](../../../g2/target/fix4-own-prehandoff.log). [전체 대상 및 기능 Clippy](../../../g2/target/fix4-clippy-prehandoff.log) 통과.
- C2-N2와 J34. 팩 아이콘·상태 문구를 보호하고 팩 이름과 경로는 줄어든다. UI 18, 내용 19의 영어 소스 도구 줄에서 337·400·500 DIP의 왼쪽과 오른쪽 경계를 측정했다. 넓힐 때 빵부스러기가 실제로 늘어난다. 기본 폭에서 진단 수 옆의 현재 단계 공간도 [이 가지의 조립 시험](../../../g2/target/fix4-chrome-language.log)으로 확인했다. UIX 가지 확대 CSV의 실조립 시험은 주도 세션이 통합 뒤 확인한다.
- [기본·확대·축소 실물 104장](../../../g2/target/uix/shots/index.html). 104장의 PNG 헤더와 해시를 확인했다. 두 언어·두 테마 기본 96장 및 이 가지 장면이 지원하는 확대·축소 8장이다. 도구 줄·창 레인·계획 사슬에는 촬영 뒤의 조정을 다시 촬영한다. [번호별 작업 메모](../../../g2/target/uix/fix4-review-notes.md).
- [중간 핵심 gate](../../../g2/target/fix4-core-before-tree.log)는 조립 시험 367개 통과, 11개 실패였다. 그중 `fx_ui1b::chrome::the_editor_toolbar_reserves_space_for_scope_and_diagnostic_counts`와 `lang::panels::the_diagram_timeline_is_drawn_in_the_window_language`는 고친 뒤 각각 통과했다.
- 중간 gate의 다른 조립 시험 9개. 다음 8개는 영어 `Line 9`·한국어 `줄 9`를 기대하나 J50의 `line 9`·`9줄`을 받는다. `fx_ask2::a_person_answers_each_line_in_the_app_and_the_record_holds_the_answers`, `fx_replay::the_debug_keys_walk_a_plan_replay_of_the_test_file_by_the_replay_table`, `fx_replay::an_edit_makes_the_replay_stale_and_its_steps_are_refused_with_the_reason`, `fx_brk::the_list_and_the_gutter_show_and_change_the_same_breakpoints`, `fx_brk::debug::a_breakpoint_removed_in_the_list_awaits_the_engines_answer`, `fx_brk::debug::a_breakpoint_removed_in_the_list_is_gone_from_the_run`, `fx_live::the_halt_shows_what_the_test_holds_its_watch_and_the_runs_values`, `fx_ui2b::a_running_round_shows_its_loop_total_from_the_plan_of_the_run_s_bytes`. `fx_start::two_profiles_are_two_runs_and_the_worst_stands_first`는 여전히 한 문자열의 이름·상태·횟수를 찾는다. 뷰는 J53에 따라 머리 오른쪽에 완료 수/전체 수, 아래의 각 프로필 행에는 이름과 실제 상태를 별도 열로 그린다.
- 다음 검증은 키트 연결 뒤의 담당 시험·Clippy, 핵심 gate와 영향 장면 재촬영이다. 회차의 최종 보고는 이 단계가 끝나면 갱신한다.

## 세 번째 고침 · 46e83e37

- C2-N2. 영어 +4의 소스 도구 줄을 337·400·500 DIP에서 그렸다. 팩 상태의 왼쪽과 오른쪽이 모두 내용 칸 안이며 폭이 늘면 빵부스러기가 넓어진다는 회귀 시험을 통과했다.
- 주도 세션이 바꾼 범위 base `95fe5e16634567f087218ab2a91949938e205ec3`을 다시 읽었다. 기본 장면 96장을 찍고 Steps 역할 레인과 축 힌트의 겹침, 좁은 Run의 키 줄바꿈, 미검증 팩의 고정 상태 폭을 고쳤다. 키트 연결 후 담당 크레이트 시험과 clippy를 통과했고 마지막 변경이 들어간 핵심 gate를 진행 중이다.
- 뷰 자체 수정 `679366ac`의 담당 크레이트 전체 대상 컴파일 통과. 인계받은 키트 `95fe5e16`을 `29f5ad9a`에서 충돌 없이 병합했다.
- 키트 인계 요청. J48의 Steps Rows는 키트 트리의 선택·키보드 탐색을 쓰므로 행의 이름을 내용 글꼴·구문 색으로 그리는 자리와 오른쪽 보조 열이 필요하다. D3-N6에는 상태 아이콘이 없는 층도 같은 폭을 남기는 자리, B12와 B3-N4에는 흐린 설명 머리, D13에는 근거 행의 흐린 이름이 필요하다. J45·J51·J55 및 C13도 키트 인계 때 연결한다.

- fix-4 시작점과 범위를 확인했다. 소유자 판정 J45~55를 기준으로 먼저 새 키트가 필요 없는 뷰를 고친다.

## 다시 대조 끝 · 4fecef74

- 키트 병합 `a47f547ed7130efb9d599d567bddbdbac48467d9`, 마지막 커밋 `4fecef7417dc5f66b321f13afeebf004ba2c18d3`. 작업 트리는 깨끗하다.
- 담당 15개 크레이트 시험 918개와 Clippy 통과. 원문·슬롯의 마지막 재검증 163개와 도구 줄 조립 회귀 시험 통과.
- 24개 장면 네 조합 96장 촬영, 마지막 조정 두 묶음 각 16장 재촬영. 번호별 대조와 그림은 [끝 보고](report.md)에 있다.
- 핵심 gate FAIL. UIX 소유 조립 시험의 `clippy::unnecessary_mut_passed`에서 멈췄다. 별도 조립 시험 368개 통과, 9개 실패. 시험별 이유와 D37·DUT 조립·확대 장면의 남은 작업도 끝 보고에 적었다.

## 다시 대조 · 최종 확인

- `4fecef74` 좁은 편집기 도구 줄에서 현재 테스트 범위가 32.5 DIP만 받던 배치를 고쳤다. 이전에 실패한 조립 시험이 통과했다.

- `cf540fa7` 슬롯 상세의 종류·빗금 설명·원문 단계 번호를 연결했다. 선택 창의 설명과 단계 위치를 확인하는 회귀 시험이 통과했다.

- `de8a4037`에서 원문 개요와 팩·벤치의 영어 비활성 사유를 J34의 소문자 표기로 통일했다.

- 핵심 gate의 조립 Clippy가 `fx_ui1b::chrome::project_and_conversation_headers_fit_the_default_docks`의 `AppHarness::start(&mut native_fonts, …)`에서 멈췄다. 담당 크레이트 검사와 조립 시험을 별도로 실행하고 있다.
- 24개 장면 × 2개 언어 × 2개 테마의 96장 촬영을 마쳤다. 원문·슬롯·아래 패널·팩·대화·트리·양식을 견본과 대조했다.

## 다시 대조 · 키트 병합

- `f75a2e7d` 단계 타임라인에서 계획의 조건 유지 길이를 해당 역할 위에 표시한다. 최종 촬영 및 핵심 gate 실행 중.

- `3d14f906`에서 실행 설정의 인라인 DUT 선택, 전체 검토 범위, 기록 상세·진단 문구, 공통 도구 줄의 현재 범위와 계약 문서를 정리했다. 24장면 두 언어·두 테마 96장 첫 촬영 완료. 마지막 검사 및 재촬영 중.

- D37, D46 인계 요청. 현재 TreeSource는 이름 뒤 보조 글만 지원한다. 진단 행에서 흐린 52 DIP 위치를 메시지 왼쪽에 두도록 TreeDetailStyle에 앞쪽 보조 열을 추가해 주면 뷰에서 연결할 수 있다. 현재 뷰는 진단 메시지를 본문으로, 위치를 보조 글로 보인다.

- 공통 키트 적용 `47670a47`. 진단 아이콘, 표 머리, 패널 탭, 상태 값과 체크 및 단축키 단추를 연결했다.

- 뷰 구조 수정 `2e862c86`. 소유자가 지정한 키트 `71723242`를 `a47f547e`에서 충돌 없이 병합했다. 공통 컨트롤 연결과 시험 진행 중.

## 다시 대조 수정 중 · f3ccf398

- 뷰에서 원문 경로의 마지막 구분자, DUT의 합친 도구 줄, 진단 수, 벤치 타입·역할, 대화와 실행·결과 표시를 정리 중이다. J31~J44의 키트 커밋은 주도 세션의 통보 뒤 병합한다.
- 조립 몫 B30/A2-N11은 DUT 폼 생성 후 뷰의 `DutView::editor_toolbar(path: gpui::AnyView, cx)` 결과를 폼의 한 줄 도구 자리에 연결한다. 공통 경로 마디 그리기 및 CSV 장면의 캐럿 위치도 조립에서 정한다.
- 키트 연결 필요 항목은 J32 심각도 아이콘, J35 공통 키 단계, J43/44 메뉴와 패널 탭, 전체 폭 안전 단추의 오른쪽 단축키다.

## 소유자 리뷰 최종 결과

- 끝 커밋 `9e61006ea217a842560b3637327a8f522f65b538`, 키트 병합 `815b1a15dce70f35f29a0b533439925564311260`. 작업 트리는 깨끗하다.
- 담당 15개 크레이트 시험 913개, Clippy, DUT의 비활성 저장과 한영 검사 두 건이 통과했다. 13개 장면의 네 조합 52장을 확인했다.
- 핵심 gate FAIL. 조립 시험 실패 24개. 전체 이름·원인, 장면 두 곳의 준비 조건 및 문서 몫은 [소유자 리뷰 끝 보고](report.md)에 적었다.

## 소유자 리뷰 · 67c0e5c5 병합 이후

- 실제 창과 견본에서 확인한 실행 설정 폭, 슬롯 타임라인·상세 위치, 검토 경고 중복을 수정했다. 대화·검토 a415e794, 상태·진단·재생 87aedc05, 벤치·실행 설정·팩 사유 7be9804d.

- 슬롯·다이어그램 d2ba0777, 프로필 키·값 가상 목록 6c4a4876, 대화 선택지 571e0d70. 15개 크레이트 913개 시험과 Clippy 통과. 13개 장면을 두 언어·두 테마로 찍었다.
- 두 장면은 조립의 준비 조건 갱신이 필요하다. `uc04-csv-table`은 7열을 요구하나 현재는 # 포함 8열이다. `uc08-results`는 전체 UTC 시각을 행 이름에서 찾으나 현재는 시·분만 그리며 전체는 툴팁에 있다.
- C35는 제안 생성 시점의 에이전트·턴 식별자가 모델에 필요하다. 대화의 현재 에이전트는 이전 제안의 작성자로 쓸 수 없다.

- 3b075efb 슬롯 수·시간 아이콘과 원문 제목, 실행 범위 상대 경로, 문자열 인용. 담당 시험·Clippy 통과. 최종 핵심 gate와 재촬영 결과는 보고서에 기록한다.

- 첫 핵심 gate에서 조립 시험이 드러낸 DUT의 비활성 저장 사유 응답과 팩 메뉴의 한영 라벨을 고쳤다. 결과 원본 줄·삭제 이름은 `ResultsView::more_actions()`로 함께 받을 수 있다. 세 조립 회귀 시험을 각각 다시 통과했다.

- 7af1e9e8 사유 응답과 메뉴 한영 표기, 결과 더 보기. 8c63a2b9 디버그 정지 시 본문의 State도 관측된 정지 원인을 표시한다. 커밋 전 capture에서 머리·본문 값 차이를 확인했고 정지와 종료 요청을 구분하는 구문을 넣었다.

- 9e61006e 실행·DUT 요약은 왼쪽, 작업 탭과 관측 표는 오른쪽이다. 실행 패널의 배치와 정지·종료 구분 시험 및 재촬영을 마쳤다.

### 실행과 편집 도구

- `5e0e2efc` 탐색기·진단 트리, `0884165e` 팩 설치·프로필. 15개 크레이트의 합친 시험은 owner-all2.log에서 통과했다.
- `7b213d38` 실행 도구·실행 설정·관측 표·개요, `afef56ff` 검토 머리와 변경 비교. 해당 실행·모니터·원문·검토 시험 통과.
- ConversationPanel::header_tools, MonitorPanel::header_tools는 현재 에이전트·새 대화·더 보기 및 관측 상태 칩을 각각 반환한다.
- 조립은 ExplorerView::bind_documents(documents, analysis, cx)를 초기화할 때 한 번 연결한다.
- `cc4fe7ce` 단계 카드와 다이어그램에 실제 원문 구역과 작은 시간 트랙을 연결했다.
- RunPanel::header_tools와 select_tab(Inspect, Breakpoints, Output), show_results를 조립에 연결한다. 기록 재생의 Step In/Out은 아래/위 화살표다.

- 가지 pkg/UIX-B
- 이전 병합 회차의 끝 커밋 615c9cb3cab811253b46071bf054bf4ab8ce78ab
- 기준 ba45f7535aa3cb90cabfab565c0a041be97daf6b
- 수정 회차 핵심 gate FAIL (371cb5a9)
- 병합 검증 PASS (담당 15개 크레이트)

## 단계와 커밋

- 157a3f89 UIX-B: Group project scripts, commands and DUT profiles in the explorer
- 4ce3a049 UIX-B: Display converted CSV cells, source lines and refusal details
- 3dbc429d UIX-B: Align diagram events and chain labels in a single virtual list
- 407d1ae3 UIX-B: Index DUT roles and bind the selected profile in the explorer
- e10bdb7f UIX-B: Organize slot cards, role timelines and source rows
- 7dfa6503 UIX-B: Group command, run and inspection panel content
- 0a27e38c UIX-B: Merge the shared screen component kit
- f0247b68 UIX-B: Show CSV details and group record exports in the shared kit
- 896032cb UIX-B: Apply kit sections to equipment, authoring and review panels
- 339f4cf1 UIX-B: Render virtual slot cards and distinguish timeline limits from durations
- e4f7e401 UIX-B: Show command source and verify explorer and CSV labels at UI 14
- 24c9d7b5 UIX-B: Size run choices and verify bilingual panel controls
- 2a5e28a0 UIX-B: Verify command and wizard labels and simplify run choice rendering
- c2b6830b UIX-B: Preserve keyboard navigation and wrap bench safety details
- 53f5d707 UIX-B: Supply both export menu titles to the shared menu

## 확인한 것

- 키트 병합은 0a27e38c에서 충돌 없이 끝났다. 탐색기의 공개 연결점은 ExplorerView::bind_context(&workspace_context, cx)다. 현재 프로필, 변경 및 해제를 창 없는 시험으로 확인했다.
- 담당 크레이트 15개의 시험과 Clippy를 실행했다. 실행 설정의 선택 키, CSV 표 전환 뒤 포커스, 벤치 안전 사유 표시와 결과 메뉴의 두 언어를 조립 시험으로도 확인했다.
- 영어·한국어 × One Dark·One Light, 1280×800의 실제 장면 10개, 40장을 g2/target/uix/shots에 두었다. 실행 설정과 벤치 장면 8장은 수정 뒤 다시 찍었다.

- b37575e7 수정 회차에서 탐색기의 누락된 항목·구역 설명·개수·그룹 원문 이동을 고쳤고 상속 프로필 저장 후 재색인 시험을 추가했다.

- 6e9d1677 프로필 저장에서 실제로 새로 훑는 경로를 Windows 정규 경로와 맞췄다. CSV의 창 줄 범위·원문과 거부 행의 Enter·두 번 누르기 시험을 통과했다.

- 1fab9321 다이어그램의 행·상대 축·대기 상한과 원인 표기, 접기·부모·첫 자식 키 및 선택 실패 처리를 고쳤다.

- 6daf4165 슬롯 카드·역할별 창 구간과 끝·간단한 Rows·상세·원문 이동을 구현했다. 다이어그램에서 대기 상한의 긴 설명을 선택 상세로 옮겼다.

- dfdb9de0 실행 설정 포인터·초점, 벤치 초점, 측정 계열 선택, 팩 상세, 명령 원문과 결과 내보내기의 수정 및 시험을 커밋했다.

- 21199b94 실물에서 확인한 초기 Rows의 장문과 서로 다른 카드 폭을 고쳤다. 일반·선택 행의 근거는 Details에서 검사한다. CSV 선택은 띠 위에 드러난다.

- 371cb5a9 CSV의 한 줄·여러 줄을 명시하고 탐색기의 저장본 안내를 공용화했다. 실행·벤치·슬롯 계약을 실제 상세와 Tab 차례로 맞췄다.

## 막힘

- 수정 회차 R2-F6에서 표의 띠가 선택·호버 아래에서 행 전체를 차지하려면 hbs_ui::Table의 행 배경 입력이 필요하다. 현재 키트는 셀의 내용만 위임한다.
- R2-F10에서 원문 변환과 표가 CSV 셀·원문 범위·거부 낱말을 공유하려면 hbs_plan::scenario_csv의 구조화 결과가 필요하다. 현재 공개 결과는 CSV 문자열 또는 거부 목록이다.
- 구역 아이콘의 도움말은 기존 Tree의 화면 좌표와 Tooltip을 이용해 뷰에서 처리했다.

## 수정 회차 결과

담당 15개 크레이트 시험·Clippy 통과. 장면 10개 40장. 최종 핵심 gate는 조립 시험 22개에서 실패했다. 실패 이름과 사유, R2-F6·F10의 범위 요청, 공통 문서 몫은 [보고서](report.md)에 있다.

REPORT UIX-B 371cb5a9c521e2460a27233d8b3623718940c778 gate=FAIL

## UIX 병합 결과

- 병합 커밋 `615c9cb3cab811253b46071bf054bf4ab8ce78ab`의 첫 부모는 UIX-B `371cb5a9c521e2460a27233d8b3623718940c778`, 둘째 부모는 UIX `76e03ae021900b9de525d47d86c72eb4df6f892e`이다.
- 팩 상세의 팩·드라이버·파일 구역 제목을 유지했다. 팩 목록과 상세의 데이터 행은 폭을 넘으면 말줄임표를 보이고, 포인터를 올리거나 Ctrl+C를 누르면 전체 문구를 읽을 수 있다. 벤치 계약에는 안전 상태로 단추의 사유, 통전 기록부 상태의 줄바꿈, Tab 이동 순서를 함께 기록했다.
- 배치 시험은 키트의 UI 본문 크기로 글자 폭을 비교한다. 벤치 시험은 같은 사유를 넓은 창과 좁은 창에서 비교한다. 소유자 승인으로 `docs/spec/ux.md` 2.1절의 구분선 한 줄을 표 머리글 아래로 옮겼다. 탐색기 계약과 시험은 2.1절 표의 화면 이름과 2.1.3절의 패널 제목을 각각 확인한다.
- 담당 15개 크레이트의 전체 기능 시험 911개 통과(실패 0, 무시 0). Clippy는 `--all-targets --all-features -- -D warnings`로 통과했고 `cargo fmt --check`도 통과했다. 검증 기록은 worktree의 `target/uix-b-merge-tests-final.log`, `target/uix-b-merge-clippy.log`, `target/uix-b-merge-fmt.log`에 있다. 조립 시험은 UIX 담당이다.

## 소유자 리뷰 회차 (52a9d8d9)

### 막힘

- B18·B23 조립은 패널 생성 직후 `BenchPanel::bind_context(&context, &documents, cx)`를 부른다. Bench 메뉴·더 보기에는 B19/J21의 동작과 기존 `BenchPanel::read_ledger`가 필요하다. B20은 병합한 키트의 방패와 Make safe 줄을 사용한다.
- 67c0e5c5의 패널 머리·편집기 도구·대화상자·트리 자리 적용. UIX 조립에는 아래의 뷰 등록 연결이 남는다.
- C10 내보내기 연결은 조립이 변환 보기에서 `TestFormatView::bind_csv_export`로 File 메뉴의 같은 명령을 제공한다.

- D10 이력의 RunEntry에는 exit·complete만 있고 판정별 수가 없다. UIX의 hbs_runs에서 기록을 읽을 때의 실제 결과를 바탕으로 판정 요약을 제공해 주어야 한다. 종료 코드로 개수를 추론하지 않는다.

- 조립 연결 준비: 탐색기와 결과의 `header_tools(cx)`를 패널 머리 tools에 둔다. 결과 더 보기에는 `SourceLine`과 `Remove`(`removal_label()`)를 연결한다. 원문 도구 줄에서는 기존 프로젝트 경로 뷰를 `SourceView::editor_toolbar(path, cx)`로 감싼다. 각 뷰 계약의 「소유자 리뷰의 표시」에 기록했다.

### 진행 커밋

- 11165c02 벤치 구역·선언 장치와 배선·세로 마법사. 8a5b1d37 CSV 표와 거부 띠·행 근거·내보내기 연결. 두 크레이트 시험 통과.

- 895eaa24 결과 트리와 Command 요약 초안. 815b1a15dce70f35f29a0b533439925564311260에서 키트 67c0e5c5를 충돌 없이 병합. 새 패널 머리·도구·트리 자리를 뷰에 연결 중.

- 01bc6042 탐색기·결과 머리 도구, 편집기 진단 도구 줄, 트리 툴팁·복사와 꺼진 동작. Command 부제는 `CommandView::header_subtitle()`이다. 실행 패널의 `header_tools(cx)`, `select_tab(PanelTab, cx)`, `show_results(cx)`도 조립에서 쓸 수 있다.
