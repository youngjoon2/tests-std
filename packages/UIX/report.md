# UIX 보고

- rev: 20 | package: UIX | status: done
- branch: pkg/UIX | commit: 46e83e37e9c72f2f3189217c231cd361ceb7d9a6 | gate: PASS

## 변경 요약

### compare-A2.md · 21행

| 항목 | 담당 | 조치와 근거 |
|---|---|---|
| A9 | UIX·UIX-B | 고침. 셸이 제목과 실제 부제 사이에 간격을 두고 왼쪽 여백을 확보한다. 기본 영어 도크에서 bench-demo의 실제 글꼴 폭도 조립 시험으로 잰다. |
| A11 | UIX·UIX-B | 고침. 가상 트리의 구역 머리를 전폭으로 그리고 첫 머리 위 여백을 없앴다. 도움 아이콘은 제목보다 작고 흐리다. |
| A15 | UIX·UIX-B | 고침. 경로와 현재 블록을 가운데 맞춘 같은 꺾쇠로 나눈다. 팩과 보기 전환 사이에 간격을 두고 DUT 도구도 한 줄에 배치했다. |
| A39 | UIX·UIX-B | 고침. Run 프로필·결과 상세·다이어그램·모니터·대화·검토·팩의 글을 구역 안에 정렬했다. 환영의 비어 있는 값에도 같은 안쪽 여백을 쓴다. |
| A46 | UIX | 고침. 문서·설정·알림 상태는 상태 표시줄의 보조 글로 그린다. 상태의 원래 값과 설명을 유지한다. |
| A47 | UIX-B | 고침. 벤치 패널의 영문 원장 키와 마지막 조회의 채널 값을 위한 폭을 재배분했다. uc09-bench의 영어 두 테마에서 확인할 수 있다. |
| A2-N1 | UIX | 고침. 팝업이 항목 이름과 실제 단축키·비활성 이유의 폭을 함께 계산한다. New project…의 끝과 오른쪽 이유가 모두 보인다. |
| A2-N2 | UIX·UIX-B | 고침. 경로 앞 마디와 범위 앞의 파일 이름은 흐리게, 캐럿을 포함하는 마지막 마디는 본문색으로 그린다. 경계마다 같은 SVG와 좌우 간격을 쓴다. |
| A2-N3 | UIX-B | 고침. 대화 입력칸에 UI 본문 글꼴을 적용했다. uc11-conversation과 uc11-review에서 말풍선 본문과 비교할 수 있다. |
| A2-N4 | UIX-B | 고침. 안전 상태로 단추의 비활성 이유는 단추 아래에 흐린 보조 크기로 표시한다. |
| A2-N5 | UIX·UIX-B | 고침. Export와 제공자 선택은 글과 뒤쪽 꺾쇠만큼 폭을 차지한다. 펼친 메뉴 폭은 별도로 계산한다. |
| A2-N6 | UIX·UIX-B | 고침. 실행·벤치의 키와 값을 각각 키 단계와 본문 단계로 그린다. 상태 값은 아이콘과 맨 글로 읽는다. |
| A2-N7 | UIX·UIX-B | 고침. Inspect·Breakpoints·Output이 공통 PanelTab을 쓰고 현재 탭 바로 아래에 강조색 선을 그린다. |
| A2-N8 | UIX | 고침. 상태 표시줄 왼쪽 여백과 아이콘 간격, 문서 탭 이름과 닫기 사이 간격을 조정하고 오른쪽 패널 아이콘을 한 무리로 배치했다. |
| A2-N9 | UIX | 고침. 제목 메뉴의 팝업 윗변을 제목 막대 아랫변에 맞췄다. uc02-menu와 uc02-menu-view에 펼친 상태가 있다. |
| A2-N10 | UIX | 고침. 테마·단추 깊이 등 설정의 한국어 이름과 도움말을 사용자가 고르는 선택지에 맞췄다. 저장 파일의 열거값은 그대로 쓴다. |
| A2-N11 | UIX·UIX-B | 고침. DUT 폼이 활성 문서 경로와 파일 동작을 제공하고 셸이 같은 줄에 보기 전환을 배치한다. 조립 시험이 경로의 실제 경계를 확인한다. |
| A2-N12 | UIX·UIX-B | 고침. Inspect에 모니터와 같은 읽기 표의 행 치수와 머리 모양을 적용했다. 값의 내용 글꼴과 위아래 공간을 함께 확보한다. |
| A2-N13 | UIX-B | 고침. 관찰 시각 값에서 키를 제거하고 시각과 시계 이름을 표시한다. 실제 프레임이 제공한 단위와 시계를 유지한다. |
| A2-N14 | UIX-B | 고침. Folders 뿌리는 펼침표와 폴더 아이콘을 가진 트리 행이다. 자식은 같은 트리의 다음 깊이에 그린다. |
| A2-N15 | UIX-B | 고침. 슬롯 제목은 굵은 UI 본문으로, 원문 코드 조각은 내용 글꼴로 그린다. uc05-steps의 두 종류를 한 카드에서 대조할 수 있다. |

### compare-B2.md · 33행

| 항목 | 담당 | 조치와 근거 |
|---|---|---|
| B1 | UIX·UIX-B | 고침. 좌우 도크 머리의 안쪽 여백과 제목·부제 간격을 맞췄다. 기본 폭에서 프로젝트 이름이 들어가는지 실제 글꼴로 검사한다. |
| B4 | UIX·UIX-B | 고침. 트리의 구역 사이 공간과 머리 높이를 설정 글 크기에 맞추고 도움 아이콘의 대비를 낮췄다. |
| B6 | UIX-B | 고침. 테스트 파일의 실제 개수를 오른쪽 보조 열에 정렬한다. |
| B10 | UIX·UIX-B | 고침. 트리 바깥의 중복 여백을 없애 선택 테두리와 구역 띠가 패널 폭을 쓴다. |
| B11 | UIX-B | 고침. 비동기 트리가 열리면 캐럿에 해당하는 테스트를 선택하고 처리한 요청을 소진한다. 이후 갱신에서는 사용자의 새 선택이 유지된다. |
| B12 | UIX-B | 고침. DUT의 Roles와 Simulation model을 아이콘 없는 구역 머리로, 실제 역할·모델을 자식 행으로 그린다. |
| B13 | UIX-B | 고침. Commands 도움말에는 call의 의미를, DUT에는 테스트가 쓰는 역할 이름과 한계를 명시했다. |
| B14 | UIX-B | 고침. 프로젝트 뿌리와 소속 테스트를 같은 Folders 트리에 놓고 부모·자식 깊이를 유지한다. |
| B15 | UIX-B | 고침. 개요 목록과 테스트의 아이콘 색을 구분하고 이름 뒤의 줄 위치는 여백이 있는 보조 글로 그린다. |
| B18 | UIX-B | 고침. Bench 구역 머리에 벤치 파일의 역할을 설명하는 도움말 아이콘을 놓았다. |
| B20 | UIX-B | 고침. 안전 상태로 단추가 패널 폭을 쓰며 왼쪽에 이름, 오른쪽에 단축키를 표시한다. 비활성 이유는 아래의 보조 글이다. |
| B21 | UIX-B | 고침. 영문 원장 키와 마지막 조회에서 알려진 채널 수가 기본 벤치 폭에 들어가도록 값 열을 조정했다. |
| B23 | UIX-B | 고침. 장치 아이콘과 선택한 DUT 선언의 타입·역할을 표시한다. 드라이버 식별자와 벤치 파일의 공통·DUT별 채널 배선은 툴팁에서 확인한다. |
| B30 | UIX·UIX-B | 고침. 조립이 실제 DUT 경로를 폼 도구 줄에 전달한다. 보기 전환과 파일 동작이 같은 줄에 있고 그 아래에서 폼이 시작한다. |
| B31 | UIX·UIX-B | 고침. DUT 폼 키는 공통 키 크기, 값은 본문 크기를 쓴다. Bench·Command의 키와 같은 역할을 같은 단계로 읽을 수 있다. |
| B34 | UIX·UIX-B | 고침. 명령 종류는 소문자(keyword 등)의 보조 크기로, 줄 번호는 같은 머리의 보조 글로 표시하고 아래 구분선을 그린다. |
| B35 | UIX-B | 고침. 카탈로그 도움말을 패널 폭에 맞춰 줄바꿈해 끝까지 읽을 수 있다. |
| B37 | UIX-B | 고침. 캐럿 줄의 Arguments 머리에 현재 줄을 가리키는 보조 설명을 표시한다. |
| B39 | UIX-B | 고침. 폼 열기 단추를 인자 구역 바로 아래에 두고 글에 맞게 폭을 잡는다. |
| B40 | UIX-B | 고침. 같은 테두리가 Arguments 머리와 인자 행 전체를 감싼다. 긴 목록은 가상화한다. |
| B44 | UIX·UIX-B | 고침. 대화 제공자 메뉴는 이름 뒤에 꺾쇠를 표시한다. 머리의 새 대화·더 보기와 독립된 조작이다. |
| B45 | UIX-B | 고침. 여러 첨부를 대화 위의 가로 칩으로 표시한다. 각 칩에서 해당 첨부를 식별할 수 있다. |
| B46 | UIX·UIX-B | 고침. 사람의 발화에는 You·나, 응답에는 그 행을 받았을 때의 실제 제공자 이름을 저장해 그린다. 대화를 닫은 뒤에도 같은 캡션이다. |
| B47 | UIX-B | 고침. 권한 카드는 해당 도구 요청 자리에 한 번 놓고 카드 테두리와 선택 동작을 구별한다. |
| B49 | UIX-B | 고침. 제안 수를 흐린 보조 크기의 한 줄로 표시한다. 이 줄을 누르면 해당 변경 검토가 열린다. |
| B50 | UIX-B | 고침. 입력칸에 좌우 여백을 주고 그 아래 오른쪽에 보내기 또는 정지를 배치했다. |
| B2-N1 | UIX-B | 고침. 뿌리 펼침표·폴더 아이콘과 자식의 한 단계 들여쓰기를 트리 행으로 표시한다. 키보드와 마우스가 같은 선택을 쓴다. |
| B2-N2 | UIX·UIX-B | 고침. 지원하지 않는 파일의 명령에서 고정 상태와 이유를 한 번씩 표시한다. 팩·벤치·개요와 조립의 비활성 이유를 문장 안 형태로 맞췄다. |
| B2-N3 | UIX-B | 고침. 검토 링크·사용량·입력 양쪽에 대화 패널의 여백을 적용하고 같은 열에 정렬했다. |
| B2-N4 | UIX-B | 고침. 응답 중에는 입력 아래의 같은 자리에 정지가 나타난다. 모델의 실제 턴 상태가 동작을 정한다. |
| B2-N5 | UIX-B | 고침. 벤치 설정 단계는 왼쪽 정렬하고 첫 입력 위에 따로 있던 선을 제거했다. |
| B2-N6 | UIX-B | 고침. 첨부 칩의 테두리가 각진 모서리를 쓴다. |
| B2-N7 | UIX-B | 고침. 선택한 저장 DUT 프로필에서 타입을 읽고 벤치 파일의 공통·프로필별 배선에서 장치→역할 연결을 읽는다. 관찰값은 스테이션이 실제로 관찰한 스냅샷에서만 읽는다. |

