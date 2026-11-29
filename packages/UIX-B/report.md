# UIX-B 보고

- rev: 20 | package: UIX-B | status: blocked
- branch: pkg/UIX-B | commit: 9e61006ea217a842560b3637327a8f522f65b538 | gate: FAIL
- 기준 `52a9d8d97aa32e276c4053d05d73f15c37ec43a6`. 작업 중 변경을 `895eaa240688ed9c22b54c3c0ed4a932c59f0344`에 커밋한 뒤 키트 `67c0e5c5133f08c7e9fc1dac041a37641f49b83e`를 `815b1a15dce70f35f29a0b533439925564311260`에서 충돌 없이 no-ff 병합했다.

## 변경 요약

| 비교 줄 | 판정 | 관찰·근거 |
|---|---|---|
| A9 | 고침 | 부제·머리 도구를 제공한다. 조립은 패널별 등록이 필요하다. |
| A10 | 고침 | Tests/Folders 고르기를 패널 머리에 장착할 수 있다. 태그 필터는 Folders에 있다. |
| A11 | 고침 | Tests 트리의 세 구역은 공통 머리·오른쪽 개수를 쓴다. |
| A15 | 고침 | 활성 문서 경로·캐럿 구역, 진단, 팩을 editor_toolbar에 제공한다. 보기·실행 단추는 조립이 붙인다. |
| A16 | 고침 | 진단은 아이콘과 수로 요약하고 긴 상태는 툴팁에 둔다. |
| A29 | 고침 | 벤치·실행·팩 설치 대화상자는 DialogFrame과 확인/닫기 동작을 쓴다. |
| A39 | 고침 | 벤치 키·값, Command 요약, 실행·검토 행에 키트 안쪽 여백을 적용했다. |
| A41 | 고침 | 슬롯 카드와 가상 목록은 선택 테와 선택 색을 쓴다. |
| A43 | 이의 | 줄번호 폭·오른쪽 여백은 hbs_ui 편집기의 치수다. 뷰는 실제 줄과 중단점 표시를 제공한다. |
| A44 | 이의 | 내용 글꼴과 크기는 설정 8을 따른다(ADR 0053 결정 2). |
| A45 | 고침 | 프로젝트·이력·문제 행은 UI 글꼴을 쓰고 소스·값·비교에는 내용 글꼴을 쓴다. |
| B1 | 고침 | 프로젝트·Command·대화가 머리 도구 또는 부제를 제공한다. 좌우 패널의 배치는 UIX가 등록한다. |
| B2 | 고침 | ExplorerView::header_tools가 Tests/Folders를 머리로 옮긴다. |
| B3 | 고침 | Tests는 태그 필터를 숨기고 Folders는 입력값과 필터를 유지한다. |
| B4 | 고침 | 테스트·명령·DUT 구역에 키트 section 스타일을 사용한다. |
| B5 | 고침 | 행 이름은 본문, 개수와 메모는 보조 크기다. |
| B6 | 고침 | 각 구역과 파일의 개수를 오른쪽 detail에 표시한다. |
| B7 | 고침 | 테스트·파일·명령·프로필·역할·모델을 선언 종류의 아이콘과 색으로 나눈다. |
| B8 | 고침 | 행 이름은 경로 구분을 /로 표시하고 원래 경로로 연다. |
| B9 | 고침 | 선택한 프로필은 오른쪽 보조 칸에 Selected를 강조한다. |
| B10 | 이의 | 키트 67c0e5c5에서는 논리 깊이가 들여쓰기도 정한다. 조립 후 UIX의 추가 visual_depth 자리에 맞춰 첫 파일의 시각 깊이를 0으로 맞출 수 있다. |
| B11 | 고침 | ExplorerView::bind_documents가 실제 문서·캐럿의 테스트를 따라 선택한다. |
| B12 | 고침 | 프로필 아래 Roles와 Simulation model을 나누고 선언된 이름과 설명을 보인다. |
| B13 | 고침 | 구역 설명은 실제 역할·모델의 문구로 제목과 툴팁에 둔다. |
| B14 | 고침 | Folders에서 뿌리 행을 접고 펼 수 있고 원래 ID로 파일을 선택한다. |
| B15 | 고침 | Outline이 현재 줄을 따르고 Enter로 이동한다. 접은 줄 위아래의 항목 ID를 보존한다. |
| B16 | 이의 | 프로젝트 더 보기의 닫기와 패널 배치는 셸·조립 몫이다. 모드 도구를 별도로 제공한다. |
| B17 | 고침 | 벤치 파일·상태·통전 기록부에 같은 section_row 여백을 적용했다. |
| B18 | 고침 | 벤치 파일, 상태 칩, 기록부 요약을 분리했다. 파일은 bind_context가 공급한다. |
| B19 | 고침 | Discover, Connect, Arm…를 한 줄로 묶고 Make safe를 그 아래에 뒀다. |
| B20 | 고침 | Make safe 줄에 방패·키와 비활성 사유를 둔다. 키 누르기도 같은 동작이다. |
| B21 | 고침 | 기록부는 짧은 값과 원래 전체 상태를 함께 제공한다. |
| B22 | 고침 | 벤치 구역 뒤에 실제 장치 및 역할을 표시한다. |
| B23 | 고침 | 선언된 장치·역할과 연결 뒤의 관측을 구분한다. 조립에서 BenchPanel::bind_context 등록이 필요하다. |
| B24 | 고침 | Arm…가 확인 절차를 표시한다. Bench 메뉴 문구·항목 등록은 UIX 몫이다. |
| B25 | 이의 | 벤치 내 Make safe는 Shield다. 상태 표시줄의 Monitor 아이콘은 셸 몫이다. |
| B26 | 고침 | 벤치 설정을 키트 대화상자에 배치하고 Esc로 닫는다. |
| B27 | 고침 | 왼쪽 세로 단계 목록과 오른쪽 필드를 분리했다. |
| B28 | 고침 | 바닥 왼쪽에 상태, 오른쪽에 단계별 동작을 놓고 다음·저장을 주 단추로 표시한다. |
| B29 | 고침 | 선택 단계의 필드를 키·값 행으로 보인다. |
| B30 | 고침 | 문서 이름과 편집 동작을 한 도구 줄에 둔다. 보기 전환 위치는 조립이 정한다. |
| B31 | 고침 | 가상화한 프로필 키·값 행은 구분선과 코드 값을 가지며 Enter와 두 번 누르기로 편집한다. |
| B32 | 고침 | 현재 프로필 출처는 머리에 한 번, 상속·저장·변경·읽기 실패는 해당 값에 표시한다. |
| B33 | 고침 | Command의 현재 띠를 요약 구조로 대체했다. 분석 부족 상태는 표시한다. |
| B34 | 고침 | 키워드·종류·원문 줄을 머리에 표시하고 header_subtitle이 현재 대상을 돌려준다. |
| B35 | 고침 | 키워드 설명은 KEYWORD_ENTRIES의 도움말을 사용한다. |
| B36 | 이의 | 선언한 폼 자료만 보여 준다(J17). |
| B37 | 고침 | 해석한 인자가 이름·값 행으로 보인다. |
| B38 | 이의 | 선언된 예제가 없을 때 예제를 생성하지 않는다(J17). |
| B39 | 고침 | 값 편집은 Open argument form으로 열고 기존 입력·확인 경로를 쓴다. |
| B40 | 고침 | 종류·설명·인자·팩 세부를 키트 구역과 행으로 배치한다. |
| B41 | 고침 | 제목·메모·코드 표기를 나눈다. 설정 크기를 따른다. |
| B42 | 이의 | 오른쪽 패널의 폭과 배경은 셸 소유다. |
| B43 | 고침 | 팩 명령은 선언한 제공자·효과·한계와 제공하지 않은 정보를 구분한다. |
| B44 | 고침 | header_tools가 제공자 고르기·새 대화·더 보기를 제공한다. 진행 중인 대화의 열기 제한은 유지한다. |
| B45 | 고침 | 첨부한 파일·복사한 턴·기준 판·가린 범위를 이력 위의 칩 행에 둔다. |
| B46 | 고침 | 말의 머리는 작은 굵은 글이고 본문은 실제 폭에 줄바꿈한다. Ctrl+C는 원문을 복사한다. |
| B47 | 고침 | 권한 카드에 설명·선택지를 묶고 제공자가 준 첫 선택지를 주 단추로 표시한다. |
| B48 | 고침 | 세션 옵션·첨부·닫기는 대화의 더 보기에서 연다. |
| B49 | 고침 | 실제 제안 수와 변경 줄, 검토 열기를 입력 바로 위에 둔다. |
| B50 | 고침 | 입력 자리글과 Send를 표시하고 비거나 턴 중이면 전송을 막는다. |
| B51 | 고침 | 사용량을 모르면 Usage · Unknown으로 표시한다. |
| B52 | 고침 | 이력은 패널 폭에 맞추고 짧은 대화는 위에서 시작한다. 끝을 보고 있을 때만 새 발화를 따라간다. |
| B53 | 이의 | 저장된 배치와 처음 열 패널은 셸·조립에서 결정한다. |
| C1 | 고침 | 원문의 editor_toolbar에 빵부스러기·캐럿·진단·팩을 제공한다. 단계·다이어그램의 정상 Current 띠는 생략했다. 조립이 도구 줄에 장착한다. |
| C2 | 고침 | Command·슬롯·팩·벤치의 상세에서 키와 값, 원문 코드 칸을 분리했다. |
| C3 | 고침 | 목록, 보조 정보, 코드 값에 해당 키트 글자 단계를 적용했다. |
| C4 | 고침 | 선택한 슬롯·행은 공통 선택 색과 테를 사용한다. |
| C5 | 고침 | 이력·트리·팩 이름은 본문, 메모와 시간·개수는 보조 단계다. |
| C6 | 고침 | 편집기 진단을 테 없는 아이콘·수와 전체 설명으로 줄였다. |
| C7 | 이의 | ADR 0053의 설정 8을 따른다. 견본의 웹 대체 글꼴을 코드 글꼴로 강제하지 않는다. |
| C8 | 이의 | A43과 같다. hbs_ui의 편집기 줄번호 칸이다. |
| C9 | 이의 | 원문 구문 색은 명세 9절의 토큰 분류표와 소스 계약 9.3을 따른다. 역할 문자열로 토큰 종류를 추정하지 않는다. |
| C10 | 고침 | CSV 위 띠에 변환 가능 상태, 행·슬롯 근거와 내보내기를 제공한다. 조립은 File 메뉴와 같은 명령을 연결한다. |
| C11 | 고침 | # 열은 실제 자료 줄, 단위는 선언된 ms 열에만 표시하며 빈 칸은 유지한다. |
| C12 | 고침 | 행 번호·숫자·명령·매개변수·원문은 각 열의 의미와 코드 글꼴에 맞춘다. |
| C13 | 고침 | 고정 헤더·행 구분과 열별 폭을 사용하는 표다. 공통 머리색·세로 칸 치수는 키트 몫이다. |
| C14 | 고침 | 선택한 CSV 행의 슬롯과 Sequence, CSV 원문 및 대응 .hbt 줄을 상세에 보인다. |
| C15 | 고침 | 거부 띠에서 변환되지 않은 실제 물리 줄 수와 전체 변환 조건을 표시한다. |
| C16 | 고침 | 거부 이유는 오류색, 자료 원문은 코드, 설명은 본문으로 구분한다. |
| C17 | 고침 | 거부 표의 하단은 원문 이동 안내다. Enter와 두 번 누르기가 원래 줄로 이동한다. |
| C18 | 고침 | 긴 자료·거부 설명은 전체 문구를 읽을 수 있다. 영어·한국어 거부 장면을 촬영했다. |
| C19 | 고침 | 선택 카드 이름과 편집·위·아래 도구는 가운데 타임라인 위에 있고 이동 단추는 아이콘이다. |
| C20 | 고침 | setup·테스트·teardown 아래 슬롯 단위로 카드를 묶고 역할을 붙인 이름을 보인다(J15). |
| C21 | 고침 | 카드에 제목·줄·종류별 아이콘과 수, 알려진 시간축 길이, 투영된 시간창 미리보기를 표시한다. 긴 제목은 툴팁에 있다. 시간창이 여러 개인 카드는 첫 알려진 창을 축소해 보이고 전체 창은 타임라인에 둔다. |
| C22 | 고침 | 카드는 공통 선택 색과 포커스 테를 사용한다. |
| C23 | 고침 | 현재 슬롯에서 얻은 상대축과 초 눈금을 사용하고 긴 축에서는 눈금을 제한한다. |
| C24 | 고침 | 역할별 동작·읽기·시간창과 uses 선언의 장비 타입을 표시한다. 시간창은 같은 상대축을 쓴다. |
| C25 | 고침 | Rows에 선언 종류별 아이콘·동작 요약 또는 원문을 두고 물리 줄 위치를 오른쪽으로 옮겼다. |
| C26 | 고침 | 고른 원문·줄·계획·읽기·줄로 가기 뒤에 슬롯 위치와 행 수를 묶었다. |
| C27 | 고침 | 두 보기 모두 plan_interval_text_in의 기준·길이를 쓰고 동작 지령부터 응답까지의 범위를 표시한다. 시간 지연과 full도 남긴다. |
| C28 | 고침 | 레인 그림은 Timeline에 둔다. 상세에는 선택한 값과 이동만 남겼다. |
| C29 | 고침 | Plan 머리와 모두 접기·펴기, 초 단위 눈금과 격자를 표시한다. |
| C30 | 고침 | 실제 setup·teardown을 사슬의 부모로 보이고 선택·접힘에 반영한다. |
| C31 | 고침 | 사슬 줄에 코드 글꼴과 종류 색, 오른쪽 원문 줄 번호를 쓴다. |
| C32 | 고침 | 표지와 짧은 이름표를 같은 행 가운데에 둔다. |
| C33 | 고침 | 동작·창·조건·기록 표지 모양과 색을 나누며 위치·길이를 모르는 경우를 유지한다. |
| C34 | 고침 | 선택한 원문·물리 줄과 시간 근거를 상세에 둔다. 범례와 모름의 이유는 유지한다. |
| C35 | 이의 | 변경 수, 일괄 거절·수락은 구현했다. ReviewSnapshot에 제안 당시의 에이전트와 턴 식별자가 없어 머리에 표시할 수 없다. |
| C36 | 고침 | 가상화한 줄 비교가 가운데 영역을 쓰며 추가·삭제 배경과 부호·코드 글꼴을 가진다. 조각 동작과 일괄 동작을 나눴다. |
| C37 | 고침 | 관측 약화는 조각 머리에 한 번 표시한다. 툴팁에 서로 다른 원문 근거를 나열한다. |
| C38 | 고침 | Install from folder…가 폴더·인터프리터·검사·설치 대화상자를 연다. 작업 쌍의 같은 거부 이유는 한 번 표시한다. |
| C39 | 고침 | 한 행에 이름·판, 자리, 상태 아이콘과 고정 어휘를 둔다. 전체 문구는 툴팁과 복사로 읽는다. |
| C40 | 고침 | 허용·철회는 상세 머리에 두고, 선언 수·라이선스·위치·다이제스트를 실제 선택 항목의 키·값으로 보인다. |
| C41 | 고침 | Drivers와 Types를 나누고 선언된 드라이버가 없을 때 빈 상태를 명시한다. |
| C42 | 이의 | 같은 전체 패널 배치와 촬영 준비 조건은 hbstudio 장면 조립 몫이다. |
| D1 | 고침 | 뷰에서 패널 머리 부제·도구를 공급한다. UIX가 셸 패널에 등록한다. |
| D2 | 고침 | 실행·결과·모니터 도구를 패널 머리에 붙이는 API가 있다. |
| D3 | 이의 | 패널 닫기는 공통 셸의 더 보기·View·상태 표시줄이 맡는다. 기록 삭제는 별도 동작으로 공급한다. |
| D4 | 고침 | 기록 걷기·디버그 이동에 이유를 담은 키트 아이콘 단추를 사용한다. |
| D5 | 고침 | 실행 속성·상세 및 모니터 표의 안쪽 여백을 키트 치수로 정렬했다. |
| D6 | 고침 | 실행·모니터의 상태에 아이콘, 낱말, 실제 원천·시계 이름을 표시한다. |
| D7 | 고침 | 이력·문제의 행 이름은 본문, 시간·메모·개수는 보조 크기다. |
| D8 | 이의 | 동시에 띄울 패널과 장면 초기 상태는 조립이 맡는다. |
| D9 | 고침 | UTC 시·분, 원천, DUT를 짧게 표시하고 전체 시작 시각·폴더·종료·크기를 툴팁과 복사에 남겼다. |
| D10 | 이의 | RunEntry가 가진 완료·종료 상태는 표시할 수 있다. 목록에 모든 기록의 실제 판정별 수를 그리려면 hbs_runs가 해당 요약을 제공해야 한다. |
| D11 | 고침 | 기록 결과는 테스트와 결과·근거 행으로 묶인 접이식 나무다. |
| D12 | 고침 | 기록 입력·플래그·선택·드라이버 정보는 별도의 Details 나무로 이동했다. |
| D13 | 고침 | 근거의 짧은 설명에 시계 이름과 시각을 붙이고 원천과 전체 근거는 상세·복사에서 읽는다. |
| D14 | 고침 | 판정 행의 위치를 보조 칸으로 분리했다. |
| D15 | 고침 | 판정별 아이콘과 색을 나누고 판정 낱말을 남겼다. |
| D16 | 고침 | 이력과 결과 두 열을 경계선으로 나누고 중복 구역 머리를 정리했다. |
| D17 | 고침 | 위치가 없으면 끝에 구분점을 붙이지 않는다. |
| D18 | 고침 | 실패만·이전·다음과 재생 단추 묶음을 머리에 제공한다. 원문 줄·삭제는 더 보기로 연결할 수 있다. |
| D19 | 고침 | Export는 실제 내보내기 형식을 선택하는 메뉴다. |
| D20 | 고침 | Continue·Pause·단계 이동·Stop·Rerun을 머리에 두고 상태를 함께 표시한다. |
| D21 | 고침 | 꺼진 디버그 아이콘은 버튼 이름과 거부 이유를 툴팁으로 제공한다. |
| D22 | 고침 | 중단 원인·정지 위치를 실제 세션 상태로 표시한다. 벤치 기한이 있을 때만 연장·남은 시간을 표시한다. |
| D23 | 고침 | Run 구역에 대상·상태·관측 시계 값을 키·값으로 표시한다. 진행 중인 실행의 정지 관측은 본문의 State에도 중단점·실패·정지 이유로 표시한다. |
| D24 | 고침 | DUT profiles 구역은 실제 실행 대상들 및 진행 상태를 읽는다. |
| D25 | 고침 | 왼쪽에 Run·DUT 요약, 오른쪽에 Inspect·Breakpoints·Output 탭을 둔다. 별도 Output 등록 제거는 UIX 몫이다. |
| D26 | 고침 | Inspect에 Reading·Value·Origin·Source·Clock 열을 두고 실제 확보한 읽기만 채운다. |
| D27 | 고침 | 위치는 원래 문서·세션의 위치를 사용한다. 정지 정보와 재생 위치를 구분한다. |
| D28 | 고침 | MonitorPanel::header_tools가 원천·상태 정보를 머리에 제공한다. |
| D29 | 고침 | 모니터의 키·값·출처·원천·시계·나이·띠에 각각 열이 있다. |
| D30 | 고침 | 표의 머리와 자료 행에 구분선을 두고 같은 폭 기준을 사용한다. |
| D31 | 고침 | 값 칸은 코드 글꼴을 쓰며 자료값과 단위를 보존한다. 문자열 필드는 인용 부호를 붙여 빈 문자열과 값 없음도 구별한다. |
| D32 | 고침 | 시계 이름·구간·나이를 관측한 단위로 보인다. 짧은 간격을 0 ms로 잘라 내지 않는다. |
| D33 | 고침 | 수치 표본과 시간 근거가 있는 읽기는 기록된 표본으로 띠를 그린다. |
| D34 | 고침 | 수동 조작의 역할·멤버·입력과 동작을 묶고, 시뮬레이션이면 이유를 한 번 알린다. |
| D35 | 고침 | Problems의 파일을 접을 수 있고 상대 경로와 실제 진단 수를 표시한다. |
| D36 | 고침 | 층·프로필·진단 수를 짧게 보이고 낡음·찾는 중·사용 불가만 필요할 때 붙인다. |
| D37 | 고침 | 발견 행은 줄:열, 해당 프로필, 메시지를 표시한다. 분류와 전체 근거는 툴팁에 남긴다. |
| D38 | 고침 | 실행 설정은 공통 틀을 쓰고 창 너비에 맞게 폭을 제한한다. 긴 목록은 스크롤 막대로 접근한다. |
| D39 | 고침 | Target의 나뉜 고르기 안에 대상과 벤치의 거부 이유를 둔다. |
| D40 | 고침 | 체크한 테스트 파일·실제 파일별 시험 제목·선택 수, 범위 선택을 Tests에 모았다. |
| D41 | 고침 | 파일·DUT 선택은 실제 선택 상태에 따라 체크 아이콘을 달리한다. |
| D42 | 고침 | Options에 토글과 설명을 두고 선택 가능한 조건을 모델과 일치시킨다. |
| D43 | 고침 | DUT 체크와 Image의 현재 값·Browse…를 분리했다. 이미지 선택은 기존 요청 경로를 사용한다. |
| D44 | 고침 | 바닥 왼쪽에 저장·실행 상태, 오른쪽에 Cancel과 실행 주 단추가 있다. |
| D45 | 고침 | 파일·DUT 목록과 프로젝트 안 단일 파일 범위는 상대 경로와 /를 쓴다. 여러 파일 범위는 선택한 이름을 모아서 표시한다. |
| D46 | 고침 | 행·메모·키·코드 값에 다른 글자 단계를 사용한다. 설정과 셸의 크기는 UIX 소유다. |
| D47 | 고침 | 영어·한국어, 밝은/어두운 테마의 실물 장면과 뷰 시험을 확인했다. 결과의 최종 결합 폭은 장면 준비 조건 수정 후 확인해야 한다. |

