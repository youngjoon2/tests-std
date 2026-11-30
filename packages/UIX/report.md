# UIX 보고

- rev: 20 | package: UIX | status: done
- branch: pkg/UIX | commit: 2b5598044cad873cd655dfe16ba5e1259a152e34 | gate: PASS

## 변경 요약


### A 대조 · 14행

| 대조 행 | 담당 | 고침과 근거 |
|---|---|---|
| A39 | UIX·UIX-B | 다이어그램 Plan 배지를 공통 안쪽 여백에 놓고 환영 화면의 빈 Project 안내도 패널 안에서 시작하게 했다. |
| A2-N15 | UIX-B | 단계 카드의 제목은 굵은 UI 글꼴, 줄 위치는 흐린 보조 글로 그린다. 카드와 가운데 제목을 같은 장면에서 대조한다. |
| A3-N1 | UIX-B·UIX | Run의 프로필 이름·상태 행에 다른 키·값 행과 같은 높이를 주고 목록을 스크롤한다. 프로필 둘의 실행 상태와 머리 개수를 조립 시험으로 확인한다. |
| A3-N2 | UIX·UIX-B | 편집기 진단 띠와 Command가 Problems와 같은 풀리지 않음 아이콘을 쓴다. 띠에는 계획 진단 원문 한 번만 남고 심각도 이름은 아이콘 툴팁에서 읽는다. |
| A3-N3 | UIX-B | 실행 설정 Tests에서 테스트 제목을 파일명과 같은 본문 크기의 흐린 글로 그린다. |
| A3-N4 | UIX | 독립 설정 창 바닥에서 벤치 상태의 이름과 값 모두 보조 크기와 흐린 색을 쓴다. |
| A3-N5 | UIX·UIX-B | 카드·상세의 원문 이동 옆·다이어그램·관찰자·결과·조립의 계획 표지에 영어 `line 25`와 한국어 `25줄`을 쓴다. 조립 시험은 실제 위치 번호와 원문 위치도 검사한다. |
| A3-N6 | UIX-B | Run의 Running 값도 Kind·State·Clock의 값과 같은 열에서 시작한다. 위치 전문은 해당 행의 툴팁에서 읽을 수 있다. |
| A3-N7 | UIX | 메뉴 머리와 문서 탭의 좌우 여백을 견본에 맞췄다. 두 언어의 글꼴과 실제 배치 시험으로 확인한다. |
| A3-N8 | UIX-B | 벤치 설정 대화상자는 두 언어 모두 560 DIP를 기준으로 삼고 사용 가능한 창 폭에 맞춘다. |
| A3-N9 | UIX-B | 실행 설정 바닥의 독립 상태 문장을 `No documents to save`로 표시한다. 거부 이유와 구분한다. |
| A3-N10 | UIX-B | Steps의 종류별 개수를 같은 순서로 놓고 구조 편집·위·아래 단추를 두 언어 모두 다음 한 줄에 둔다. |
| A3-N11 | UIX-B·UIX | 대화 기록과 카드에 안쪽 여백을 두고 변경 요약을 입력 칸 왼쪽에 맞췄다. 작성 칸은 입력할 수 있을 때와 응답 중 잠겼을 때 모두 두 테마의 편집기 바탕을 쓴다. 비활성 글과 테가 잠금을 표시한다. |
| A3-N12 | UIX-B | Inspect 표 아래 자원과 관찰자 설명의 간격을 확보했다. 패널을 스크롤해 마지막 설명을 끝까지 읽을 수 있다. |

### B 대조 · 14행