### compare-C2.md · 37행

| 항목 | 담당 | 조치와 근거 |
|---|---|---|
| C1 | UIX·UIX-B | 고침. `assembly_tabs.rs`와 `hbs_view_source/src/view.rs`가 앞선 경로를 흐리게, 구문에서 찾은 현재 범위를 본문색으로 그린다. |
| C2 | UIX·UIX-B | 고침. 키트 `section_row_with_label_width`가 키 폭과 안쪽 여백을 확대한다. 단계·검토·다이어그램·팩의 상세 본문은 구역 안쪽에서 시작한다. |
| C5 | UIX·UIX-B | 고침. `hbs_ui::table`의 자료 표 머리와 `hbs_view_steps/src/cards.rs`의 카드 제목은 굵게, 단계·다이어그램의 물리 줄은 흐린 보조 단계로 그린다. |
| C12 | UIX-B | 고침. `csv_grid.rs`에서 `.hbt` 칸은 `line` 또는 `lines`와 실제 범위만 표시하고 Params에는 가변 폭을 배정한다. |
| C13 | UIX·UIX-B | 고침. 일반·거부 CSV에 자료 표 머리 모양을 사용해 굵기와 열 구분선을 맞췄고 `#` 열의 머리와 수를 오른쪽에 맞췄다. `hbs_ui::table`, `csv_grid.rs`. |
| C14 | UIX-B | 고침. `test_format.rs`가 선택 상세 머리에 매핑에서 온 Slot·TC·Sequence를 한 번 쓰고 원문은 코드 칸에 둔다. |
| C18 | UIX-B | 고침. 거부 표의 Detail 열에 남는 폭을 주고 선택한 거부 이유의 전문을 표 아래에 줄 바꿔 표시한다. 칸 툴팁도 유지한다. `test_format.rs`. |
| C19 | UIX-B | 고침. `hbs_view_steps/src/view.rs`가 가운데 머리에 고른 슬롯 제목·종류별 수·Plan·구조 편집 및 이동 동작을 둔다. |
| C20 | UIX-B | 고침. `slots.rs`에서 call 대상의 이름을 구문으로 가져와 setup 카드 제목을 만든다. 실제 인수를 포함한 원문은 슬롯 상세에서 확인한다. |
| C21 | UIX-B | 고침. `cards.rs`가 카드 제목을 굵은 UI 본문, 줄 위치와 설명을 흐린 보조 글로 그린다. 미리보기에는 테두리가 있고 종류별 개수는 정해진 순서로 표시한다. |
| C22 | UIX-B | 고침. `cards.rs`와 `view.rs`의 카드 목록은 블록 제목 아래 일정한 간격으로 각진 카드를 놓는다. 동작만 있는 카드도 미리보기 눈금이 있다. |
| C23 | UIX-B | 고침. `lanes.rs`와 `view.rs`가 Timeline 머리에 상대 시계·계획 길이를 붙이고 선택한 슬롯의 축과 지령부터 응답까지 구간을 표시한다. |
| C24 | UIX-B | 고침. `lanes.rs`가 같은 축에 역할과 창을 놓고 동작·읽기·조건 유지 및 창 경계를 투영 근거로 구분한다. 역할과 조건 줄이 있을 때만 유지 길이를 그린다. |
| C25 | UIX-B | 고침. `rows.rs`와 `slots.rs`가 선택 슬롯의 자식만 평평한 목록으로 보인다. 종류 아이콘, 역할·동작·관측 요약, 물리 줄 위치가 서로 다른 자리다. |
| C26 | UIX-B | 고침. `view.rs`가 상세에 선택한 종류·읽기·줄 옆 이동 단추를 놓고 중복 들여쓰기를 없앴다. 실제 직속 step 순번과 시간창 근거를 주고 CSV 매핑이 없으면 TC·Sequence를 붙이지 않는다. |
| C28 | UIX-B | 고침. `lanes.rs`와 `view.rs`가 창 이름을 짧게 표시하고 전체 동작·조건은 툴팁에 둔다. 시간 근거는 선택 상세에서 읽는다. |
| C29 | UIX-B | 고침. `hbs_view_diagram/src/view.rs`에 안쪽 여백을 둔 Plan 표시와 접기·펼치기 아이콘 두 개가 있다. 구역 제목, 축 눈금과 빗금은 `drawing.rs`에서 확대를 따른다. |
| C30 | UIX-B | 고침. `layout.rs`가 실제 테스트 앞에 `test`를 붙이고 setup·teardown과 함께 접을 수 있는 사슬 행으로 배치한다. |
| C31 | UIX-B | 고침. 다이어그램의 사슬은 코드 단계, 줄 위치는 오른쪽 흐린 보조 단계다. `layout.rs`가 원천이 현재 문서이고 줄을 찾은 행에 실제 물리 줄을 둔다. |
| C32 | UIX-B | 고침. `drawing.rs`가 시간 한계가 알려진 조건 대기에 상한을 넣은 짧은 표지를 만들고 전체 구간 및 모르는 이유는 표지 툴팁에 둔다. |
| C33 | UIX-B | 고침. `drawing.rs`가 지령부터 응답까지의 구간에 확대를 따르는 빗금을 그린다. 축의 창·유지·대기 표지는 각 계획값을 쓴다. |
| C34 | UIX·UIX-B | 고침. 선택한 사슬의 물리 줄은 Selected 머리 오른쪽에 두고 상세와 범례의 여백을 나눴다. 범례의 모르는 길이는 채움 없는 점선 사각형이다. `hbs_view_diagram/src/{drawing,view}.rs`. |
| C36 | UIX-B | 고침. `hbs_view_review/src/lib.rs`가 조각 줄 범위 오른쪽에 거절·수락을 두고 비교 줄에 부호·줄 번호·원래 들여쓰기를 그린다. |
| C38 | UIX-B | 고침. 팩 상세 머리에 선택한 이름·판·자리를 보인다. 확인 입력을 보존하고 허용·철회 단추를 맞춘다. `hbs_view_packs/src/{lib,manager}.rs`. |
| C39 | UIX·UIX-B | 고침. `hbs_view_packs/src/lib.rs`와 키트 상태 표시는 이름·자리부터 줄이고 고정 상태와 아이콘을 보존한다. 이름·판·상태의 전문은 툴팁으로 읽는다. |
| C40 | UIX-B | 고침. `manager.rs`가 다이제스트·허용 상태·기여 수를 공통 키·값에 놓고 선택한 팩의 선언에서 개수를 가져온다. 허용 전 ID 확인 입력을 유지한다. |
| C42 | UIX·UIX-B | 수용. J42에 따라 대화에서 연 검토 장면은 오른쪽 Conversation을 유지한다. `hbstudio/examples/uix/scenes.rs`의 검토 장면이 해당 흐름을 연다. |
| C2-N1 | UIX·UIX-B | 고침. 문서 경로와 현재 범위 사이에도 키트 꺾쇠를 쓰고 경로와 같은 줄 가운데에 맞춘다. `assembly_tabs.rs`, `hbs_view_source/src/view.rs`. |
| C2-N2 | UIX·UIX-B | 고침. 원문 도구 줄이 팩 이름·자리를 먼저 줄이고 미검증 등 고정 어휘와 아이콘을 앞세운다. 이름과 상태 전문은 툴팁으로 읽는다. `hbs_ui::StatusLabel`, `view.rs`. |
| C2-N3 | UIX·UIX-B | 고침. `DiagnosticKind`를 편집기·상태줄이 공유한다. 오류·경고는 0도, 풀리지 않음·힌트는 양수일 때 서로 다른 아이콘으로 보인다. `strip.rs`, `shell_status.rs`. |
| C2-N4 | UIX-B | 고침. `layout.rs`가 wait until도 물리 줄을 표시한다. 대기 상한은 현재 언어의 표지로 분리하고 완료 시각은 계획에 없는 값으로 유지한다. |
| C2-N5 | UIX-B | 고침. `lanes.rs`가 창을 Timeline 격자 안의 같은 상대 축에 그린다. 시작·끝과 동작의 기준이 일치하고 별도 창 축은 없어졌다. |
| C2-N6 | UIX·UIX-B | 고침. 팩 상세는 공통 `section_row`의 키 칸과 본문 들여쓰기를 사용해 같은 열에 값을 맞춘다. 드라이버 빈 상태와 타입도 구역 안쪽에서 시작한다. |
| C2-N7 | UIX-B | 고침. `hbs_view_packs/src/lib.rs`가 허용·철회를 같은 줄에 두고 쓸 수 없는 이유는 그 아래 전체 폭에 보인다. `manager/tests.rs`가 동작별 이유를 검증한다. |
| C2-N8 | UIX-B | 고침. `test_format.rs`가 읽기 전용·변환할 수 없음 표시의 글과 테 사이에 UI 크기에 비례하는 여백을 둔다. |
| C2-N9 | UIX-B | 고침. 팩 이름·목록 머리와 Types 구역이 중복되는 접두어를 줄였다. 타입 행은 선언된 이름과 판을 표시한다. `hbs_view_packs/src/lib.rs`. |
| C2-N10 | UIX·UIX-B | 고침. `hbs_view_source/src/{language,view}.rs`가 현재 문서의 분석과 선택에서 범위를 찾는다. CSV 장면에서 실제 테스트 줄을 고르면 세 번째 빵부스러기가 보이고, 해당 범위 앞에서는 문서까지만 표시한다. |