## 수용 기준별 근거

- 기준은 ADR 0054, owner-review J9~J30, compare-A~D이다. 표는 뷰가 맡은 줄과 양쪽이 나눠 맡은 줄을 담는다. 화면별 행의 자료는 실제 문서, 계획, 저장 기록, 관측 또는 에이전트가 선언한 선택지에서 얻는다.
- `cargo test --all-features --no-fail-fast`로 담당 15개 크레이트의 시험 913개를 통과했다. 실패·무시 0개다. 담당 15개 크레이트의 전체 기능 시험과 `clippy --all-targets --all-features -- -D warnings`를 검사했다. 원문은 `target/owner-last-tests.log`, `target/owner-last-clippy.log`에 있다. 실행 패널의 최종 배치는 `target/owner-layout-tests.log`, `target/owner-layout-clippy.log`로 다시 확인했다. DUT의 비활성 저장 사유와 언어 검출기 두 시험도 조립에서 개별 통과했다.
- `examples/uix/capture.ps1`로 이 가지의 앱을 촬영했다. 장면 13개에 영어·한국어와 밝은·어두운 테마를 조합한 52장이다. 프로젝트, 원문, CSV 거부, 슬롯, 다이어그램, 실행 설정, 디버그, 벤치, 벤치 설정, DUT, 모니터, 검토·대화, 팩 관리자다. 슬롯·실행 설정·모니터 12장, DUT·팩 8장, 디버그의 정지 상태 4장과 실행 패널의 최종 배치를 쓰는 장면 6개의 24장을 같은 이름으로 갱신했다. 촬영 원문은 `target/owner-final-capture.log`, `target/owner-final-capture-detail.log`, `target/owner-handoff-capture.log`, `target/owner-debug-state-capture.log`, `target/owner-run-layout-capture.log`다. 최종 52장은 중복을 제외한 수다.
- [계획·실행 설정](../../../g2/target/uix/owner-plan-compare.png), [벤치·모니터·팩](../../../g2/target/uix/owner-bench-compare.png), [검토·거부 표](../../../g2/target/uix/owner-review-compare.png), [한국어 밝은 화면](../../../g2/target/uix/owner-ko-light-compare.png), [DUT·마법사·디버그](../../../g2/target/uix/owner-forms-debug-compare.png)에서 왼쪽이 현재 앱이고 오른쪽이 확정 견본이다. 실행 설정의 폭, 역할별 시간축, 두 칸 상세, 선택지 줄바꿈과 중복 경고를 대조했다. 스크린샷·장면 데이터는 target 아래에 둔다.

