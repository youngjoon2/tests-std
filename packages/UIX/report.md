# UIX 보고

- rev: 20 | package: UIX | status: done
- branch: pkg/UIX | commit: 52a9d8d97aa32e276c4053d05d73f15c37ec43a6 | gate: PASS
- 검토 대상 `82a541f18705ed173c94da54e8363be642b70226`. 범위 기준은 V 커밋 `3ebc42f49f23ed0c419aec8b32c3f38ae6230d09`이다. UIX 수정 `76e03ae0`과 UIX-B 수정 `371cb5a9`가 `615c9cb3`을 거쳐 `2db8f6b1`에 통합됐다.

## 변경 요약

### 수정 회차의 결함별 결과

R1~R4는 UIX의 검토 1~4, W1~W4는 UIX-B 수정 지시서의 화면 지적이다. 표는 두 꾸러미를 병합한 상태를 기준으로 한다.

| 결함 | 판정 | 조치와 확인 근거 |
|---|---|---|
| G1 | 고침 | 감독 시험의 파이프 동기 읽기가 앱의 응답을 보내는 창 없는 실행기까지 막을 수 있었다. 이제 별도 스레드에서 한 응답을 읽고 완료 사건으로 시험을 깨운다. 시나리오를 재생하는 경우에는 실제 엔진·시뮬레이터를 복사해 곧 덮어쓰던 절차도 없앴다. 감독 한도와 병렬도는 유지했다. `waiting_for_a_pipe_reply_leaves_the_test_dispatcher_free`가 이 대기 방식을 검증한다. |
| V1 | 고침 | 키트 코드 상자의 두 번째 줄에서 밑줄과 내림획이 들어가는지 실제 D2Coding 글리프 경계로 검사한다. 병합된 Command 패널은 고정 높이 한 줄과 공용 줄임·툴팁을 쓴다. 최종 원문 장면의 실제 패널에서도 `$dut.var.boot_banner`의 밑줄을 확인했다. |
| V2 | 고침 | 가운데 탭은 제목과 표시의 실제 폭을 사용한다. 활성 파일이나 포인터를 올린 파일은 닫기 표시가 보이고, 수정한 파일은 제목 뒤에 점이 보인다. 좁은 폭에서의 페이지 이동·선택·전체 이름 툴팁을 유지했다. |
| R1-F1 | 고침 | 벤치 패널 머리의 더 보기를 열 때마다 팔레트의 명령 가용성을 다시 읽는다. 미연결·연결·안전 요청 대기 사이의 ‘연결 닫기’와 거부 사유가 즉시 바뀌고 갱신 중에도 메뉴가 열려 있다. |
| R1-F2 | 고침 | 평평·베벨·은은한 그림자·그라데이션 각각에서 글·아이콘·주 동작·나뉜 선택 단추에 키보드 포커스 테두리가 보인다. `every_depth_paints_a_keyboard_focus_ring_on_each_button_kind`가 베벨에서도 테두리 폭과 색을 확인한다. |
| R1-F3 | 고침 | One Dark·One Light에서 단추 종류와 입체감에 따른 면·윗변·베벨·그림자의 실제 속성을 검사한다. `text_primary_icon_and_segment_have_the_sampled_faces_and_shadows`는 모든 입체감을 같은 평면으로 그리면 실패한다. |
| R1-F4 | 고침 | 펼친 메뉴는 거부 이유를 포함한 이름, 키, 자식 표시의 폭을 계산한다. 두 언어의 일곱 메뉴를 직접 열어 실제 글리프 폭과 키 칸이 겹치지 않는지 검사한다. |
| R1-F5 | 고침 | 74개 상위 항목의 한국어 이름·명령 ID 또는 하위 메뉴 종류를 별도의 손작성 fixture에 고정했다. 키와 거부 사유도 그 fixture의 ID로 찾은 팔레트 행과 대조하므로 Step In·Step Out을 서로 바꾸면 시험이 실패한다. |
| R1-F6 | 고침 | 테마·UI 글꼴·단추 입체감 시험에서 기본값과 다른 값을 먼저 두 창에 적용한 뒤 잘못된 원문을 읽힌다. 기본값 고정, 앞 값 유지, 잘못된 파일 덮어쓰기를 구별한다. |
| R1-F7 | 고침 | 견본에서 옮긴 패널 그림 여덟을 Lucide 0.577.0 원본으로 교체했다. `Icon::ALL`의 28개 항목 모두에 대응하는 원본 바이트와 라이선스 고지를 확인한다. |
| R1-F8 | 고침 | 설정 7의 UI 크기를 1rem의 기준으로 쓴다. 화면 본문은 0.875rem, 보조 글은 약 0.78rem이고 영역·행의 치수는 기준 rem을 따른다. 상태 표시줄의 DUT·벤치·대상 선택과 진단 수는 평소 바탕과 그림자가 없는 작은 보조 글 단추다. |
| R1-F9 | 고침 | 네 입체감의 주 동작 면, 베벨 안쪽 명암, 선택한 칸, 윗변의 빛, 그라데이션과 누른 상태의 1px 이동을 견본에 맞췄다. 구역 마지막 행의 아래 선도 한 번만 보인다. |
| R1-F10 | 고침 | 확정 메뉴의 항목 묶음 사이에 선을 그렸다. 선은 키보드 정지점이나 명령 번호를 늘리지 않는다. 메뉴가 열려 있으면 옆 머리에 포인터를 올려 그 메뉴로 이동한다. |
| R1-F11 | 고침 | 환영의 시작 작업과 최근 폴더가 키트의 공용 작업 행을 사용한다. 계약 38.4와 설명서에 예제 열기 → 새 프로젝트 → 벤치 설정 → 폴더 열기의 순서를 맞췄다. |
| R1-F12 | 고침 | 설정의 글꼴 크기 행에서 앞으로 Tab을 누르면 − → 값 입력 → + → 기본값 순서로, 거꾸로 누르면 역순으로 이동한다. |
| R1-F13 | 고침 | 공간이 부족해 열어 둔 영역을 그릴 수 없으면 패널 아이콘의 선택 강조를 풀고 옆에 ‘공간 부족’을 표시한다. 창을 넓히면 표지가 사라지고 실제로 보이는 패널의 강조가 돌아온다. |
| R1-F14 | 고침 | 호출자가 없는 `Shell::open_menu_group`을 제거했다. 설정 뷰의 도달할 수 없다는 가정도 없애고 실제 설정 종류로 컨트롤을 만든다. |
| R1-F15 | 고침 | 의존성 문서에 장면 창의 `Win32_UI_WindowsAndMessaging`, `GetSystemMetrics`, 활성화 없는 `SetWindowPos`, 개발용 `gpui_platform/test-support`를 명시했다. |
| R1-F16 | 고침 | 시험이 IBM Plex Sans KR·D2Coding의 실제 제품 글꼴 이름과 그려진 영문·한글의 글꼴을 고정한다. 설치되어 있는 다른 글꼴 이름으로 상수를 바꾸면 실패한다. |
| R1-F17 | 고침 | 변이 설명에 변경 전 단언, 새 단언, 변경 이유를 대조했다. 복원 시험은 닫힌 가운데를 포함한 저장 배치 전체를 비교한다. 메뉴 시험은 열린 문서가 없더라도 사용 가능한 기존 네 작업과 저장의 조건부 가용성을 각각 확인한다. 실행 설정을 바꾼 통합 시험도 목록 → 취소 → 실행의 실제 키 경로와 원래 엔진 사건·기록을 함께 검사한다. |
| R4-F1 | 고침 | 대화는 오른쪽에서 명령 패널과 한 자리를 나누며 가운데 검토와 함께 열린다. 예전 보조 영역에 저장한 대화 배치는 복원된다. UX 기준, 설계 10장, 조립 계약, 코드 지도와 Zed 참고서의 영역 설명을 맞췄다. |
| R4-F2 | 고침 | 설명서의 화면 글 대조표와 팔레트 목록을 실제 등록된 98개 명령, 일곱 메뉴와 상태 표시줄 조작에 맞췄다. |
| R4-F3 | 고침 | 품질 규칙 3장의 예외에 화면 언어와 단추 입체감을 포함했다. 잘못된 모양 값은 원문과 이유를 표시하고 기본값으로 그리며 오류가 남은 원본을 덮어쓰지 않는다. |
| R4-F4 | 고침 | 화면 기준, 키트 계약·고지와 코드 지도에서 패널 그림 여덟을 포함한 Lucide 0.577.0 원본 28개의 출처를 일치시켰다. |
| R4-F5 | 고침 | 환영 작업 순서, ‘프로젝트’ 패널 이름, 단일 패널 머리, 상태 표시줄의 Tab 순서와 툴팁, 알 수 없는 언어·입체감 진단, 설정표 1~12번의 설명을 실제 조립·모델에 맞췄다. |
| R4-F6 | 고침 | IBM Plex Sans KR와 D2Coding을 확정 자산으로 문서화했다. 의존성 후보·Zed 참고서의 옛 기본값을 UI 기준 14, 내용 글자 15, 현재 설정 수와 OFL 고지에 맞췄다. |
| R4-F7 | 고침 | UX의 화면 표·첫 실행·탐색·다이어그램·메뉴와 상태 표시줄을 갱신했다. 여백은 기준 rem으로, 글꼴은 코드에 고정한 이름으로 설명하며 설정 12의 잘못된 값에 대한 이유도 실었다. |
| R4-F8 | 고침 | 설계 10장과 기능 사양서에서 언어·테마·내용 글꼴을 구분하고 `.hbt` 보기 띠의 CSV를 포함했다. 설계 13장과 EDT-11은 범용 표 편집을 제외하고, 변환한 CSV를 읽기 전용 표로 보는 경로를 인정한다. |
| R4-F9 | 고침 | 설명서에서 내용 글꼴 설정이 미치는 범위, 시간 레인의 표시 한도, 패널 아이콘과 공간 부족 표시, DUT 역할·타입·시뮬레이션, 메뉴·패널 전환 절과 예전 사진을 읽을 때의 주의점을 실제 동작에 맞췄다. |
| R2-F1 | 고침 | Tests에서 읽지 못한 폴더·링크는 원인과 함께 남는다. 해석할 수 없는 DUT 프로필은 접혀 있을 때도 경고와 원인을 보인다. |
| R2-F2 | 고침 | 건너뛴 테스트의 제목·계획 사유를 슬롯 목록에 남기고, 풀리지 않은 슬롯 카드는 상태 낱말로 구분한다. |
| R2-F3 | 고침 | 다이어그램의 좌우 키로 접기·펼치기와 부모·첫 자식 이동을 복구했다. Enter·Space의 키 반복은 접기를 재실행하지 않는다. 슬롯 목록의 페이지 키는 보이는 행 수만큼 움직인다. |
| R2-F4 | 고침 | 선택한 슬롯 카드의 원문 줄·조작 수·미리보기, 역할별 시간 표지·창 끝, Rows의 줄 범위, Details의 원문과 원문으로 이동하는 사건을 실제 화면에서 검사한다. 창이 없는 슬롯의 순서 표시도 확인한다. |
| R2-F5 | 고침 | 거부 행의 Enter와 두 번 누르기가 각각 그 행의 원문으로 가는지, 태그로 걸러도 읽지 못한 파일은 남는지, 부모 DUT를 저장하면 자식의 상속 역할이 다시 읽히는지 검사한다. |
| R2-F6 | 고침 | 통합 후 공용 `Table`에 행 배경 입력을 추가했다. CSV 슬롯 띠가 셀 사이와 여백까지 한 행을 채운다. 포인터와 고른 행의 배경은 띠 위에 나타난다. `csv_slot_bands_hover_and_selection_fill_the_entire_row`에서 세 상태를 행 전체에 걸쳐 확인한다. |
| R2-F7 | 고침 | 계획 길이를 알 수 없는 행에는 ‘모름(이유)’과 전체 원문 툴팁을 제공한다. 조건 대기 상한은 상대 원점에서 점선으로 긋고 범례에 빗금·상한 표본과 ‘Unknown length’를 표시한다. |
| R2-F8 | 고침 | 선택 슬롯의 원문 순서대로 역할을 놓고 눈금·창 막대·창 끝을 같은 상대 축에 표시한다. Timeline과 Rows를 나누고 긴 조건과 근거는 선택 행의 Details에 둔다. |
| R2-F9 | 고침 | 기본 트리의 세 구역은 개수와 함께 펼쳐진다. CSV 상세에 레코드·슬롯·대응 원문 범위와 `within`의 하위 줄을 보인다. 슬롯의 위치·행과 읽기, 다이어그램의 짧은 표지와 선택 안내도 표시한다. |
| R2-F10 | 후속 | 주도 세션 판정으로 변환기 공개 API 변경을 후속으로 남겼다. 현재 `hbs_plan`이 공개하는 결과는 CSV 문자열 또는 거부 목록이다. 뷰가 성공한 셀을 해독하고 원문 줄 범위와 번역된 사유를 대응한다. 변환기가 이 자료를 직접 공개하는 것이 남았다. |
| R2-F11 | 고침 | 쓰지 않는 `rows_focus_handle`을 제거하고, 장면에서 쓰는 `expand_entry`의 프로젝트 상대 경로와 펼치기 동작을 탐색기 계약에 적었다. |
| R2-F12 | 고침 | 다이어그램이 보낸 선택 요청이 거절되면 그 요청의 표식을 지운다. 다음에 다른 뷰에서 온 선택 사건을 받아 해당 줄을 펼친다. |
| R2-F13 | 고침 | 저장된 `group` 선언 이름과 원문 줄을 색인한다. 편집 중에도 그 행에 저장본임을 밝히고 활성화하면 해당 선언 줄로 간다. |
| R3-F1 | 고침 | 실행 설정의 일반 행은 한 번 누르면 선택하고 Enter 또는 두 번 누르면 한 번 적용한다. 디버그를 두 번 눌러도 두 번 뒤집히지 않는다. |
| R3-F2 | 고침 | 포인터로 시뮬레이션 대상을 실제 선택하고 연결 없는 벤치를 눌러 거부 원인과 기존 대상 보존을 확인한다. 디버그 행의 선택과 적용도 나누어 검사한다. |
| R3-F3 | 고침 | 실행 대상 Simulation과 Bench를 두 칸짜리 한 행에 모았다. |
| R3-F4 | 고침 | 체크 상태를 키트의 `Success`와 `Square` 아이콘으로 구분한다. |
| R3-F5 | 고침 | 정지한 실행의 상세 구역 이름을 두 언어의 ‘Halt inspection / 멈춤 들여다보기’로 맞췄다. |
| R3-F6 | 고침 | Command의 근거 원문을 고정 높이 한 줄의 공용 `TruncatedLabel`로 그린다. 긴 줄은 말줄임하고 툴팁에서 원문 전체를 읽을 수 있다. |
| R3-F7 | 고침 | 문서 ID가 같아도 답을 만든 판과 현재 판이 다르면 그 답의 원문 미리보기를 숨기는 시험을 추가했다. |
| R3-F8 | 고침 | 모니터를 다시 정렬해 같은 행 번호가 다른 측정 계열을 가리키면 선택과 상세를 지운다. 앞에 새 계열을 삽입하는 시험으로 확인한다. |
| R3-F9 | 고침 | 벤치 패널의 안전 조작·설정·기록부, 실행 설정의 취소·실행이 화면 순서대로 키보드 포커스를 받는다. |
| R3-F10 | 고침 | 팩 상세를 Pack·Drivers로 나누고 폴더 검사 결과에는 Files와 능력별 드라이버 검증 수준을 표시한다. 선언 목록에 근거가 없을 때는 폴더 검사를 안내한다. |
| R3-F11 | 고침 | 결과 패널의 내보내기 메뉴에서 세 항목에 각각 CSV, JUnit XML, 줄 단위 CSV 형식과 내보내는 동작을 명시했다. |
| R3-F12 | 고침 | 헤더·선택지·대상·옵션을 재배치한 뒤의 목록 키 이동과 하단 포커스 순서를 뷰 시험·실행·결과 계약에 맞췄다. 통합에서는 실행을 확정하는 16개 시험이 선택 목록 → 취소 → 실행 경로를 사용한다. |
| W1 | 고침 | 슬롯 카드의 외곽선과 바탕으로 카드를 구분한다. 역할별 Timeline에는 조작 눈금과 창 막대·창 끝이 있고 Rows에는 짧은 동작과 원문 위치가 남는다. 상세 시간 설명은 고른 행 아래에서 읽는다. |
| W2 | 고침 | 다이어그램의 사슬 줄에는 짧은 표지와 길이를 두고 자세한 시간 근거는 Selected에 둔다. 축 머리는 상대 원점과 눈금 글을 표시한다. |
| W3 | 고침 | 프로젝트 구역 머리에는 이름·개수·정보 아이콘을 보인다. 긴 설명은 아이콘 툴팁에서 읽고 파일 행에는 해당 파일의 개수를 표시한다. |
| W4 | 고침 | 실행 설정 하단 오른쪽에 취소와 주 동작 실행을 배치하고 Tests의 파일마다 반복되던 ‘선택 안 됨’을 뺐다. 실행 여부와 거부 이유는 그대로 확인할 수 있다. |