### compare-D2.md · 31행

| 항목 | 담당 | 조치와 근거 |
|---|---|---|
| D5 | UIX·UIX-B | 고침. 결과의 기록 위치, 실행의 프로필·Inspect, 모니터의 수동 조작, 실행 설정의 대상 행에 UI 크기에 비례하는 안쪽 여백을 적용했다. 키·값 행의 여백은 키트 `section_row`와 치수 시험으로 확인한다. |
| D6 | UIX·UIX-B | 고침. J35·J36에 따라 실행 종류와 상태를 본문 글자로 표시한다. 위치는 Run 구역에, 미관측 대상은 읽기 표에, 자원·관찰자 정보는 보조 글에 배치했다. `hbs_view_run/src/{panel,inspection}.rs`. |
| D12 | UIX·UIX-B | 고침. Details에 기록의 원천, DUT, 테스트 파일, 고름, 플래그, 역할별 드라이버와 보고된 검증 수준, 폴더를 키·값으로 표시한다. 나무와 가상 상세 목록의 높이를 나누고 각각 스크롤한다. `hbs_view_results/src/{record,view}.rs`. |
| D13 | UIX-B | 고침. 증거 내용 오른쪽 끝에 기록의 시계 이름과 표본 시각을 보조 글로 정렬한다. Details와 기록 행의 툴팁에서 시각의 위치 어휘 `Record`를 확인할 수 있다(J37). |
| D14 | UIX-B | 고침. 나무 행에 물리 줄 번호를 `line 4`처럼 짧게 보이고, 파일과 해당 문서가 열렸는지는 툴팁에 담았다. 원본 문서로 이동하는 기존 위치 관계를 유지한다. |
| D19 | UIX·UIX-B | 고침. Export 단추 폭은 이름과 뒤쪽 꺾쇠에 맞춘다. 펼친 메뉴는 선택 항목과 키 또는 비활성 사유를 재서 폭을 정한다. 키트의 `menu_names_and_reasons_fit_and_the_export_trigger_has_a_trailing_chevron`이 두 폭을 확인한다. |
| D22 | UIX·UIX-B | 고침. 실행 머리에는 `Paused · Breakpoint · line 25` 형식의 칩을 그린다. 파일과 실행 중 프레임은 Run 구역에서 확인한다. 실제 중단점을 이용하는 `fx_replay::run` 조립 시험이 칩·프레임·원문 줄 표시를 대조한다. |
| D23 | UIX·UIX-B | 고침. Run의 Kind에 실제 실행 종류와 선택한 DUT 이름을 함께 표시하고 State를 본문 값으로 그린다. Clock은 관찰한 수와 단위, 흐린 시계 이름을 한 덩어리씩 표시한다. +4 실물에서도 `Simulation run · ecu_a`, `Paused · Breakpoint`, `840 ms · Virtual clock`이 보인다. `RunView.request.profile_chain`과 디버그 관찰이 원천이다. |
| D24 | UIX·UIX-B | 고침. 단독 실행에는 선택 프로필과 그 상태를, 연속 실행에는 완료 수/전체 수와 프로필별 진행·종료·대기를 표시한다. UC07 디버그는 계약상 파일 하나·프로필 하나다. 두 프로필은 별도의 실제 시뮬레이션 조립 시험 `fx_start::two_profiles_are_two_runs_and_the_worst_stands_first`에서 첫 실행과 대기, 서로 다른 두 기록, 종료 행을 확인한다. |
| D25 | UIX·UIX-B | 고침. Inspect·Breakpoints·Output은 공용 `panel_tabs()`와 `ButtonKind::PanelTab`을 사용한다. 띠는 투명하며 선택 탭 아래에 강조색 선을 그린다. 키트 시험이 단추 깊이별 선택선과 바탕을 확인한다. |
| D26 | UIX·UIX-B | 고침. Inspect와 Monitor의 읽기 표가 보조 크기의 머리와 아래 선, 동일한 행 높이를 사용한다. 읽기·값·출처·원천·시계는 실제 글 너비를 재어 여백을 두고, 폭이 모자라면 같은 표를 가로로 스크롤한다. 기본·+4 회귀 시험은 읽기/값 간격과 마지막 시계까지의 접근을 확인한다. 읽지 못한 대상은 표 안의 `Unknown` 값과 이유 툴팁으로 나타낸다. |
| D27 | UIX-B | 고침. 현재 실행의 시험·step·파일·줄은 Run 구역의 `Running` 키·값 행이 보여 준다. Inspect는 실제 읽기와 미관측 대상의 표를 표시한다. 활성 실행이 끝나면 실행 중 위치 행이 사라진다. |
| D28 | UIX·UIX-B | 고침. 모니터 머리는 해당 시뮬레이션·벤치 세션의 상태를 테두리 칩으로 보인다. 수동 폼에서 효과 등급이 확인된 경우 그 값을 옆에 보조 글로 표시한다. `hbs_view_monitor/src/lib.rs`의 머리와 `form::Controls::effect_label`. |
| D34 | UIX·UIX-B | 고침. Manual 행에 역할·멤버·인수, 읽기/동사 선택과 Send를 배치했다. 수동 세션 한계는 더 보기에서 열고, 선택할 수 없는 사유는 흐린 보조 글에 표시한다. 기존 전송·세션 한계 경로를 유지한다. |
| D36 | UIX·UIX-B | 고침. J32의 결정대로 세 층을 유지한다. 층마다 실제 진단의 가장 높은 심각도를 표시하고, 진단이 없는 현재 층은 합격 표시를 생략한다. 예전 자료와 사용할 수 없는 층은 해당 상태를 표시한다. `hbs_view_problems/src/rows.rs`. |
| D37 | UIX·UIX-B | 고침. 통합에서 `TreeDetailStyle::Leading { width_at_14: 52 }`를 연결했다. 앞쪽의 흐린 위치 열 다음에 본문 크기 메시지가 온다. `hbs_view_problems/tests/problems/{fx_prj,fx_ui1b}.rs`가 두 범위의 열 순서와 확대에 비례하는 실제 폭을 검사한다. |
| D40 | UIX-B | 고침. Tests에서 파일 선택 수와 체크 목록을 먼저 보이고 시험 제목을 해당 파일명 옆의 보조 글에 배치했다. 파일 범위를 키보드로 선택하며 대상·프로필은 다음 구역에 표시한다. `hbs_view_run/src/settings.rs`. |
| D41 | UIX·UIX-B | 고침. 여러 파일·프로필은 선택 시 주 색의 네모 안에 체크를 표시한다. 하나의 실행 범위는 라디오로 고른다. `fx_ask2`, `fx_newprj`, `stage6::author`가 실제 파일 행을 껐다 켜고 파일 범위를 이름으로 찾아 확인한다. |
| D43 | UIX-B | 고침. Target and profiles 안에서 DUT 체크 두 개를 한 줄에 놓고 프로필별로 실행한다는 설명을 붙였다. 이미지 선택은 같은 구역의 Browse를 통해 연다. 단일 벤치·디버그 실행의 허용 범위는 기존 계약을 따른다. |
| D46 | UIX·UIX-B | 고침. Inspect·Monitor의 표 머리와 모니터의 불가 사유는 보조 크기, Run 키와 일반 값 및 Problems 진단 메시지는 본문 크기를 쓴다. 읽은 값은 내용 글꼴을 유지한다(J20·J35). |
| D47 | UIX·UIX-B | 고침. 실행 종류와 시계에서 중복 표기를 줄이고 한글 낱말·단위가 이어지도록 했다. 영어 읽기 표의 시계 열에 별도 폭을 배정했다. One Light의 막과 선택 탭 바탕은 D25·D2-N8의 공용 키트에서 바뀐다. |
| D2-N1 | UIX·UIX-B | 고침. 관찰 시각의 키는 Clock이고 값에는 `840 ms · Virtual clock`처럼 시간·단위와 실제 시계만 둔다. 시각이 없으면 미상으로 표시한다. `hbs_view_run/src/debug_controls.rs`. |
| D2-N2 | UIX·UIX-B | 고침. 실행 전 Kind는 선택된 대상의 본문 값을 한 줄로 표시한다. 상태 칩의 여백을 걷어 영어 `Simulation run`의 중간 줄바꿈을 없앴다. `hbs_view_run/src/panel.rs`. |
| D2-N3 | UIX·UIX-B | 고침. 이전·다음 실패의 화살표와 Step In·Step Out을 구별한다. 실행과 기록 걷기의 진입·이탈에는 `Icon::StepInto`와 `Icon::StepOut`의 막대가 있는 화살표를 쓴다. |
| D2-N4 | UIX·UIX-B | 고침. 실행 머리의 단계 이동·정지·상태 무리에 선을 뒀다. 통합에서 결과 머리의 실패 탐색, Export, 기록 걷기 사이에도 독립 1 DIP 선과 배율을 따르는 좌우 여백을 넣었다. `hbs_view_results/tests/results/fx_ui3.rs`가 두 언어에서 두 선의 실제 간격을 확인한다. |
| D2-N5 | UIX·UIX-B | 고침. 층에 풀리지 않은 항목이 있으면 전용 심각도 아이콘을 그린다. `layer_icon`은 진단 수와 신선도를 따로 보며, 현재이고 진단 수가 0인 층의 아이콘은 `None`이다. |
| D2-N6 | UIX-B | 고침. Run setup의 순서는 Tests → Target and profiles → Options다. Target 행과 DUT 목록, Image를 두 번째 구역 안에 넣어 구역명과 값의 관계를 표시한다. |
| D2-N7 | UIX-B | 고침. File·Test·Tag·현재 시험은 단일 범위 라디오를 사용한다. 선택 행은 라디오 표식으로 알아볼 수 있어 `Selected` 보조 글을 제거했다. 키보드 단일 선택을 조립 시험에서 확인한다. |
| D2-N8 | UIX | 고침. 공용 대화상자 막은 One Light에서 `#14161e` 불투명도 18%, One Dark에서 검정 28%다. 키트가 창의 현재 테마에 맞춰 그린다. `hbs_ui/src/modal.rs`. |
| D2-N9 | UIX·UIX-B | 고침. 대화상자 머리의 닫기 버튼에는 × 아이콘을 두고, Close와 Esc는 툴팁으로 보인다. 기존 Escape 닫기 동작과 초기 포커스 규칙을 유지한다(J40). |
| D2-N10 | UIX-B | 고침. 모니터에서 값·출처에 필요한 폭을 배정하고 표 머리와 데이터의 열 시작을 맞췄다. 실제 자료가 있는 채널에는 이력 띠를 그리며, 원천이나 시계 값을 줄이기 위해 바꾸지 않는다. `hbs_view_monitor/src/lib.rs`. |