| 대조 행 | 담당 | 고침과 근거 |
|---|---|---|
| B12 | UIX·UIX-B | 프로필을 펼치면 역할과 시뮬레이션 모델의 이름·설명이 같은 작은 흐린 줄에 나온다. 기본 사진의 접힌 프로필은 탐색기 펼침 시험으로 보완한다. |
| B15 | UIX·UIX-B | Outline 목록은 패널 폭을 쓰며 키트가 일반 행 이름과 줄 메모 사이에 별도 간격을 준다. |
| B23 | UIX-B | 장치에는 역할 색의 아이콘과 배선 메모를 표시한다. 괄호 안 타입은 선택된 프로필이 선언한 역할의 타입이고 툴팁에서 역할·프로필과 드라이버를 확인한다. |
| B31 | UIX-B | DUT 폼의 키는 흐린 본문이며 값 열은 기본 130 DIP 키 칸 뒤에서 시작한다. |
| B40 | UIX-B | Command의 Arguments 테두리는 도움말과 같은 왼쪽 선에서 시작한다. 실제 행 수로 본문과 아래 테두리에 필요한 높이를 정한다. |
| B47 | UIX-B | 권한 요청과 실제 도구 이름을 여백 있는 카드 안에 묶었다. 대상·도구 정보와 에이전트가 보낸 허용 선택지를 보존한다. |
| B49 | UIX-B·UIX | 변경 수와 검토 열기 글의 중복 여백을 제거했다. 실제 버튼 글자와 바로 아래 입력 테두리의 시작점을 대조하고 Enter로 검토가 열리는지 확인한다. |
| B2-N1 | UIX-B | Folders 뿌리의 펼침표와 이름을 0단계 행에 맞춰 자식까지 동일한 들여쓰기를 적용한다. |
| B3-N1 | UIX-B | Command 인자 목록을 머리·실제 행·테두리 높이로 배치하고 폼 열기 단추와 틈을 둔다. 확대·축소하는 원문 장면에도 같은 계산을 쓴다. |
| B3-N2 | UIX·UIX-B | 빈 Project의 안내와 Folders의 태그 필터에 공통 패널 여백을 적용한다. |
| B3-N3 | UIX | Outline·Commands·벤치 장치가 공통 트리의 이름과 메모 사이 간격을 쓴다. |
| B3-N4 | UIX·UIX-B | 벤치 파일에서 읽은 장치라는 설명을 머리에 한 번, 작은 흐린 글로 표시한다. 뒤쪽 정보 아이콘에 출처 전문이 있다. |
| B3-N5 | UIX | 트리 첫 구역에서 윗선을 생략해 바로 위 패널 머리의 아래 선 하나가 보인다. |
| B3-N6 | UIX·UIX-B | Command의 미해결 진단도 편집기·Problems와 같은 심각도 아이콘과 색을 읽는다. |

### C 대조 · 33행