J6에 따라 꺼진 메뉴 행은 이름 뒤에 `Unavailable (이유)` 또는 `쓸 수 없음(이유)`를 붙인다. 확정 견본에서 이유가 보였던 오른쪽 칸은 앱에서 해당 명령의 단축키를 표시한다.

## 수용 기준별 근거

### UC-1~14의 19개 장면

각 행의 마지막 네 칸은 동일한 장면을 두 언어와 두 테마로 연 PNG다. 프로젝트·벤치·원본·기록은 격리한 예제 자료를 사용한다. 도움말 창, 팩 검사 결과 등 장면에 나오지 않는 상태는 해당 행에 기재한 창 없는 시험으로 구분했다. [전체 갤러리](../../../g1/target/uix/shots/index.html)

| UC·장면 | 구현한 동작 | 견본과의 차이·장면 조건 | 창 없는 시험 | 영어 One Dark | 영어 One Light | 한국어 One Dark | 한국어 One Light |
|---|---|---|---|---|---|---|---|
| UC-1 환영 | 시작 작업 네 개와 최근 폴더의 이름·전체 경로를 키트의 작업 행에 표시한다. | 프로젝트를 열기 전의 시작 탭이다. 긴 경로는 해당 행 툴팁으로 읽는다. | `start_rows_fit_both_languages_and_recent_paths_have_their_own_column` | [uc01-welcome-en-dark.png](../../../g1/target/uix/shots/uc01-welcome-en-dark.png) | [uc01-welcome-en-light.png](../../../g1/target/uix/shots/uc01-welcome-en-light.png) | [uc01-welcome-ko-dark.png](../../../g1/target/uix/shots/uc01-welcome-ko-dark.png) | [uc01-welcome-ko-light.png](../../../g1/target/uix/shots/uc01-welcome-ko-light.png) |
| UC-2 메뉴 | 일곱 메뉴에 명령·키·현재 거부 원인을 표시한다. 구분선, 머리 사이의 포인터 전환, 최근 폴더와 내보내기 하위 메뉴, 앱 안의 키 목록·정보를 제공한다. | 파일 메뉴를 연 장면이다. J6에 따라 거부 원인은 이름 뒤에 두고 단축키는 오른쪽에 둔다. 도움말에서 외부 프로그램을 여는 항목은 생략했다. | `menu_groups_and_their_rows_match_the_confirmed_design`<br>`the_open_menu_rows_fit_both_languages_and_hover_switches_sections`<br>`the_seven_menus_fit_and_help_opens_in_the_current_window` | [uc02-menu-en-dark.png](../../../g1/target/uix/shots/uc02-menu-en-dark.png) | [uc02-menu-en-light.png](../../../g1/target/uix/shots/uc02-menu-en-light.png) | [uc02-menu-ko-dark.png](../../../g1/target/uix/shots/uc02-menu-ko-dark.png) | [uc02-menu-ko-light.png](../../../g1/target/uix/shots/uc02-menu-ko-light.png) |
| UC-3 프로젝트 | Tests의 테스트 스크립트·명령·DUT 프로필 구역이 펼쳐져 있고 이름·개수와 정보 도움말이 보인다. 폴더 보기와 태그 필터를 제공한다. | 예제 `tests/boot.hbt`를 펼친다. 오류가 있는 폴더·링크, 변경 전 group 선언, 선택한 프로필과 상속 역할 갱신은 해당 시험에서 확인한다. | `tests_filter_keeps_unknown_files_and_reveals_matching_tests`<br>`saving_a_parent_profile_refreshes_the_inherited_roles`<br>`the_explorer_marks_the_initial_dut_and_follows_the_workspace_picker` | [uc03-project-en-dark.png](../../../g1/target/uix/shots/uc03-project-en-dark.png) | [uc03-project-en-light.png](../../../g1/target/uix/shots/uc03-project-en-light.png) | [uc03-project-ko-dark.png](../../../g1/target/uix/shots/uc03-project-ko-dark.png) | [uc03-project-ko-light.png](../../../g1/target/uix/shots/uc03-project-ko-light.png) |
| UC-4 원문·명령·문제 | 파일 탭과 보기 띠, 원문, 현재 줄의 Command 근거와 도움말, 문서·프로젝트 진단을 함께 보여 준다. 상태 표시줄에는 실제 캐럿과 진단 수가 나타난다. | 예제 `boot.hbt`의 `expect uart.line`을 고른다. 근거 원문에 `$dut.var.boot_banner`가 있으며 다른 판의 문서에는 그 근거를 표시하지 않는다. | `studio_labels_and_command_code_paint_the_embedded_fonts_and_full_descenders`<br>`source_preview_requires_the_answers_document_revision`<br>`scope_choices_and_check_project_stay_separate_at_ui14`<br>`the_status_bar_tracks_line_and_unicode_column_of_the_source_caret` | [uc04-source-en-dark.png](../../../g1/target/uix/shots/uc04-source-en-dark.png) | [uc04-source-en-light.png](../../../g1/target/uix/shots/uc04-source-en-light.png) | [uc04-source-ko-dark.png](../../../g1/target/uix/shots/uc04-source-ko-dark.png) | [uc04-source-ko-light.png](../../../g1/target/uix/shots/uc04-source-ko-light.png) |
| UC-4 CSV 성공 | 읽기 전용 변환표에 CSV 여섯 필드와 대응 `.hbt` 줄을 표시한다. 슬롯 띠는 행 너비를 채우고 선택한 행의 Details에 슬롯·레코드·원문 줄 범위를 보인다. | `fixtures/s7/csv/action-event.hbt`와 pulse 타입 사본, 장면용 Send/Receive 대응표를 사용한다. 데이터는 네 행이며 마지막 `within`은 하위 원문까지 대응한다. | `a_windowed_record_keeps_the_slot_and_both_source_lines`<br>`csv_headers_fit_at_ui14_and_details_follow_the_painted_selection`<br>`formats_switch_without_editing_and_both_file_dialogs_use_the_same_conversion`<br>`csv_slot_bands_hover_and_selection_fill_the_entire_row` | [uc04-csv-table-en-dark.png](../../../g1/target/uix/shots/uc04-csv-table-en-dark.png) | [uc04-csv-table-en-light.png](../../../g1/target/uix/shots/uc04-csv-table-en-light.png) | [uc04-csv-table-ko-dark.png](../../../g1/target/uix/shots/uc04-csv-table-ko-dark.png) | [uc04-csv-table-ko-light.png](../../../g1/target/uix/shots/uc04-csv-table-ko-light.png) |
| UC-4 CSV 거부 | 변환할 수 없는 행의 줄·사유·세부·원문을 보존한다. 한 번 눌러 고르고 Enter나 두 번 누르기로 해당 원문 줄을 연다. | 예제 `boot.hbt`의 실제 변환 거부다. 사유는 창의 언어로 표시하며 성공 표와 거부 목록을 구분한다. | `refusal_activation_emits_the_original_line_for_keyboard_and_double_click`<br>`refusal_keeps_the_source_and_uses_the_translated_detail`<br>`view_source_leads_back_from_the_csv_view` | [uc04-csv-refused-en-dark.png](../../../g1/target/uix/shots/uc04-csv-refused-en-dark.png) | [uc04-csv-refused-en-light.png](../../../g1/target/uix/shots/uc04-csv-refused-en-light.png) | [uc04-csv-refused-ko-dark.png](../../../g1/target/uix/shots/uc04-csv-refused-ko-dark.png) | [uc04-csv-refused-ko-light.png](../../../g1/target/uix/shots/uc04-csv-refused-ko-light.png) |
| UC-5 슬롯 | 테두리와 바탕으로 나눈 카드에 원문 위치와 조작 수를 두고, Timeline에 역할별 조작·창 막대·창 끝을 표시한다. Rows에서 고른 줄의 근거와 원문 이동은 Details에 있다. | 예제에서 `power_up` 호출을 접고, 길이가 알려진 주 문서의 창을 골라 역할 축과 내용을 확인한다. 시간이 없는 사건은 순서로 표시한다. 이 폭에서 상세의 아래쪽 창 레인은 가로로 스크롤해 끝까지 읽으며, 원문·줄 번호·3 s 근거는 위에 보인다. | `the_chosen_card_draws_its_windows_as_lanes_on_one_axis`<br>`a_length_the_plan_does_not_know_builds_no_lane_and_loops_are_named` | [uc05-steps-en-dark.png](../../../g1/target/uix/shots/uc05-steps-en-dark.png) | [uc05-steps-en-light.png](../../../g1/target/uix/shots/uc05-steps-en-light.png) | [uc05-steps-ko-dark.png](../../../g1/target/uix/shots/uc05-steps-ko-dark.png) | [uc05-steps-ko-light.png](../../../g1/target/uix/shots/uc05-steps-ko-light.png) |
| UC-5 다이어그램 | 사슬과 계획 표지를 같은 행에 두고 상대 축의 눈금을 표시한다. 선택한 줄의 기준·지연·길이는 Selected에, 빗금·조건 상한·모르는 길이는 범례에 있다. | 주 문서의 창 줄을 고르고 WindowBar와 해당 줄의 Selected를 기다린다. 조건 대기의 상한은 완료 시각과 구분한다. | `the_diagram_timeline_is_drawn_in_the_window_language`<br>`outside_selection_reveals_the_fold_and_self_selection_emits_once`<br>`conditional_wait_draws_its_timeout_without_a_known_completion` | [uc05-diagram-en-dark.png](../../../g1/target/uix/shots/uc05-diagram-en-dark.png) | [uc05-diagram-en-light.png](../../../g1/target/uix/shots/uc05-diagram-en-light.png) | [uc05-diagram-ko-dark.png](../../../g1/target/uix/shots/uc05-diagram-ko-dark.png) | [uc05-diagram-ko-light.png](../../../g1/target/uix/shots/uc05-diagram-ko-light.png) |
| UC-6 실행 설정 | Tests·대상·옵션을 나누고 Simulation·Bench를 한 행에 둔다. 한 번 눌러 행을 선택하고 Enter 또는 두 번 누르기로 적용한다. 취소·실행은 하단 오른쪽에 있다. | 연결 전 벤치의 거부와 실행 조건을 보인다. 이 장면에서 실행을 시작하지 않는다. 실행 설정으로 시작하는 실제 시험은 목록 → 취소 → 실행의 키 순서로 확인한다. | `mouse_target_buttons_and_option_activation_follow_the_drawn_choices`<br>`four_scope_choices_follow_the_current_outline_and_stay_in_one_file`<br>`run_settings_keeps_choices_and_footer_legible_at_ui14` | [uc06-run-settings-en-dark.png](../../../g1/target/uix/shots/uc06-run-settings-en-dark.png) | [uc06-run-settings-en-light.png](../../../g1/target/uix/shots/uc06-run-settings-en-light.png) | [uc06-run-settings-ko-dark.png](../../../g1/target/uix/shots/uc06-run-settings-ko-dark.png) | [uc06-run-settings-ko-light.png](../../../g1/target/uix/shots/uc06-run-settings-ko-light.png) |
| UC-7 실행·디버그 | 실행 위치, Halt inspection / 멈춤 들여다보기, 중단점을 구역으로 나누고 정지·계속·단계 명령을 연결한다. | fixture로 만든 일시 정지 시뮬레이션이 저장된 테스트 원문을 가리킨다. 정지 위치·시계와 실제 벤치의 장비 검증을 구별한다. | `the_list_shows_every_open_documents_breakpoints_with_place_text_and_state`<br>`paused_toolbar_uses_the_halt_frame_token_and_clock_instead_of_older_progress`<br>`halt_and_monitor_identify_the_same_simulated_run_and_the_saved_assertion` | [uc07-debug-en-dark.png](../../../g1/target/uix/shots/uc07-debug-en-dark.png) | [uc07-debug-en-light.png](../../../g1/target/uix/shots/uc07-debug-en-light.png) | [uc07-debug-ko-dark.png](../../../g1/target/uix/shots/uc07-debug-ko-dark.png) | [uc07-debug-ko-light.png](../../../g1/target/uix/shots/uc07-debug-ko-light.png) |
| UC-8 결과 | 실행 이력과 고른 기록의 테스트·검사·근거를 나란히 표시한다. 결과 패널의 내보내기 메뉴에서 JUnit XML·CSV·줄 단위 CSV 형식을 고른다. | 손작성 시뮬레이션 기록의 이력과 상세에 같은 UTC·실행 ID를 사용한다. 저장한 입력 네 개의 해시와 실패한 원본 줄의 근거가 일치할 때 장면을 만든다. | `the_selected_record_is_exported_as_the_line_csv_of_hbs_export`<br>`the_selected_record_is_exported_to_the_chosen_file_with_the_bytes_of_hbs_export` | [uc08-results-en-dark.png](../../../g1/target/uix/shots/uc08-results-en-dark.png) | [uc08-results-en-light.png](../../../g1/target/uix/shots/uc08-results-en-light.png) | [uc08-results-ko-dark.png](../../../g1/target/uix/shots/uc08-results-ko-dark.png) | [uc08-results-ko-light.png](../../../g1/target/uix/shots/uc08-results-ko-light.png) |
| UC-9 벤치 | 구성·연결·무장·장비, 안전 조작과 거부 이유를 구분한다. 긴 기록부 칩은 아이콘 옆에 줄바꿈되고 더 보기 메뉴는 열 때 현재 가용성을 다시 읽는다. | 연결 전의 벤치다. 기록부·안전 제어는 모델이 제공한 상태를 따른다. 좁은 패널에서 긴 영어·한국어와 공백 없는 값을 확인한다. | `make_safe_and_its_reason_remain_separate_at_ui14`<br>`status_label_wraps_full_words_and_unbroken_values_in_a_narrow_panel`<br>`the_bench_header_menu_rechecks_connection_and_pending_reasons_on_open` | [uc09-bench-en-dark.png](../../../g1/target/uix/shots/uc09-bench-en-dark.png) | [uc09-bench-en-light.png](../../../g1/target/uix/shots/uc09-bench-en-light.png) | [uc09-bench-ko-dark.png](../../../g1/target/uix/shots/uc09-bench-ko-dark.png) | [uc09-bench-ko-light.png](../../../g1/target/uix/shots/uc09-bench-ko-light.png) |
| UC-9 벤치 설정 | 다섯 단계의 선택 띠, 현재 단계의 입력, 다음으로 갈 수 있는 조건과 이유를 표시한다. | 설정 마법사의 첫 단계다. 연결·무장·장비 신원이나 포트 값을 가정하지 않는다. | `setup_step_labels_fit_at_ui14`<br>`a_step_is_picked_with_the_keyboard_and_only_its_fields_are_drawn`<br>`an_existing_bench_prevents_both_setup_writes_and_preserves_its_bytes` | [uc09-setup-en-dark.png](../../../g1/target/uix/shots/uc09-setup-en-dark.png) | [uc09-setup-en-light.png](../../../g1/target/uix/shots/uc09-setup-en-light.png) | [uc09-setup-ko-dark.png](../../../g1/target/uix/shots/uc09-setup-ko-dark.png) | [uc09-setup-ko-light.png](../../../g1/target/uix/shots/uc09-setup-ko-light.png) |
| UC-9 DUT 폼 | 선택한 프로필의 문서 동작과 설정 필드, 안전 관련 읽기 전용 값과 편집할 수 있는 값을 구분한다. | 격리한 `duts/ecu_a.dut.toml`의 설정 하위 보기를 연다. 적용 가능성과 거부 원인은 각 필드의 실제 상태를 따른다. | `dut_form_headers_and_commands_fit_in_both_languages`<br>`the_explorer_marks_the_initial_dut_and_follows_the_workspace_picker` | [uc09-dut-form-en-dark.png](../../../g1/target/uix/shots/uc09-dut-form-en-dark.png) | [uc09-dut-form-en-light.png](../../../g1/target/uix/shots/uc09-dut-form-en-light.png) | [uc09-dut-form-ko-dark.png](../../../g1/target/uix/shots/uc09-dut-form-ko-dark.png) | [uc09-dut-form-ko-light.png](../../../g1/target/uix/shots/uc09-dut-form-ko-light.png) |
| UC-10 모니터 | 값·출처·원천·시계와 구간·나이·띠를 독립 열로 그리고, 고른 관측의 근거와 검증 수준을 상세에 표시한다. 정렬 뒤 같은 인덱스의 계열이 달라지면 상세를 해제한다. | 테스트 줄에 대응하는 모의 시뮬레이션 관측이다. 1280px에서 가상 시계 구간과 나이의 폭을 검사한다. 모르는 원문과 목록 안 구분자는 제 필드에 남는다. | `measurement_headers_align_with_cells_and_details_show_full_evidence`<br>`inserting_an_earlier_series_clears_the_previous_measurement_selection`<br>`separators_in_evidence_stay_in_their_own_localized_part` | [uc10-monitor-en-dark.png](../../../g1/target/uix/shots/uc10-monitor-en-dark.png) | [uc10-monitor-en-light.png](../../../g1/target/uix/shots/uc10-monitor-en-light.png) | [uc10-monitor-ko-dark.png](../../../g1/target/uix/shots/uc10-monitor-ko-dark.png) | [uc10-monitor-ko-light.png](../../../g1/target/uix/shots/uc10-monitor-ko-light.png) |
| UC-11 대화·검토 | 오른쪽 대화에 이력·입력·권한, 가운데 검토에 변경 목록과 선택한 원본·제안·분석 상태를 표시한다. | fixture의 권한 대기와 실제 변경 자료를 쓴다. 실제 AI를 실행하지 않는다. J2에 따라 오른쪽 명령 패널과 대화는 번갈아 보인다. | `the_right_dock_switches_to_conversation_beside_the_center_review`<br>`review_scene_has_a_pending_permission_and_a_real_diff_while_the_source_is_unchanged`<br>`risk_needs_an_individual_confirmation_and_rejecting_a_row_removes_it_from_bulk` | [uc11-review-en-dark.png](../../../g1/target/uix/shots/uc11-review-en-dark.png) | [uc11-review-en-light.png](../../../g1/target/uix/shots/uc11-review-en-light.png) | [uc11-review-ko-dark.png](../../../g1/target/uix/shots/uc11-review-ko-dark.png) | [uc11-review-ko-light.png](../../../g1/target/uix/shots/uc11-review-ko-light.png) |
| UC-12 팩 관리자 | 왼쪽 목록과 오른쪽 팩·드라이버 상세를 나눈다. 폴더 검사 결과에서 파일·능력별 검증 수준을 확인한다. 긴 문구는 말줄임하고 툴팁과 복사에는 원문을 유지한다. | 제품 팩 `std 0.7.1`을 고른 장면이다. 선언 목록에서 얻을 수 없는 검사 근거는 폴더 검사를 안내한다. | `a_chosen_pack_shows_its_detail_and_its_state_has_an_icon`<br>`narrow_pack_and_detail_rows_reveal_and_copy_the_full_digest`<br>`the_conformance_levels_of_an_inspected_pack_read_in_the_window_language` | [uc12-packs-en-dark.png](../../../g1/target/uix/shots/uc12-packs-en-dark.png) | [uc12-packs-en-light.png](../../../g1/target/uix/shots/uc12-packs-en-light.png) | [uc12-packs-ko-dark.png](../../../g1/target/uix/shots/uc12-packs-ko-dark.png) | [uc12-packs-ko-light.png](../../../g1/target/uix/shots/uc12-packs-ko-light.png) |
| UC-13 설정 | 언어·테마·입체감·UI 기준 크기와 내용 글자 크기를 조정한다. 테마와 입체감은 나뉜 선택, 크기는 −·입력·+·기본값이고 포커스도 그 순서다. | 실제 설정 창을 별도로 연다. 잘못된 원문·이유와 두 창의 기본값 복원은 설정 파일을 사용하는 시험에서 확인한다. | `depth_segments_round_trip_each_word_and_reset_preserves_the_other_lines`<br>`button_depth_reaches_both_windows_and_invalid_raw_is_preserved`<br>`font_size_tab_order_decrements_edits_increments_and_resets` | [uc13-settings-en-dark.png](../../../g1/target/uix/shots/uc13-settings-en-dark.png) | [uc13-settings-en-light.png](../../../g1/target/uix/shots/uc13-settings-en-light.png) | [uc13-settings-ko-dark.png](../../../g1/target/uix/shots/uc13-settings-ko-dark.png) | [uc13-settings-ko-light.png](../../../g1/target/uix/shots/uc13-settings-ko-light.png) |
| UC-14 명령 팔레트 | 등록 명령의 검색 결과, 키와 거부 사유를 표시한다. 팔레트와 메뉴는 같은 실행·가용성 경로를 사용한다. | 영어는 Run, 한국어는 실행으로 검색한다. 명령의 가용성은 활성 문서와 벤치 상태에 따라 달라진다. | `the_part2_commands_and_part1_are_every_registered_command`<br>`the_palette_the_panel_and_the_page_give_the_bench_panels_one_reason`<br>`ctrl_shift_p_and_f1_open_and_close_the_palette_and_focus_goes_back` | [uc14-palette-en-dark.png](../../../g1/target/uix/shots/uc14-palette-en-dark.png) | [uc14-palette-en-light.png](../../../g1/target/uix/shots/uc14-palette-en-light.png) | [uc14-palette-ko-dark.png](../../../g1/target/uix/shots/uc14-palette-ko-dark.png) | [uc14-palette-ko-light.png](../../../g1/target/uix/shots/uc14-palette-ko-light.png) |