### 통합과 문서

UIX는 키트·셸 `71723242`, 설정·환영·메뉴 `a4152724`, 발화자 보존 `89ac280d`, 조립·확대 장면·명세 `7e2a3009` 순으로 커밋했다. 그 위에 UIX-B `4fecef7417dc5f66b321f13afeebf004ba2c18d3`을 두 부모 병합 `a4b69137730deab6de4cef18a00ae17328e60393`으로 합쳤다. 조립은 UIX-B의 뷰 API를 호출해 DUT 도구 줄과 CSV 범위를 연결한다. 키트와 Problems는 실제 위치 열을 공유한다. UIX-B 보고가 지적한 chrome.rs의 불필요한 가변 참조는 `7e2a3009`에서 정리했다.

공통 UX 명세·기능 사양·설명서·코드 지도에는 진단 수와 신선도, 벤치 선언·관찰, 실행·기록의 시계와 값, 대화 캡션, 실행 설정과 패널 탭을 반영했다. 조립과 뷰 계약에는 경로·CSV 선택·배율, D37 위치 열을 반영했다. [UX 명세](../../../g1/docs/spec/ux.md) · [기능 사양](../../../g1/docs/spec/functional-spec.md) · [설명서](../../../g1/docs/manual/README.md) · [조립 계약](../../../g1/docs/interfaces/hbstudio.md) · [키트 계약](../../../g1/docs/interfaces/hbs_ui.md) · [문제 뷰 계약](../../../g1/docs/interfaces/hbs_view_problems.md)

## 수용 기준별 근거

### 기본 24개 장면과 확대 8장

각 장면은 한국어·영어와 One Dark·One Light로 다시 촬영했다. 주 창은 1400 × 860, 독립 설정 창은 820 × 520이다. 아래 표에는 최종 화면, 비교 가능한 V 기준 그림, 연결 시험이 있다. [전체 갤러리](../../../g1/target/uix/shots/index.html)

