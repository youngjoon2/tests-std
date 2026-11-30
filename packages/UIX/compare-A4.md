# 다시 대조 A4. 틀과 글자
- 본 그림: 24개 × 4, 확대·축소 20장
- 대상: `D:\hbstudio-wt\g1` 커밋 `2b559804`의 장면 그림(`target\uix\shots`, 116장). 24장면의 네 그림을 반 크기 2×2 묶음으로 모두 봤다. 영어 One Dark는 대부분 원래 크기로 봤고, 필요한 곳은 잘라 키웠다. 확대·축소 20장은 모두 원래 크기로 봤다. 견본 그림 22장과 견본 원본의 CSS도 봤다. 파일과 worktree는 고치지 않았다. cargo, gate, 앱은 돌리지 않았다.
- 재는 법: 앞 회차와 같다. 같은 낱말의 잉크 폭(px)과 줄·선의 위치를 화소에서 쟀다. 견본 좌표는 창 기준(그림 좌표에서 x−81, y−221)으로 옮겼다. 잘라 낸 그림은 `A4crops\` 아래에 있다.

## 앞 표의 줄마다
| 줄 | 상태 | 지금 보이는 것(일부·그대로·나빠짐일 때) | 그림 |
|---|---|---|---|
| A39 | 고쳐짐 | (다이어그램 머리 띠 `Plan` 칩 테두리 x 283. 패널 가장자리 271에서 12px로 견본(11px)과 같다. 환영의 빈 Project `No folder open`/`열린 폴더 없음` 잉크 x 9. 네 그림이 같다) | uc05-diagram 4장, uc01-welcome 4장 |
| A2-N15 | 고쳐짐 | (카드 제목 `Start the target`이 굵게 87px. 가운데 머리 87px, 견본 카드 87px와 같다. 줄 위치는 소문자 `line 21`/`21줄`, 흐린 보조 글) | uc05-steps 4장, +4 |
| A3-N1 | 고쳐짐 | (DUT profiles 행의 선이 y 732·764로 32px 간격이고, 글 743~753이 그 가운데에 있다. `ecu_a.dut.toml` 시작 x 282는 Kind 키와 같은 열이다. 멈춘 실행 장면에서는 Run 행 다섯 줄에 밀려 프로필 행이 바닥 아래에 있다. 그 열의 세로 스크롤 막대(x 530~535)가 두 테마에서 보인다. 눌린 행은 어느 배율에서도 없다) | 전 장면 4장, 확대·축소 |
| A3-N2 | 고쳐짐 | (도구 줄, 상태 표시줄, 편집기 진단 띠, Command 머리, Problems 층 줄이 모두 같은 붉은 `?` 원 아이콘을 쓴다. 띠는 `Unresolved. The registry or type does not declare this name. …` 한 번뿐이다. 이 글은 계획이 낸 원문(`hbs_plan` kind.rs)이고, 앞에 따로 찍은 심각도 낱말은 없다) | uc04-problems 4장 |
| A3-N3 | 그대로 | 실행 설정 Tests의 흐린 시험 제목이 여전히 보조 단계다: `Boot` 22px, `banner` 33px. 견본은 본문 단계로 25·38px이다. 같은 행의 파일 이름 `tests/boot.hbt`는 79px로 본문이다. 코드(`hbs_view_run/src/settings.rs` 1883~1889)가 제목에 `.secondary()`를 쓴다. 보고의 「본문 크기의 흐린 글」과 다르다. +4에서도 같은 비로 작다 | uc06-run-settings 4장, +4 |
| A3-N4 | 고쳐짐 | (설정 창 바닥 줄 `Bench state:` 30·27px, 값 `Disconnected` 66px로 둘 다 보조 단계의 흐린 글이다. 앞 회차에는 73px였다. 값 앞의 (i)는 상태 라벨의 아이콘이다(J9)) | uc13-settings 4장 |
| A3-N5 | 고쳐짐 | (어디서나 소문자 `line n`이다: Steps 카드·Rows, 다이어그램 사슬과 Selected, Command 머리, 실행 머리 칩 `Paused · Breakpoint · line 25`, Running 값 `· line 21`, CSV `line 4`, 결과 나무, 검토. 한국어는 `25줄`, `21줄`) | 줄 위치가 있는 전 장면 4장, 확대·축소 |
| A3-N6 | 고쳐짐 | (Running 두 줄의 값이 Kind·State·Clock과 같은 x 350에서 시작한다. 한국어도 같은 열) | 멈춘 실행 장면 4장 |
| A3-N7 | 고쳐짐 | (메뉴 글 사이 42·43·50·44·58·57px. 견본은 42·42·50·44·57·57px다. `Help` x 334로 견본 338에서 4px. 탭 글 시작은 Welcome 283, Review 359, Pack manager 422, boot.hbt 523이고, 견본 282·357·419·520에서 1~3px) | 전 장면 |
| A3-N8 | 고쳐짐 | (벤치 설정 대화상자가 두 언어 모두 x 약 404~996의 같은 폭이다) | uc09-setup 4장 |
| A3-N9 | 고쳐짐 | (`No documents to save` 대문자 시작. +4도 같다) | uc06-run-settings en 2장, +4 |
| A3-N10 | 고쳐짐 | (두 언어 모두 첫 줄은 제목, `▷ 2 □ 1 ○ 2`, [Plan]/[계획]이다. 둘째 줄은 [Edit structure]/[구조 편집] ↑ ↓이다. 개수는 아이콘 + 수로 차례가 같다) | uc05-steps 4장 |
| A3-N11 | 고쳐짐 | (`You`가 머리 아래선에서 15px 아래로 내려왔다(앞 회차 6px). 변경 요약 첫 잉크 x 1118은 입력 칸 테 1117과 맞는다. 입력 칸은 편집기 바탕이다. 견본의 첨부 칩 줄이 없는 것은 B 영역(J23)이다) | uc11-conversation, uc11-review 4장, +4 |
| A3-N12 | 고쳐짐 | (`No held resources` 줄이 어느 배율에서도 온전하다: 원래 크기 잉크 820~830에 패널 바닥 834, +4는 808~821에 827, −2는 827~833에 838. 바닥에서 반쯤 잘린 줄이 없다. 그 아래 줄은 화면 밖이다(「확인하지 못한 것」)) | Inspect가 보이는 장면 4장, 확대·축소 |

## 새 차이
| 번호 | 장면 | 무엇 | 견본 | 앱 | 심각도(주요·경미) |
|---|---|---|---|---|---|
| N1 | uc13-settings en dark +4 | 확대한 설정 창의 행 배치와 잘림 | 행마다 한 줄이다: 왼쪽에 이름과 설명, 오른쪽에 조작과 [Reset]. 내용이 넘치면 스크롤 막대로 보인다 | Button depth 행의 [Reset]만 설명 아래 왼쪽(x 317~376, y 380~410)으로 내려가, 그 행이 세 줄이 됐다. UI font size 행은 바닥 줄에 가려 설명 `…Spacing scales with this` 아래가 잘리고, Content font size 행은 보이지 않는다. 오른쪽(x 797~818)과 가운데 구분선(x 284~303) 어디에도 스크롤 막대가 없다 | 주요 |
| N2 | uc12-packs en dark +4 | 좁아진 팩 목록 행에서 아이콘이 납작해짐 | 상태 라벨의 아이콘과 낱말은 온전하다(J34). 아이콘은 UI 크기에 비례한다 | 원래 크기에서 팩 아이콘 12px, 상태 아이콘 14px이다. +4에서 고른 `std` 행은 팩 아이콘 6px, 상태 아이콘 6px로 점처럼 줄었다(`• s... … ◦ Product location (verified)`). `acme` 행의 팩 아이콘도 9px다. 기대값은 각각 약 15·18px이다. 상태 낱말은 온전하지만 상태 아이콘이 깨진다. C 영역과 겹친다 | 주요 |
| N3 | uc10-monitor en dark +4, uc04-csv-table en dark +4 | 확대하면 넓은 표가 패널 폭을 넘는데 가로 스크롤 막대가 없음 | 넘치면 스크롤된다. 같은 배율의 Inspect 표에는 가로 스크롤 막대(y 797)가 보인다 | 모니터: Age 값이 패널 끝에서 `820 m`로 글자 중간에서 잘린다. Strip 열은 보이지 않는다. 표 아래 y 712~765에 막대가 없다. CSV: `.hbt` 열이 화면 밖이고 Params 열은 머리 글 없는 빈 띠로 줄었다(원래 크기 머리 9개 중 7개만 보인다). 표 아래 y 332~368에도 막대가 없다. C·D 영역과 겹친다 | 주요 |
| N4 | uc04-csv-table 4장, 도구 줄이 있는 전 장면 | J55 팩 상태와 진단 수의 간격, 진단 수의 모양 | 팩 상태는 진단 수 무리와 「상태 표시줄의 항목 사이와 같은 폭」만큼 떨어진다(J55). 도구 줄의 진단 수는 상태 표시줄과 같은 모양이다(J14) | 도구 줄: 진단 수 무리 끝(x 665)에서 팩 아이콘(676)까지 10px다. 상태 표시줄의 항목 사이는 18~20px다(Ln/Col→DUT 20, DUT→Bench 19, Bench→Target 18). 진단 수 안쪽 간격도 다르다: 도구 줄의 `1`→`⚠`는 4px, 상태 표시줄의 `0`→`⚠`는 17px다. 아이콘과 수는 같다. C 영역과 겹친다 | 경미 |
| N5 | 멈춘 실행·모니터·기록이 있는 장면, 특히 One Light 2장 | 실행·디버그 머리 상태 칩의 테두리(J51) | 테두리는 상태색 그대로다(One Dark `#DEC184`, One Light `#A48819`). 안은 패널 바탕이다 | 안은 패널 바탕이다(맞음). 테두리는 상태색을 흐리게 섞은 색이다: One Dark `#5D4C2F`, One Light `#F4E7D1`. One Light의 패널 바탕은 `#EBEBEC`라 칩 테두리가 거의 보이지 않는다. `No active run` 칩도 One Light에서 `#CBCDF6`로 흐리다. D 영역과 겹친다 | 경미 |
| N6 | 멈춘 실행 장면 ko 2장, ko +4·−2 | 한국어 Running 값의 블록 낱말이 반만 옮겨짐 | (J50) 사슬과 같은 블록 낱말 `test · …`, `step · …` | 한국어는 `테스트 · Boot banner and current …`인데 아래 줄은 `step · Start the target · boot.hbt · 21줄`이다. 한 구역에서 `test`만 옮겨지고 `step`은 원문이다. 사슬은 둘 다 코드 낱말이다. D 영역과 겹친다 | 경미 |
| N7 | uc11-conversation, uc11-review 4장, +4 | 권한 요청 카드의 테두리가 사각형이 아님 | 여백 있는 한 사각형 카드 안에 제목, 대상, 단추 | 카드의 오른쪽 테가 `Tool call · boot-edit` 줄(y 약 287)에서 끝난다. 단추 줄은 더 좁은 테(x 1121~1261)로 따로 둘러져, 카드의 오른쪽 아래 귀퉁이가 비어 있다(ㄱ자 꼴). B 영역과 겹친다 | 경미 |
| N8 | uc04-csv-table en dark +4 | 빵부스러기 첫 마디가 점 하나로 줄어듦 | (J34) 이름과 경로가 먼저 줄고 줄인 것은 말줄임표로 보인다 | `. › … › 1`. 첫 마디 `tests`가 `.` 하나만 남아 경로 `.`처럼 읽힌다. 팩 이름은 `…`다. 상태 낱말 `Product location (unverified)`는 온전하다(C2-N2대로). C 영역과 겹친다 | 경미 |