### 2·3·5. 공통 조작과 시험 변경

일곱 메뉴의 명령 74개는 별도 기댓값과 대조했다. 영어·한국어에서 메뉴 글과 단축키가 실제 펼침 영역 안에 들어가는지 Windows 글자 폭으로 검사했다. 상태줄의 패널을 고르면 해당 패널이 열리고, 폭이 부족해지면 선택색이 풀리며 이유가 표시된다. 새 설정 파일의 기준 글자 크기는 14, 내용 크기는 15다. 네 입체감에서 키보드 포커스를 검사하며, 저장된 값이 잘못되면 원문과 이유가 남고 실제 그림에는 해당 기본값이 적용된다. [UIX 수정 시험](../../../g1/target/uix/fix-verified.log)

UIX-B 보고의 조립 시험 22개 가운데 19개가 통합 직후 재현됐다. 16개는 실행 설정의 선택 목록에서 취소와 실행을 차례로 거치는 조작 경로로 복구했다. 탐색기 3개는 처음부터 펼친 세 구역의 개수와 파일별 테스트 개수를 검사한다. 나머지 3개는 통합 직후에도 통과했다. 다이어그램은 언어 전환 뒤 짧은 표지와 선택 상세의 긴 근거를 함께 확인하고, 글꼴 오류는 언어 검사로, CSV 변환은 실제 표의 행과 가져오기·내보내기 바이트로 검증했다. 최종 조립 시험은 369개다. 새 CSV 시험은 두 테마에서 각 열의 양쪽 여백과 중앙 위치에 최종적으로 그려진 색을 비교한다. 5만 행 시험은 배경 함수가 호출되는 행 수도 화면 범위로 제한한다. [병합 직후](../../../g1/target/uix/finish-assembly-before.log) · [변경 뒤](../../../g1/target/uix/finish-components.log)

<details>
<summary>시험별로 무엇을 바꿨고 어떤 회귀를 잡는가</summary>

### 기존 시험에서 바꾼 것과 이유