| 장면 | 화면에서 확인한 것 | 조건과 견본과의 차이 | 창 없는 시험 | V 기준 | 영어 Dark | 영어 Light | 한국어 Dark | 한국어 Light |
|---|---|---|---|---|---|---|---|---|
| uc01-welcome | 시작 작업과 최근 폴더. 프로젝트를 열기 전 세 영역의 빈 상태가 보인다. | 프로젝트를 열기 전이다. 최근 폴더는 격리된 예제 한 곳이다. | `start_rows_fit_both_languages_and_recent_paths_have_their_own_column` | [영어 Dark](../../../g1/target/uix/shots/baseline/uc01-welcome-en-dark.png) | [en-dark](../../../g1/target/uix/shots/uc01-welcome-en-dark.png) | [en-light](../../../g1/target/uix/shots/uc01-welcome-en-light.png) | [ko-dark](../../../g1/target/uix/shots/uc01-welcome-ko-dark.png) | [ko-light](../../../g1/target/uix/shots/uc01-welcome-ko-light.png) |
| uc02-menu | 파일 메뉴의 그룹, 명령, 키와 현재 사용할 수 없는 이유. | 현재 벤치 상태와 열린 문서를 기준으로 명령 가용성을 계산한다. | `menu_groups_and_their_rows_match_the_confirmed_design`<br>`the_open_menu_rows_fit_both_languages_and_hover_switches_sections`<br>`the_seven_menus_fit_and_help_opens_in_the_current_window` | [영어 Dark](../../../g1/target/uix/shots/baseline/uc02-menu-en-dark.png) | [en-dark](../../../g1/target/uix/shots/uc02-menu-en-dark.png) | [en-light](../../../g1/target/uix/shots/uc02-menu-en-light.png) | [ko-dark](../../../g1/target/uix/shots/uc02-menu-ko-dark.png) | [ko-light](../../../g1/target/uix/shots/uc02-menu-ko-light.png) |
| uc02-menu-view | 보기 메뉴의 확대, 축소, 원래 크기. 확대 키는 셸과 독립 설정 창에서 같은 설정을 쓴다. | 확대·축소·원래 크기는 UI 및 내용 크기를 함께 저장한다. 범위 끝에서는 거부 사유가 나온다. | `whole_window_zoom_keys_menu_and_palette_persist_only_the_two_sizes` | V 이후 추가 | [en-dark](../../../g1/target/uix/shots/uc02-menu-view-en-dark.png) | [en-light](../../../g1/target/uix/shots/uc02-menu-view-en-light.png) | [ko-dark](../../../g1/target/uix/shots/uc02-menu-view-ko-dark.png) | [ko-light](../../../g1/target/uix/shots/uc02-menu-view-ko-light.png) |
| uc03-project | Tests 구역의 파일과 선언, 선택 DUT와 Project 머리의 도구. | 태그 필터는 Folders 보기에 있다. Tests 보기는 파일·선언·선택된 프로필을 표시한다. | `tests_ignore_the_folder_filter_and_preserve_unknown_files`<br>`project_and_conversation_headers_fit_the_default_docks`<br>`saving_a_parent_profile_refreshes_the_inherited_roles`<br>`the_explorer_marks_the_initial_dut_and_follows_the_workspace_picker` | [영어 Dark](../../../g1/target/uix/shots/baseline/uc03-project-en-dark.png) | [en-dark](../../../g1/target/uix/shots/uc03-project-en-dark.png) | [en-light](../../../g1/target/uix/shots/uc03-project-en-light.png) | [ko-dark](../../../g1/target/uix/shots/uc03-project-ko-dark.png) | [ko-light](../../../g1/target/uix/shots/uc03-project-ko-light.png) |
| uc03-folders | 실제 tests 폴더를 펼친 폴더 보기. 문서 경로와 하위 테스트를 확인한다. | 프로젝트 상대 경로이며 tests 폴더와 boot.hbt의 하위 테스트를 펼쳤다. | `the_invented_project_shows_the_rows_of_each_expansion`<br>`a_filter_keeps_the_tests_with_all_its_tags_their_files_and_folders` | V 이후 추가 | [en-dark](../../../g1/target/uix/shots/uc03-folders-en-dark.png) | [en-light](../../../g1/target/uix/shots/uc03-folders-en-light.png) | [ko-dark](../../../g1/target/uix/shots/uc03-folders-ko-dark.png) | [ko-light](../../../g1/target/uix/shots/uc03-folders-ko-light.png) |
| uc03-outline | 현재 캐럿의 테스트 행과 Outline. 원문 이동과 접기는 뷰 시험에서도 검증한다. | boot.hbt 테스트 제목의 현재 줄을 선택했다. | `the_explorer_and_then_the_outline_are_on_the_left`<br>`the_outline_rows_are_the_entries_with_their_labels` | V 이후 추가 | [en-dark](../../../g1/target/uix/shots/uc03-outline-en-dark.png) | [en-light](../../../g1/target/uix/shots/uc03-outline-en-light.png) | [ko-dark](../../../g1/target/uix/shots/uc03-outline-ko-dark.png) | [ko-light](../../../g1/target/uix/shots/uc03-outline-ko-light.png) |
| uc04-source | 편집기 경로·현재 범위·진단 개수, 줄번호 간격, 현재 expect 줄의 Command. | 작성 장면은 expect 줄의 읽기 이름 uart.line을 선택한다. 디버그 장면은 중단점 줄의 캐럿을 표시한다. 폼·예제는 카탈로그에 선언된 경우에만 표시한다. | `the_editor_toolbar_reserves_space_for_scope_and_diagnostic_counts`<br>`studio_labels_and_command_code_paint_the_embedded_fonts_and_full_descenders`<br>`source_preview_requires_the_answers_document_revision`<br>`scope_choices_and_check_project_stay_separate_at_ui14` | [영어 Dark](../../../g1/target/uix/shots/baseline/uc04-source-en-dark.png) | [en-dark](../../../g1/target/uix/shots/uc04-source-en-dark.png) | [en-light](../../../g1/target/uix/shots/uc04-source-en-light.png) | [ko-dark](../../../g1/target/uix/shots/uc04-source-ko-dark.png) | [ko-light](../../../g1/target/uix/shots/uc04-source-ko-light.png) |
| uc04-problems | 예제의 실제 진단을 선택한 Problems. 범위와 출처, 원문 이동을 제공한다. | 고의로 풀리지 않는 명령이 있는 diagnostic.hbt에서 실제 분석 결과를 선택했다. | `the_problems_panel_labels_are_drawn_in_the_window_language`<br>`scope_choices_and_check_project_stay_separate_at_ui14` | V 이후 추가 | [en-dark](../../../g1/target/uix/shots/uc04-problems-en-dark.png) | [en-light](../../../g1/target/uix/shots/uc04-problems-en-light.png) | [ko-dark](../../../g1/target/uix/shots/uc04-problems-ko-dark.png) | [ko-light](../../../g1/target/uix/shots/uc04-problems-ko-light.png) |
| uc04-csv-table | 번호 #를 포함한 여덟 열과 슬롯 띠. 선택한 행에는 원문 범위와 레코드가 있다. | 저장한 HBT에서 얻은 읽기 전용 미리보기다. 선택한 행의 원문을 함께 표시한다. | `a_windowed_record_keeps_the_slot_and_both_source_lines`<br>`csv_headers_fit_at_ui14_and_details_follow_the_painted_selection`<br>`formats_switch_without_editing_and_both_file_dialogs_use_the_same_conversion`<br>`csv_slot_bands_hover_and_selection_fill_the_entire_row` | V 이후 추가 | [en-dark](../../../g1/target/uix/shots/uc04-csv-table-en-dark.png) | [en-light](../../../g1/target/uix/shots/uc04-csv-table-en-light.png) | [ko-dark](../../../g1/target/uix/shots/uc04-csv-table-ko-dark.png) | [ko-light](../../../g1/target/uix/shots/uc04-csv-table-ko-light.png) |
| uc04-csv-refused | CSV로 변환할 수 없는 줄의 번호, 사유, 세부와 원문. | 변환하지 못한 모든 줄의 원문을 보존하고 내보내기는 제공하지 않는다. | `refusal_activation_emits_the_original_line_for_keyboard_and_double_click`<br>`refusal_keeps_the_source_and_uses_the_translated_detail`<br>`view_source_leads_back_from_the_csv_view` | V 이후 추가 | [en-dark](../../../g1/target/uix/shots/uc04-csv-refused-en-dark.png) | [en-light](../../../g1/target/uix/shots/uc04-csv-refused-en-light.png) | [ko-dark](../../../g1/target/uix/shots/uc04-csv-refused-ko-dark.png) | [ko-light](../../../g1/target/uix/shots/uc04-csv-refused-ko-light.png) |
| uc05-steps | 슬롯의 시간 창을 선택해 역할별 Timeline과 선택한 원문을 표시한다. | 예제 시간 창을 선택했다. 예상 길이를 모르는 명령은 모르는 값으로 표시한다. | `the_chosen_card_draws_its_windows_as_lanes_on_one_axis`<br>`a_length_the_plan_does_not_know_builds_no_lane_and_loops_are_named` | [영어 Dark](../../../g1/target/uix/shots/baseline/uc05-steps-en-dark.png) | [en-dark](../../../g1/target/uix/shots/uc05-steps-en-dark.png) | [en-light](../../../g1/target/uix/shots/uc05-steps-en-light.png) | [ko-dark](../../../g1/target/uix/shots/uc05-steps-ko-dark.png) | [ko-light](../../../g1/target/uix/shots/uc05-steps-ko-light.png) |
| uc05-diagram | 계획 시간 축, 사건과 창 막대. Selected에는 고른 원문과 시간 근거가 있다. | 선택한 within 줄의 계획 상한을 사용했다. 측정값과 시계 원점을 구분한다. | `the_diagram_timeline_is_drawn_in_the_window_language`<br>`outside_selection_reveals_the_fold_and_self_selection_emits_once`<br>`conditional_wait_draws_its_timeout_without_a_known_completion` | [영어 Dark](../../../g1/target/uix/shots/baseline/uc05-diagram-en-dark.png) | [en-dark](../../../g1/target/uix/shots/uc05-diagram-en-dark.png) | [en-light](../../../g1/target/uix/shots/uc05-diagram-en-light.png) | [ko-dark](../../../g1/target/uix/shots/uc05-diagram-ko-dark.png) | [ko-light](../../../g1/target/uix/shots/uc05-diagram-ko-light.png) |
| uc06-run-settings | Tests의 범위·파일 선택, 대상·DUT·이미지, Options, 적용과 실행. 긴 목록은 안쪽에서 스크롤한다. | 예제 파일이 여럿이라 Options까지 안쪽에서 스크롤한다. 실제 벤치는 미연결이다. | `mouse_target_buttons_and_option_activation_follow_the_drawn_choices`<br>`four_scope_choices_follow_the_current_outline_and_stay_in_one_file`<br>`run_settings_keeps_choices_and_footer_legible_at_ui14` | [영어 Dark](../../../g1/target/uix/shots/baseline/uc06-run-settings-en-dark.png) | [en-dark](../../../g1/target/uix/shots/uc06-run-settings-en-dark.png) | [en-light](../../../g1/target/uix/shots/uc06-run-settings-en-light.png) | [ko-dark](../../../g1/target/uix/shots/uc06-run-settings-ko-dark.png) | [ko-light](../../../g1/target/uix/shots/uc06-run-settings-ko-light.png) |
| uc07-debug | 디버그 정지 위치와 Run and debug의 Inspect, Breakpoints, Output. | 예제 파일과 인메모리 시뮬레이션 관찰을 연결했다. 실시간 엔진 실행은 별도 조립 시험에서 확인한다. | `the_halt_shows_what_the_test_holds_its_watch_and_the_runs_values`<br>`the_list_shows_every_open_documents_breakpoints_with_place_text_and_state`<br>`paused_toolbar_uses_the_halt_frame_token_and_clock_instead_of_older_progress`<br>`halt_and_monitor_identify_the_same_simulated_run_and_the_saved_assertion` | [영어 Dark](../../../g1/target/uix/shots/baseline/uc07-debug-en-dark.png) | [en-dark](../../../g1/target/uix/shots/uc07-debug-en-dark.png) | [en-light](../../../g1/target/uix/shots/uc07-debug-en-light.png) | [ko-dark](../../../g1/target/uix/shots/uc07-debug-ko-dark.png) | [ko-light](../../../g1/target/uix/shots/uc07-debug-ko-light.png) |
| uc08-results | 실패 1, 통과 2, 정지 완료의 세 기록. 첫 행을 골라 실제 실패 근거를 연다. 시·분 UTC와 전체 시작 시각 툴팁을 대조한다. | 검증용 저장 이력 세 개를 읽었다. 선택한 실패 기록을 펼쳤다. | `result_scene_selects_rails_evidence_among_three_saved_outcomes`<br>`history_paints_counted_failed_passed_stopped_and_unknown_records_in_both_languages`<br>`history_caches_only_whole_test_verdicts_and_recorded_stops`<br>`the_selected_record_is_exported_as_the_line_csv_of_hbs_export` | [영어 Dark](../../../g1/target/uix/shots/baseline/uc08-results-en-dark.png) | [en-dark](../../../g1/target/uix/shots/uc08-results-en-dark.png) | [en-light](../../../g1/target/uix/shots/uc08-results-en-light.png) | [ko-dark](../../../g1/target/uix/shots/uc08-results-ko-dark.png) | [ko-light](../../../g1/target/uix/shots/uc08-results-ko-light.png) |
| uc09-bench | 장치와 역할 선언, 현재 벤치 상태, 전폭 안전 동작과 사용할 수 없는 이유. | 선언된 역할과 배선을 보여 주는 미연결 상태다. 실제 장비·포트 접근은 없다. | `status_label_wraps_full_words_and_unbroken_values_in_a_narrow_panel`<br>`the_bench_header_menu_rechecks_connection_and_pending_reasons_on_open` | [영어 Dark](../../../g1/target/uix/shots/baseline/uc09-bench-en-dark.png) | [en-dark](../../../g1/target/uix/shots/uc09-bench-en-dark.png) | [en-light](../../../g1/target/uix/shots/uc09-bench-en-light.png) | [ko-dark](../../../g1/target/uix/shots/uc09-bench-ko-dark.png) | [ko-light](../../../g1/target/uix/shots/uc09-bench-ko-light.png) |
| uc09-dut-form | 선택한 DUT 프로필의 Form, 값과 출처. | 선택 DUT의 저장된 설정 파일을 연다. 연결·실측을 뜻하지 않는다. | `dut_form_headers_and_commands_fit_in_both_languages`<br>`the_explorer_marks_the_initial_dut_and_follows_the_workspace_picker` | V 이후 추가 | [en-dark](../../../g1/target/uix/shots/uc09-dut-form-en-dark.png) | [en-light](../../../g1/target/uix/shots/uc09-dut-form-en-light.png) | [ko-dark](../../../g1/target/uix/shots/uc09-dut-form-ko-dark.png) | [ko-light](../../../g1/target/uix/shots/uc09-dut-form-ko-light.png) |
| uc09-setup | 설정 마법사의 장치·후보와 검사 단계. 예제 자료로 만들었다. | 마법사의 첫 단계다. 값은 선택할 때 정해지며 자동으로 장비를 열지 않는다. | `setup_step_labels_fit_at_ui14`<br>`a_step_is_picked_with_the_keyboard_and_only_its_fields_are_drawn`<br>`an_existing_bench_prevents_both_setup_writes_and_preserves_its_bytes` | [영어 Dark](../../../g1/target/uix/shots/baseline/uc09-setup-en-dark.png) | [en-dark](../../../g1/target/uix/shots/uc09-setup-en-dark.png) | [en-light](../../../g1/target/uix/shots/uc09-setup-en-light.png) | [ko-dark](../../../g1/target/uix/shots/uc09-setup-ko-dark.png) | [ko-light](../../../g1/target/uix/shots/uc09-setup-ko-light.png) |
| uc10-monitor | 시뮬레이션 관찰의 출처·단위·시계, 선택할 수 있는 값과 수치 추세. | 시험용 시뮬레이션 읽기·가상 시계를 제공했다. 수동 요청은 이 세션에서 쓸 수 없다. | `measurement_headers_align_with_cells_and_details_show_full_evidence`<br>`inserting_an_earlier_series_clears_the_previous_measurement_selection`<br>`separators_in_evidence_stay_in_their_own_localized_part` | [영어 Dark](../../../g1/target/uix/shots/baseline/uc10-monitor-en-dark.png) | [en-dark](../../../g1/target/uix/shots/uc10-monitor-en-dark.png) | [en-light](../../../g1/target/uix/shots/uc10-monitor-en-light.png) | [ko-dark](../../../g1/target/uix/shots/uc10-monitor-ko-dark.png) | [ko-light](../../../g1/target/uix/shots/uc10-monitor-ko-light.png) |
| uc11-conversation | 검증용 대화의 발화자·권한·파일 변경 요약, 제안 검토와 머리 도구. | 검증용 대화·권한 요청·제안을 표시한다. 실제 AI 세션은 띄우지 않았다. | `the_change_summary_bar_counts_the_proposal_and_opens_its_review`<br>`project_and_conversation_headers_fit_the_default_docks` | V 이후 추가 | [en-dark](../../../g1/target/uix/shots/uc11-conversation-en-dark.png) | [en-light](../../../g1/target/uix/shots/uc11-conversation-en-light.png) | [ko-dark](../../../g1/target/uix/shots/uc11-conversation-ko-dark.png) | [ko-light](../../../g1/target/uix/shots/uc11-conversation-ko-light.png) |
| uc11-review | 실제 제안 출처와 턴, 변경 파일과 차이, 수락·거절 동작. | 알려진 제안의 에이전트와 턴을 사용한다. 비교 중인 원본은 그대로다. | `the_right_dock_switches_to_conversation_beside_the_center_review`<br>`review_scene_has_a_pending_permission_and_a_real_diff_while_the_source_is_unchanged`<br>`risk_needs_an_individual_confirmation_and_rejecting_a_row_removes_it_from_bulk` | [영어 Dark](../../../g1/target/uix/shots/baseline/uc11-review-en-dark.png) | [en-dark](../../../g1/target/uix/shots/uc11-review-en-dark.png) | [en-light](../../../g1/target/uix/shots/uc11-review-en-light.png) | [ko-dark](../../../g1/target/uix/shots/uc11-review-ko-dark.png) | [ko-light](../../../g1/target/uix/shots/uc11-review-ko-light.png) |
| uc12-packs | 선택한 팩의 Details와 능력별 검증 수준, 허용·철회와 검사. | 선택한 표준 팩의 위치·설명과 등록된 능력을 표시한다. 실제 장비 검증은 별도다. | `a_chosen_pack_shows_its_detail_and_its_state_has_an_icon`<br>`narrow_pack_and_detail_rows_reveal_and_copy_the_full_digest`<br>`the_conformance_levels_of_an_inspected_pack_read_in_the_window_language` | [영어 Dark](../../../g1/target/uix/shots/baseline/uc12-packs-en-dark.png) | [en-dark](../../../g1/target/uix/shots/uc12-packs-en-dark.png) | [en-light](../../../g1/target/uix/shots/uc12-packs-en-light.png) | [ko-dark](../../../g1/target/uix/shots/uc12-packs-ko-dark.png) | [ko-light](../../../g1/target/uix/shots/uc12-packs-ko-light.png) |
| uc13-settings | 독립 설정 창의 탐색과 미리보기. 저장된 설정과 현재 벤치 상태를 보여 준다. | 별도 설정 창의 820×520 캡처다. 나머지 장면은 주 창 1400×860이다. | `depth_segments_round_trip_each_word_and_reset_preserves_the_other_lines`<br>`button_depth_reaches_both_windows_and_invalid_raw_is_preserved`<br>`font_size_tab_order_decrements_edits_increments_and_resets` | [영어 Dark](../../../g1/target/uix/shots/baseline/uc13-settings-en-dark.png) | [en-dark](../../../g1/target/uix/shots/uc13-settings-en-dark.png) | [en-light](../../../g1/target/uix/shots/uc13-settings-en-light.png) | [ko-dark](../../../g1/target/uix/shots/uc13-settings-ko-dark.png) | [ko-light](../../../g1/target/uix/shots/uc13-settings-ko-light.png) |
| uc14-palette | 명령, 키, 사용 조건이 나타나는 명령 팔레트. | run을 입력했다. 연속 일치 항목은 등록 순서로 보이며 비활성 항목은 오른쪽에 이유가 있다. | `the_part2_commands_and_part1_are_every_registered_command`<br>`the_palette_the_panel_and_the_page_give_the_bench_panels_one_reason`<br>`ctrl_shift_p_and_f1_open_and_close_the_palette_and_focus_goes_back` | [영어 Dark](../../../g1/target/uix/shots/baseline/uc14-palette-en-dark.png) | [en-dark](../../../g1/target/uix/shots/uc14-palette-en-dark.png) | [en-light](../../../g1/target/uix/shots/uc14-palette-en-light.png) | [ko-dark](../../../g1/target/uix/shots/uc14-palette-ko-dark.png) | [ko-light](../../../g1/target/uix/shots/uc14-palette-ko-light.png) |