## 소유자의 세 지적
- **① 처음 켤 때 왼쪽의 벤치 단추.** 해결(내 영역 몫). 첫 장면 uc01-welcome은 왼쪽 Project(`No folder open`, x 9 안쪽 여백), 오른쪽 Command, 아래 Run and debug다. 벤치 패널 uc09-bench의 구성은 다음과 같다. 격자로 늘어놓은 단추는 없다. 원래 크기, +4, −2에서 모두 같은 짜임이다.
  - Bench 구역(Bench file, State, Ledger)
  - `[Discover] [Connect] [Arm…]`
  - 넓은 `Make safe … Ctrl+Shift+F12`
  - 보조 단계의 이유 한 줄
  - `Devices in bench file (i)` 머리 아래 장치 목록(`psu1 → main (supply)` 꼴)
- **② 같은 역할의 글이 화면마다 같은 크기인가.** 하나만 남았다(A3-N3). 같은 낱말의 잉크 폭을 견줬다(앱 / 견본).
  - Run history: 기록 행 `Simulation` 58 / 58, `UTC` 33 / 33. 결과 나무 행 `Simulation run` 58·18 / 58·18. Run 구역 값 `Simulation run · ecu_a` 58·18·33 / 58·18. 모두 본문 단계로 같다. 「Run history만 큰 글」은 없다.
  - 트리·목록 행(본문): `tests/boot.hbt` 79 / 78, `tests/diagnostic.hbt` 왼쪽 트리·Problems 110, 팔레트 `Run: Start simulation run` 24·27·57·17 / 같음, 환영 `bench-demo` 69 / 69, 시작 항목 낱말 폭 같음.
  - 패널 머리(보조 대문자): `PROJECT` 51 / 51, `COMMAND` 59 / 59, `CONVERSATION` 91 / 90, `MONITOR` 53, `PROBLEMS` 61, `RESULTS` 50. 부제 `expect` 37 / 37.
  - 표 머리(보조): CSV `#` 8 / 7, `TC#` 23 / 22, `Sequence` 55 / 55, `Command` 57 / 57, `Params` 42 / 42, `WindowTime (ms)` 74·25 / 74·25, `Description` 64 / 63, `.hbt` 22 / 20. 모니터 `Role.read.field` 74.
  - 구역 제목(굵은 본문): `Details` CSV·결과 39 / 39, `Appearance` 68 / 68, 대화상자 제목 `Settings — hbstudio` 전체 112 / 112.
  - 키·보조 글: CSV `CSV row` 22·20 / 22·20, 팩 상세 키 40 / 40과 값 21·16·64 / 같음, 메모 `commands/power.hbt` 109 / 107, 상태 표시줄 `DUT · ecu_a.dut.toml` 100 / 100, `Target · Simulation` 92 / 91, 대화 변경 요약 6·34·2·24·8·35 / 6·34·2·24·8·34, 설정 설명 209 / 209.
  - 내용 글꼴: 편집기와 Command 제목 `expect` 43으로 같다. 견본과 다른 글꼴이라 폭을 직접 견주지 않는다. 내용 글꼴 15는 판정대로라 차이로 세지 않는다.
  - 남은 예외: 실행 설정의 흐린 시험 제목이 보조 단계다(A3-N3 그대로). 앞 회차 예외 A3-N4(설정 바닥 값)와 A2-N15(카드 제목)는 고쳐졌다.
