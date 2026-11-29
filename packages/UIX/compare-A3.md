# 다시 대조 A. 틀과 글자
- 본 그림: 24개 × 4, 확대·축소 8장
- 대상: `D:\hbstudio-wt\g1` 커밋 `46e83e37`의 장면 그림(`target\uix\shots`). 네 그림을 반 크기 2×2 묶음으로 모두 보고, 영어 One Dark는 대부분 원래 크기로, 필요한 곳은 잘라 키워 봤다. 견본 그림 22장. 파일과 worktree는 고치지 않았고 cargo, gate, 앱은 돌리지 않았다.
- 재는 법: 그림의 화소에서 같은 낱말의 잉크 폭(px)과 줄·선의 y 위치를 쟀다. 같은 낱말이 같은 폭이면 같은 단계다(본문 12.25, 보조 10.9의 폭 비는 약 0.89). 견본 좌표는 창 기준(그림 좌표에서 x−81, y−221)으로 옮겨 견줬다.

## 앞 표의 줄마다
| 줄 | 상태 | 지금 보이는 것(일부·그대로·나빠짐일 때) | 그림 |
|---|---|---|---|
| A9 | 고쳐짐 | (머리 왼쪽 여백 11px(견본 10), 제목과 부제 사이 8px(견본 8). `PROJECT`→`bench-demo`, `COMMAND`→`expect`, `프로젝트`→`bench-demo` 모두 떨어져 있음) | uc04-source 4장, uc03-*, uc09-bench |
| A11 | 고쳐짐 | ((i) 아이콘 10px(견본 9), 구역 위아래 선이 x 1~268 패널 폭 가득, 첫 구역 위 빈 띠 없음. 제목과 (i) 사이가 5px로 견본 9px보다 조금 좁은 것은 눈에 거의 띄지 않음) | uc04-source, uc03-project 4장 |
| A15 | 고쳐짐 | (한 줄. 빵부스러기 구분자 둘이 같은 모양, 앞뒤 8px. 앞 마디 흐림. 팩 (i)와 `.hbt` 단추 테두리 사이 6px. DUT 문서도 한 줄: `duts › ecu_a.dut.toml`, Open file·Undo·Redo·Save, 보기 고르기) | uc04-source, uc05-*, uc09-dut-form 4장 모두 |
| A39 | 일부 | 대부분 안쪽 7~9px로 들어왔다(결과 `Record · …` x 279, 모니터 `Manual`·이유 279, 검토 `Changes`·`Lines` 278~279, 팩 `Pack ID to permit` 618(상세 가장자리 607), 대화 `Usage · Unknown` 1118, Inspect 머리 `Reading` 557, 환영의 `No DUT profile selected` 280·`No halt inspection` 557). 남은 것 둘: (1) 다이어그램 머리 띠의 `Plan` 칩 테두리가 x 274로 패널 가장자리(271)에서 3px(견본 12px). (2) 환영의 Project 빈 상태 `No folder open`/`열린 폴더 없음`의 잉크가 x=1에 붙어 있음(견본의 구역 안쪽 여백 10px 꼴이 아님) | uc05-diagram 4장, uc01-welcome 4장 |
| A46 | 고쳐짐 | (그림 없음. 코드 `hbs_ui/src/button.rs`의 `StatusPresentation::Bar`가 바탕·테두리 없이 흐린 보조 글로 그리고 `hbstudio/src/items.rs`가 `status_bar()`를 쓴다) | 코드 |
| A47 | 고쳐짐 | (영어 `Ledger · ⓘ Last read: 0 channels` 한 줄, 한국어 `통전 기록부 · 마지막 조회 0채널` 한 줄. 잘림·접힘 없음) | uc09-bench 4장, 확대 4장 |
| A2-N1 | 고쳐짐 | (`New project…` 온전하고 오른쪽 칸에 `Unavailable (bench connected or run in progress)`. 한국어도 온전) | uc02-menu 4장 |
| A2-N2 | 고쳐짐 | (`tests › boot.hbt › Boot banner and current`. 두 구분자 같은 모양·같은 높이(y 69~74), 앞뒤 간격, 앞 마디 흐림, 마지막 마디 본문색. 마지막 마디가 앞 마디보다 1px 위에 그려지는 것은 2배로 키워야 보이는 정도) | 도구 줄이 있는 전 장면, 4장 모두 |
| A2-N3 | 고쳐짐 | (자리 글 `message…` 57px, 견본 `Message...` 56px. 본문 단계) | uc11-conversation, uc11-review 4장 |
| A2-N4 | 고쳐짐 | (`Make safe · Unavailable (disconnected)` 줄의 `Make` 25px, 단추의 `Make` 28px. 보조 단계의 흐린 한 줄) | uc09-bench 4장 |
| A2-N5 | 고쳐짐 | (`Export ⌄`, `Claude ⌄`. 앞 ≡ 없음, 글에 맞는 폭) | uc08-results, uc11-* 4장 |
| A2-N6 | 고쳐짐 | (Run의 Kind·State 값이 아이콘 + 맨 글, `Simulation` 58px로 키와 같은 본문 단계. 벤치 State·Ledger도 맨 글. 칩 안 접힘 없음) | uc04-*, uc06, uc09-bench, uc14 4장 |
| A2-N7 | 고쳐짐 | (Inspect·Breakpoints·Output이 바탕 없는 글 탭, 고른 탭 아래 강조색 밑줄. 밝은 테마에서도 보임) | Run and debug 장면 4장 |
| A2-N8 | 고쳐짐 | (상태 표시줄 왼쪽 아이콘 x 14·45·74(견본 14·44·74), 오른쪽 아이콘 간격 약 30, 구분선 없음. 탭 이름과 × 사이 9px(견본 11)) | 전 장면 |
| A2-N9 | 고쳐짐 | (팝업 윗변 y 29 = 제목 막대 아래 끝. 견본도 같은 자리(창 기준 y 29)) | uc02-menu, uc02-menu-view 4장 |
| A2-N10 | 고쳐짐 | (`테마` / `One Dark, One Light 또는 시스템 테마를 고릅니다.`, `단추 입체감` / `단추와 떠 있는 면의 입체감을 정합니다.` 원값 낱말 없음) | uc13-settings ko 2장 |
| A2-N11 | 고쳐짐 | (A15와 같음) | uc09-dut-form 4장 |
| A2-N12 | 고쳐짐 | (Inspect 행 28px(견본 27), 표 머리는 모니터와 같은 크기) | Inspect가 보이는 장면 |
| A2-N13 | 고쳐짐 | (`Clock · 840 ms · Virtual clock`, `시계 · 840 ms · 가상 시계` 한 줄. 키를 되풀이하지 않음) | uc04-source, uc07 등 4장 |
| A2-N14 | 고쳐짐 | (꺾쇠 + 폴더 아이콘 + `bench-demo`, 상자 없음) | uc03-folders 4장 |
| A2-N15 | 일부 | 카드 제목이 코드 글꼴에서 UI 글꼴로 바뀌었으나 굵지 않다: 카드의 `Start the target`이 83px 보통 굵기, 견본 카드 제목과 같은 화면 가운데 머리의 `Start the target`은 87px 굵게. 카드의 줄 위치는 `Line 8`처럼 대문자(N5) | uc05-steps 4장 |
| A2-정1 | 고쳐짐 | (DUT 폼의 Command가 `⚠ Unavailable (unsupported file type)`. 낱말 되풀이 없음. 한국어 `쓸 수 없음(이 파일 종류에는 없음)`) | uc09-dut-form 4장 |
| A2-정2 | 고쳐짐 | (꺼진 이유가 모든 입구에서 소문자 시작: 메뉴, 팔레트 `Unavailable (no connected bench)`, 실행 설정, 벤치, 모니터, 팩, DUT 폼) | uc02-menu, uc14, uc06, uc09-*, uc10, uc12 |
| A2-정3 | 고쳐짐 | (풀리지 않음이 있는 문서에서 상태 표시줄과 도구 줄이 함께 `⊗ 0 ⚠ 0 ? 1`(붉은 ?)을 보임) | uc04-problems 4장 |