| 파일과 시험 | 82a541f1에서 바꾼 검증 | 바꾼 이유와 남았던 약점 |
|---|---|---|
| `hbs_shell/src/shell_tests.rs`<br>`region_keys_recover_hidden_focus_and_reveal_status_items` | 640 DIP 고정 폭을 40rem으로 바꾸고 긴 DUT·벤치·대상 선택값을 실제 상태 항목에 넣었다. | 14px에서도 공간 부족, 숨은 포커스 복구, 상태 항목 스크롤을 실제로 일으키기 위해서다. |
| `hbs_shell/src/shell_tests.rs`<br>`restored_closed_center_starts_with_visible_focus` | 패널 등록을 포함한 복원 fixture를 사용하고 보이는 상태 셀의 포커스를 읽었다. 종전의 전체 `LayoutState` 비교를 가운데의 `open == false`만 확인하는 것으로 줄였다. | 옛 영역 버튼은 없어졌다. 포커스 대상 교체는 필요하지만 나머지 영역·크기의 복원 검사를 뺀 것은 같은 이유로 정당화되지 않는다(F17). |
| `hbs_shell/src/shell_tests.rs`<br>`separators_drag_preferences_and_reopen_without_losing_them` | 구분선 끌기와 키보드 한 걸음의 16 DIP 상수를 설정 기준 1rem으로 계산했다. | 기본이 14px로 바뀌어도 구분선의 이동량과 닫았다 열었을 때의 선호 크기를 검증하기 위해서다. J1 뒤에는 `rem_pixels(1.)`가 이 단위다. |
| `hbs_shell/src/shell_tests.rs`<br>`tab_goes_through_the_status_bar_in_its_drawn_order` | 예전 영역 단추 다섯의 배열로 관찰하던 포커스를 상태 셀 종류별로 읽고 안전 → 왼쪽 패널 → 상태 → 고르기 → 오른쪽 끝 패널 순서를 비교했다. | 새 상태 표시줄에서 Tab으로 모든 표시된 선택을 왼쪽부터 지난다는 계약을 확인한다. |
| `hbs_shell/src/shell_tests.rs`<br>`tabs_registration_notifications_and_state_roundtrip` | 아래 패널의 예전 탭 좌표 클릭을 해당 상태 아이콘의 실제 중앙 클릭으로 바꾸고, 이전 패널 머리가 없어지고 새 패널 머리가 보이는지도 확인했다. | 한 영역에는 패널 머리 하나만 보인다. 앞 패널 전환과 배치 저장·복원을 같은 사용자 경로로 검증한다. |
| `hbs_shell/src/shell_tests.rs`<br>`the_connected_safety_button_stays_before_the_scrolling_status_items` | 옛 보조 영역 단추를 직접 포커스하던 조작을 긴 선택 세 개를 넣고 상태 표시줄 마지막 셀에 포커스하는 것으로 바꿨다. | 나머지 셀이 실제로 스크롤될 때 안전 단추가 고정되어 있는지를 봐야 한다. |
| `hbs_shell/src/shell_tests.rs`<br>`the_frame_records_the_theme_the_render_drew_with`<br>`hbs_ui/src/theme.rs`<br>`explicit_modes_ignore_os_and_system_tracks_all_appearances` | 기본 테마 기대를 Light 또는 System에서 Dark로 고쳤다. 명시적 Light/Dark와 System에서 OS 변경을 따르는 사례는 계속 둔다. | ADR 0053이 기본만 One Dark로 바꿨다. 저장한 System 값은 계속 시스템 밝기를 따른다. |
| `hbs_shell/tests/dialog/mod.rs`<br>`a_press_outside_the_dialog_does_nothing_and_reaches_nothing_beneath` | 왼쪽 패널을 등록한 다음 실제 패널 아이콘 중앙을 대화상자 바깥의 클릭 지점으로 사용했다. | 사라진 영역 단추 좌표가 빈 공간이 되면 모달 뒤에 있는 실제 조작을 막는지 시험할 수 없다. |
| `hbs_shell/tests/panels/mod.rs`<br>`another_panel_of_an_open_region_becomes_active_and_its_strip_follows`<br>`each_status_icon_selects_its_panel_and_repeating_it_closes_the_region`<br>`replacing_the_focused_panel_releases_its_hidden_focus` | 등록된 패널마다 상태 아이콘을 고르고 반복 클릭해 영역을 닫는 사례, 패널 교체 후 숨은 포커스를 내놓는 사례로 옛 영역 탭 띠 시험을 교체했다. | 비중앙 영역의 입구와 표시가 탭 줄에서 아이콘과 단일 머리로 바뀌었다. |
| `hbs_shell/tests/tabs/mod.rs`<br>`the_paging_control_keeps_focus_when_it_activates_a_document_tab` | 프로젝트 패널 하나와 문서 아홉에서 문서 열한 개로 늘렸고, 한 페이지에 둘 이상 보이고 두 페이지를 진행할 수 있는지를 직접 확인한다. | 글꼴 기본 14에서 더 많은 탭이 보일 때도 쪽 넘김 컨트롤의 포커스와 문서 활성 전환을 검증한다. |
| `hbs_ui/src/combobox_tests.rs`<br>`pages_move_a_visible_page_and_skip_a_disabled_destination`<br>`painted_rows_include_detail_reason_and_non_color_match_decoration` | 팝업의 21rem 높이를 `21 * 14`, 행의 보조 글과 꺼진 이유 높이를 14 DIP로 바꾸었다. | UI 기준 크기가 16에서 14로 바뀌어도 보이는 한 페이지 이동, 꺼진 행 건너뜀과 화면 장식의 기준을 유지한다. |
| `hbs_ui/src/icons.rs`<br>`all_lucide_bytes_match_the_pinned_upstream_release` | 원본 길이·지문 표와 `Icon::ALL` 개수의 일치 검사를 고정값 20과의 비교로 축소했다. | 82a541f1에서는 견본 그림 여덟 개가 기존 원본 표 밖에 있었다. 이는 upstream 원본 전체를 확인할 계약을 약화했다(F7). 수정 회차에서는 실제 Lucide 28개 각각을 고정해야 한다. |
| `hbs_ui/src/menu.rs`<br>`menu_dismissal_restores_focus_and_paints_above_a_later_sibling`<br>`popup_resize_keeps_its_last_row_wholly_inside_a_small_window` | 메뉴의 고정 클릭 좌표를 팝업 경계와 행 높이로 계산한 지점으로 바꾸고, 작은 창의 활성 행 높이를 48에서 39 DIP로 갱신했다. | 14px 기본과 촘촘한 메뉴에서 정확히 같은 항목을 누르고 마지막 줄이 전부 보이는지 판단한다. |
| `hbs_ui/src/metrics.rs`<br>`rem_dimensions_scale_at_bounds_and_default_but_lines_do_not`<br>`hbs_ui/src/tests.rs`<br>`actual_elision_preserves_complete_korean_syllables_and_token_text_style` | 기본 치수 사례의 16/32/8/4를 14/28/7/3.5로 옮기고, 한글 생략 행의 글꼴·줄 높이를 새 기본으로 검증했다. | 창 기준 rem과 그린 글의 측정이 서로 어긋나는 것을 잡는다. J1 뒤에는 rem과 본문·보조 글 비율을 별도로 검사한다. |
| `hbs_ui/tests/tree/mod.rs`<br>`a_frame_of_fifty_thousand_rows_asks_and_builds_only_the_rows_of_the_viewport`<br>`each_faulty_row_is_drawn_in_its_place_with_its_fault`<br>`the_frame_records_depth_expansion_selection_and_no_fault`<br>`the_rows_follow_the_font` | 트리 행의 높이·보이는 줄 수·오류 자리·선택의 비교를 일반 목록의 `2rem` 대신 트리 전용 `ceil(1.6rem)`에 맞췄다. | 기본 화면에서 더 많은 트리 행이 보인다. 5만 행 가상화와 선택·오류 행의 제자리 표시 검사는 유지한다. |
| `hbs_view_bench/tests/panel/mod.rs`<br>`the_panel_state_lines_have_the_icon_of_their_state` | 벤치 패널을 160 DIP 폭으로 줄이고 실제 통전 기록부 사유가 두 줄 이상이며 마지막 글이 패널 안에 남는지 확인했다. | 상태 아이콘만 맞고 긴 장비 안전 사유가 잘리는 변경을 종전 아이콘 검사로는 찾을 수 없었다. |
| `hbs_view_conversation/src/tests.rs`<br>`korean_composition_enter_and_shift_enter_leave_only_the_explicit_submit`<br>`hbs_view_review/src/tests.rs`<br>`risk_needs_an_individual_confirmation_and_rejecting_a_row_removes_it_from_bulk`<br>`hbs_view_run/tests/run/fx_brk.rs`<br>`the_list_shows_every_open_documents_breakpoints_with_place_text_and_state` | 대화·검토·중단점 사례를 UI 14에서 그리고 대화 기록 높이, 검토 상세 제목 또는 중단점 행 상태를 실제 화면에서 확인한다. | 새 밀도로 구역 내용이 사라져도 한글 조합·권한·키 기능의 모델 단언만으로는 찾지 못한다. |
| `hbs_view_diagram/tests/diagram/fx_lane.rs`<br>`a_millisecond_window_and_a_ten_second_window_differ_by_the_axis_rule`<br>`hbs_view_steps/tests/steps/fx_lane.rs`<br>`the_chosen_card_draws_its_windows_as_lanes_on_one_axis` | 기존 시간 비례 단언에 다이어그램 사슬과 시간축 행의 수직 정렬, 선택 줄 머리, 그리고 단계의 슬롯·타임라인·행·상세 배치를 두 언어에서 검사하는 조건을 보탰다. | 양축 길이가 맞아도 대응하는 선택 상세나 열이 겹칠 수 있다. 새 배치와 원래 시간축 의미를 함께 본다. |
| `hbs_view_explorer/tests/explorer/states.rs`<br>`a_new_explorer_shows_a_project_that_is_already_ready` | 이미 준비된 프로젝트에 늦게 붙은 탐색기에서 Folders 모드를 실제로 고르고 공개 빌드 횟수를 한 번에서 두 번으로 바꿨다. | 기본 Tests의 최초 표시와 사용자가 고른 폴더 트리의 표시가 독립적으로 필요하다. |
| `hbs_view_monitor/src/series.rs`<br>`a_rows_words_are_the_run_panels_words_with_its_own_capabilitys_level` | 원천에 구분자 ` · `가 포함된 미인식 값을 주고 값·출처·원천 셀 각각의 원래 철자와 미확인 상태를 검사했다. | 긴 한 줄을 구분 기호로 다시 잘라 열에 배치하면 실제 원문이 섞이므로 모델이 구분한 열을 쓴다는 계약을 확인한다. |
| `hbs_view_results/tests/results/fx_meas2.rs`<br>`the_selected_record_is_exported_as_the_line_csv_of_hbs_export` | 고정 내보내기 단추 존재와 메서드 직접 호출을 `내보내기` 메뉴 클릭, 실제 팝업 표시, End·Enter 선택으로 바꿨다. | 줄 단위 CSV가 하위 항목으로 옮겨졌다. 화면을 거쳐 저장되는 바이트가 여전히 CLI 기준과 같은지를 본다. |
| `hbs_view_run/tests/run/mod.rs`<br>`a_missing_document_explains_the_unavailable_scope_and_its_confirm_action`<br>`four_scope_choices_follow_the_current_outline_and_stay_in_one_file` | 구역 머리 뒤의 실제 첫 선택으로 이동하도록 Home/End 조작을 조정하고, 가상 목록이 바닥 단추와 겹치지 않으며 유효 높이가 남는지 검사했다. | 실행 설정 구역 머리는 선택 항목 수와 다르다. 문서별 범위와 거절/확인을 기존대로 제어할 수 있어야 한다. |
| `hbs_view_settings/src/view.rs`<br>`each_language_candidate_has_its_name` | 언어 전용 후보 함수에서 사라진 컨트롤 인자를 제거했다. en·ko의 표시 이름이 자기 언어에 맞는지는 그대로 확인한다. | 테마와 입체감은 나뉜 선택으로 바뀌어 언어 콤보의 후보 공급을 공유하지 않는다. |
| `hbs_view_settings/tests/settings/approval.rs`<br>`setting_11_is_the_last_agent_item_with_its_state_and_lines`<br>`hbs_view_settings/tests/settings/search.rs`<br>`a_hangul_composition_does_not_filter_until_it_is_committed`<br>`the_search_shows_the_items_whose_name_or_description_match` | 설정 전체 10→11, 모양 범주 4→5, 검색 및 조합 완료 뒤의 예상 행에 `ButtonDepth`를 추가했다. | 새 항목도 검색·범주에 포함되고, 승인 스위치는 여전히 에이전트 범주의 마지막에 있다. |
| `hbs_view_settings/tests/settings/approval.rs`<br>`the_appearance_check_gives_the_reason_the_field_gives`<br>`hbs_view_settings/tests/settings/writes.rs`<br>`a_refused_value_stays_in_the_field_with_its_reason_and_nothing_is_written` | 테마 콤보에 `Dark`를 입력하는 사례를 없애고 모델의 대소문자 오류 `UnknownWord`를 직접 검사했다. 재설정 기대도 16에서 14로 고쳤다. | 나뉜 테마 컨트롤에는 임의 문자열을 붙일 수 없다. 잘못된 파일 값·AI 요청의 거절과 원문 보존은 여전히 검증해야 한다. |
| `hbs_view_settings/tests/settings/files.rs`<br>`a_missing_file_shows_every_setting_empty`<br>`before_the_first_read_nothing_is_shown_and_every_control_is_off`<br>`each_fixture_text_is_drawn_after_its_read` | 빈 파일에는 dark·soft_shadow·14를, 아직 읽지 않았으면 입체감도 숨김으로 기대한다. 모든 키 fixture를 범주별로 나누는 경계를 네 행에서 다섯 행으로 옮겼다. | 설정이 없는 상태와 아직 읽지 않은 상태를 구별하며 새 모양 항목까지 실제 출력과 맞춘다. |
| `hbs_view_settings/tests/settings/keys.rs`<br>`escape_with_the_language_list_open_closes_only_the_list`<br>`escape_with_the_mode_list_open_closes_only_the_list`<br>`hbs_view_settings/tests/settings/kit.rs`<br>`a_failed_paint_of_each_kind_of_field_is_a_notice_with_the_fields_name`<br>`a_refused_paste_in_each_kind_of_field_is_a_notice_with_the_fields_name` | Escape·Ctrl-W와 잘못된 붙여넣기·그리기 오류를 시험하는 콤보를 테마에서 언어로 옮기고 해당 두 언어 문구를 대조한다. | 테마의 콤보는 없어졌고 언어는 같은 실제 입력·팝업을 쓴다. 존재하는 콤보에서 포커스와 거절 이유를 계속 본다. |
| `hbs_view_settings/tests/settings/writes.rs`<br>`a_key_written_as_a_table_is_not_stored_and_says_why`<br>`every_write_case_through_its_control_gives_the_bytes_of_the_case`<br>`the_window_appearance_is_not_changed_by_the_view` | 모드 목록에 Down을 보내던 것을 화면의 테마 세 칸 중 원하는 칸으로 Tab/Enter하거나 `choose_segment`를 부르는 것으로 고쳤다. | 변경된 키보드 입구로 같은 값 쓰기·거절, 로컬 미리보기 여부를 본다. 현 기본 Dark를 다시 고르면 구분되지 않는 테마 적용 시험은 F6에서 다른 값을 골라야 한다. |
| `hbs_view_settings/tests/surface/items.rs`<br>`every_note_says_what_quality_rules_2_says_when_the_setting_is_empty`<br>`every_setting_has_one_item_with_the_control_of_its_kind`<br>`the_ai_setting_contract_exposes_only_its_four_appearance_settings`<br>`the_appearance_settings_are_the_four_items_of_the_category_appearance` | 사용자 설정 표에 입체감의 컨트롤과 빈 값 설명을 추가하고, 종전 모양 네 항목 시험은 AI 조작이 노출하는 네 항목만 따로 고정하도록 분리했다. | 화면 모양 다섯 항목과 AI 조작이 허용된 네 항목의 계약은 다르다. 설정을 추가했다고 AI 권한을 넓혀서는 안 된다. |
| `hbs_workspace/tests/surface/contract27/settings.rs`<br>`a_new_settings_service_has_read_nothing`<br>`setting_keys_are_the_eleven_settings_in_row_order`<br>`setting_keys_are_the_rows_of_the_quality_rules_table`<br>`setting_keys_are_the_ten_settings_in_row_order`<br>`the_font_bounds_and_defaults_are_the_kits`<br>`the_mode_words_are_system_light_and_dark` | 새 항목이 경로가 아님을 추가하고 설정 키 열한 개의 등록 순서·설정 표 번호 1~12·키트 기본 UI 14와 기본 테마 Dark를 대조한다. | 번호 하나가 폐지된 설정 표에 12번 입체감이 추가됐다. 파일 키와 화면·키트·모델의 기본이 일치해야 한다. |
| `hbstudio/tests/fixture/mod.rs`<br>`edit_and_file_reuse_their_commands_and_run_offers_export_choices`<br>`menu_groups_and_their_rows_match_the_confirmed_design`<br>`the_menu_entries_are_the_list_of_ux_1`<br>`the_menu_is_the_fixture_and_runs_registered_commands` | 평평한 다섯 메뉴의 UX 문장·ID 표 시험을 일곱 묶음의 이름과 순서, 편집·파일 ID 재사용과 실행의 내보내기 하위 항목 검사로 교체했다. | 메뉴 구조 변경으로 기존 다섯 쌍을 그대로 비교할 수 없었다. 일부 항목의 ID만 보고 나머지 라벨→명령 연결을 검사하지 않은 것은 F5로 다시 고쳐야 한다. |
| `hbstudio/tests/fixture/mod.rs`<br>`the_explorer_rows_are_the_top_entries_of_the_contract_27_snapshot`<br>`the_explorer_rows_group_the_scripts_of_the_contract_27_snapshot`<br>`hbstudio/tests/start/documents.rs`<br>`enter_on_a_file_row_opens_its_tab_and_the_view_shows_its_first_lines` | 최상위 폴더 fixture의 접힘 행을 비교하던 시험을 세 구역과 프로젝트 상대경로의 스크립트 행 확인으로 고쳤다. 시작 시험은 테스트 선언이 없는 `.hbt` 파일을 행 텍스트로 찾아 Enter로 열고 그 문서의 첫 줄까지 확인한다. | 기본은 Tests다. 테스트 선언이 있는 스크립트에서 Enter는 펼치기이므로, ‘파일 행을 열기’ 계약을 독립적으로 확인할 리프가 필요하다. |
| `hbstudio/tests/fx_ai/attach.rs`<br>`a_step_range_and_an_unopened_file_go_to_the_agent_as_copies`<br>`hbstudio/tests/fx_ai2/mod.rs`<br>`the_next_request_works_on_the_copy_the_earlier_turn_left` | 첨부 선택기·다음 턴의 사본 검증 전에 기존 대화 패널을 오른쪽에서 활성화했다. 선택한 step, 첨부한 미개봉 파일 및 이전 턴 사본의 내용 단언을 유지했다. | 첫 시작에 오른쪽에는 명령 패널이 보인다. 보이지 않는 대화 자식에 키를 보내지 않고 사용자 경로로 대화를 연다. |
| `hbstudio/tests/fx_ai/place.rs`<br>`a_layout_saved_with_the_conversation_in_the_auxiliary_dock_opens_it_there`<br>`a_layout_saved_with_the_conversation_on_the_right_opens_it_there`<br>`the_conversation_and_the_review_open_in_the_auxiliary_region_beside_the_command_panel`<br>`the_right_dock_switches_to_conversation_beside_the_center_review`<br>`hbstudio/tests/fx_ui3/review.rs`<br>`the_conversation_and_the_review_are_seen_together_on_a_first_start` | 첫 실행 기대를 오른쪽 대화와 가운데 검토로 교체하고, 전용 복원 사례는 이전 보조 영역에 대화를 저장한 뒤 그 자리에서 여는 것으로 바꿨다. | 한 영역 한 패널 계약에 따라 명령과 대화는 같은 자리를 쓰지만, 저장한 옛 배치를 몰래 옮기면 안 된다. |
| `hbstudio/tests/fx_safe/settings.rs`<br>`an_unread_ledger_keeps_make_safe_off_in_both_windows_until_a_read_finds_channels`<br>`hbstudio/tests/fx_wiz/reasons.rs`<br>`the_palette_the_panel_and_the_page_give_the_bench_panels_one_reason` | 안전 단추와 단계별 거절 사유를 찾는 문자열 선택자를 키트 `text_selector`로 만들도록 바꾸었다. 원래 이유와 상태의 일치 단언은 유지한다. | 긴 이유·밑줄 등 화면 글의 식별자를 키트와 같은 방식으로 읽으며, 누를 수 없는 벤치 명령의 상태를 모델 값만으로 확인하지 않는다. |
| `hbstudio/tests/fx_start/mod.rs`<br>`an_image_file_chosen_in_the_settings_is_the_runs_and_a_pin_refuses_it`<br>`while_a_bench_is_connected_the_image_window_opens_after_the_warning` | 실행 설정 목록 길이를 더해 Down 횟수를 정하는 대신 실제 목록에서 `이미지 · app` 행에 이동해 Enter한다. | 구역 제목 행이 추가됐으므로 고정 색인은 다른 조작을 고른다. 고른 이미지 바이트의 경로·핀 거절·벤치 경고 순서를 보존한다. |
| `hbstudio/tests/fx_ui1b/chrome.rs`<br>`the_menus_save_is_disabled_without_a_document_tab` | 새 파일 메뉴에서 저장의 자리를 셋째에서 일곱째로 옮겼다. 종전에는 저장 외의 모든 항목의 켜짐을 확인했으나 82a541f1에서는 설정 하나만 켜졌는지 봤다. | 새 메뉴에는 프로젝트/탭/벤치 상태에 의해 정당하게 꺼지는 명령이 있다. 그렇더라도 한 항목만 확인하면 다른 가용성 오류를 놓친다(F17). |
| `hbstudio/tests/lang/panels.rs`<br>`the_diagram_timeline_is_drawn_in_the_window_language` | 기다림 줄이 있는 문서를 연 뒤 해당 줄을 다이어그램 API로 선택하고 두 언어의 시간축과 선택 상세를 검사했다. | 새 다이어그램의 상세는 실제 선택에 따라 바뀐다. |
| `hbstudio/tests/scenario/commands.rs`<br>`the_part2_commands_and_part1_are_every_registered_command` | 빈 팔레트 끝 인덱스를 계산할 때 화면에 추가한 실제 명령 열여섯을 넣었다. | 추가 명령이 검색 결과에서 빠지거나 두 번 들어오는 경우와 마지막 행의 키보드 경계를 검사한다. |
| `hbstudio/tests/stage3/edits.rs`<br>`a_font_write_from_the_settings_window_is_painted_by_both_windows` | 설정 창의 첫 글꼴 칸까지 Tab 수를 테마 3칸·입체감 4칸과 각 초기화가 있는 실제 차례로 바꿨다. | 두 창에 반영되는 글꼴 쓰기 검사가 이름이 다른 컨트롤을 조작하지 않도록 한다. |
| `hbstudio/tests/start/commands.rs`<br>`a_menu_entry_runs_its_command_and_a_refusal_is_a_notice`<br>`the_save_menu_refusal_uses_one_language_and_changes_with_the_open_window` | 저장 메뉴 위치를 새 파일 메뉴 등록 순서에 맞췄다. 활성 탭 없이 저장을 요청한 알림과 열린 창의 두 언어 바뀜은 계속 확인한다. | 일곱 머리 메뉴의 파일 쪽에 새 항목이 앞쪽으로 들어왔다. 다른 명령으로 같은 통과를 내지 않아야 한다. |
| `hbstudio/tests/start/launch.rs`<br>`a_refused_layout_text_is_one_notice_and_is_still_in_the_file_after_the_next_quit`<br>`a_rejected_ui_state_file_opens_the_default_layout_and_is_one_notice`<br>`unknown_app_folders_open_the_window_with_one_notice_and_the_settings_item_unavailable` | 일반 셸의 빈 `LayoutState::default()` 대신 새 프로젝트의 실제 기본 배치(보조 영역 닫힘)를 비교한다. | 손상된 상태 파일, 거절된 배치 글, 앱 폴더 미상에서 알림 수·보존과 기본 복원 계약은 같고 초기 영역 상태만 바뀌었다. |
| `hbstudio/tests/start/launch.rs`<br>`the_window_waits_for_the_ui_state_only_and_the_shell_is_drawn_while_the_folder_is_scanned`<br>`hbstudio/tests/start/paths.rs`<br>`the_folder_window_opens_the_chosen_folder_and_no_choice_does_nothing` | 스캔 완료와 폴더 선택 뒤 예상 트리를 현재 언어의 기본 Tests 세 구역과 프로젝트 상대경로로 바꿨다. 스캔 전 상태와 폴더 선택 취소 사례는 유지한다. | 비어 있지 않은 정상 프로젝트에서 Folders를 명시적으로 열어 새 기본 트리를 우회하면 회귀를 잡지 못한다. |
| `hbstudio/tests/start/settings.rs`<br>`the_settings_theme_mode_reaches_both_windows_and_an_invalid_one_draws_the_default`<br>`hbstudio/tests/surface/facts.rs`<br>`the_settings_font_range_and_defaults_are_the_kits` | 테마 오류의 결과와 키트/모델 기본 대조를 System에서 Dark로 바꾸었다. | 기본값 변경은 의도한 계약이다. 명시적 Dark 저장도 단순 기본 Dark로 통과하던 약점은 F6의 추가 검증 대상이다. |
| `hbstudio/tests/test_formats/mod.rs`<br>`formats_switch_without_editing_and_both_file_dialogs_use_the_same_conversion` | CSV 원문 줄 목록을 비교하던 부분을 실제 읽기 전용 표의 열 개수·행 셀(변경된 매개변수와 원본 줄 포함) 비교로 바꿨다. | 형식 전환은 내보내기 바이트를 변경하지 않는다. 표의 구조로 읽을 수 있게 된 결과와 기존 가져오기·내보내기 바이트를 함께 검증한다. |