| 대조 행 | 담당 | 고침과 근거 |
|---|---|---|
| C2 | UIX·UIX-B | 다이어그램 Plan과 검토 파일·조각 머리에 안쪽 여백을 주고 Steps의 상대 시각은 Timeline 머리 오른쪽에 둔다. |
| C5 | UIX-B | 단계 카드 제목을 굵은 UI 글꼴로 그린다. 줄 위치는 제목과 분리해 흐린 보조 글로 읽는다. |
| C13 | UIX·UIX-B | CSV와 거부 표에서 머리와 본문의 세로 경계를 일치시키고 번호 열의 머리와 수치를 모두 오른쪽에 맞춘다. |
| C18 | UIX-B·UIX | 거부 사유 열에 더 많은 폭을 주고 기본 1400 DIP에서 가장 긴 Sequence 설명까지 검사했다. 더 좁은 창에서는 셀 툴팁과 선택한 행 아래에서 전문을 읽는다. |
| C19 | UIX-B | 슬롯 제목 줄에 종류별 아이콘·수와 Plan 표시를 놓고 편집 단추는 둘째 줄에 두었다. 두 언어의 순서는 같다. |
| C21 | UIX-B | 굵은 제목 밑에 계획에서 얻은 동작·창·관측의 수와 미리보기를 그린다. 동작 눈금, 창 빗금, 관측·유지는 계획에 있는 구간만 쓴다. |
| C22 | UIX-B | 카드 묶음 머리와 카드의 높이를 따로 계산해 머리 유무가 카드 사이 여백을 바꾸지 않게 했다. 긴 목록은 가상화한다. |
| C23 | UIX·UIX-B | 상대 시간과 길이를 Timeline 머리 오른쪽 보조 글로 옮기고, 축 원점 앞 칸에 빗금을 그린다. |
| C24 | UIX-B | 역할 이름과 레인 선을 분리했다. 동작 눈금·관측/유지 구간·창 구간과 끝 점선을 서로 다른 모양으로 그린다. |
| C25 | UIX·UIX-B | Steps Rows의 요약은 내용 글꼴과 구문 색, 위치는 오른쪽 보조 열로 그린다. 인접 코드 행 사이에 가는 구분선을 둔다. |
| C28 | UIX-B | 한국어 Plan 설명은 낱말 경계에서 줄을 바꾼다. 확대된 Details는 열 안에서 끝까지 스크롤한다. |
| C29 | UIX·UIX-B | 다이어그램 Plan에 안쪽 여백을 주고 접기·펴기에 별개의 화살표를 순서대로 쓴다. 축 원점 앞에는 머리 높이의 빗금을 둔다. |
| C30 | UIX-B | 다이어그램의 setup·test·step 블록과 명령 행은 각각 패널 바탕과 편집기 바탕으로 구분한다. |
| C31 | UIX·UIX-B | 사슬은 키워드·역할·값의 구문 색과 흐린 줄 위치를 쓴다. UI 14에서 행 높이 25 DIP이고 확대에 따라 변한다. |
| C32 | UIX-B | Window와 알 수 있는 창 길이의 이름표를 막대 끝에서 띄워 읽을 수 있게 했다. |
| C33 | UIX·UIX-B | 창 앞 구간에는 행 높이에 맞는 대각선 빗금을 그린다. 실제 창 길이는 계획에서 가져온다. |
| C38 | UIX-B | 팩 목록 도구 줄의 Packs 머리를 보통 글로 그린다. 설치·권한 조작과의 역할을 구분한다. |
| C2-N2 | UIX·UIX-B | 영어 +4의 미검증 팩 상태를 고정 폭으로 보존하고 경로·이름부터 줄인다. 1400·1600 DIP 조립과 뷰의 좁은 세 폭에서 검증한다. |
| C2-N6 | UIX-B | 팩 상세의 권한 값 시작점을 Digest·위치·라이선스·내용 값과 같은 열에 맞췄다. |
| C3-N1 | UIX-B | Timeline은 이름표와 구간을 다른 자리에 배치해 레인 선이 글자 가운데를 지나지 않는다. |
| C3-N2 | UIX·UIX-B | Collapse all, Expand all 순서로 각각 접기·펴기 화살표를 표시한다. 키보드 선택과 툴팁은 유지한다. |
| C3-N3 | UIX-B | 가운데 제목 줄 아래에 구조 편집과 위·아래 단추를 한 묶음으로 놓아 한국어에서도 둘째 줄에 단추 하나만 남는 현상을 고쳤다. |
| C3-N4 | UIX·UIX-B | 진단 수와 팩 확인 상태 사이에 항목 간격을 두고 팩은 전용 아이콘을 쓴다. |
| C3-N5 | UIX-B | 선택한 CSV 거부 이유 전문은 표 아래에 간격을 두고 흐린 보조 글로 표시한다. |
| C3-N6 | UIX-B | CSV 설명 셀이 없는 경우에도 영어 세부 열의 이유를 소문자로 시작한다. 변환기의 거부 사실과 원문은 보존한다. |
| C3-N7 | UIX-B | CSV 상세 코드에서 공통 들여쓰기만 제거해 첫 줄의 명령을 왼쪽에 맞추고 상대 들여쓰기를 보존한다. |
| C3-N8 | UIX-B | 다이어그램 Selected의 한국어 설명은 낱말 단위로 넘긴다. |
| C3-N9 | UIX-B | 창 안의 expect·let은 계획이 제공한 창 구간에 관측 표시를 그린다. 모르는 길이를 보충하지 않는다. |
| C3-N10 | UIX-B | 사슬의 블록과 자식은 UI 14에서 깊이당 14 DIP씩 들여쓴다. |
| C3-N11 | UIX-B | 검토 파일 줄에는 이름을, 조각 머리에는 줄 범위를 둔다. 같은 한 줄을 바꾸면 `line 24`로 한 번 표시한다. |
| C3-N12 | UIX-B | 팩 아이콘 뒤 이름·판과 설치 위치를 붙이고 확인 상태를 오른쪽에 둔다. |
| C3-N13 | UIX-B | 팩 상세의 폴더 검사 안내를 작은 흐린 글로 표시한다. |
| C3-N14 | UIX-B | 상세의 키·값 목록을 Pack 구역 머리 아래에 두고 Drivers·Types와 같은 구조를 쓴다. |