- **③ Ctrl+= / Ctrl+- 확대·축소.** 틀과 글은 함께 비례한다. 그러나 +4의 새 장면 셋에서 잘림과 깨짐이 보인다(N1~N3).
  - 비례(원래 → +4, 비 1.29): 제목 막대 30 → 39, 상태 표시줄 25 → 32, 상태 표시줄 왼쪽 아이콘 간격 31 → 38, 메뉴 막대 `File` 19 → 24. 메뉴 팝업은 폭 345 → 445, 행 간격 22 → 29, 윗변이 제목 막대 아래 끝(y 38~39)이다. 팔레트는 폭 621 → 798, 행 25 → 32, 낱말 24·27·57 → 32·34·73. 설정 창은 왼쪽 범주 폭 219 → 283, `Appearance` 68 → 88, `Language` 51 → 67, 바닥 줄 30·27 → 38·34, 닫기 × 8 → 12다. 실행 설정 대화상자는 폭 약 680 → 864이고 안쪽 세로 스크롤 막대가 보인다. 원문·벤치 +4·−2는 앞 회차 측정과 같다(UI 12에서 0.86).
  - +4에서 잘 맞는 것: 메뉴(꺼진 이유 `Unavailable (bench connected or run in progress)`까지 팝업 안), 팔레트, 실행 설정(스크롤 막대, `No documents to save`), 결과(나무·기록 열 말줄임과 스크롤 막대), 대화, 디버그(Inspect 가로 스크롤 막대).
  - +4에서 깨지는 것: 설정 창의 [Reset] 줄바꿈과 바닥 잘림(N1), 팩 목록 아이콘이 납작해짐(N2), 모니터·CSV 표의 가로 넘침에 스크롤 막대 없음(N3), CSV 빵부스러기 `.`(N8).
  - 고정 px로 남은 틀은 찾지 못했다. N2는 고정 px가 아니라 줄어드는 행에서 아이콘이 함께 눌리는 것이다.