### 기존 시험도 사용하는 공통 도우미

| 파일과 도우미 | 바뀐 점과 이유 |
|---|---|
| hbs_shell/tests/subviews/mod.rs · selected_buttons | 선택 배경 토큰을 `ElementHover`로 교체해 새 나뉜 선택의 실제 칠에서 어느 하위 보기를 골랐는지 읽는다. |
| hbs_ui/src/scrollbar_tests.rs · Host | 16px를 명시해 종전의 32 DIP 고정 행·240 DIP 뷰포트에 대해 손으로 계산한 스크롤 위치 단언을 보존했다. 단순히 기본 14를 넣어 기대를 느슨하게 하지 않았다. |
| hbs_ui/tests/editor/frame.rs · PADDING, hbs_ui/tests/tabs/mod.rs · open | 에디터 좌표 계산에서 14px의 여백 7 DIP를 사용한다. 고정폭 탭의 기존 세 페이지 네 항목 사례는 50rem 뷰포트로 고정해 기본 배수의 영향을 떼었다. |
| hbs_view_settings/tests/settings/mod.rs · Widgets / stops_of / choose_segment / depth_item / unusable_items | 언어 콤보와 테마·입체감 나뉜 선택의 실제 개수·탭 차례를 구분하고, 초기화와 꺼짐의 독립적인 기대 행에 입체감을 넣었다. 이 도우미를 쓰는 파일·쓰기·승인·검색과 키 시험은 같은 화면 경로를 실행한다. |
| hbs_workspace/tests/fixture/contract27.rs · decoded, contract27a2.rs · token | 손으로 만든 읽기 결과 모형은 입체감 문자열 넷과 `UnknownDepth`까지 구분하고 쓰기 모형은 선택값의 철자를 바이트로 만든다. 기존 파일 왕복과 주위 바이트 보존 검사가 새 설정에도 걸린다. |
| hbstudio/tests/run/{choices,real,stage_five}.rs · open / enter / confirm_file / start_debug | 파일 수·범위 수로 이동 횟수를 합산하던 도우미를 실제 키보드 Home/Down과 그린 행의 이름·선택 경계로 바꿨다. 끝내지 않은 시뮬레이션, 디버그, 실행 종료·닫기 시험이 섹션 머리나 다른 파일을 Enter하지 않게 한다. 확인 준비 상태를 계속 검사한다. |
| hbstudio/tests/measurements/mod.rs · measure_in, examples/studio_measure/main.rs · sample_reports_all_views_and_each_latency_boundary | 예전 스텝 카드의 캐럿/위젯 좌표 대신 실제 그린 가상 슬롯 행의 인덱스·중앙 좌표에서 키를 보내고, 그 다음 그린 선택과 보이는 범위 변화를 측정한다. 일반 모델의 선택을 바꾸기만 한 것을 렌더 지연으로 계산하지 않는다. |
| hbstudio/tests/surface/one_language.rs · menu_title_has_english / scan | 메뉴 제목 뒤 같은 메뉴에 연결된 `with_english`의 영어 한 쌍만 허용하도록 소스 검사의 두 경로를 확장했다. 다른 메뉴의 영어나 항목의 영어로 제목을 대신하면 실패한다. 합성 사례의 명령 라벨 호출도 현재 API 이름에 맞췄다. |
| hbstudio/tests/ui_corner/mod.rs · SETTING_11_KNOB | 모양 항목 추가로 뒤로 밀린 실제 설정 승인 토글의 인덱스를 10으로 고쳐 같은 모서리·손잡이를 본다. 다른 컨트롤의 색을 찾아 통과하지 않게 한다. |
| hbstudio/tests/support/engine.rs · copy_folder / tests/hbstudio.rs / tests/uix/simulation.rs | 공통 복사 도우미를 장면 시험에서도 쓰도록 공개 범위를 같은 크레이트 안에서 넓히고 `uix` 시험 모듈을 등록했다. 시뮬레이션 중단·모니터, 대화·검토를 실제 앱 모델로 재현할 수 있도록 한 시험 기반 변경이다. |

### 새로 추가한 독립 사례

이 사례들은 기존 단언을 교체하지 않았다. 위 표에 실은 대체 시험을 제외하고 새로 잡게 된 실패 조건을 적었다.

| 파일과 시험 | 잡는 실패 |
|---|---|
| `hbs_station/tests/monitor/words.rs`<br>`separators_in_evidence_stay_in_their_own_localized_part` | 값이나 미지 원문 안에 들어 있는 구분자를 열 경계로 쓴다. |
| `hbs_ui/src/button.rs`<br>`status_label_wraps_full_words_and_unbroken_values_in_a_narrow_panel` | 긴 영문·한글·공백 없는 값을 자르거나 아이콘을 줄이고 짧은 칩의 높이를 바꾼다. |
| `hbs_ui/src/fonts.rs`<br>`font_failure_keeps_the_native_diagnostic_in_both_languages` | 글꼴 설치 실패 때 원래 진단을 버리거나 한국어 창에 영어 안내만 보인다. |
| `hbs_ui/src/fonts.rs`<br>`ui_and_editor_runs_shape_both_alphabets_in_the_embedded_family` | 영어 또는 한국어의 실제 글리프를 묶은 UI·편집기 글꼴 외의 글꼴로 그린다. |
| `hbs_ui/src/surface.rs`<br>`chosen_segment_and_popup_follow_all_four_depths_in_both_themes` | 입체감이나 테마 변경이 선택한 칸·떠 있는 면에 반영되지 않는다. |
| `hbs_ui/src/tabs.rs`<br>`studio_tab_titles_are_painted_in_full_at_the_default_ui_size` | 닫기와 저장 표시 공간이 남아야 하는 파일 탭의 이름을 여유 폭에서도 줄인다. |
| `hbs_view_bench/tests/panel/mod.rs`<br>`make_safe_and_its_reason_remain_separate_at_ui14` | 좁은 벤치 패널에서 안전 단추와 쓸 수 없는 이유가 겹치거나 잘린다. |
| `hbs_view_bench/tests/setup/mod.rs`<br>`setup_step_labels_fit_at_ui14` | 영어·한국어 마법사 단계 이름을 실제 글자보다 좁게 배치한다. |
| `hbs_view_command/tests/form/values.rs`<br>`command_source_precedes_the_localized_help_at_ui14` | 다른 문서 판의 코드를 보이거나 원문 구역을 명령 도움말 뒤에 놓는다. |
| `hbs_view_diagram/tests/diagram/fx_lane.rs`<br>`conditional_wait_draws_its_timeout_without_a_known_completion` | 조건 대기의 한계를 확정된 완료 시각으로 그린다. |
| `hbs_view_dut/tests/fields/layout.rs`<br>`dut_form_headers_and_commands_fit_in_both_languages` | 언어에 따라 DUT 폼 제목과 실제 편집 단추가 겹치거나 잘린다. |
| `hbs_view_explorer/tests/explorer/rows.rs`<br>`both_mode_buttons_fit_at_ui14` | 프로젝트 패널의 테스트·폴더 선택 글이 한 언어에서 잘린다. |
| `hbs_view_explorer/tests/explorer/rows.rs`<br>`bound_profile_follows_the_current_choice_and_later_changes` | 시작 전에 선택한 DUT를 놓치거나 변경·해제 뒤에도 이전 표시가 남는다. |
| `hbs_view_explorer/tests/explorer/rows.rs`<br>`scripts_commands_and_profiles_come_from_the_index` | 그룹만 선언한 파일을 테스트에 넣거나 그룹을 선언한 파일을 잃는다. |
| `hbs_view_explorer/tests/explorer/rows.rs`<br>`selected_profile_expands_declared_role_types_and_simulation` | DUT 역할·타입·모델을 파일 이름에서 추측하거나 실제 선언을 가린다. |
| `hbs_view_monitor/tests/session/mod.rs`<br>`measurement_headers_align_with_cells_and_details_show_full_evidence` | 측정 열과 머리가 어긋나거나 선택 행 상세에서 수집 구간·검증 근거가 빠진다. |
| `hbs_view_packs/src/manager/tests.rs`<br>`narrow_pack_and_detail_rows_reveal_and_copy_the_full_digest` | 좁은 목록이나 상세에서 긴 해시가 열을 넘거나 전체 문구가 툴팁·복사에서 빠지는 변경 |
| `hbs_view_packs/src/manager/tests.rs`<br>`pack_list_details_and_action_labels_fit_at_ui14` | 영어·한국어에서 팩 목록·상세가 겹치거나 조작 이름이 잘린다. |
| `hbs_view_problems/tests/problems/mod.rs`<br>`scope_choices_and_check_project_stay_separate_at_ui14` | 진단 범위를 바꾸는 컨트롤과 프로젝트 검사 단추가 겹친다. |
| `hbs_view_run/tests/run/mod.rs`<br>`run_settings_keeps_choices_and_footer_legible_at_ui14` | 실행 설정의 확인 단추와 선택 목록이 겹치거나 선택 목록이 높이 0이 된다. |
| `hbs_view_settings/tests/settings/writes.rs`<br>`depth_segments_round_trip_each_word_and_reset_preserves_the_other_lines` | 입체감 네 값 중 하나를 다른 철자로 쓰거나 초기화하며 다른 키·줄끝을 바꾼다. |
| `hbs_view_source/src/csv_grid.rs`<br>`decoded_fields_slot_bands_and_details_follow_the_source` | 인용된 쉼표를 새 필드로 나누거나 띠·근거 소스 줄을 한 행씩 어긋나게 한다. |
| `hbs_view_source/src/csv_grid.rs`<br>`refusal_keeps_the_source_and_uses_the_translated_detail` | 거부 표에서 원문이나 번역된 세부 사유가 빠진다. |
| `hbs_view_source/tests/part2/csv_grid.rs`<br>`csv_headers_fit_at_ui14_and_details_follow_the_painted_selection` | CSV 머리의 끝이 잘리거나 행을 바꿔도 상세가 첫 행에 머문다. |
| `hbs_view_welcome/src/lib.rs`<br>`start_rows_fit_both_languages_and_recent_paths_have_their_own_column` | 시작 동작이 한국어에서 잘리거나 최근 폴더 이름과 경로가 겹친다. |
| `hbstudio/tests/start/commands.rs`<br>`the_seven_menus_fit_and_help_opens_in_the_current_window` | 일곱 메뉴가 충돌하거나 도움말의 키 목록·앱 정보가 별도 앱으로 열린다. |
| `hbstudio/tests/start/documents.rs`<br>`the_explorer_marks_the_initial_dut_and_follows_the_workspace_picker` | 조립이 기존 DUT 선택이나 실제 DUT 선택기의 다음 선택을 탐색기에 연결하지 않는다. |
| `hbstudio/tests/start/launch.rs`<br>`the_status_bar_tracks_line_and_unicode_column_of_the_source_caret` | 같은 줄 안에서 한글 열만 옮겼는데 상태 표시줄의 줄·열이 갱신되지 않는다. |
| `hbstudio/tests/start/settings.rs`<br>`button_depth_reaches_both_windows_and_invalid_raw_is_preserved` | 입체감이 두 창 중 하나에만 반영되거나 유효하지 않은 저장 원문이 사라진다. |
| `hbstudio/tests/surface/one_language.rs`<br>`a_menu_title_needs_english_on_its_own_menu` | 다른 메뉴에 적힌 영어 제목을 재사용해 이 메뉴의 번역 누락을 놓친다. |
| `hbstudio/tests/uix/mod.rs`<br>`halt_and_monitor_identify_the_same_simulated_run_and_the_saved_assertion` | 모니터와 멈춘 위치에 서로 다른 실행 ID·소스 줄·시계를 사용한다. |
| `hbstudio/tests/uix/mod.rs`<br>`review_scene_has_a_pending_permission_and_a_real_diff_while_the_source_is_unchanged` | 대기 중인 권한이나 실제 차이가 빠지거나 검토 전 파일을 변경한다. |

### 이번 수정 회차의 시험 변경 (82a541f1..76e03ae0)

아래는 수정 전후의 시험 본문과 그 시험이 호출하는 도우미를 대조한 기록이다. 마지막 칸은 단언으로 구별할 수 있는 회귀 예시다. 변이를 실제 실행한 결과와 gate의 판정은 별도 실행 기록에서 확인한다. 주도 측 검증 기록은 최종 시험 1,151개, 조립 369/369 두 번(81.14초·80.15초), 최종 메뉴 시험 한 건 재실행, Clippy·fmt 통과다.