## 새 차이
| 번호 | 장면 | 무엇 | 견본 | 앱 | 심각도(주요·경미) |
|---|---|---|---|---|---|
| N1 | Run and debug 아래 패널이 보이는 전 장면(uc01, uc02-*, uc03-*, uc04-source·csv-*, uc05-*, uc06, uc07, uc09-*, uc11-*, uc12, uc14), 4장 모두와 확대 8장 | Run 구역 아래 DUT profiles 행의 높이 | DUT profiles 행은 키·값 행(`ecu_a` / `Running`), 행 높이 약 32px | 행이 선과 선 사이 12px(예: uc04-csv-table y 733~745, uc01 같음)라 13px 높이의 글 `ecu_a.dut.toml`, `No DUT profile selected`가 위아래 선에 닿고 밑줄 글자(`_`)가 아래 선에 겹침. 글 시작 x 279로 위 구역의 키(283)와도 어긋남. 디버그 장면에서는 `ecu_a · Paused · Breakpoint`가 반쯤만 보임. D 영역과 겹침 | 주요 |
| N2 | uc04-problems 4장 모두 | 풀리지 않음 심각도의 아이콘이 자리마다 다름 | (J32, `ux.md` 531행) 심각도마다 다른 아이콘, 풀리지 않음을 오류 아이콘으로 그리지 않음 | 도구 줄·상태 표시줄·Problems는 붉은 `?`, 편집기 아래 진단 줄은 오류와 같은 `⊗`, Command 패널 머리는 노란 `⚠`. 진단 줄은 `⊗ Unresolved Unresolved. The registry …`(한국어 `풀리지 않음 풀리지 않음: …`)로 낱말도 되풀이. C·B 영역과 겹침 | 주요 |
| N3 | uc06-run-settings 4장 모두 | 실행 설정 Tests의 시험 제목 크기 | 파일 이름 옆의 흐린 시험 제목이 본문 단계(`Boot` 25px, `banner` 38px) | 보조 단계(`Boot` 22px, `banner` 33px). 같은 대화상자의 파일 이름(`tests/boot.hbt` 79px)은 본문. D 영역과 겹침 | 경미 |
| N4 | uc13-settings 4장 모두 | 설정 창 바닥 줄 왼쪽 상태의 글 크기 | `Bench state: no connection` 전체가 보조 단계의 흐린 글 | `Bench state:`는 보조(30·27px로 견본과 같음)인데 값 `ⓘ Disconnected`는 본문 단계·본문색(73px, 벤치 패널의 값과 같은 크기). 오른쪽 `Defaults: …`는 보조 | 경미 |
| N5 | uc05-steps, uc05-diagram 4장 모두, Inspect 아래 줄이 있는 장면 | 줄 위치 낱말의 대소문자 | 어디서나 `line 7`, `line 21` | Steps 카드·행(`Line 8`, `Line 22`), 다이어그램 사슬 행과 Selected 머리(`Line 7`, `Line 24`), Inspect 아래 관찰자 줄(`… boot.hbt · Line 25 …`)은 대문자, Command 머리·CSV `.hbt` 열·결과 나무·Outline은 소문자 `line`. 크기는 모두 보조로 같음. C·D 영역과 겹침 | 경미 |
| N6 | 멈춘 실행이 있는 장면(uc02-*, uc03-*, uc04-source, uc05-*, uc07, uc11-*, uc12) 4장 모두와 원문 확대 4장 | Run 구역 키·값 줄의 값 열 | (J36) 한 구역의 값은 한 열 | Kind·State·Clock 값은 x 337에서, `Running` 두 줄의 값은 x 407에서 시작해 같은 구역에 값 열이 둘. 그래서 `Test · Boot banner an…`, `step · Start the target …`가 일찍 잘림. D 영역과 겹침 | 경미 |
| N7 | 전 장면 | 메뉴 막대 항목과 문서 탭의 좌우 여백 | 메뉴 단추 안쪽 9px + 테 1px + 간격 2px(글 사이 약 24px), 탭 안쪽 왼쪽 12·오른쪽 10px(`Welcome` 탭 폭 72) | 메뉴 글 사이 약 20px라 항목마다 4px씩 좁아 `Help`가 견본보다 29px 왼쪽(x 309, 견본 창 기준 338). 탭 안쪽 8·8px(`Welcome` 탭 폭 67, `Pack manager` 94 대 99). 글 폭은 같음 | 경미 |
| N8 | uc09-setup 4장 모두 | 벤치 설정 대화상자의 폭 | 견본 대화상자는 정한 폭(실행 설정 680, 설정 820) | 내용에 따라 폭이 바뀜: 영어 386px(x 507~892), 한국어 335px(x 532~866) | 경미 |
| N9 | uc06-run-settings en 2장 | 대화상자 바닥 줄 상태 글의 첫 글자 | `No documents to save` | `no documents to save`(소문자 시작). 이유 글이 아니라 상태 문장이다 | 경미 |
| N10 | uc05-steps ko 2장 | 한국어에서만 가운데 머리가 깨짐 | 제목 줄, 그 아래 `[Edit structure] ↑ ↓` 한 줄 | 한국어는 `[구조 편집] ↑`가 제목 줄 끝에 붙고 `↓`만 혼자 다음 줄로 넘어감. 종류별 개수의 차례도 언어마다 다름(영어 `Action 2 · expect 2 · within 1`, 한국어 `expect 2 · within 1 · 동작 2`). C 영역과 겹침 | 경미 |
| N11 | uc11-conversation, uc11-review 4장 모두 | 대화 패널의 여백과 정렬 | 머리 아래 첨부 칩 줄과 간격 뒤에 `You`, 변경 요약 `1 change · open in Review`는 패널 왼쪽 여백에 맞춤, 입력 칸은 더 어두운 바탕 | `You`가 머리 아래선(y 57)에서 6px 아래(y 64)에 바로 붙음, 변경 요약이 가운데 정렬(x 1191~1318), 입력 칸 바탕이 패널과 같은 색. 크기는 견본과 같음. B 영역과 겹침 | 경미 |
| N12 | Inspect가 보이는 장면 4장 모두, 확대 장면 | Inspect 표 아래 두 줄 | (J36) 표 아래 보조 단계 흐린 한 줄씩 | `No held resources`와 `Armed observer · …` 두 줄이 줄 사이 없이 붙고, 아래 줄이 패널 바닥에서 잘림(원래 크기에서 아래 획, +4에서 절반). 스크롤로 보이는지는 그림으로 알 수 없음. D 영역과 겹침 | 경미 |