## 설계 결정과 이유

- 파일과 행 이름은 줄여도 원래 경로·줄 ID를 보존한다. 접기 전후, 원문 이동, Enter·두 번 누르기, 복사와 내보내기는 같은 원자료를 쓴다. 저장 상태·관측·검증은 각 값의 원천을 따른다.
- 슬롯 카드는 원문 구역 아래에 모으되 계획 슬롯 하나를 한 카드로 표시한다(J15). 투영이 모르는 시간은 모르는 이유와 함께 두며 실제 명령으로 보간하지 않는다. 역할 타입은 해당 문서의 단일 uses 선언에서만 읽는다.
- 긴 대화는 실제 폭에 따라 줄바꿈하는 가상 목록을 쓴다. 전체 메시지 복사와 자동 따라가기, 이전 위치 유지가 함께 동작한다. 검토는 제안 조각·실제 변경 줄을 가상화하고 고유한 관측 약화 근거를 툴팁에 모은다.
- 실행 설정은 실제 프로젝트 목록이 길어도 모든 구역에 도달할 수 있게 스크롤 막대를 둔다. 파일 수와 테스트 제목은 현재 인덱스에서 얻는다.

## 문서 몫

- 공통 UX 2.1.3·4.8 및 기능 사양서에 프로젝트의 선택 추적, 정상 Current 생략, 편집기 진단과 팩 상태의 자리, Outline 접기와 원문 이동을 반영한다. 코드 글자·값과 UI 본문, 보조 메모를 구분한다.
- 벤치에는 선언 장치·역할과 관측 상태의 구분, 전폭 안전 상태 단추와 거부 이유 한 줄을 명시한다. 실행·디버그의 Inspect/Breakpoints/Output과 결과의 접이식 테스트·근거, UTC 시·분 이력·원문 위치·내보내기·걷기를 설명한다.
- CSV에는 실제 줄 번호, 슬롯/Sequence, 변환 가능 조건과 같은 파일 내보내기 명령을 명시한다. 슬롯과 다이어그램은 계획 시간과 측정 시간을 구별한다. 팩 허용·철회/검사·설치, 프로필 값 출처, 대화 첨부·권한 선택, 검토 근거 표시는 각 뷰 계약과 맞춘다.