## 정직성·어휘
- J49: 홀로 선 상태 문장은 대문자 시작이다: `No documents to save`, `No active run`, `No halt inspection`, `No held resources`, `Not a command line`, `No folder open`. 이유 글은 소문자 시작이다: `Unavailable (no connected bench)`, `(bench connected or run in progress)`, `(disconnected)`, `(unsupported file type)`, `(inspect the selected folder first)`, `(no tags to select)`, `(cursor outside a test)`, `(no manual operation in a simulation session)`. 어긋난 곳은 찾지 못했다.
- J50: 줄 위치 덧붙임은 모두 소문자 `line n`이고, 한국어는 `n줄`이다. 상태 표시줄의 `Ln 25, Col 9`/`25줄, 9칸`은 편집기 위치 표기로 견본과 같은 꼴이다. 한국어 Running 값의 블록 낱말이 반만 옮겨진 것은 N6이다.
- J45: 풀리지 않음 아이콘이 다섯 자리에서 하나다. 진단 띠에 `Unresolved Unresolved.` 되풀이가 없다(A3-N2).
- J51: 상태 표시줄의 값(`DUT · …`, `Bench · …`, `Target · …`)과 Run의 Kind 값에 아이콘이 없다. 상태 값(`Paused · Breakpoint`, `Disconnected`, `No active run`)에만 아이콘이 있다. 칩 안은 패널 바탕이다. 테두리가 견본보다 흐린 것은 N5다.
- 고정 어휘: `Unknown`/`알 수 없음`, `Disconnected`/`연결 안 됨`, `Product location (unverified)`/`제품 자리(미검증)`, `Virtual clock`/`가상 시계`, `Selected`/`고름`, `Unavailable (…)`/`쓸 수 없음(…)`은 그대로다. 0이나 통과로 채운 값은 내 영역에서 찾지 못했다.
- 참고(결함 아님): 한국어 대화의 `Allow once`, `Deny`는 에이전트가 보낸 선택지 이름의 원문이다(보고의 정직성 판정 A3). 환영의 최근 폴더 칸에 촬영용 작업 폴더 경로가 보이는 것은 차이로 세지 않았다.