| 확대 장면 | 영어 One Dark | 한국어 One Dark |
|---|---|---|
| uc04-source +4 (UI 18, 내용 19) | [`uc04-source-en-dark-zoom+4.png`](../../../g1/target/uix/shots/uc04-source-en-dark-zoom+4.png) | [`uc04-source-ko-dark-zoom+4.png`](../../../g1/target/uix/shots/uc04-source-ko-dark-zoom+4.png) |
| uc04-source -2 (UI 12, 내용 13) | [`uc04-source-en-dark-zoom-2.png`](../../../g1/target/uix/shots/uc04-source-en-dark-zoom-2.png) | [`uc04-source-ko-dark-zoom-2.png`](../../../g1/target/uix/shots/uc04-source-ko-dark-zoom-2.png) |
| uc09-bench +4 (UI 18, 내용 19) | [`uc09-bench-en-dark-zoom+4.png`](../../../g1/target/uix/shots/uc09-bench-en-dark-zoom+4.png) | [`uc09-bench-ko-dark-zoom+4.png`](../../../g1/target/uix/shots/uc09-bench-ko-dark-zoom+4.png) |
| uc09-bench -2 (UI 12, 내용 13) | [`uc09-bench-en-dark-zoom-2.png`](../../../g1/target/uix/shots/uc09-bench-en-dark-zoom-2.png) | [`uc09-bench-ko-dark-zoom-2.png`](../../../g1/target/uix/shots/uc09-bench-ko-dark-zoom-2.png) |