#### 글자, 버튼, 경계선

| 파일과 시험 | 무엇을 바꿨고 왜 바꿨는가 | 잡는 회귀 |
|---|---|---|
| `hbs_ui/src/metrics.rs`의 `rem_dimensions_scale_at_bounds_and_default_but_lines_do_not` | J1. 설정 최소·기본·최대에서 제목 1rem, 본문 0.875rem, 보조 0.78rem을 각각 검사한다. 기본 설정의 1rem은 14px, 실제 UI 글자는 12.25px다. 종전의 배치 비율과 고정 선 두께 검사도 남겼다. | 보조와 본문 역할을 서로 바꾸거나 글자에 맞춰 배치 rem까지 줄이면 실패한다. |
| `hbs_ui/src/text_input_tests.rs`의 `font_roles_scale_actual_bounds_placeholder_and_caret_and_reuse_shaping` | 원래 단언은 UI/문서 글꼴을 따로 바꿨을 때 한 줄 입력의 실제 글자, 한 줄 뷰포트, 바깥 상자와 왼쪽 여백, 캐럿도 함께 변하는지를 지켰다. UI/문서 설정 (12,24), (16,16), (24,12)를 실제로 그린다. UI는 설정×0.875, 문서는 설정 그대로여야 한다. 뷰포트 높이 1.5×글자, 바깥 높이 2×글자+2, 왼쪽 여백 0.5×글자+1에만 그리기 경계의 **물리 1픽셀** 오차(`px(1. / scale_factor)`)를 허용한다. 캐럿과 뷰포트 높이 일치, 실제 요소와 프레임 경계 일치, 포커스와 비활성 placeholder, 유휴 redraw·캐럿 이동에서 shaping 횟수 불변을 확인한다. | 캐럿만 옛 글자 크기를 쓰거나 여백을 없애거나 다시 그릴 때마다 shaping하면 실패한다. 배율에 따른 소수점 경계만 반올림된 경우 통과한다. |
| `hbs_ui/src/text_area_tests.rs`의 `height_grows_from_four_to_twelve_rows_then_scrolls_and_reveals_caret` | 원래 계약인 4줄 최소, 6줄 내용에 맞춘 증가, 12줄 최대와 이후 스크롤을 그대로 시험한다. 실제 1·6·40줄 텍스트에서 모델 줄 수는 정확해야 하고, 뷰포트 높이 6·9·18×글자만 물리 1픽셀까지 허용한다. 마지막 줄이 보이고 캐럿이 뷰포트 안에 있는지도 검사한다. | 최대가 한 줄 달라지거나 마지막 캐럿으로 스크롤하지 않으면 실패한다. |
| 같은 파일의 `appearance_and_width_reflow_while_idle_selection_and_scroll_reuse_layout` | UI/문서 각각의 실제 글자와 캐럿 높이(1.5×)를 정확히 대조한다. UI 기대만 0.875배로 옮겼다. 폭을 넓힐 때 줄 수 감소, 유휴·선택·스크롤에서 shaping 재사용, 캐럿의 뷰포트 포함을 계속 검사한다. | UI 역할만 바뀌지 않거나 문서까지 0.875배로 줄이거나 캐시를 버리면 실패한다. |
| `hbs_ui/src/tests.rs`의 `actual_elision_preserves_complete_korean_syllables_and_token_text_style` | 실제 말줄임 라벨의 글자와 줄 높이를 UI 본문 배수에 맞춘다. 잘린 한글 음절, 토큰 색·서체를 확인하는 원래 검사는 유지한다. | 본문 크기를 되돌리거나 한글 음절을 훼손하면 실패한다. |
| `hbs_ui/src/split.rs`의 `hit_area_scales_at_font_bounds_while_visible_line_stays_one_dip`, `hbs_shell/src/shell_tests.rs`의 `separators_drag_preferences_and_reopen_without_losing_them` | 분리선의 영역·저장 길이·드래그 한 걸음 계산에는 설정의 1rem을 쓴다. 실제 경계의 1 DIP와 조정한 크기의 재열기 검증을 유지한다. | 본문 축소 때문에 분리선 클릭 면적이나 저장한 패널 폭이 달라지면 실패한다. |
| `hbs_ui/tests/toggle/mod.rs`의 `the_switch_is_slightly_rounded_in_every_state_at_each_ui_font`, `hbstudio/tests/ui_corner/mod.rs`의 `radii_are`, `hbs_ui/examples/gallery/main.rs`의 `every_page_draws_inside_the_window_at_three_font_sizes_in_both_themes` | 반지름·설정된 화면 배율·갤러리 뷰포트에는 1rem을 기준으로 쓴다. 여러 크기와 상태에서 실제 칠한 모서리와 페이지 경계를 비교한다. | 0.875배 글자 높이를 배치 단위로 쓰면 화면 형상 대조가 어긋난다. |
| `hbs_ui/tests/support/tests.rs`의 `window_size_fonts_theme_activation_and_clipboard_change_as_asked`, `hbs_shell/tests/support/tests.rs`의 `layout_events_appearance_and_window_size_change_as_asked`, `hbs_view_settings/tests/support/tests.rs`의 `the_view_is_the_focused_root_of_its_window`와 `settings/writes.rs`의 `the_window_appearance_is_not_changed_by_the_view` | 도우미에 지정한 UI 설정값과 설정 뷰의 권한을 볼 때 1rem을 관찰한다. UI 본문 배수는 위 키트의 실제 글자 시험에서 독립적으로 검사한다. | 지정한 설정 크기의 전달이 끊기거나 설정 뷰가 스스로 창 외관을 바꾸면 실패한다. |
| `hbs_ui/src/fonts.rs`의 `studio_labels_and_command_code_paint_the_embedded_fonts_and_full_descenders`, `src/editor/layout.rs`의 `source_rows_paint_korean_and_english_in_d2coding` | F16/V1. 옛 `ui_and_editor_runs_shape_both_alphabets_in_the_embedded_family`의 한·영 검증을 실제 라벨·두 줄 명령·소스 행에 걸었다. 두 글꼴 이름을 고정해 그려진 run마다 비교한다. 두 번째 명령 줄의 `_`, `g`, `j`는 글리프의 잉크가 있고 아래 경계를 넘지 않아야 한다. 소스 행은 내용과 15px를 독립 검사한다. | UI와 고정폭 글꼴을 바꾸거나 영문만 적합한 다른 서체를 섞거나 마지막 줄 아래를 자르면 실패한다. |
| `hbs_ui/src/surface.rs`의 `text_primary_icon_and_segment_have_the_sampled_faces_and_shadows`, `section_rows_separate_at_the_top_and_share_the_outer_bottom_border` | 견본의 두 테마에서 버튼 종류·깊이·상태별 면, 그림자 순서와 색을 비교하고 상태 항목의 평면 처리를 검사한다. 정보 표의 행은 위에만 선을 두어 바깥 상자와 끝선을 공유하는지 검사한다. | 선택 버튼의 그림자를 일반 버튼과 같게 만들거나 행의 아랫선을 다시 더하면 실패한다. |
| `hbs_ui/tests/corners/mod.rs`의 `every_depth_paints_a_keyboard_focus_ring_on_each_button_kind` | 두 테마×네 깊이에서 일반·아이콘·주요·선택·상태 버튼에 실제 Tab으로 이동한다. 각각의 실제 포커스와 그 경계에 칠한 포커스 색 선을 확인한다. 평면 주요 버튼은 바깥 고리의 2px 간격을 검사한다. | Bevel 테두리가 포커스 선을 덮거나 특정 종류에서 포커스 색이 그려지지 않으면 실패한다. |
| `hbs_ui/src/icons.rs`의 `all_lucide_bytes_match_the_pinned_upstream_release` | F7. 원래 아이콘에 새 패널·더보기 아이콘 여덟 개를 더해 표의 아이콘 목록 전체와 `Icon::ALL`의 순서·개수를 대조한다. 원본별 길이와 바이트 지문을 검사한다. | 원본 여덟 개 중 하나를 누락하거나 모양만 비슷한 SVG로 교체하면 실패한다. |

#### 탭, 명령과 상태

| 파일과 시험 | 무엇을 바꿨고 왜 바꿨는가 | 잡는 회귀 |
|---|---|---|
| `hbs_ui/src/tabs.rs`의 `studio_tab_titles_are_painted_in_full_at_the_default_ui_size` | V2. 720px의 실제 가운데 띠에서 한·영 고정 패널 세 개와 활성 문서 한 개를 그린다. 페인트한 제목 전체, 짧은 패널 폭이 파일보다 좁음, 저장 안 됨 점과 활성 문서 닫기 표시가 함께 보임, 마지막 탭이 오른쪽 경계를 넘지 않음을 검사한다. | 너비를 모두 같은 값으로 되돌리거나 파일의 두 표시 중 하나가 제목 자리를 빼앗으면 실패한다. |
| `hbs_shell/tests/tabs/mod.rs`의 `the_close_mark_of_a_tab_requests_its_close`와 `entry`, `tests/support/mod.rs`의 `center_tab` | 가운데 탭의 클릭 지점을 실제 그린 프레임에서 찾는다. 활성 파일은 hover 전에도 닫기 표시가 있고, 비활성 깨끗한 파일은 hover 후 직접 닫히며, 옆으로 옮겨온 저장 안 된 파일을 닫으면 확인창이 뜨는 흐름을 보존한다. | 닫기를 누르면 먼저 다른 문서가 활성화되거나 저장 안 된 문서가 확인 없이 닫히면 실패한다. |
| `hbs_shell/tests/dialog/mod.rs`의 `a_press_outside_the_dialog_does_nothing_and_reaches_nothing_beneath`, `finder/mod.rs`의 `escape_a_press_outside_and_ctrl_p_close_the_file_finder_with_dismissed`, `palette/mod.rs`의 `ctrl_shift_p_and_f1_open_and_close_the_palette_and_focus_goes_back` | 바깥 클릭을 보낼 셸 탭 좌표를 고정 폭 산술에서 실제 첫 탭 가운데로 바꿨다. 대화상자 아래로 입력이 새는지, 찾기·팔레트 닫힘 사건이나 포커스 복귀가 맞는지를 그대로 확인한다. | 빈 공간을 클릭한 결과로 탭에 대한 입력 차단이 성공한 것처럼 보이는 허점을 막는다. |
| `hbs_shell/src/shell_tests.rs`의 `restored_closed_center_starts_with_visible_focus` | F17. 각 구역의 등록된 활성 패널 ID, 닫힌 가운데, 왼쪽의 21rem 선호 폭을 넣고 복원 후 전체 `LayoutState` 동등성을 되살렸다. 초기 상태 막대 포커스와 다음 Tab의 실제 대상도 검사한다. | 가운데가 닫혀 있어도 다른 구역의 패널이나 크기가 초기화되면 실패한다. |
| `hbstudio/tests/fx_ui1b/chrome.rs`의 `the_menus_save_is_disabled_without_a_document_tab`, `the_bench_header_menu_rechecks_connection_and_pending_reasons_on_open` | F17/F1/J6. 문서가 없을 때 저장의 전체 이름·이유·비활성, 폴더 열기·새 문서·설정·종료 네 행의 활성, 문서를 연 뒤 저장의 활성·이름을 확인한다. 벤치 구역의 같은 더보기 메뉴를 연결 전, 비무장 연결, 안전 조치 응답 대기 중에 다시 열어 연결 닫기 행과 팔레트가 같은 이유를 보여 주는지 확인한다. | 저장 외의 정상 항목을 함께 끄거나 연결 상태 변화 후 오래된 이름·이유·활성을 쓰면 실패한다. |
| `hbstudio/tests/fixture/mod.rs`의 `menu_groups_and_their_rows_match_the_confirmed_design`, `tests/start/commands.rs`의 `the_seven_menus_fit_and_help_opens_in_the_current_window` | F5. 손으로 적은 일곱 메뉴의 순서와 각 한글 라벨·대상 명령 ID 또는 하위 메뉴 종류를 함께 대조한다. 실제 메뉴와 팔레트의 키·활성·비활성 이유도 이 독립 표의 대상으로 조회한다. 최근 폴더 및 기록 내보내기 하위 항목에 대한 종전 관찰도 남겼다. | 표시 이름을 그대로 둔 채 Step In과 Step Out의 명령 ID만 맞바꿔도 실패한다. |
| `hbstudio/tests/start/commands.rs`의 `the_open_menu_rows_fit_both_languages_and_hover_switches_sections` | F4/F10/J6. 한·영 1280×800 창에서 첫 메뉴를 클릭한 뒤 나머지 여섯 메뉴로 포인터를 옮긴다. 실제 글꼴로 비활성 이유를 포함한 행과 키를 측정해 각각 팝업 경계와 서로의 공간을 지키는지, 구분선 위치가 일곱 개의 독립 기대 목록과 같은지 검사한다. | 고정 폭이 긴 한글 이유나 단축키를 자르거나 hover 전환·구분선 한 곳을 빠뜨리면 실패한다. |
| `hbstudio/tests/fx_newprj/palette.rs`의 `the_new_project_commands_id_is_written_once` | 새 독립 메뉴 표에도 명령 ID 원문이 필요해 제품 소스 조사에서 `fixtures` 디렉터리만 제외한다. 제품의 유일한 리터럴이 `assembly_commands.rs`에 있고 등록 코드가 상수를 쓰는 기존 규칙을 유지한다. | 제품 코드에 명령 ID 리터럴을 다시 복제하면 계속 실패한다. |
| `hbs_shell/tests/panels/mod.rs`의 `a_region_without_room_opens_hidden_and_focus_stays` | F13. 요청은 저장되지만 영역이 그려지지 않을 때 포커스 유지와 실제 ‘공간 부족’ 표시, 선택 강조 소멸을 함께 본다. 1280×800으로 늘리면 선택 강조가 돌아오고 사유가 사라져야 한다. | 사용자가 볼 수 없는 패널에 선택 색을 남기거나 충분한 공간에서도 경고를 남기면 실패한다. |

#### 설정, 키 순서와 G1 파이프