## 소유자의 세 지적
- **① 처음 켤 때 왼쪽의 벤치 단추.** 해결(내 영역 몫). 첫 장면 uc01-welcome은 왼쪽 Project(`No folder open`), 오른쪽 Command, 아래 Run and debug다. 벤치 패널 uc09-bench는 Bench 구역(Bench file, State, Ledger), `[Discover] [Connect] [Arm…]`, 넓은 `Make safe … Ctrl+Shift+F12`, 그 아래 보조 단계의 이유 한 줄, 장치 목록이다. 격자로 늘어놓은 단추는 없다. 남은 작은 것은 Project 빈 상태 글이 x=1에 붙은 것(A39)뿐이다.
- **② 같은 역할의 글이 화면마다 같은 크기인가.** 대체로 해결. 같은 낱말의 잉크 폭을 재 견줬다(앱 / 견본).
  - 본문 단계 행: `Simulation` 58 — Run Kind 값, Inspect Source 열, 결과 기록 행(Run history), 결과 나무 모두 58(견본 58). `tests/boot.hbt` 트리·실행 설정 79(견본 78). `ecu_a.dut.toml` 트리·Run 패널·문서 탭·빵부스러기 84(견본 83). `tests/diagnostic.hbt` 왼쪽 트리·Problems 나무 110. 환영 `bench-demo` 69(69), 시작 항목 낱말 폭 같음. 메뉴 `New test` 48(48). 팔레트 `Start simulation run` 24·27·57·17(같음). 대화 `Review.` 42(41). 벤치 장치 `psu1` 26(26).
  - 키: `Kind` 23(23), `State` 28(29), `Bench file` 33·16(33·16). 설정 이름 `Language` 51(51), 설명 낱말 폭 같음.
  - 구역 제목(굵은 본문): `Run` 21(21), `DUT profiles` 23·43(같음), `Details` 39 — CSV·결과·Steps 모두 39(39), `Bench` 34(34), `Arguments` 62(62), `Appearance` 68(68), `Selected` 49(49), 대화상자 제목 `Settings — hbstudio` 47·9·49(47·9·50).
  - 보조 단계: 패널 머리 `PROJECT` 51, `RESULTS` 50(49), `MONITOR` 53, `PROBLEMS` 61, `CONVERSATION` 91(90), `OUTLINE` 50 — 견본과 같음. 표 머리 `Reading` 41(40), `Origin` 30(29), 모니터 머리 같음. 줄 위치 `line 25` 17·12(같음). 메모 `commands/power.hbt` 109(108). 상태 표시줄 `Simulation` 51(51). 설정 바닥 `Defaults: …` 낱말 폭 같음.
  - 남은 예외: 실행 설정의 시험 제목이 보조 단계(N3), 설정 바닥 줄의 값이 본문 단계(N4), 슬롯 카드 제목이 굵지 않음(A2-N15). 한국어는 같은 코드 경로라 따로 재지 않고 눈으로 같은 단계임을 봤다.