### D 대조 · 13행

| 대조 행 | 담당 | 고침과 근거 |
|---|---|---|
| D5 | UIX-B | Run 프로필 행과 Monitor 수동 줄을 각 패널의 다른 키·값 또는 표 글과 같은 안쪽 열에 맞췄다. |
| D13 | UIX·UIX-B | 근거 행에서 일반 정보 아이콘을 빼고 `evidence`·`근거`만 흐리게 그린다. 값은 본문색, 시계와 시각은 오른쪽 보조 열이다. |
| D24 | UIX-B·UIX | Run은 머리에 진행 수, 각 행에 프로필 이름과 해당 실행 상태를 둔다. 실행 전, 선택 없음, 두 프로필 완료를 구분해 검사한다. |
| D26 | UIX-B | 읽지 못한 대상의 값·출처·시계는 고정 어휘 Unknown이고 원천은 실행이 확인한 값을 쓴다. 이유는 툴팁에 남긴다. |
| D28 | UIX·UIX-B | 모니터 머리의 상태 칩은 상태색 테두리 안에 패널 바탕을 쓴다. |
| D34 | UIX-B | 수동 줄에 역할·멤버·이름 붙인 인자와 송신을 둔다. 실제 읽기와 동사 호출이 다른 벤치 경로를 사용하여 종류 선택을 유지한다. 시뮬레이션에서는 차단 이유를 표시한다. |
| D3-N1 | UIX-B·UIX | Running의 키 폭을 다른 행과 맞추고 값에는 `test`·`step`과 실제 위치를 쓴다. 실행·재생 위치의 한영 표기를 조립 시험에서도 검사한다. |
| D3-N2 | UIX-B | Inspect의 표 아래 메모에 줄 사이 간격을 두고 스크롤로 끝까지 볼 수 있게 했다. |
| D3-N3 | UIX-B | Inspect와 Monitor가 글 값을 같은 따옴표 표기로 표시한다. |
| D3-N4 | UIX-B | Kind·Target·Record와 결과의 사실 값은 일반 정보 아이콘 없이 맨 글로 표시한다. |
| D3-N5 | UIX·UIX-B | 실행·디버그 머리에서도 상태 테두리와 패널 바탕을 사용한다. One Dark와 One Light에 같은 원칙을 적용한다. |
| D3-N6 | UIX·UIX-B | Problems의 두 검사 범위에서 같은 깊이의 층 이름이 같은 열에 오도록 상태가 없는 행도 아이콘 폭을 비운다. |
| D3-N7 | UIX-B | 실행 설정의 영어 저장 상태는 독립 문장 `No documents to save`이며 한국어는 `저장할 문서 없음`이다. |

### 정직성·어휘 판정