| 파일과 시험 | 무엇을 바꿨고 왜 바꿨는가 | 잡는 회귀 |
|---|---|---|
| `hbstudio/tests/start/settings.rs`의 `the_settings_font_sizes_reach_the_window_and_invalid_ones_draw_the_default` | F6. 정상 쓰기 직전 값과 기본값이 겹치던 검사를 분리했다. UI 20·문서 18을 그린 뒤 UI 17을 적용해 제목 높이 2.25×17을 보고, 파일의 99를 다시 읽어 제목이 기본 14에 해당하는 높이와 모델의 무효 상태를 보이는지 검사한다. | 정상 쓰기를 무시하거나 잘못된 값을 읽은 뒤 마지막 정상값 17을 고수하면 실패한다. |
| 같은 파일의 `the_settings_theme_mode_reaches_both_windows_and_an_invalid_one_draws_the_default` | F6. 처음부터 Light를 설정해 주 창·설정 창을 확인한 뒤 Dark, Light로 바꾼다. 무효 문자열을 다시 읽은 뒤 두 창이 기본 Dark가 되는지 확인한다. | 영구 Dark, 마지막 Light 유지, 한 창만 갱신하는 구현을 구분한다. |
| 같은 파일의 `button_depth_reaches_both_windows_and_invalid_raw_is_preserved` | F6. 파일의 Gradient로 시작해 두 창에서 Flat·SoftShadow·Bevel을 실제 적용한 뒤 잘못된 값을 읽는다. 원문 보존과 명시된 기본 SoftShadow 적용을 함께 검사한다. | 항상 기본 깊이를 그리거나 잘못된 값에서 마지막 Bevel을 그대로 쓰면 실패한다. |
| `hbs_view_settings/tests/settings/writes.rs`의 `font_size_tab_order_decrements_edits_increments_and_resets`, `settings/mod.rs`의 `focus_part`, `hbstudio/tests/stage3/edits.rs`의 `a_font_write_from_the_settings_window_is_painted_by_both_windows` | F12. 글자 행에서 키보드로 감소→입력→증가→초기화 순서를 실제 사용한다. 시작 16에서 감소 15, 직접 입력 19와 파일 저장, 증가 20, 초기화로 설정 항목 삭제를 확인한다. 기존 조립 시험의 실제 입력 필드까지의 Tab 수를 14에서 15로 조정해 두 창에 적용되는지 계속 검사한다. | 감소와 입력 순서가 뒤집히거나 Enter가 이웃 컨트롤을 작동시키면 실패한다. |
| `hbstudio/tests/support/pipe.rs`의 `waiting_for_a_pipe_reply_leaves_the_test_dispatcher_free` | G1. 응답을 만드는 일을 GPUI 전경 큐에 넣고, 대기는 다른 OS 스레드에서 수행하는지 스레드 ID와 실제 응답을 검사한다. 독자는 한 번에 한 요청만 맡고 버퍼를 돌려주며, 완료가 대기자를 깨운다. | 전경 스레드가 다음 줄을 동기로 기다리면 답을 만들 작업이 실행되지 않거나 스레드 비교가 실패한다. |
| `hbstudio/tests/aic_a/mod.rs`의 가져오기·조작 handshake와 `a_new_file_goes_through_the_review_and_is_written_new_on_accept`, `aic_p/mod.rs`의 `operated_as`·`ended`, `aic_p/cards.rs`의 개인 승인·철회/취소/대화 닫기 세 시험, `look.rs`의 `the_state_is_what_the_screen_shows`, `runs.rs`의 승인 실행·무승인 실행/첫 중지 두 시험 | G1. 실제 감독 프로세스가 보내는 다음 한 줄을 비동기로 기다린다. 원래 handshake·대화록 대조, 카드 결정·거부, 화면 상태, 실행 주체·중지 순서, EOF와 종료의 검사 경로를 보존한다. 직접 만드는 프로젝트는 공용 fixture의 DUT 프로필을 복사하고, `support/engine.rs`는 이 시험에서 사용할 실제 엔진·simhost 또는 지정된 재생 peer만 설치한다. | GPUI가 응답을 보내야 다음 줄이 오는 상황의 교착을 드러낸다. 감독 한도와 실제 회신 대조가 남아 잘못된 승인·엔진 메시지도 여전히 실패한다. |

#### F17 시험 변경 대조표

UIX-B 수정의 비교 기준은 `53f5d707..371cb5a9`이다. 병합 `615c9cb3`은 두 부모 `371cb5a9`와 `76e03ae0`를 대조했다. 마지막 표는 통합점 `2db8f6b1` 이후 마무리 변경을 다룬다. 같은 기능을 상위 조립과 하위 뷰에서 확인하는 경우 두 관찰 지점을 구분했다.

##### UIX-B 수정 회차

| 크레이트와 시험 | 기대를 바꾼 이유와 검출하는 회귀 |
| --- | --- |
| hbs_view_explorer · `scripts_commands_and_profiles_come_from_the_index` | 색인에서 선택한 프로필에 오류가 있어도 선택·경고가 함께 보인다. 부모 행의 경고 아이콘, 선택 표지와 자식에 적힌 같은 원인을 확인해 프로필을 접으면 오류가 사라지는 경우를 잡는다. |
| hbs_view_explorer · `tests_filter_keeps_unknown_files_and_reveals_matching_tests` | smoke와 bench 태그가 있는 테스트와 읽지 못하는 파일을 한 폴더에 둔다. smoke 필터에서 일치하는 자식만 펼치고, 색인 실패 파일은 경고 행으로 남겨야 한다. 태그가 미상인 파일을 불일치로 처리하면 실패한다. |
| hbs_workspace · `saving_a_parent_profile_refreshes_the_inherited_roles` | 실제 문서 저장으로 부모에 역할 link와 타입 console을 추가한다. 다시 읽은 자식 프로필에도 그 역할이 나타나야 한다. 열린 문서만 갱신하거나 정규화한 Windows 경로와 색인 경로가 맞지 않아 새 색인이 오지 않으면 실패한다. |
| hbs_view_command · `source_preview_requires_the_answers_document_revision` | 같은 문서와 같은 줄에서 Answer의 판과 현재 판이 일치할 때 원문을 확인하고, 편집으로 판만 바꿨을 때 원문 행이 사라지는지 본다. 이전 답에 새 줄을 붙이는 오류를 잡는다. |
| hbs_view_source · `a_windowed_record_keeps_the_slot_and_both_source_lines` | CSV 2행의 TC/Sequence 3/7에 대응하는 `within`과 하위 `expect`를 함께 확인한다. 표의 .hbt 열은 3–4, 상세는 두 줄의 실제 바이트와 슬롯 3/7이어야 한다. 하위 한 줄만 보이는 매핑을 잡는다. |
| hbs_view_source · `refusal_activation_emits_the_original_line_for_keyboard_and_double_click` | 거부 행 두 개에 서로 다른 원문 줄을 넣는다. 한 번 클릭은 선택만 하고 Enter와 다른 행의 두 번 클릭만 각각 정확한 줄로 이동해야 한다. 첫 클릭에 이동하거나 표시 순번을 원문 줄로 쓰면 실패한다. |
| hbs_view_diagram · `outside_selection_reveals_the_fold_and_self_selection_emits_once` | 외부 선택으로 접힌 사슬이 열리고 자체 선택은 한 번만 통지되는 기존 기대에 실제 키 입력으로 펼친 부모에서 첫 자식으로, 자식에서 직속 부모로 이동하는 단언을 더했다. 좌우 키가 현재 행에 머물거나 형제로 가면 실패한다. |
| hbs_view_steps · `the_chosen_card_draws_its_windows_as_lanes_on_one_axis` | 선택한 카드와 다음 카드의 좌우 경계, 제목·줄 수·종류별 개수, 같은 축 위 역할의 지령과 두 창 끝 위치를 측정한다. 작은 창을 축 끝까지 늘리는 오류, 카드별 너비 차이 및 선택 슬롯 밖 줄의 혼입을 잡는다. 짧은 Rows에서 선택하면 상세의 실제 원문·위치·모름 이유 및 ‘줄로 가기’ 사건의 원문 줄 ID까지 확인한다. |
| hbs_view_steps · `a_length_the_plan_does_not_know_builds_no_lane_and_loops_are_named` | 길이가 없는 행에 가짜 시간 레인을 그리지 않는 기존 단언에 ‘순서 · 시간 창 없음’의 실제 표시를 추가했다. 빈 시간 축을 정상 레인처럼 보이거나 안내를 빼면 실패한다. |
| hbs_view_steps · `literal_projections_keep_cards_parts_windows_and_resource_lanes`, `a_person_line_is_a_row_with_the_length_of_the_person_s_answer` | 긴 계획 근거를 선택 상세로 옮겼다. 전자는 가상화된 Rows에서 같은 파일의 실제 동작을 골라 장비 동작의 미상 길이를 확인한다. 후자는 ask/operator의 원문은 목록에 남기고, 각각 선택해 ‘사람의 답’에 따른 미상 길이를 확인한다. 단순히 목록에서 설명을 지우거나 두 종류의 이유를 섞으면 실패한다. |
| hbs_view_steps · `loop_values_and_skip_reason_come_from_the_plan_rows`, `unresolved_without_projection_keeps_the_raw_command_and_no_duration` | 선택한 건너뜀 행은 계획이 준 사유로 표시하고, 투영이 없는 미해결 행은 알려지지 않은 길이·원문과 함께 ‘풀리지 않음’을 표시해야 한다. 건너뜀을 숨기거나 정상·해결됨처럼 그리면 실패한다. |
| hbs_view_run · `four_scope_choices_follow_the_current_outline_and_stay_in_one_file` | 표시되는 푸터의 Tab 차례를 따라 취소와 확인을 구분하도록 조작을 바꿨다. 파일 안의 네 실행 범위와 실제 선택 대상에 관한 기존 단언을 유지한다. 목록에서 바로 실행하거나 다른 테스트의 범위로 넘어가면 실패한다. |
| hbs_view_run · `mouse_target_buttons_and_option_activation_follow_the_drawn_choices` | 두 대상 단추의 실제 경계를 클릭한다. 연결된 벤치가 없을 때 그 이유와 현재 Simulation 선택을 확인하고, Debug 옵션은 한 번 클릭으로 선택하고 두 번 클릭으로 값이 바뀌는지 본다. 꺼진 벤치를 적용하거나 첫 클릭만으로 옵션을 뒤집으면 실패한다. |
| hbs_view_monitor · `inserting_an_earlier_series_clears_the_previous_measurement_selection` | 첫 측정의 선택 뒤 앞에 정렬되는 다른 계열을 삽입한다. 이전 인덱스가 가리키는 다른 계열을 선택한 채 상세에 띄우면 실패한다. |
| hbs_view_packs · `a_chosen_pack_shows_its_detail_and_its_state_has_an_icon` | Pack·Drivers 등의 구역 머리가 생겨 상세 행 타입이 달라졌다. 실제 상세의 글과 아이콘을 꺼내 기존 상태·팩 자리·선택 상세의 증거를 그대로 비교한다. 팩 자리나 검증 상태를 잃어도 행 개수만으로 통과하는 경우를 막는다. |

##### UIX와의 병합에서 조정한 뷰 시험

| 시험 | 기대를 바꾼 이유와 검출하는 회귀 |
| --- | --- |
| `setup_step_labels_fit_at_ui14`, `dut_form_headers_and_commands_fit_in_both_languages`, `run_settings_keeps_choices_and_footer_legible_at_ui14`, `pack_list_details_and_action_labels_fit_at_ui14`, `the_chosen_card_draws_its_windows_as_lanes_on_one_axis` | UI 14의 실제 본문은 12.25px다. 글줄 폭을 그때의 `UiMetrics::ui_font_size()`로 모양낸 뒤 실제 셀·행·단추와 비교한다. 설정 수치를 본문 픽셀로 오인한 측정을 제거하고 두 언어의 실제 글, 옆 아이콘과 여백, 잘림 검출을 유지한다. |
| `the_panel_state_lines_have_the_icon_of_their_state`, `make_safe_and_its_reason_remain_separate_at_ui14` | 좁은 창의 통전 기록부는 경고 아이콘과 사유 전체를 같은 상태 칩 안에 담아야 한다. 안전화는 같은 문구를 넓은 창에서 한 줄로 측정한 다음 140px 창에서 실제 줄바꿈과 오른쪽 경계를 비교한다. 글꼴 변경 탓에 달라지는 고정 픽셀 높이 대신, 문구를 잘라 한 줄로 두거나 바깥으로 밀어내는 회귀를 잡는다. |
| `the_strings_from_ux_2_1_3_are_written_there` | UX 2.1 대응표에는 화면 이름 ‘프로젝트 트리’, 2.1.3 제목에는 탐색 패널 이름이 있다. 각각 그 자리에서 확인해 화면 이름과 패널 이름을 한 문자열로 덮는 회귀를 잡는다. |
| `measurement_headers_align_with_cells_and_details_show_full_evidence` | 합치기 전 측정 시험은 값·출처·원천을 한 열로 찾았다. 병합한 UC10에서는 두 언어·두 테마의 1280px 화면에서 독립 열 머리와 실제 값의 경계 및 선택 상세를 확인한다. 값을 인접 열로 밀거나 근거를 합쳐 표시하는 오류를 잡는다. 앞에 새 계열이 삽입될 때의 선택 해제 시험도 유지한다. |
| `narrow_pack_and_detail_rows_reveal_and_copy_the_full_digest` | 구역 머리와 별개로 좁은 목록·상세의 실제 데이터 행을 확인한다. 말줄임은 가용 폭 안에 있고, 마우스를 올린 툴팁과 Ctrl+C에는 같은 전체 원문이 있어야 한다. 축약된 다이제스트를 복사하거나 구역 머리를 데이터 행으로 고르는 오류를 잡는다. |

##### 조립 시험 22개

UIX-B 보고에서 실패한 22개 이름을 두 로그의 실제 시험 이름으로 대조했다. 통합 직후 `finish-assembly-before.log`에서는 그중 3개가 통과했고 전체 조립 시험은 350개 통과·19개 실패였다. 마무리 `finish-components.log`에서는 22개 전부를 포함한 조립 시험 369개가 통과했다. 아래 세 시험은 통합 직후부터 통과했다.

| 통합 직후 통과한 시험 | 보존하거나 추가로 확인한 기능 |
| --- | --- |
| `surface::one_language::the_screen_crates_read_no_half_of_a_pair_and_no_display_of_unknown_language` | 글꼴 설치 오류도 현재 창 언어로 표현하는 기존 수정이 합쳐졌다. 검사 대상에서 언어 쌍의 한쪽만 읽거나 언어가 불명확한 오류의 Display를 직접 쓰면 실패한다. 이번 조립 수정에서 예외 경로를 추가하지 않았다. |
| `lang::panels::the_diagram_timeline_is_drawn_in_the_window_language` | 선택 행의 상세에서 긴 Wait 문장을 읽는 기존 수정으로 이미 통과했다. 마무리에서 짧은 행 표지 ‘Wait · 1 s / 대기 · 1 s’도 추가해, 한국어·영어로 바꿀 때 행과 상세가 함께 갱신되고 상대 언어가 남지 않는지 확인한다. |
| `test_formats::formats_switch_without_editing_and_both_file_dialogs_use_the_same_conversion` | 읽기 전용 형식을 전환해도 문서 바이트가 보존된다. 독립 CSV 표의 준비와 표시, 가져오기·내보내기 파일 대화상자가 같은 변환 결과를 쓰는지를 계속 확인한다. 이번 경로 수선에서 원문 트리의 첫 행을 CSV 결과로 간주하지 않는다. |

다음 16개는 실행 설정의 선택 목록 다음에 취소, 그다음에 실행이 놓여 실패했다. 공용 `confirm_from_choices`는 목록에 실제 키보드 초점이 있고 이번 확인 상태가 Run 또는 SaveAndRun인지 먼저 검사한 뒤 Tab 두 번과 Enter로 실행한다. 기존 사건과 기록에 관한 단언은 해당 키 입력으로 시작한 실행의 응답을 기다린다.