- **③ Ctrl+= / Ctrl+- 확대·축소.** 들어갔고 내 영역의 틀과 글은 함께 비례한다. 원래(UI 14) → +4(UI 18) → −2(UI 12)로 잰 값:
  - 높이: 제목 막대 30 → 39 → 26, 도크 머리 27 → 35 → 23, 트리 구역 머리 24 → 31 → 20, 트리 행 22 → 28 → 18, 상태 표시줄 24 → 31 → 20.
  - 글: 메뉴 `File` 19 → 24 → 16, `PROJECT` 51 → 66 → 44, 탭 `Welcome` 51 → 66 → 44, 트리 `tests/pair_a.hbt` 88 → 113 → 76, 내용 글꼴 `expect` 43 → 55 → 38(15 → 19 → 13의 비).
  - 아이콘·여백: 상태 표시줄 아이콘 12 → 15 → 10, 아이콘 간격 31 → 39 → 26, 왼쪽 여백 14 → 18 → 12, 도크 머리 왼쪽 여백 11 → 14 → 9, 트리 파일 아이콘 12 → 14 → 10, 벤치 `Discover` 단추 63 → 81 → 54, 벤치 값 열 x 106 → 136 → 92, 도크 폭(왼쪽 270 → 347 → 232)과 아래 패널 높이(252 → 325 → 214)도 비례.
  - 비는 18/14 = 1.29, 12/14 = 0.86과 맞는다. 내 영역에서 고정 px로 남은 것은 찾지 못했다.
  - 확대 장면에서 본 잘림·넘침: DUT profiles 행이 모든 배율에서 눌려 있음(N1), Inspect 아래 줄이 바닥에서 잘림(N12, +4에서 더 많이), +4에서 Inspect 표가 가로 스크롤로 넘어가 Origin 열이 `Setpoint readb`에서 잘려 보임(보고서의 의도: 가로 스크롤 막대가 보인다), +4 빵부스러기가 `Boot banner and cu…`로 줄어듦(J34대로 이름이 먼저 줄고 진단 수와 팩 아이콘은 남음). 그 밖의 겹침, 글 넘침, 한국어에서만 깨지는 곳은 확대 8장에서 찾지 못했다.