## gate 출력

[핵심 gate 전체 기록](../../../g2/target/owner-checked-gate.log)

담당 뷰·모델의 시험과 Clippy는 통과했다. 핵심 gate의 마지막 실패 대상은 `hbstudio --test hbstudio`다. 이 가지의 조립 시험 결과를 그대로 적는다.

```text
test result: FAILED. 345 passed; 24 failed; 0 ignored; 0 measured; 0 filtered out; finished in 69.69s

error: test failed, to rerun pass `-p hbstudio --test hbstudio`
[gate] FAIL [tests]: cargo test failed (exit 101)
```

| 조립 시험 | 실패한 확인과 조립에서 맞출 곳 |
|---|---|
| `fx_ask2::value_form::the_text_of_a_person_line_is_edited_in_the_command_panel` | Command가 키워드·종류·줄과 인자 요약을 먼저 표시한다. 이 시험은 예전 ask 제목과 열린 입력 폼을 찾는다(J17). |
| `fx_auth::value_form::the_values_of_a_keyword_line_are_edited_in_the_command_panel` | Command의 within 요약에서 예전 키워드 제목·항상 열린 폼을 찾는다. 편집은 Open argument form에서 시작한다(J17). |
| `fx_live::the_halt_shows_what_the_test_holds_its_watch_and_the_runs_values` | 실행 설정의 예전 행 순서에 Home/End·방향키를 보낸 뒤 debug와 pause_on_failure를 검사한다. 재편한 Options에서 해당 토글을 골라야 한다(J24). |
| `fx_brk::debug::a_breakpoint_removed_in_the_list_is_gone_from_the_run` | 실행 설정의 예전 행 순서로 키를 보내 debug가 켜졌다고 가정한다. J24에서 Options가 다른 위치다. |
| `fx_brk::debug::a_breakpoint_removed_in_the_list_awaits_the_engines_answer` | 실행 설정의 예전 행 순서로 키를 보내 debug가 켜졌다고 가정한다. J24에서 Options가 다른 위치다. |
| `fx_replay::run::a_run_started_during_a_replay_takes_the_position_and_the_keys` | 예전 실행 설정 행을 눌러 debug 켜짐을 기대한다. 현재 Options 토글을 선택해야 한다. |
| `fx_brk::the_list_and_the_gutter_show_and_change_the_same_breakpoints` | 중단점 목록을 연 뒤 행을 골라 삭제한 것으로 기대하나 실제 파일의 14줄 중단점이 남는다. 새 RunPanel의 Breakpoints 탭·포커스 연결을 확인해야 한다. |
| `fx_simmon::the_monitor_shows_the_runs_twins_through_its_pause_and_names_its_end` | 실행 설정에서 예전 End/Up 위치를 눌러 debug를 켰다고 가정한다. 모니터 관찰에 도달하기 전에 실패한다. |
| `lang::commands::the_five_buttons_name_their_operation` | 꺼진 Pause의 이름 뒤에 거부 이유가 붙은 문구를 찾는다. J10/J13의 아이콘 툴팁·상태 칩을 검사해야 한다. |
| `fx_wiz::the_panels_discover_finds_addresses_and_only_setup_opens_the_wizard` | 패널 본문에서 이전 bench-setup-label을 찾는다. Bench setup…는 J21에서 메뉴 동작이다. |
| `fx_wiz::a_press_without_a_dut_or_bench_goes_on_after_the_choice_with_its_confirmation` | 본문에서 bench-inspect-label을 찾는다. 안전 세부 동작은 J21의 더 보기·Bench 메뉴에 있다. |
| `fx_wiz::reasons::the_palette_the_panel_and_the_page_give_the_bench_panels_one_reason` | Disconnected일 때 본문에서 Keep armed의 거부 사유를 찾는다. J21은 무장 중에만 이 제어를 표시한다. |
| `lang::panels::the_problems_panel_labels_are_drawn_in_the_window_language` | Problems에서 예전 긴 층 라벨을 기대한다. J9의 짧은 층/개수와 별도 Unavailable 이유를 표시한다. |
| `fx_wiz::the_bench_page_asks_for_the_panels_requests_by_the_panels_way` | 벤치 페이지 시험이 본문의 이전 inspect 단추와 사유를 찾는다. J21에서 이 동작은 메뉴를 거친다. |
| `fx_ui3::palette::the_breakpoint_commands_are_off_with_the_lists_reason` | 중단점 목록 명령 후 Home으로 선택한 것으로 가정하나 실행 패널은 선택한 중단점 없음으로 보고한다. 조립에서 Breakpoints 탭과 포커스가 함께 열려야 한다. |
| `run::close::both_stop_commands_send_one_request_and_show_acknowledgement_then_completion` | 정지 동작의 예전 텍스트 단추를 찾는다. J13의 아이콘 단추로 표시된다. |
| `start::commands::the_seven_menus_fit_and_help_opens_in_the_current_window` | Open recent의 꺼진 이유가 예전 메뉴 항목 문구 안에 있을 것으로 검사한다. J10은 메뉴 오른쪽에 표시한다. |
| `start::documents::enter_on_a_file_row_opens_its_tab_and_the_view_shows_its_first_lines` | 예상 행 이름을 Windows 역슬래시로 만든다. J18의 행은 /를 사용한다. |
| `start::launch::a_refused_layout_text_is_one_notice_and_is_still_in_the_file_after_the_next_quit` | 저장된 시작 상태가 없을 때의 예전 LayoutState를 비교한다. J26이 기본 활성 패널을 바꿨다. |
| `start::launch::a_rejected_ui_state_file_opens_the_default_layout_and_is_one_notice` | 저장된 시작 상태가 없을 때의 예전 LayoutState를 비교한다. J26이 기본 활성 패널을 바꿨다. |
| `start::launch::unknown_app_folders_open_the_window_with_one_notice_and_the_settings_item_unavailable` | 저장된 시작 상태가 없을 때의 예전 LayoutState를 비교한다. J26이 기본 활성 패널을 바꿨다. |
| `start::launch::the_window_waits_for_the_ui_state_only_and_the_shell_is_drawn_while_the_folder_is_scanned` | 폴더 탐색 뒤 예전 테스트 구역·아이콘·메모 구조를 비교한다. J18의 행 구조와 다르다. |
| `start::paths::the_folder_window_opens_the_chosen_folder_and_no_choice_does_nothing` | 폴더를 연 뒤 예전 탐색기 행 목록을 비교한다. J18이 구역·표시 경로·아이콘을 바꿨다. |
| `test_formats::formats_switch_without_editing_and_both_file_dialogs_use_the_same_conversion` | CSV 위에 별도 Read-only 띠가 있어야 한다고 검사한다. J14/J19의 한 줄 요약과 내보내기를 검사해야 한다. |