촬영은 g1에서 `.\crates\hbstudio\examples\uix\capture.ps1`로 재현한다. 장면 창이 앱의 실제 명령으로 선택·확대를 적용하고 그 상태가 준비됐을 때 찍는다. 촬영 시작 뒤 갱신한 104장의 파일명·규격, PNG 청크 CRC, 서로 다른 해시 104개, 갤러리의 그림과 링크를 검사했다. [촬영 기록](../../../g1/target/uix/fix3-integrated-capture.log) · [104장 검증](../../../g1/target/uix/fix3-integrated-verified.log)

### UIX-B가 인계한 조립 시험

| 조립 시험 | 새 화면에서 확인한 동작 |
|---|---|
| `fx_ask2::a_person_answers_each_line_in_the_app_and_the_record_holds_the_answers` | 테스트 파일을 이름으로 찾아 실제 체크를 끄고 다시 켠 뒤 파일 범위를 골라 실행한다. 사람의 줄마다 입력한 응답이 저장된 기록에 남는다. |
| `fx_mon::the_monitor_picks_role_and_verb_and_shows_the_effect_class_before_sending` | 역할·동사를 고르고 현재 보내기 단추에서 효과 등급을 확인해 요청한다. |
| `fx_newprj::a_new_project_is_written_opened_checked_and_run_in_simulation` | 새 프로젝트의 테스트 파일 선택과 파일 범위를 구별해 선택하고 실제 시뮬레이션 종료를 확인한다. |
| `fx_replay::run::a_run_started_during_a_replay_takes_the_position_and_the_keys` | 중단점 칩의 짧은 상태, 프레임의 실행 파일·시험과 원문 gutter 위치를 따로 확인한다. |
| `fx_ui1b::chrome::project_and_conversation_headers_fit_the_default_docks` | 실제 영문 글꼴로 Project 부제와 대화 머리 도구가 기본 도크 안에 들어가는지 잰다. |
| `fx_wiz::reasons::the_palette_the_panel_and_the_page_give_the_bench_panels_one_reason` | 벤치의 요청 대기·실행 상태에서 팔레트, 패널, 페이지와 머리 메뉴의 한 가지 원인을 비교한다. |
| `lang::commands::the_five_buttons_name_their_operation` | 수동 세션 한도를 여는 아이콘의 툴팁과 실제 동작을 검사한다. |
| `stage6::author::keyboard_authoring_from_empty_project_matches_the_handwritten_scenario` | 파일 체크와 단일 범위를 키보드로 선택한 뒤 손으로 쓴 실행 시나리오·저장 바이트와 비교한다. |
| `test_formats::formats_switch_without_editing_and_both_file_dialogs_use_the_same_conversion` | CSV 원문 열의 line/lines, 포맷 전환 시 원문 보존, 두 파일 대화가 실행하는 변환을 검사한다. |

같은 최종 gate에서 위 아홉 시험이 각각 통과했다. D24의 별도 시험은 선택한 두 DUT의 실행·대기 행, 완료된 두 기록과 결과 순서를 확인한다. 확대 배치 시험에서는 상태와 시계의 글꼴 폭, 옆 열 간격, 가로로 스크롤한 뒤 마지막 시계 열의 오른쪽 경계까지 확인한다. [집중 시험 로그](../../../g1/target/uix/fix3-reported-tests.log)

### 설명서 사진 후보

한국어 One Dark 원본의 도크 경계를 측정한 뒤 아홉 후보를 만들고, 각 후보를 다시 열어 원본 사각형 안의 모든 픽셀과 대조했다. [픽셀 대조 기록](../../../g1/target/uix/fix3-integrated-manual.log)