## 정직성·어휘
- 앞 표의 세 줄은 고쳐졌다(위 A2-정1~3).
- N2(주요): 풀리지 않음이 편집기 진단 줄에서 오류와 같은 `⊗`로, Command 패널에서 `⚠`로 그려져 J32와 `ux.md` 531행(심각도별로 서로 다른 아이콘)에 어긋난다. 진단 줄은 `Unresolved Unresolved. …`로 상태 낱말을 되풀이한다(J34의 「이유 글은 상태 낱말을 되풀이하지 않는다」와 같은 꼴).
- 팩 상태 `Product location (unverified)`/`제품 자리(미검증)`, `Disconnected`, `Make safe`, `Running`, `Selected`, `Unavailable (…)`/`쓸 수 없음(…)`, `Virtual clock`/`가상 시계`, `Unknown`은 고정 어휘대로다. 0이나 통과로 채운 값은 내 영역에서 찾지 못했다.
- 참고(결함 아님): 한국어 대화의 허용 카드 단추 `Allow once`, `Deny`가 영어인 것은 에이전트가 보낸 선택지 이름이다(`hbstudio/examples/uix/conversation.jsonl`의 `options[].name`). 환영의 최근 폴더 칸에 장면 작업 폴더의 실제 경로(`D:\hbstudio-wt\g1\target\uix\workspace\bench-demo`)가 찍힌다. 사용자 이름은 없지만 설명서 사진으로 쓰면 그 경로가 실린다.

## 확인하지 못한 것
- 확대·축소한 상태의 메뉴, 팔레트, 설정 창, 대화상자와 범위 끝에서 꺼진 Zoom 항목의 모양: 확대 장면은 원문과 벤치뿐이다. 팔레트의 Zoom 명령도 그림에 없다(팔레트 장면은 `run`으로 거른 것).
- Edit, Run, Debug, Bench, Help 메뉴의 펼친 모양.
- 포인터를 올린 모양, 툴팁, 키보드 포커스 테, 메뉴의 키보드 활성 행, 비활성 창의 제목 막대.
- 상태 표시줄의 StatusLabel 항목(A46): 어느 장면에도 나오지 않아 코드로만 봤다.
- 실행 설정의 `Target` 행(A39의 한 항목): 대화상자 안쪽 스크롤 아래에 있어 그림에 없다.
- 아래 패널 바닥에서 잘린 줄(N1, N12)이 스크롤로 보이는지.