| 대조서 | 적용한 판정 |
|---|---|
| A3 | J45에 따라 진단 심각도와 원문을 분리했다. 에이전트 권한 카드에서 온 선택지 이름은 원문으로 남긴다. |
| B3 | J46의 배선 메모는 `→ main (supply)`처럼 역할에 타입을 붙인다. 타입을 모르면 괄호에 모름을 쓰고, 배선된 역할이 없으면 타입을 표시하지 않는다. 출처 툴팁에 DUT 프로필·역할·드라이버를 밝힌다. Command의 풀리지 않음에는 J45를 적용했다. |
| C3 | J49·J53·J55에 따라 거부 이유 표기, 좁은 폭에서의 미검증 상태, 진단 수와 팩 상태 간격을 고쳤다. **J47은 주도 세션 후속이다.** 현재 `scenario_csv`가 CSV 명령 대응이 없을 때 보내는 `Unresolved`와 세부 원문을 표시한다. |
| D3 | J50·J52에 따라 Run·관찰자 줄의 언어별 위치 표기와 미확인 읽기의 값·출처·시계를 고쳤다. 원천은 호스트가 확인한 실행 원천이다. Problems의 진단 전문과 빈 Project 안내는 A3-N2·B3-N2에도 기록했다. |

### 병합 및 통합 검증

주도 세션의 병합 `30aabc76`에 UIX-B `45da6acf`와 UIX 키트 인계 `b778af9f`가 모두 포함됐다. 조립 기대값은 `d96f7114`, 키트·사슬 높이는 `04114720`, 대화 변경 요약의 시작점은 `8ae5fe33`에서 고쳤다. 실물 대조 뒤 응답 중 입력 바탕, 영어 CSV 거부 사유의 가로 폭, Steps 상세와 기록·중단점의 줄 위치까지 최종 검증에 포함했다.

첫 병렬 조립에서는 사람 응답 시험의 질문이 마감 직전 확인에서 사라졌고, 모니터 시험은 송신 통로 종료를 보고했다. 이어서 모니터에 아직 행이 게시되지 않은 경우도 확인했다. 사람 응답 시험은 가상 시계로 마감 1ms 전과 마감 시점을 각각 관찰한다. 모니터 시험은 자식의 통로를 유지하면서 같은 세션의 관측 행이 게시된 뒤 값을 확인한다. 두 시험 모두 실제 자식 프로세스, 기록과 안전 조건을 보통 병렬 core에서 검증했다. [초기 조립 실행](../../../g1/target/uix/fix4-joined-assembly.log) · [모니터 행 게시 확인](../../../g1/target/uix/fix4-clock-interactions.log)

별도의 실행 모델 시험에서는 heartbeat가 아직 전송 중인 사람 답변을 앞질러 대화록 순서가 바뀐 경우가 있었다. 시험은 예제 peer의 journal에 답변 수신이 기록된 뒤 가상 시계를 마감까지 진행하고 heartbeat로 거부를 해제한다. 기대 대화록 전체와 시간 경계는 그대로 검사한다. [실패 당시의 대화록 순서](../../../g1/target/uix/fix4-ask3-transcript-core.log)

성능 계측 예제에서도 단계 카드가 스크롤되는지 확인했다. 첫 휠 입력에서 카드가 60.5 DIP 움직인 뒤에도 첫 카드가 남았다. 목록이 뷰포트 밖의 카드 두 장 높이까지 미리 측정하게 해 다음 카드를 계속 그릴 수 있도록 고쳤다. 기존 R1 계측은 창 크기를 바꾸기 전에 휠 입력으로 첫 표시 카드 번호가 바뀌는지 확인한다. 32장 회귀 시험에서는 같은 뷰포트에 연속 아래 휠을 보내 처음 화면 밖에 있던 카드가 첫 카드의 위치까지 오는지 검사한다. [연속 스크롤 시험](../../../g1/target/uix/fix4-rail-wheel.log) · [스크롤 계측 시험](../../../g1/target/uix/fix4-measure-cards.log)