## 확인하지 못한 것
- Inspect 탭의 `No held resources` 아래 줄(`Armed observer …`): 원래 크기와 확대·축소에서 화면 밖에 있다. Inspect 열에 세로 스크롤 막대가 보이지 않는다(Run 열에는 x 530~535에 보인다). 그래서 스크롤로 끝까지 보이는지 그림으로 알 수 없다.
- 설정 창 +4(N1), 모니터·CSV +4(N3)의 내용이 스크롤로 닿는지: 막대가 그려지지 않았을 뿐인지 스크롤이 없는 것인지 그림으로 가를 수 없다.
- 다이어그램 +4의 Selected 상자: 범례 아래가 비어 있고 왼쪽 테(x 361)만 보인다. 상자가 스크롤 아래에 있는지 알 수 없다(C 영역).
- 확대 장면은 영어 One Dark뿐이다(원문·벤치 말고는). 한국어 +4의 메뉴·팔레트·설정, One Light +4, 축소 −2의 메뉴·팔레트·설정은 그림이 없다. 범위 끝에서 꺼진 Zoom 항목과 그 이유의 모양도 그림이 없다.
- Edit, Run, Debug, Bench, Help 메뉴의 펼친 모양. 포인터를 올린 모양, 툴팁, 키보드 포커스 테, 비활성 창의 제목 막대.
- 실행 설정 대화상자 아래쪽 Target and profiles 구역: 안쪽 스크롤 아래라 그림에 없다.