| 실행 또는 디버그 확인을 지나는 시험 | 계속 검출하는 기능 회귀 |
| --- | --- |
| `fx_ask2::a_person_answers_each_line_in_the_app_and_the_record_holds_the_answers` | 실제 ask와 operator 줄에 사람의 답이 전달되고 줄별 답이 기록과 다시보기에 남는지 본다. 질문 원문·위치·시간 또는 어느 한 답이 사라지면 실패한다. |
| `fx_brk::debug::a_breakpoint_removed_in_the_list_awaits_the_engines_answer` | 목록에서 지운 중단점 집합은 엔진의 응답 전까지 대기이며, 올바른 응답으로 대기가 끝나야 한다. 요청 시점에 완료로 표시하면 실패한다. |
| `fx_brk::debug::a_breakpoint_removed_in_the_list_is_gone_from_the_run` | 삭제 후의 집합이 실제 엔진에 반영되어 남긴 줄에서만 멈춘다. 삭제한 줄 8에서 다시 멈추거나 유지한 줄 7을 지나치면 실패한다. |
| `fx_live::the_halt_shows_what_the_test_holds_its_watch_and_the_runs_values` | 멈춤 화면에 현재 위치, 테스트가 잡은 자원과 원문 줄, 감시 항목 및 실행에서 나온 값이 함께 있어야 한다. 정지 위치만 표시하면 실패한다. |
| `fx_newprj::a_new_project_is_written_opened_checked_and_run_in_simulation` | 마법사가 새 프로젝트·DUT·역할을 디스크에 쓰고, 연 프로젝트를 검사한 뒤 시뮬레이션까지 실제로 실행한다. UI에서 만들었다고만 표시하거나 다른 입력을 실행하면 실패한다. |
| `fx_replay::run::a_run_started_during_a_replay_takes_the_position_and_the_keys` | 계획 재생 중 실제 디버그 실행을 시작하면 재생이 끝나고 표시 위치와 조작 키가 실행에 귀속돼야 한다. 재생 위치나 키가 계속 남으면 실패한다. |
| `fx_simmon::the_monitor_shows_the_runs_twins_through_its_pause_and_names_its_end` | 시뮬레이션 쌍둥이의 계측과 콘솔 원천을 실행·일시정지에서 확인하고 종료 표시까지 본다. 값이나 원천을 바꾸거나 종료를 실행 중으로 계속 표시하면 실패한다. |
| `run::stage_five::breakpoint_step_into_a_group_then_stop_writes_the_actual_final_frame` | 중단점에서 그룹 안으로 한 단계 들어가 실제 중지했을 때 그 최종 프레임이 기록돼야 한다. 실행 중 위치를 잘못 남기면 실패한다. |
| `run::stage_five::focused_live_keys_send_the_declared_operation_and_observation_token` | 포커스를 가진 실행 키가 약속한 디버그 동작과 관측 토큰을 함께 보내야 한다. 다른 동작이나 오래된 토큰을 보내면 실패한다. |
| `run::stage_five::losing_control_at_a_breakpoint_preserves_the_recorded_cause` | 중단점에서 제어가 끊긴 세션의 원인이 `ControlLost(heartbeat_expired)`로 보존돼야 한다. 정상 중지로 바꾸거나 사용자가 보내지 않은 stop을 기록하면 실패한다. |
| `stage6::author::keyboard_authoring_from_empty_project_matches_the_handwritten_scenario` | 빈 프로젝트에서 키보드로 작성한 시나리오를 손으로 만든 기준과 대조한다. 작성·실행 입구가 끊기거나 만들어진 내용이 달라지면 실패한다. |
| `run::close::both_stop_commands_send_one_request_and_show_acknowledgement_then_completion` | 두 중지 명령 경로 각각 요청이 한 번뿐이고 승인 후 완료가 순서대로 표시돼야 한다. 중복 전송하거나 승인만으로 완료라고 표시하면 실패한다. |
| `run::close::closing_a_running_window_safes_and_leaves_an_aborted_record_for_the_next_app` | 실행 중 창을 닫으면 안전화가 수행되고 다음 앱이 중단된 기록을 읽는다. 창만 닫고 기록이나 안전화 절차를 잃으면 실패한다. |
| `run::real::the_real_example_saves_runs_follows_moves_reruns_and_refuses_changed_bytes` | 실제 예제의 저장·실행·원문 이동·재실행을 거치고 입력 바이트가 바뀐 경우에는 재실행을 거부한다. 앞 줄을 삽입한 뒤 원문 링크가 옮겨간 줄을 찾지 못하거나 변경된 입력을 원래 기록과 동일하게 취급하면 실패한다. |
| `run::real::welcome_creates_a_benchless_example_and_runs_it_to_a_simulated_result` | 환영 창에서 벤치 없는 예제를 만든 뒤 시뮬레이션으로 실제 결과를 남긴다. 벤치 없음을 이유로 시뮬레이션을 막거나 결과를 쓰지 않으면 실패한다. |
| `run::stage_five::deleting_the_selected_record_requires_the_second_choice_and_preserves_other_bytes` | 기록 삭제에는 두 번째 선택이 필요하고 선택한 기록만 삭제돼야 한다. 첫 선택에서 지우거나 다른 기록의 바이트를 건드리면 실패한다. |

다음 세 시험은 기본 Tests 트리의 스크립트·명령·프로필 구역이 모두 펼쳐지고 행에 개수가 표시되는 변경을 반영했다. 조립 fixture는 세 구역의 개수를 각각 2·0·0으로, 두 스크립트의 테스트 수를 각각 1로 고정했다. `the_explorer_rows_group_the_scripts_of_the_contract_27_snapshot`은 실제 fixture가 그 개수·순서·열림 상태를 지키는지 확인한다.

| 기본 트리를 지나는 시험 | 계속 검출하는 기능 회귀 |
| --- | --- |
| `start::documents::enter_on_a_file_row_opens_its_tab_and_the_view_shows_its_first_lines` | 추가한 테스트 없는 파일의 수는 0, 파일을 포함한 스크립트 수는 3이다. 실제 파일 행에서 Enter를 눌러 정확한 탭·툴팁·첫 원문 줄이 보이는지 여전히 확인한다. |
| `start::launch::the_window_waits_for_the_ui_state_only_and_the_shell_is_drawn_while_the_folder_is_scanned` | UI 상태 응답 전에는 창을 열지 않고, 응답이 오면 폴더 훑기를 기다리는 중에도 셸을 그려야 한다. 훑기 전후의 탐색기 상태와 완료된 실제 행을 검증한다. |
| `start::paths::the_folder_window_opens_the_chosen_folder_and_no_choice_does_nothing` | 폴더 선택 대화상자가 선택한 한 폴더를 열고 새 행을 그린다. 취소하면 기존 폴더·상태를 유지한다. 여러 항목이나 파일을 요구하거나 취소 때 상태를 바꾸면 실패한다. |

##### 마무리 CSV 표의 회귀

| 시험 | 추가한 기대와 검출하는 회귀 |
| --- | --- |
| `csv_slot_bands_hover_and_selection_fill_the_entire_row` | 각 테마에서 네 행으로 세 슬롯을 그린다. 같은 슬롯의 두 행은 같은 띠, 다음 슬롯은 원래 바탕이다. 전체 행 크기의 사각형과 각 열의 양쪽 여백·중앙에서 가장 위에 그린 색을 확인한다. 셀 내부가 선택·호버를 가리거나, 행마다 무조건 번갈아 칠하거나, 선택한 행의 색을 포인터가 덮으면 실패한다. |
| `fifty_thousand_rows_build_only_the_rows_of_the_viewport` | 기존 셀·생성 행 수 상한에 새 배경 콜백 호출 집합을 더했다. 첫 측정 행과 화면에 구성한 행 이외까지 배경을 미리 계산하면 실패한다. 선택한 행에는 선택색이 우선하므로 슬롯 바탕 호출을 요구하지 않는다. |

</details>

### 4. 글꼴과 실행 파일 크기

IBM Plex Sans KR Regular·SemiBold는 UI에, D2Coding은 원문 편집기에 적용한다. `source_rows_paint_korean_and_english_in_d2coding`과 `studio_labels_and_command_code_paint_the_embedded_fonts_and_full_descenders`가 한국어와 영어의 실제 Windows 글꼴 선택을 확인한다. V와 K의 같은 dev 빌드에서 `hbstudio.exe`는 66,715,136바이트에서 75,885,568바이트가 됐다. 차이는 +9,170,432바이트다. [V 측정](../../../g1/target/uix/base-size.txt) · [K 측정](../../../g1/target/uix/K-size.txt)

| 묶은 파일 |공식 원본과 판 | 바이트 | SHA-256 | 라이선스 본문 |
|---|---|---:|---|---|
| IBMPlexSansKR-Regular.ttf | [IBM Plex Sans KR 1.1.0, ba3013d](https://github.com/IBM/plex/tree/ba3013d72a8419a22c758cc51c44e04ac7ea565b/packages/plex-sans-kr/fonts/complete/ttf/hinted) | 2,533,776 | `193af4c0c4f979251edd13708ea4c3eb4d0d07f9352b3d2a58b43b042767183b` | [SIL OFL 1.1](../../../g1/crates/hbs_ui/assets/fonts/OFL-IBM.txt) |
| IBMPlexSansKR-SemiBold.ttf | [IBM Plex Sans KR 1.1.0, ba3013d](https://github.com/IBM/plex/tree/ba3013d72a8419a22c758cc51c44e04ac7ea565b/packages/plex-sans-kr/fonts/complete/ttf/hinted) | 2,481,868 | `c1640995dae522401987918ac5caf90c2d7ecc90552216b653c97754fa941eb3` | [SIL OFL 1.1](../../../g1/crates/hbs_ui/assets/fonts/OFL-IBM.txt) |
| D2Coding.ttf | [NAVER D2Coding VER1.4.0](https://github.com/naver/d2-coding-font/releases/tag/VER1.4.0) | 4,119,796 | `d5f2b6bf5b1826cfbf3734c70582f0cd42ea2e1d6c2636ae681b612bc9c5682f` | [SIL OFL 1.1](../../../g1/crates/hbs_ui/assets/fonts/OFL-D2Coding.txt) |

### 6. 장면 재현

g1의 PowerShell에서 아래 명령으로 격리된 예제와 앱 창을 준비한다. 해당 창의 렌더 결과에서 19개 장면을 영어·한국어와 One Dark·One Light로 다시 찍었다. 이번 실행의 빌드 포함 시간은 **149.9초**였다. 76개 파일이 이번 실행에서 생성됐고 HTML에서 연결되며, 각각의 PNG가 1280×800 또는 설정 창의 1536×1095로 열리는지 확인했다. [촬영 로그](../../../g1/target/uix/finish-capture.log) · [최종 갤러리](../../../g1/target/uix/shots/index.html) · [V 기준](../../../g1/target/uix/shots/baseline/index.html)

```powershell
.\crates\hbstudio\examples\uix\capture.ps1
```

장면은 `target/uix`에 마련한 설정, 최근 폴더, 팩과 프로젝트 사본을 쓴다. CSV 성공·거부 장면은 표가 실제 행과 선택을 그린 뒤 찍는다. 원문 장면은 명령 패널에 원문이 들어가는 폭을 사용한다. 슬롯과 다이어그램은 예제의 실제 시간 창을 골라 축과 선택 상세를 표시한다. 실장비와 실제 AI 세션은 실행하지 않았다.

### 7. 공통 문서와 설명서 사진

세 구역의 개수와 Info 도움말, 저장된 그룹 선언으로 이동하는 동작, 상속 프로필 갱신, CSV와 within 원문 범위, 슬롯과 다이어그램의 계획 축을 계약·설명서와 맞췄다. 실행 설정의 선택과 적용, 멈춤 들여다보기, 모니터 선택 해제, 팩의 능력별 검증 수준, 세 결과 내보내기 이름도 반영했다. [화면 기준](../../../g1/docs/spec/ux.md) · [기능 사양서](../../../g1/docs/spec/functional-spec.md) · [설명서](../../../g1/docs/manual/README.md) · [코드 지도](../../../g1/docs/architecture/code-map/app.md)

후보 아홉 장은 이번 한국어 One Dark 원본에서 다시 잘랐고, 각 후보의 모든 픽셀이 원본 사각형과 일치했다. 채택과 기존 사진 설명의 교체는 소유자가 확인한다. [후보 생성 기록](../../../g1/target/uix/finish-manual.log) · [픽셀 대조](../../../g1/target/uix/finish-manual-pixels.log)

| 기존 사진 |설명서의 자리 | 새 장면과 범위 | 후보 파일 |
|---|---|---|---|
| `example-source.png` | 빠른 시작 / 예제 열기 | uc04-source 전체. boot.hbt, 명령·문제 패널 | [example-source.png](../../../g1/target/uix/manual/example-source.png) |
| `welcome.png` | 화면 둘러보기 / 영역 다섯 | uc01-welcome 전체. 시작 작업과 최근 폴더 | [welcome.png](../../../g1/target/uix/manual/welcome.png) |
| `statusbar.png` | 상태 표시줄 / 차례 | uc04-source 하단. 선택한 DUT와 실행 대상 | [statusbar.png](../../../g1/target/uix/manual/statusbar.png) |
| `explorer.png` | 탐색과 파일 찾기 / 탐색 패널 | uc03-project 왼쪽. Tests와 프로젝트 상대 경로 | [explorer.png](../../../g1/target/uix/manual/explorer.png) |
| `problems.png` | 문제 패널 | uc04-source 아래. 문서와 진단 요약 | [problems.png](../../../g1/target/uix/manual/problems.png) |
| `run-panel.png` | 실행·디버그 패널 | uc07-debug 아래. 정지한 시뮬레이션 | [run-panel.png](../../../g1/target/uix/manual/run-panel.png) |
| `results.png` | 결과 보기 | uc08-results 아래. 선택한 기록과 상세 | [results.png](../../../g1/target/uix/manual/results.png) |
| `bench.png` | 벤치 패널 | uc09-bench 왼쪽. 연결 전 상태 | [bench.png](../../../g1/target/uix/manual/bench.png) |
| `pack-manager.png` | 팩 관리자 | uc12-packs 가운데. 선택한 std와 상세 | [pack-manager.png](../../../g1/target/uix/manual/pack-manager.png) |

### 8. 핵심 gate

scope.txt로 선정한 기본 병렬 핵심 gate가 통과했다. 시험 2,572개가 통과했고 실패·무시는 0개다. 편집기 글꼴 시험은 fixture가 허용되는 tests/editor로 옮겨 실제 그리기의 단언을 유지했다. 실행 옵션과 기한은 저장소의 기본값이다. [전체 gate 로그](../../../g1/target/uix/finish-core.log)

## 설계 결정과 이유

- G1에서 GPUI 시험 스레드가 파이프를 동기적으로 읽는 사이, 같은 실행기에서 회신을 보내야 할 작업이 대기할 수 있었다. 읽기 완료가 시험을 깨우도록 바꿨다. 감독 기한과 기존 응답·종료 확인은 유지했다. [기본 병렬 회귀](../../../g1/target/uix/fix-g1-after.log)
- J6에 따라 비활성 이유는 명령 이름 뒤에 둔다. 견본과 위치가 다른 이유는 팔레트와 메뉴가 같은 가용성 설명을 제공한다는 FR-UXA-18을 따르기 때문이다.
- CSV 슬롯 경계는 변환된 행에서 한 번 구하고, 키트 표가 화면에 나타나는 행만 그린다. 칸의 여백·남은 너비까지 같은 배경을 적용하고, 선택·포인터 바탕은 표가 관리한다. 읽기 전용과 거부 행의 원문 이동은 보존했다.

## gate 출력

```text
[gate] PASS (core: inputs, toolchain, paths, format, links, layers, scans, dependencies, clippy, tests)
```

## 계약과 다른 점, 남은 것

- 주도 세션 판정에 따라 review-2 F10의 변환기 공유는 후속이다. 표의 셀·원문 범위·지역화한 거부 이유를 공용으로 제공하는 `hbs_plan` API는 이번 변경 범위 밖에 있다.
- 장면의 데이터는 예제, 시뮬레이션, 저장 기록과 모의 승인 상태다. 실장비에서의 측정·무장이나 실제 AI 실행의 검증 수준으로 해석하지 않는다.

## 의존성과 lock 변경

V 이후 매니페스트·Cargo.lock 변경은 없다. V에서 개발용 자기 창 촬영에 사용한 gpui_platform의 test-support, Windows 창 위치 API와 의존 목록은 [의존성 문서](../../../g1/docs/architecture/dependencies.md)에 있다. Lucide 0.577.0 SVG 28개와 원본 해시, ISC·Feather MIT 고지, 세 글꼴의 OFL 1.1 본문을 확인했다. [키트 고지](../../../g1/crates/hbs_ui/NOTICE.md)

## 리드에게 요청

소유자의 실물 검토 대상은 두 언어의 메뉴와 상태줄, 슬롯·다이어그램의 선택 상세, CSV 행의 띠, 설정 네 입체감과 설명서 사진 후보 아홉 장이다. [최종 갤러리](../../../g1/target/uix/shots/index.html)

REPORT UIX 52a9d8d97aa32e276c4053d05d73f15c37ec43a6 gate=PASS