## 수용 기준별 근거

### 24개 장면과 20개 확대·축소 그림

기본 장면마다 영어·한국어와 One Dark·One Light 네 장을 찍었다. 기본 주 창은 1400 × 860, 독립 설정 창은 820 × 520이다. 표의 시험은 화면에 쓴 기능과 화면 밖에서 확인해야 하는 동작을 함께 검증한다. [최종 갤러리](../../../g1/target/uix/shots/index.html)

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

J53에서 추가한 영어 One Dark +4 장면은 UI 18·내용 19를 사용한다.

| 장면 | 확대 그림 |
|---|---|
| uc02-menu | [영어 One Dark +4](../../../g1/target/uix/shots/uc02-menu-en-dark-zoom+4.png) |
| uc04-csv-table | [영어 One Dark +4](../../../g1/target/uix/shots/uc04-csv-table-en-dark-zoom+4.png) |
| uc05-steps | [영어 One Dark +4](../../../g1/target/uix/shots/uc05-steps-en-dark-zoom+4.png) |
| uc05-diagram | [영어 One Dark +4](../../../g1/target/uix/shots/uc05-diagram-en-dark-zoom+4.png) |
| uc06-run-settings | [영어 One Dark +4](../../../g1/target/uix/shots/uc06-run-settings-en-dark-zoom+4.png) |
| uc07-debug | [영어 One Dark +4](../../../g1/target/uix/shots/uc07-debug-en-dark-zoom+4.png) |
| uc08-results | [영어 One Dark +4](../../../g1/target/uix/shots/uc08-results-en-dark-zoom+4.png) |
| uc10-monitor | [영어 One Dark +4](../../../g1/target/uix/shots/uc10-monitor-en-dark-zoom+4.png) |
| uc11-conversation | [영어 One Dark +4](../../../g1/target/uix/shots/uc11-conversation-en-dark-zoom+4.png) |
| uc12-packs | [영어 One Dark +4](../../../g1/target/uix/shots/uc12-packs-en-dark-zoom+4.png) |
| uc13-settings | [영어 One Dark +4](../../../g1/target/uix/shots/uc13-settings-en-dark-zoom+4.png) |
| uc14-palette | [영어 One Dark +4](../../../g1/target/uix/shots/uc14-palette-en-dark-zoom+4.png) |

g1에서 `.\crates\hbstudio\examples\uix\capture.ps1`로 재현한다. 이번 촬영은 빌드 포함 212.8초 걸렸다. 촬영 로그와 갤러리에서 116개 파일명을 대조하고 모두 이번 실행 이후 생성됐는지 확인했다. 해시는 116개가 모두 다르고 PNG 청크 CRC와 규격이 일치했다. [촬영 로그](../../../g1/target/uix/fix4-integrated-capture.log) · [116장 검사](../../../g1/target/uix/fix4-integrated-verified.log) · [확대·축소 모음](../../../g1/target/uix/fix4-zoom-gallery.png)

### 최종 원본과 견본에서 확인한 세부