| 기존 사진과 설명서의 자리 | 원본 장면 | 왼쪽 위 | 가로 × 세로 | 담긴 내용과 후보 |
|---|---|---|---|---|
| `example-source.png` · 빠른 시작 / 예제 열기 | [uc04-source-ko-dark.png](../../../g1/target/uix/shots/uc04-source-ko-dark.png) | (0, 0) | 1400 × 860 | 전체 주 창. boot.hbt의 시뮬레이션 중단 줄, 왼쪽 탐색기와 아래 실행 패널. [후보 그림](../../../g1/target/uix/manual/example-source.png) |
| `welcome.png` · 화면 둘러보기 / 처음 띄운 창 | [uc01-welcome-ko-dark.png](../../../g1/target/uix/shots/uc01-welcome-ko-dark.png) | (0, 0) | 1400 × 860 | 프로젝트를 열기 전의 환영 탭. 시작 동작 네 개와 최근 폴더. [후보 그림](../../../g1/target/uix/manual/welcome.png) |
| `statusbar.png` · 화면 둘러보기 / 상태 표시줄 | [uc04-source-ko-dark.png](../../../g1/target/uix/shots/uc04-source-ko-dark.png) | (0, 835) | 1400 × 25 | 왼쪽·오른쪽의 패널 아이콘, 현재 줄·열, 고른 DUT·벤치·대상. [후보 그림](../../../g1/target/uix/manual/statusbar.png) |
| `explorer.png` · 탐색과 파일 찾기 / 탐색 패널 | [uc03-project-ko-dark.png](../../../g1/target/uix/shots/uc03-project-ko-dark.png) | (0, 30) | 270 × 805 | 왼쪽 프로젝트 패널. 테스트·폴더 선택, 세 구역, boot.hbt의 고른 테스트와 선택된 DUT. [후보 그림](../../../g1/target/uix/manual/explorer.png) |
| `problems.png` · 검사 / 문제 패널 | [uc04-problems-ko-dark.png](../../../g1/target/uix/shots/uc04-problems-ko-dark.png) | (271, 585) | 838 × 250 | 아래의 실제 문제 패널. diagnostic.hbt의 층별 건수와 풀리지 않은 명령의 줄·열 및 원인. [후보 그림](../../../g1/target/uix/manual/problems.png) |
| `run-panel.png` · 실행 / 실행·디버그 패널 | [uc07-debug-ko-dark.png](../../../g1/target/uix/shots/uc07-debug-ko-dark.png) | (271, 585) | 838 × 250 | 아래 실행 패널. 중단점에서 멈춘 시뮬레이션의 실행 위치, 관찰값과 시계, 디버그 제어. [후보 그림](../../../g1/target/uix/manual/run-panel.png) |
| `results.png` · 실행 / 결과 보기 | [uc08-results-ko-dark.png](../../../g1/target/uix/shots/uc08-results-ko-dark.png) | (271, 585) | 838 × 250 | 아래 결과 패널. 선택한 시뮬레이션 기록의 실패 칩, 판정 나무, 상세와 기록 걷기 제어. [후보 그림](../../../g1/target/uix/manual/results.png) |
| `bench.png` · 벤치 / 벤치 패널 | [uc09-bench-ko-dark.png](../../../g1/target/uix/shots/uc09-bench-ko-dark.png) | (0, 30) | 270 × 805 | 왼쪽 벤치 패널. bench 파일·연결 전 상태, 제어의 사유와 역할·장비 나무. [후보 그림](../../../g1/target/uix/manual/bench.png) |
| `pack-manager.png` · 팩 관리 / 팩 관리자 | [uc12-packs-ko-dark.png](../../../g1/target/uix/shots/uc12-packs-ko-dark.png) | (271, 30) | 838 × 554 | 가운데 팩 관리자 탭. 선택된 std와 출처·라이선스·내용, 목록, 설치·허가 제어. [후보 그림](../../../g1/target/uix/manual/pack-manager.png) |

프로젝트와 벤치는 왼쪽 패널, 문제·실행·결과는 가운데 열의 아래 패널, 팩 관리자는 아래 실행 패널 위에 있는 가운데 탭을 잘랐다. 문제 패널에는 진단을 선택한 전용 장면 `uc04-problems`를 사용한다. 사진 채택과 기존 설명서의 대체 텍스트 변경은 소유자가 결정한다.

### 4. 내장 글꼴과 같은 조건에서 잰 실행 파일 크기

IBM Plex Sans KR Regular·SemiBold는 UI에, D2Coding은 원문 편집기에 적용한다. `source_rows_paint_korean_and_english_in_d2coding`과 `studio_labels_and_command_code_paint_the_embedded_fonts_and_full_descenders`가 한국어와 영어의 실제 Windows 글꼴 선택을 확인한다. V와 K의 같은 dev 빌드에서 `hbstudio.exe`는 66,715,136바이트에서 75,885,568바이트가 됐다. 차이는 +9,170,432바이트다. [V 측정](../../../g1/target/uix/base-size.txt) · [K 측정](../../../g1/target/uix/K-size.txt)

| 묶은 파일 |공식 원본과 판 | 바이트 | SHA-256 | 라이선스 본문 |
|---|---|---:|---|---|
| IBMPlexSansKR-Regular.ttf | [IBM Plex Sans KR 1.1.0, ba3013d](https://github.com/IBM/plex/tree/ba3013d72a8419a22c758cc51c44e04ac7ea565b/packages/plex-sans-kr/fonts/complete/ttf/hinted) | 2,533,776 | `193af4c0c4f979251edd13708ea4c3eb4d0d07f9352b3d2a58b43b042767183b` | [SIL OFL 1.1](../../../g1/crates/hbs_ui/assets/fonts/OFL-IBM.txt) |
| IBMPlexSansKR-SemiBold.ttf | [IBM Plex Sans KR 1.1.0, ba3013d](https://github.com/IBM/plex/tree/ba3013d72a8419a22c758cc51c44e04ac7ea565b/packages/plex-sans-kr/fonts/complete/ttf/hinted) | 2,481,868 | `c1640995dae522401987918ac5caf90c2d7ecc90552216b653c97754fa941eb3` | [SIL OFL 1.1](../../../g1/crates/hbs_ui/assets/fonts/OFL-IBM.txt) |
| D2Coding.ttf | [NAVER D2Coding VER1.4.0](https://github.com/naver/d2-coding-font/releases/tag/VER1.4.0) | 4,119,796 | `d5f2b6bf5b1826cfbf3734c70582f0cd42ea2e1d6c2636ae681b612bc9c5682f` | [SIL OFL 1.1](../../../g1/crates/hbs_ui/assets/fonts/OFL-D2Coding.txt) |
## 설계 결정과 이유

- J31은 UI 14를 기준으로 길이를 비례 계산한다. 테스트는 UI 12·14·18·24에서 같은 역할의 글과 치수 비율을 확인한다. J34는 이름·경로·설치 위치를 먼저 줄여 고정 상태 어휘를 읽을 수 있게 한다. 비활성 이유는 영어 문장 안에서 소문자로 시작하고, 독립 상태와 조작 통로의 전송 기준 문장은 정해진 표기를 유지한다. 두 언어 중 하나만 읽는 화면과 같은 판정의 전송 응답을 각각 시험한다. J39·40은 두 언어의 설정 설명, 닫기 툴팁과 밝은 테마의 막에 적용했다.
- J32·35·36은 상태를 만드는 모델과 표시 위치를 맞췄다. 같은 분석의 심각도별 수가 원문과 상태 표시줄에 표시된다. 층 요약은 가장 무거운 심각도를 사용하고, 빈 현재 층에는 통과 표시가 없다. 키·값은 본문 값으로, 중단점의 위치는 Run의 실제 프레임으로 읽는다. 확대된 Run의 Kind와 State는 낱말 단위로, Clock은 시각·단위와 시계 이름을 함께 표시한다. Inspect는 실제 글 폭과 열 사이 간격을 보존하고 좁은 도크에서 가로 스크롤한다. D37의 고정 폭 앞 열에는 줄·열만 표시하고 진단 본문은 한 가상 행에 표시하고 잘린 전문은 툴팁에 보존한다.
- J33·37은 선언과 관찰, 기록과 시계의 뜻을 보존한다. 역할의 타입은 선택된 저장 DUT 프로필에서, 공통·프로필별 배선은 벤치 파일에서, 관찰은 스테이션에서 읽는다. 결과 상세·툴팁에는 기록의 위치를, 이력 머리와 각 증거에는 해당 시계를 명시한다. CSV 거부 원문과 원래 이유, 알 수 없는 계획 길이와 출처는 툴팁에서도 읽을 수 있다.
- J38·41·42·43·44는 사람이 하는 동작과 표시를 연결한다. 종료된 대화도 발화 당시 캡션을 유지한다. 실행 설정에서 파일·프로필은 복수 체크, 범위는 단일 선택이다. 권한 카드·검토는 해당 대화에서 이어지고, 에이전트·내보내기는 뒤쪽 꺾쇠 메뉴, 실행 패널의 내부 탐색은 밑줄 탭을 쓴다.

## gate 출력

보통 병렬 core에서 2,746개 통과, 실패·무시·필터 제외 0개다. [전체 gate 로그](../../../g1/target/uix/fix3-integrated-core.log)

```text
[gate] PASS (core: inputs, toolchain, paths, format, links, layers, scans, dependencies, clippy, tests)
```

## 계약과 다른 점, 남은 것

J42의 검토 장면 오른쪽에는 검토를 연 대화가 남는다. D24의 디버그 사진은 실제 선택이 한 프로필이어서 한 프로필을 표시한다. 두 프로필의 순차 실행은 실제 시뮬레이션 조립 시험에서 확인했다. 촬영과 시험은 격리한 예제·시뮬레이션·재생 자료를 사용했다. 원문 아래 진단 띠에는 심각도와 계획이 보낸 진단 전문을 각각 표시한다. 예를 들어 풀리지 않은 명령에서는 영문 진단 전문도 Unresolved로 시작한다.

## 의존성과 lock 변경

다시 대조 기준 `f3ccf398` 이후 새 크레이트나 Cargo.lock 변경은 없다. 키트의 추가 SVG는 기존 Lucide 출처와 라이선스를 따른다. [키트 출처·라이선스](../../../g1/crates/hbs_ui/NOTICE.md)

## 리드에게 요청

소유자 화면 대조에 최종 104장 갤러리를 사용해 주세요. 설명서 아홉 후보는 검토 후 채택할 수 있습니다.

REPORT UIX 46e83e37e9c72f2f3189217c231cd361ceb7d9a6 gate=PASS