## 계약과 다른 점, 남은 것

- UIX의 장면 준비 검사에서 두 곳이 시간 초과했다. `uc04-csv-table`은 열 7개를 요구한다. J19의 #를 포함한 표는 8개다. `uc08-results`는 전체 `started_utc` 문자열을 행 이름에서 찾는다. J12의 행에는 HH:MM UTC, 툴팁에는 원래 시작 시각이 있다. 두 장면의 이전 그림은 이번 촬영 수에 포함하지 않았다. CSV 값·거부 원문, 이력·근거 나무는 해당 뷰 시험으로 확인했다.
- B10은 UIX의 후속 키트에서 제공하는 시각 깊이와 첫 행의 들여쓰기를 통합 후 확인한다. C35와 D10은 제안의 원래 에이전트·턴, 저장 이력의 판정별 수를 모델에서 받을 수 있어야 한다. 현재 세션을 과거 제안에 붙이거나 종료 코드로 실패 수를 만들지 않았다.
- 이 가지의 장면은 67c0e5c5 시점 조립을 사용한다. 조립이 머리 도구를 등록하면 해당 뷰가 도구의 본문 중복을 제거한다. 견본의 패널 배치, 머리 도구가 장착된 최종 폭 및 새 Folders·Outline·Problems·Conversation 장면은 UIX에서 통합 촬영한다.

## 의존성과 lock 변경

UIX-B의 새 의존성과 lock 변경은 없다.

## 리드에게 요청

- 프로젝트는 `ExplorerView::bind_documents`와 기존 프로필 연결을 사용한다. 벤치는 `BenchPanel::bind_context`에 현재 문서·벤치 문맥을 등록한다. 편집기 도구 줄에는 `SourceView::editor_toolbar`, CSV 내보내기에는 `TestFormatView::bind_csv_export`로 File 메뉴 명령을 연결한다.
- 탐색기·결과·실행·모니터·대화의 `header_tools`와 `CommandView::header_subtitle`을 등록한다. 결과 더 보기의 두 항목 이름은 `more_actions()`로 얻고, `action_reason`과 `perform`으로 실행한다. 복수 삭제 이름은 현재 표시한 기록 수를 따른다. 실행의 기존 Output 진입점은 `select_tab`으로 보내고 결과는 `show_results`를 사용한다.
- 위 두 장면의 준비 검사와 C35·D10의 모델 값을 통합하고 같은 장면 상태에서 다시 확인한다.

REPORT UIX-B 9e61006ea217a842560b3637327a8f522f65b538 gate=FAIL