| 확인 항목 | 최종 그림의 근거 |
|---|---|
| A3-N11·B49 대화와 검토 | 응답 중 정지 단추가 보이는 장면에서도 입력 안쪽은 One Dark `#282C33`, One Light `#FAFAFA`다. 인접 패널은 각각 `#2F343E`, `#EBEBEC`다. 기본 영문 대화의 요약 첫 잉크 x=1119와 입력 왼쪽 테 x=1117의 차이는 2px다. [입력과 요약 확대](../../../g1/target/uix/fix4-qa-Final-uc11-conversation-en-dark-zoom0-1100-659.png) |
| C25 단계 Rows와 J50 | 원문 22~26줄의 구문 색과 오른쪽 줄 위치를 각각 확인했다. 선택 테와 일반 행 구분선이 구별된다. 구분선은 두 언어 모두 One Dark `#363C46`, One Light `#DFDFE0`다. 원문 이동 단추 옆 위치는 `line 24`·`24줄`이다. [Rows 확대](../../../g1/target/uix/fix4-qa-Final-uc05-steps-en-dark-zoom0-495-292.png) · [한국어 상세](../../../g1/target/uix/shots/uc05-steps-ko-dark.png) |
| C31 다이어그램 사슬 | UI 14에서 영어 One Dark 경계는 y=165, 190, 215, 240, 265px로 25px 간격이다. 두 언어·테마에서 같은 간격을 확인했다. 작은 UI와 큰 내용 글을 따로 설정한 경우는 시험이 행 높이와 글의 하한을 확인한다. [사슬 확대](../../../g1/target/uix/fix4-qa-Final-uc05-diagram-en-dark-zoom0-270-123.png) |
| C2-N2·C18 CSV | 영어 One Dark +4에서 팩 상태는 `Product location (unverified)`의 닫는 괄호까지 보이고 경로가 먼저 줄어든다. 기본 영어 거부표에서 17·21·28줄의 TC#·Sequence 이유 전문이 선택을 옮기지 않아도 보인다. [확대 도구 줄](../../../g1/target/uix/fix4-qa-Final-uc04-csv-table-en-dark-zoom4-0-38.png) · [영어 거부표](../../../g1/target/uix/shots/uc04-csv-refused-en-dark.png) |

[최종 픽셀 측정](../../../g1/target/uix/fix4-qa-final.txt) · [언어와 테마별 측정](../../../g1/target/uix/fix4-qa-variants-final.txt) · [기본 그림과 견본 1](../../../g1/target/uix/fix4-compare-0.png) · [2](../../../g1/target/uix/fix4-compare-1.png) · [3](../../../g1/target/uix/fix4-compare-2.png) · [4](../../../g1/target/uix/fix4-compare-3.png)

### 조립 시험 아홉 건

J50에서는 중단점 추가·제거, 재생, 오래된 계획의 거부, 입력 답변과 실행 회차의 실제 줄 번호를 언어별 화면 표기와 대조한다. J53에서는 첫 프로필 실행 중의 `0 / 2`와 실행·대기 상태, 마지막의 `2 / 2`를 확인한다. 최종 화면에서도 실패한 ecu_b가 통과한 ecu_a보다 위에 있고 판정이 각 이름과 같은 행에 그려지는지 확인한다.

| 판정 | 최종 core에서 통과한 시험 |
|---|---|
| J50 | `fx_ask2::a_person_answers_each_line_in_the_app_and_the_record_holds_the_answers` |
| J50 | `fx_brk::the_list_and_the_gutter_show_and_change_the_same_breakpoints` |
| J50 | `fx_brk::debug::a_breakpoint_removed_in_the_list_is_gone_from_the_run` |
| J50 | `fx_brk::debug::a_breakpoint_removed_in_the_list_awaits_the_engines_answer` |
| J50 | `fx_live::the_halt_shows_what_the_test_holds_its_watch_and_the_runs_values` |
| J50 | `fx_replay::the_debug_keys_walk_a_plan_replay_of_the_test_file_by_the_replay_table` |
| J50 | `fx_replay::an_edit_makes_the_replay_stale_and_its_steps_are_refused_with_the_reason` |
| J50 | `fx_ui2b::a_running_round_shows_its_loop_total_from_the_plan_of_the_run_s_bytes` |
| J53 | `fx_start::two_profiles_are_two_runs_and_the_worst_stands_first` |

C18의 `all_three_long_csv_refusals_fit_in_the_default_english_studio`는 1400 DIP 영어 창에서 이유와 세부 셀의 실제 안쪽 너비를 앱의 내장 글꼴로 그린 문장 폭과 비교한다. 420 DIP로 좁히면 거부 표 머리의 안내가 다음 줄로 넘어간다. 뷰 시험은 이 폭에서 두 행이 그려지는지, 선택한 행 아래 전문을 읽고 Enter·두 번 클릭으로 원문에 갈 수 있는지 검사한다.

확대 CSV의 `the_zoomed_csv_toolbar_keeps_the_unverified_pack_status_in_view`는 영어 One Dark +4에서 1400·1600 DIP의 고정 상태 글과 경로 폭을 확인한다. 뷰 시험은 337·400·500 DIP 도구 줄을 그린다. 최종 core에 두 시험이 포함됐다.

### 설명서 사진 후보

한국어 One Dark의 최종 촬영 원본에서 아홉 후보를 만들었다. 도크 경계와 모든 픽셀을 원본 사각형과 대조했다. [후보 생성·픽셀 검증](../../../g1/target/uix/fix4-integrated-manual.log)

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

- 키트에서 진단 아이콘·상태 칩·메모와 아이콘 자리·표 구분선·시간축 빗금·내용 글꼴을 맡는다. 뷰는 모델이 낸 의미와 실제 원문, UTF-8 토큰 범위, 선언한 배선과 저장 기록을 전달한다. 키트는 행을 그릴 때 원문을 다시 해석하지 않는다.
- 다이어그램 사슬은 가상 목록의 행 그리기와 키보드 페이지 이동에 같은 행 높이를 사용한다. Steps의 구분선과 상호작용 상태는 같은 행에 그린다. 대화 입력은 준비 상태와 권한 응답 중 모두 견본의 편집기 바탕을 쓰며, 입력 차단은 흐린 글·테와 실제 편집 동작에 반영된다.
- 화면에서 상태를 읽는 위치가 달라진 J53은 모델 행과 그려진 셀을 함께 검사한다. 영어의 상태 문장·이유 글·줄 덧붙임과 한국어 줄 번호 순서를 UX 어휘, 기능 사양, 사용 설명서에 맞췄다. [UX 규칙](../../../g1/docs/spec/ux.md) · [기능 사양](../../../g1/docs/spec/functional-spec.md) · [사용 설명서](../../../g1/docs/manual/README.md) · [조립과 촬영](../../../g1/docs/interfaces/hbstudio.md)
- J54의 벤치 수동 읽기는 읽기 대상, 동사 송신은 매개변수와 효과 등급을 사용한다. 실제 동작을 구분하는 종류 선택을 유지했다. 화면의 송신 가능 여부는 같은 안전 관문의 판정을 따른다.

## gate 출력

보통 병렬 core에서 2,760개 시험 통과, 실패·무시·필터 제외 각 0개다. [전체 gate 로그](../../../g1/target/uix/fix4-integrated-core.log)

```text
[gate] PASS (core: inputs, toolchain, paths, format, links, layers, scans, dependencies, clippy, tests)
```

## 계약과 다른 점, 남은 것

- J47의 CSV 거부 사유는 주도 세션이 맡은 변환기 후속이다. UI에서는 변환기가 낸 사유와 원문을 유지한다.
- 장면은 격리한 예제·시뮬레이션·재생 기록을 사용했다. 다중 DUT의 완료 상태, 펼친 프로필, 툴팁과 가상 목록의 화면 밖 행은 조립·뷰 시험에서 검증했다. 실장비 동작과 소유자의 화면 수락은 이번 gate의 검증 대상 밖이다.

## 의존성과 lock 변경

fix-4 검토 기준 `46e83e37` 이후 새 의존성이나 Cargo.lock 변경은 없다. 화면에 쓰는 기존 글꼴·아이콘의 출처와 사용 조건은 키트에 있다. [출처와 라이선스](../../../g1/crates/hbs_ui/NOTICE.md)

## 리드에게 요청

최종 갤러리와 설명서 후보를 소유자 대조에 사용하고, J47의 CSV 변환기 후속을 이어받아 주십시오.

REPORT UIX 2b5598044cad873cd655dfe16ba5e1259a152e34 gate=PASS
