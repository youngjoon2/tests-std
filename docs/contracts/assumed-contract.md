# hilbench 가정 목록

hbstudio가 기대는 hilbench의 동작과 데이터 형태를 한 행에 하나씩 적은 목록이다. 실제 hilbench를 쓸 수 있게 되는 날 이 목록과, hilbench 응답을 해석하는 코드 모듈 한 곳만 다시 확인하면 되도록 유지한다. 매니저가 관리한다.

## 0. 읽는 법

- hilbench 사실의 출처는 인계 문서 `docs\01`~`05`뿐이다. 이 PC에는 hilbench가 없어서 실제와 대조한 행이 아직 없다.
- **ID** `HC-nnn`: 한 번 준 번호는 바꾸지도 다시 쓰지도 않는다. 새 행은 다음 번호를 받아 주제에 맞는 절에 넣는다.
- **내용**: 큰따옴표 안은 인계 문서의 문장을 그대로 옮긴 것이다(파일 이름과 경로에만 코드 표기를 입혔다). `가정:` 뒤는 hbstudio가 참이라고 보고 만드는 것, `이유:` 뒤는 그 가정이 필요한 까닭, `미정:` 뒤는 가정조차 하지 않은 것이다.
- **출처**: `문서 NN §N`. 머리말은 첫 절 앞의 문장, 말미는 마지막 절 끝의 문장이다. `Q-nn`은 `questions-for-hilbench.md`의 질문 번호, `제안 P1~P11`은 `docs\contracts\proposals`의 제안서(`P1-…md`~`P11-…md`)다.
- **상태**(앞의 세 상태는 모두 "미검증"이다. `확인됨`으로 바꾸는 규칙은 16절에 있다):

| 상태 | 뜻 |
|---|---|
| 문서 명시 | 인계 문서에 적혀 있다. 실제 hilbench로 확인한 것은 아니다 |
| 가정 | hbstudio에 필요하지만 인계 문서에 없다 |
| 제안 | hbstudio가 hilbench에 낸 제안에만 있다. 지금의 hilbench에는 없다고 본다 |
| 확인됨 | 소유자 답변이나 형태 probe 보고로 실제와 대조했다. 근거를 출처 칸에 적는다 |

- **소비처**: 가칭 모듈 이름(`hbs_*`, `docs\architecture`)과 요구사항 ID(`DOC-1` 등, `docs\spec\requirements.md`). 모듈 이름과 개념어(슬롯, 행 ID 등)는 어휘이지 정해진 타입 이름이 아니다.
- 용어(전체는 `docs\spec\glossary.md`): **슬롯** = TC#와 Sequence가 같은 행의 묶음. **envelope** = `schema_version/ok/data 또는 error` 구조의 응답. **대역** = 개발 전용 hilbench 흉내 실행 파일(제품에 포함하지 않는다). **형태 probe** = 실제 hilbench의 조회 응답에서 키와 타입만 보고하는 실행 파일(마지막 단계에 제공. hilbench의 `config probe`와 다른 것이다).
- **대역 표시**: 대역이 capabilities에서 자신을 밝히는 표시(와 시나리오 이름)는 hbstudio가 정한 대역의 계약이다. hilbench의 사실이 아니므로 이 목록의 행이 아니다. 모양은 `docs\interfaces\hbs_hilbench.md`(접점 7)에 적는다(T022 결정 f). 대역 표시가 없다는 것은 실제 hilbench로 확인됐다는 뜻이 아니다. 실제 hilbench의 응답은 이 목록의 상태 규칙(16·17절)으로만 확인된다.
- 예시에만 나오는 이름과 값(명령 이름, Params 키, 경로, `NO_FRAME_TIMEOUT` 등)은 형태를 보이려는 것이다. 전체 목록으로 쓰지 않는다.
- 이 목록에 없는 hilbench 동작이나 형태가 코드·fixture·대역에 필요하면 먼저 여기에 행을 추가한다. 대역의 응답은 이 목록에서 손으로 옮긴다.

## 1. 경계·설치·조회 명령

| ID | 내용 | 출처 | 상태 | 소비처 | 틀렸을 때 영향 |
|---|---|---|---|---|---|
| HC-001 | "소스 없이 설치본 CLI/MCP/KB로 연동한다." | 문서 01 §1 | 문서 명시 | hbs_hilbench, hbs_rpc / P-2 | 연동 계층을 다시 설계해야 한다 |
| HC-002 | "Windows 기본 설치본: `%LOCALAPPDATA%\hilbench\bin\hilbench.exe`" | 문서 04 머리말 | 문서 명시 | 설정 "hilbench 실행 파일 경로"를 비웠을 때 찾는 위치 | 기본 위치에서 찾지 못해 "사용 불가"가 된다 |
| HC-003 | "선택 실행파일·CWD·버전을 고정하고 소스 내부 모듈 대신 공개 인터페이스를 쓴다." | 문서 04 머리말 | 문서 명시 | hbs_rpc, hbs_hilbench | 실행마다 대상이 달라져 결과를 버전에 연결하지 못한다 |
| HC-004 | 조회 명령(문서의 호출 예 그대로): `capabilities --json`, `catalog --json`, `kb status --json`, `kb search 'CAN 수신 확인' --kind command --top-k 5 --json`, `kb get 'cmd:ExpectCanRx' --json` | 문서 04 §1 | 문서 명시 | hbs_hilbench(조회), 형태 probe / CAT-1 | 조회 호출이 실패한다 |
| HC-005 | MCP 서버 시작 예: `mcp serve --workspace 'C:\tc'`. "MCP는 stdio 프로토콜이며 stdout에 일반 로그를 섞지 않는다." | 문서 04 §1 | 문서 명시 | hbs_rpc, hbs_hilbench | MCP 연결이 안 되거나 줄 단위 해석이 깨진다 |
| HC-006 | "capabilities로 schema/features를 확인하고 버전만으로 지원을 추측하지 않는다." | 문서 04 §1 | 문서 명시 | hbs_hilbench, hbs_catalog / CAT-6, DBG-2 | 기능을 켜고 끄는 근거가 없어진다 |
| HC-007 | "실행기·KB·catalog 버전을 맞추고 미지원 기능을 숨기지 않는다." 버전이 세 가지다 | 문서 01 §5 | 문서 명시 | hbs_catalog / CAT-6 | 버전 불일치를 알리지 못한다 |
| HC-008 | "전체 명령 목록은 복제하지 않고 대상 설치본에서 조회한다." | 문서 01 §7 말미 | 문서 명시 | hbs_catalog / CAT-1 | 명령 목록의 출처가 없어진다 |
| HC-009 | "명령 이름·alias·허용 키·수명·effect는 catalog를 조회한다." | 문서 01 §5 | 문서 명시 | hbs_catalog / CAT-1, CAT-2 | 자동완성과 Params 키 후보를 만들 수 없다 |
| HC-010 | "설명·필수 Params·형식·Action/Expect 조합은 KB 본문을 읽는다." | 문서 01 §5 | 문서 명시 | hbs_catalog, hbs_agent / CAT-3, CAT-4, AI-3 | 명령 설명과 Expect 후보의 근거가 없어진다 |
| HC-011 | "검색 snippet만으로 생성하지 않고 next_part/next_offset을 처리한다." | 문서 01 §5 | 문서 명시 | hbs_hilbench / CAT-3 | 본문 일부를 전부로 오인한다 |
| HC-012 | "KB source:line은 출처 식별자이며 로컬 소스 접근을 요구하지 않는다." | 문서 01 §5 | 문서 명시 | hbs_catalog, hbs_view_*(명령 설명) | 출처를 열 수 있는 파일 링크처럼 보여 준다 |
| HC-013 | KB id의 예: `cmd:ExpectCanRx`, `batch:keys` | 문서 04 §1, 문서 02 §4 | 문서 명시 | hbs_hilbench | 카드를 id로 열지 못한다 |

## 2. CSV 계약과 헤더

| ID | 내용 | 출처 | 상태 | 소비처 | 틀렸을 때 영향 |
|---|---|---|---|---|---|
| HC-014 | "기본 작성 형식은 CSV다. FUNC는 별도 문법/변환 fixture가 필요하다." | 문서 02 머리말 | 문서 명시 | hbs_doc / DOC-10 | FUNC 파일을 다뤄야 하게 된다 |
| HC-015 | 헤더 예시: `TC#,Sequence,Command,Params,WindowTime,Description` | 문서 02 §1 | 문서 명시 | hbs_doc / DOC-1, DOC-4 | 컬럼 역할을 잘못 읽는다 |
| HC-016 | 컬럼 표: TC# = "정수 TC 번호" | 문서 02 §1 | 문서 명시 | hbs_doc, hbs_plan / DOC-2 | TC 묶음과 실행 순서가 틀린다 |
| HC-017 | 컬럼 표: Sequence = "TC 내부 슬롯 번호". "같은 TC#/Sequence가 한 슬롯이다." | 문서 02 §1 | 문서 명시 | hbs_doc, hbs_plan / SLOT-1 | 슬롯 묶음이 전부 틀린다 |
| HC-018 | 컬럼 표: Command = "등록 명령/alias, 대소문자 무시" | 문서 02 §1 | 문서 명시 | hbs_doc, hbs_catalog / CAT-2 | 명령을 catalog에서 못 찾거나 잘못 찾는다 |
| HC-019 | 컬럼 표: Params = "key=value;key=value, 없으면 빈 셀" | 문서 02 §1 | 문서 명시 | hbs_doc / DOC-3 | Params 해석이 틀린다 |
| HC-020 | 컬럼 표: WindowTime = "ms, 빈 값은 0" | 문서 02 §1 | 문서 명시 | hbs_plan / SLOT-4, DIAG-2 | 시간 계산이 전부 틀린다 |
| HC-021 | 컬럼 표: Description = "선택 설명, 실행 의미 변경 없음" | 문서 02 §1 | 문서 명시 | hbs_doc, hbs_plan / SLOT-2 | 설명 편집을 무해하다고 잘못 안내한다 |
| HC-022 | "UTF-8/BOM을 읽고 빈 행과 앞 공백 제외 # 주석을 무시한다." | 문서 02 §1 | 문서 명시 | hbs_doc / DOC-1 | 주석·빈 행을 실행 행으로 센다 |
| HC-023 | "legacy Timeout 헤더와 WindowTime은 동시에 사용할 수 없다." | 문서 02 §1 | 문서 명시 | hbs_doc, hbs_plan(Studio 검사) / DOC-4 | Studio 검사가 틀린 오류를 낸다 |
| HC-024 | "WaitTime은 시간 컬럼이 아니라 Wait 명령 alias다." | 문서 02 §1 | 문서 명시 | hbs_doc, hbs_plan / DOC-4 | WaitTime을 컬럼으로 오인한다 |
| HC-025 | `"-" 셀의 빈 값 처리와 원문 표현을 구분한다.` 문서는 `-` 셀이 빈 값으로 처리된다는 것만 전제하고 어느 컬럼에서인지는 말하지 않는다(HC-148) | 문서 02 §1 | 문서 명시 | hbs_doc / DOC-4 | `-`를 값으로 읽는다 |
| HC-026 | "파일 하나에 여러 TC가 있으므로 파일과 TC를 구분한다." | 문서 01 §4 | 문서 명시 | hbs_doc, hbs_project / DOC-2 | 파일 하나를 TC 하나로 본 화면이 틀린다 |
| HC-027 | "TC/Sequence 번호는 실행 의미가 있으며 화면 ID와 분리한다." | 문서 01 §4 | 문서 명시 | hbs_doc / DOC-2 | 번호 변경이 실행을 바꾼다는 안내가 빠진다 |
| HC-028 | "같은 슬롯 반복 명령은 tc/seq/name만으로 행을 유일하게 식별하지 못한다." | 문서 02 §5, 문서 05 §6 | 문서 명시 | hbs_doc(외부 참조의 행 찾기) / RUN-3, LINT-3 | 유일하다면 대응이 쉬워질 뿐이다 |
| HC-029 | "요구사항 intent sidecar는 소비 도구와 schema를 별도 합의한다." 합의된 sidecar 형식은 아직 없다 | 문서 01 §4 | 문서 명시 | hbs_doc / DOC-9 | sidecar를 만들지 않는 근거가 바뀐다 |

## 3. Params

| ID | 내용 | 출처 | 상태 | 소비처 | 틀렸을 때 영향 |
|---|---|---|---|---|---|
| HC-030 | "CSV를 먼저 읽고 셀 내부 Params를 해석한다." | 문서 02 §2 | 문서 명시 | hbs_doc / DOC-3 | 인용이 섞인 Params를 잘못 쪼갠다 |
| HC-031 | 인용 예시: Params `command="echo a; echo b"` → CSV 셀 `"command=""echo a; echo b"""` → 값 `echo a; echo b` | 문서 02 §2 | 문서 명시 | hbs_doc / DOC-1, DOC-3 | 중첩 인용의 round-trip과 값 표시가 틀린다 |
| HC-032 | "인용된 값의 ;/=를 구분자로 쪼개지 않는다." | 문서 02 §2 | 문서 명시 | hbs_doc / DOC-3 | 값이 여러 쌍으로 쪼개진다 |
| HC-033 | "key=value는 첫 번째 =로 나누며 값에 추가 =가 있을 수 있다." | 문서 02 §2 | 문서 명시 | hbs_doc / DOC-3 | 키와 값의 경계가 틀린다 |
| HC-034 | "키 누락/= 없는 쌍은 오류다." | 문서 02 §2 | 문서 명시 | hbs_doc, hbs_plan(Studio 검사) / DOC-3 | Studio 검사와 hilbench 판정이 어긋난다 |
| HC-035 | "생략·빈 문자열·0·false를 다른 입력 상태로 보존한다." | 문서 02 §2 | 문서 명시 | hbs_doc / DOC-3 | 편집 뒤 의미가 달라진다 |
| HC-036 | "진법·bool·hex bytes·단위·범위는 명령별 KB 카드를 따른다." | 문서 02 §2 | 문서 명시 | hbs_catalog, hbs_view_*(명령 설명) / CAT-5 | Studio가 값을 임의로 해석한다 |
| HC-037 | "context 참조와 논리 network/path를 임의 수치로 변환하지 않는다." | 문서 02 §2 | 문서 명시 | hbs_doc, hbs_agent / AI-5 | 값이 바뀐 채 저장된다 |
| HC-038 | "폼용 타입·단위·조건부 입력 schema는 현재 catalog만으로 완성되지 않는다." "catalog는 schema/tool/commands를 담으며 완전한 Params 타입 schema가 아니다." | 문서 01 §5, 문서 04 §1 | 문서 명시 | hbs_catalog / CAT-5 | 있다면 타입 폼이 가능해진다(제안 P3) |
| HC-039 | "T32 scalar symbol에는 직접 변수명만 쓰고 계산은 context 명령으로 표현한다." | 문서 02 §3 | 문서 명시 | hbs_agent(생성 안내) / AI-3 | AI가 실행되지 않는 식을 제안한다 |

## 4. 실행 순서와 공유 관측 창

| ID | 내용 | 출처 | 상태 | 소비처 | 틀렸을 때 영향 |
|---|---|---|---|---|---|
| HC-040 | "TC# 오름차순 → 내부 Sequence 오름차순으로 실행한다." | 문서 03 §1 | 문서 명시 | hbs_plan, hbs_debug / DIAG-1, DBG-1 | 다이어그램과 계획 재생의 순서가 틀린다 |
| HC-041 | "같은 TC#/Sequence가 한 슬롯이며 Action은 파일 순서다." | 문서 03 §1 | 문서 명시 | hbs_plan / DIAG-1, SLOT-5 | 슬롯 안 순서가 틀린다 |
| HC-042 | "각 행 WindowTime을 더해 행 사이 대기로 쓰지 않는다." | 문서 03 §1 | 문서 명시 | hbs_plan / DIAG-2 | 시간을 합산해 보여 주게 된다 |
| HC-043 | 관측 구간 표: Action 있음 = "유효 Action 시간의 최댓값" | 문서 03 §1 | 문서 명시 | hbs_plan / SLOT-4, DIAG-2 | 슬롯 대표 시간이 틀린다 |
| HC-044 | 관측 구간 표: Expect-only = "가장 긴 Expect WindowTime" | 문서 03 §1 | 문서 명시 | hbs_plan / SLOT-4, DIAG-2 | 위와 같다 |
| HC-045 | 관측 구간 표: Action+Expect, cycle 0 = "최소 5ms". 적용 예: "첫 슬롯은 Action+Expect의 최소 관측 5ms 규칙을 적용한다." | 문서 03 §1, 문서 02 §3 | 문서 명시 | hbs_plan / SLOT-4, DIAG-2 | 위와 같다 |
| HC-046 | 관측 구간 표: Action-only, cycle 0 = "추가 공유 대기 없음, inline 동작은 수행" | 문서 03 §1 | 문서 명시 | hbs_plan / DIAG-2 | 0ms 슬롯의 표시가 틀린다 |
| HC-047 | "Action이 있으면 Expect WindowTime은 구간을 늘리지 않는다." "예: Action 100/300 + Expect 1000 → 공유 300ms, 합산 아님." | 문서 03 §1 | 문서 명시 | hbs_plan / SLOT-5 | Expect 시간 편집의 영향 안내가 틀린다 |
| HC-048 | "이 문서는 현재 KB 실행 모델을 요약하며 명령별 예외는 해당 카드를 따른다." | 문서 03 머리말 | 문서 명시 | hbs_plan, hbs_catalog | 예외 명령을 일반 규칙으로 계산한다 |
| HC-049 | "시간 모델은 대상 실행기 버전에 연결한다." "Wait 의미가 바뀐 버전 간 문서/fixture를 섞지 않는다." | 문서 03 §7 말미 | 문서 명시 | hbs_plan, 대역 | 다른 버전의 규칙으로 계산한다 |
| HC-050 | "기계 판독 가능한 시간/evidence 계획과 resolved 자원 조회도 추가 계약이다." "추가 시간 metadata API가 이미 있다고 가정하지 않는다." | 문서 01 §5, 문서 03 §7 말미 | 문서 명시 | hbs_plan / DIAG-6 | 있다면 Studio 계산을 대체할 수 있다(제안 P2) |

## 5. Wait와 조건 대기

| ID | 내용 | 출처 | 상태 | 소비처 | 틀렸을 때 영향 |
|---|---|---|---|---|---|
| HC-051 | "현재 Wait/WaitTime은 해당 행에서 직접 기다린 뒤 다음 Action을 실행한다." | 문서 03 §3 | 문서 명시 | hbs_plan / DIAG-2, SLOT-5 | 직접 대기의 위치가 틀린다 |
| HC-052 | "waitTime Params가 있으면 직접 대기값, 없으면 CSV WindowTime을 사용한다." | 문서 03 §3 | 문서 명시 | hbs_plan / DIAG-2 | 직접 대기값이 틀린다 |
| HC-053 | "CSV WindowTime은 직접 대기값과 별도로 공유 cycle을 정한다." 문서 02 §3은 "Wait는 해당 행에서 직접 대기하며 CSV WindowTime은 cycle과 별도다."라고 적는다. 두 문장의 관계는 Q-25 | 문서 03 §3, 문서 02 §3 | 문서 명시 | hbs_plan / DIAG-2 | Wait가 있는 슬롯의 관측 구간이 틀린다 |
| HC-054 | "예: waitTime=50, WindowTime=100 → 50ms 직접 대기 후 남은 창까지 진행한다." | 문서 03 §3 | 문서 명시 | hbs_plan / DIAG-2 | 위와 같다 |
| HC-055 | "waitTime=100, WindowTime=0도 실제로 100ms 직접 대기한다." 예: 문서 02 §3의 `1,2,Wait,waitTime=100,0,100ms 직접 대기` | 문서 03 §3, 문서 02 §3 | 문서 명시 | hbs_plan / DIAG-2 | 직접 대기를 0ms로 표시한다 |
| HC-056 | "명시한 waitTime이 빈 값/비수치/0 이하면 build 오류다." | 문서 03 §3 | 문서 명시 | hbs_plan(Studio 검사) / LINT-1 | Studio 검사가 틀린다 |
| HC-057 | "조건 대기는 최대 timeout과 실제 조건 충족 시점을 구분한다." | 문서 03 §3 | 문서 명시 | hbs_plan / DIAG-2 | timeout을 실제 소요 시간처럼 표시한다 |
| HC-058 | "WaitForCanSleep은 timeout 필수이며 자기 대기와 cycle 기여를 구분한다." | 문서 03 §3 | 문서 명시 | hbs_plan / DIAG-2 | 이 명령의 시간 표시가 틀린다 |
| HC-059 | "모든 Wait*가 같은 규칙이라고 이름만으로 추론하지 않는다." | 문서 03 §3 | 문서 명시 | hbs_plan | 이름이 Wait로 시작하는 명령에 같은 규칙을 적용한다 |

## 6. 증거와 판정 시점

| ID | 내용 | 출처 | 상태 | 소비처 | 틀렸을 때 영향 |
|---|---|---|---|---|---|
| HC-060 | "CAN/UDP 수신은 슬롯 시작부터 윈도우 끝까지 받은 프레임을 사용한다." | 문서 03 §4 | 문서 명시 | hbs_plan / DIAG-3 | 수신 증거 구간이 틀린다 |
| HC-061 | "이전 슬롯 프레임은 다음 슬롯의 수신 증거가 되지 않는다." "다른 슬롯으로 Expect를 옮기면 증거 범위가 달라진다." | 문서 03 §4, 문서 02 §1 | 문서 명시 | hbs_plan / SLOT-5 | Expect 이동의 영향 안내가 틀린다 |
| HC-062 | "inline 상태 검사는 끝 부근에 확보한 값을 근거로 한다." | 문서 03 §4 | 문서 명시 | hbs_plan / DIAG-3 | 상태 확보 지점이 틀린다 |
| HC-063 | "증거 확보와 최종 PASS/FAIL 계산은 다른 시점일 수 있다." | 문서 03 §4 | 문서 명시 | hbs_plan, hbs_debug / DIAG-3 | 증거 시점을 판정 시점으로 표시한다 |
| HC-064 | "저장 출력/덤프 검사는 단순 수신 구간으로 표현하지 않는다." | 문서 03 §4 | 문서 명시 | hbs_plan / DIAG-3 | 저장 결과 검사를 수신 구간으로 그린다 |
| HC-065 | "native T32 배열 읽기 등 예외는 명령 카드대로 표시한다." | 문서 03 §4 | 문서 명시 | hbs_plan, hbs_catalog / DIAG-3 | 예외 명령의 증거 표현이 틀린다 |
| HC-066 | "같은 channel/id의 ExpectCanRx 반복은 프레임 소비 순서에 영향을 준다." "Expect 이동/재정렬은 관측 범위·소비 관계 변경으로 안내한다." | 문서 03 §4 | 문서 명시 | hbs_plan / SLOT-5 | 재정렬을 무해하다고 안내한다 |
| HC-067 | "같은 채널 자기 송신 확인에는 tx_echo 조건도 확인한다." | 문서 02 §1 | 문서 명시 | hbs_agent(생성 안내), hbs_view_*(명령 설명) / CAT-4 | 자기 송신 확인 TC의 안내가 빠진다 |

## 7. 지속 동작·context·실제 시간

| ID | 내용 | 출처 | 상태 | 소비처 | 틀렸을 때 영향 |
|---|---|---|---|---|---|
| HC-068 | "catalog lifecycle의 role/family/context_param을 활용한다." | 문서 03 §5 | 문서 명시 | hbs_catalog, hbs_plan / DIAG-4 | 지속 자원 트랙을 만들 근거가 없다 |
| HC-069 | "모든 자원 key/의존성이 catalog에 정의된 것은 아니다." "미확정 start/stop 연결은 후보로 표시하고 추측해 확정하지 않는다." | 문서 03 §5 | 문서 명시 | hbs_plan / DIAG-4 | 후보를 확정된 연결처럼 그린다 |
| HC-070 | "주기 송신은 start/stop 사이 자원 띠로 표시한다." "context·지속 자원은 TC 경계를 넘어 유지될 수 있다." | 문서 03 §2 | 문서 명시 | hbs_plan / DIAG-4 | 자원 띠를 슬롯·TC 안에서 끊는다 |
| HC-071 | "context는 TC 경계에서 자동 초기화되지 않는다." | 문서 02 §3 | 문서 명시 | hbs_plan / DIAG-4 | context 흐름을 TC마다 끊어 보여 준다 |
| HC-072 | "동일 key 재시작/종료 시 활성 자원 경고는 lint 근거를 함께 보여준다." 어느 쪽의 lint인지는 Q-27 | 문서 03 §5 | 문서 명시 | hbs_plan(Studio 검사) / SLOT-5 | 경고의 출처를 잘못 표시한다 |
| HC-073 | "Action이 창보다 오래 걸리면 overrun될 수 있다." "다음 슬롯은 실제 완료 이후 기준을 사용하며 밀린 시간을 만회하지 않는다." | 문서 03 §5 | 문서 명시 | hbs_plan, hbs_debug / DIAG-6, 제안 P1 | 계획 시간을 실제 시각처럼 표시한다 |
| HC-074 | "실제 시간은 TIMING, 실제 버스 증거는 BLF/HW 결과로 확인한다." "계획 합계를 실제 전체 실행 시간이나 송신 프레임 수로 확정하지 않는다." | 문서 03 §5 | 문서 명시 | hbs_plan, hbs_hilbench / DIAG-6, RUN-3 | 계획값을 실측처럼 표시한다 |

## 8. JSON의 구분과 envelope

| ID | 내용 | 출처 | 상태 | 소비처 | 틀렸을 때 영향 |
|---|---|---|---|---|---|
| HC-075 | 구분 표: `catalog --json` = "stdout, schema/tool/commands" | 문서 04 §2 | 문서 명시 | hbs_hilbench, 대역, 형태 probe | catalog를 읽지 못한다 |
| HC-076 | 구분 표: `KB --json` = "stdout, schema_version/ok/data 또는 error" | 문서 04 §2 | 문서 명시 | hbs_hilbench, 대역, 형태 probe | KB 응답을 읽지 못한다 |
| HC-077 | 구분 표: MCP 도구 = "응답 envelope, schema_version/ok/data 또는 error" | 문서 04 §2 | 문서 명시 | hbs_hilbench, 대역 | MCP 도구 응답 전부를 읽지 못한다 |
| HC-078 | 구분 표: `bench --json <path>` = "최종 상태 파일, exit_code/status 등". "bench --json을 stdout JSON 옵션으로 해석하지 않는다." | 문서 04 §2 | 문서 명시 | hbs_hilbench / RUN-3 | 최종 상태를 엉뚱한 곳에서 찾는다 |
| HC-079 | 구분 표: `--progress-json <path>` = "진행 파일, phase/current_tc/current_sequence 등" | 문서 04 §2 | 문서 명시 | hbs_hilbench, hbs_debug / RUN-2 | 슬롯 위치를 표시하지 못한다 |
| HC-080 | "필수 schema 오류/빈 stdout을 정상 기본값으로 채우지 않는다." | 문서 04 §2 | 문서 명시 | hbs_hilbench / NFR-4 | 깨진 응답을 정상처럼 보여 준다 |
| HC-081 | 응답 예: `{"schema_version":1,"ok":true,"data":{"job_id":"<id>","status":"queued"}}`, `{"schema_version":1,"ok":false,"error":{"code":"busy","message":"<사유>"}}` | 문서 04 §5 | 문서 명시 | hbs_hilbench, 대역 | envelope 해석이 틀린다 |
| HC-082 | "ok는 요청 성공이지 TC PASS가 아니다." | 문서 04 §5 | 문서 명시 | hbs_hilbench, hbs_project / RUN-3 | 요청 성공을 PASS로 표시한다 |

## 9. MCP 도구와 실행 요청

| ID | 내용 | 출처 | 상태 | 소비처 | 틀렸을 때 영향 |
|---|---|---|---|---|---|
| HC-083 | 흐름 1: "hilbench_capabilities / hilbench_command_catalog 조회." | 문서 04 §3 | 문서 명시 | hbs_hilbench, 대역 / CAT-1 | 도구 호출이 실패한다 |
| HC-084 | 흐름 2: "hilbench_kb_search → hilbench_kb_get으로 본문 확인." | 문서 04 §3 | 문서 명시 | hbs_hilbench, hbs_agent(조회 전용 통로), 대역 / CAT-3 | 위와 같다 |
| HC-085 | 흐름 3: `hilbench_inspect_script`에 `{"path":"C:/tc/routing.csv"}` 전달 | 문서 04 §3 | 문서 명시 | hbs_hilbench, 대역 / LINT-2 | 검사 호출이 실패한다 |
| HC-086 | "inspect는 제한된 정적 검사이며 필수값·build·HW 준비를 보장하지 않는다." "Batch inspect는 모든 참조 script/include를 따라 검사하지 않는다." | 문서 04 §3 | 문서 명시 | hbs_project, hbs_view_*(검사) / LINT-2 | 검사 범위를 과장해 표시한다 |
| HC-087 | "inspect command_samples는 제한된 샘플이며 전체 편집 모델이 아니다." | 문서 02 §5 | 문서 명시 | hbs_hilbench | 샘플을 문서 구조의 근거로 쓴다 |
| HC-088 | "errors는 초기 실패 문자열 또는 위치 객체일 수 있고 잘림을 처리해야 한다." | 문서 02 §5 | 문서 명시 | hbs_hilbench, 대역 / LINT-2, LINT-3 | 오류를 놓치거나 위치 이동이 틀린다 |
| HC-089 | 흐름 4: "입력 확정 후 hilbench_start_run 또는 hilbench_start_batch." | 문서 04 §3 | 문서 명시 | hbs_hilbench, 대역 / RUN-1, RUN-5 | 실행을 시작하지 못한다 |
| HC-090 | 흐름 5: "job_id 보관 → hilbench_get_job 조회 → terminal 확인." | 문서 04 §3 | 문서 명시 | hbs_hilbench, 대역 / RUN-1 | 실행 상태를 추적하지 못한다 |
| HC-091 | 흐름 6: "hilbench_result_summary와 artifact/log 도구로 결과 확인." | 문서 04 §3 | 문서 명시 | hbs_hilbench, 대역 / RUN-3 | 결과를 읽지 못한다 |
| HC-092 | 실행 요청 예시의 키: `script`, `mode`(예 `"hardware"`), `bench_config`, `elf_path`, `report`(예 `"csv"`). "경로/이미지/준비는 실제 운영 입력이며 예시 자체가 실행 승인은 아니다." | 문서 04 §4 | 문서 명시 | hbs_hilbench, 대역 / RUN-5 | 실행 요청이 거부된다 |
| HC-093 | "Flash는 명시적 flash/bin_path 입력으로 구분하고 no_prereq와 함께 쓰지 않는다." | 문서 04 §4 | 문서 명시 | hbs_project / RUN-5, CFG-2 | 금지된 입력 조합을 허용한다 |
| HC-094 | "MCP mock은 물리 backend를 격리하며 지원 core/CAN 범위만 실행한다." "장비 명령의 mock 지원을 추측하지 않는다." | 문서 04 §4 | 문서 명시 | hbs_hilbench, hbs_project / RUN-5 | mock 실행이 장비를 움직인다 |
| HC-095 | "지원 도구와 인자는 대상 MCP 목록/KB 카드에서 확인한다." | 문서 04 §7 말미 | 문서 명시 | hbs_hilbench | 문서의 도구 이름을 전부로 본다 |

## 10. job 수명·진행·취소

| ID | 내용 | 출처 | 상태 | 소비처 | 틀렸을 때 영향 |
|---|---|---|---|---|---|
| HC-096 | "active: queued/running/cancelling, terminal: passed/failed/error/cancelled." | 문서 04 §5 | 문서 명시 | hbs_hilbench, hbs_debug, 대역 / RUN-1 | 완료 판단이 틀린다 |
| HC-097 | "연결이 끊겨도 worker는 계속될 수 있어 동일 workspace/state-dir로 조회한다." | 문서 04 §5 | 문서 명시 | hbs_hilbench, hbs_rpc / RUN-1 | 끊김을 실패나 취소로 표시한다 |
| HC-098 | "cancel_job은 취소 요청이며 강제 종료/부분 결과를 별도 처리한다." | 문서 04 §5 | 문서 명시 | hbs_hilbench / RUN-1 | 취소 요청을 취소 완료로 표시한다 |
| HC-099 | "응답 유실 후 무조건 start를 재전송해 중복 실행하지 않는다." | 문서 04 §5 | 문서 명시 | hbs_hilbench / RUN-1 | 같은 실행이 두 번 돈다 |
| HC-100 | "progress=100/reporting은 완료가 아니며 terminal·종료 코드·결과를 확인한다." | 문서 04 §5 | 문서 명시 | hbs_hilbench, hbs_project / RUN-2 | 끝나지 않은 실행을 완료로 표시한다 |
| HC-101 | "진행 JSON의 sequence는 기록 순번, current_sequence는 TC 슬롯 위치다." "진행 JSON은 슬롯 위치이며 모든 명령 시작/종료 이벤트가 아니다." | 문서 04 §5, 문서 03 §6 | 문서 명시 | hbs_hilbench, hbs_debug / RUN-2, DBG-3 | 현재 슬롯 표시가 틀린다 |

## 11. busy·오류·종료 코드·검사 단계

| ID | 내용 | 출처 | 상태 | 소비처 | 틀렸을 때 영향 |
|---|---|---|---|---|---|
| HC-102 | "CLI 직접 실행은 shell 문자열 대신 argv, HILBENCH_BUSY_POLICY=fail을 쓴다." | 문서 04 §6 | 문서 명시 | hbs_rpc, hbs_hilbench / NFR-6 | 한글·공백 경로가 깨지거나 busy 처리가 달라진다 |
| HC-103 | "MCP도 busy fail 정책을 사용하며 기존 실행을 자동 종료하지 않는다." | 문서 04 §6 | 문서 명시 | hbs_hilbench / RUN-1 | 새 요청이 기존 실행을 끊는다 |
| HC-104 | "busy(4)는 상태 파일이 없을 수 있어 exit code/stderr를 함께 확인한다." | 문서 04 §6 | 문서 명시 | hbs_hilbench, 대역 / RUN-1 | busy를 알 수 없는 오류로 표시한다 |
| HC-105 | "로그/아티팩트는 페이지와 next_offset/잘림을 처리한다." | 문서 04 §6 | 문서 명시 | hbs_hilbench, 대역 / RUN-3 | 잘린 로그를 전부로 표시한다 |
| HC-106 | "외부 result_dir는 allowed root를 따르고 job_id와 동시에 전달하지 않는다." | 문서 04 §6 | 문서 명시 | hbs_hilbench / RUN-3 | 결과 조회가 거부된다 |
| HC-107 | "invalid_request/not_found/unknown_job/access_denied 등의 원인을 표시한다." error code로는 `busy`도 나온다(HC-081) | 문서 04 §6 | 문서 명시 | hbs_hilbench, 대역 / RUN-1 | 원인을 구분해 보여 주지 못한다 |
| HC-108 | "연결 오류와 취소, 도구 오류와 TC 실패를 구분한다." | 문서 04 §6 | 문서 명시 | hbs_hilbench, hbs_project / RUN-1 | 서로 다른 실패를 하나로 표시한다 |
| HC-109 | "정적 검사≠build/HW 준비 완료≠mock 결과≠실장비 PASS." "정의 전 참조 등 build 검사는 정적 검사와 구분한다." | 문서 05 §4, 문서 02 §3 | 문서 명시 | hbs_project / RUN-4, LINT-1 | 검사 통과를 실행 가능으로 표시한다 |
| HC-110 | "CLI --mock은 CAN만 모사하고 다른 장비 backend는 실제다." "MCP mock의 물리 격리와 혼동하지 않는다." | 문서 05 §4 | 문서 명시 | hbs_hilbench / RUN-5 | CLI `--mock`을 안전한 모의 실행으로 보아 장비가 실제로 움직인다 |
| HC-111 | "일반 bench exit 0/1/2/4는 pass/fail/error/busy다." | 문서 05 §4 | 문서 명시 | hbs_hilbench, 대역 / RUN-3 | 종료 코드 해석이 틀린다 |
| HC-112 | "exit 0이어도 실제 TC 수와 SUMMARY 판정을 확인한다." | 문서 05 §4 | 문서 명시 | hbs_hilbench, hbs_project / RUN-3 | TC 0개 실행을 PASS로 표시한다 |
| HC-113 | "취소·not_run·빈 TC·누락 결과는 실행된 PASS가 아니다." | 문서 05 §4 | 문서 명시 | hbs_project / RUN-3 | 미실행을 PASS로 표시한다 |

## 12. 결과 파일

| ID | 내용 | 출처 | 상태 | 소비처 | 틀렸을 때 영향 |
|---|---|---|---|---|---|
| HC-114 | 읽는 순서 1: "job/status로 terminal·exit code·error 확인." | 문서 05 §5 | 문서 명시 | hbs_hilbench / RUN-3 | 결과를 읽는 출발점이 틀린다 |
| HC-115 | 읽는 순서 2: "`SUMMARY_<stem>.yaml`로 run.passed·실행 TC 수·준비 실패 확인." | 문서 05 §5 | 문서 명시 | hbs_hilbench / RUN-3 | 판정을 읽지 못한다 |
| HC-116 | 읽는 순서 3: "`RESULT_<stem>.csv`로 실패 TC/Sequence/명령·Details/ReasonCode 확인." | 문서 05 §5 | 문서 명시 | hbs_hilbench / RUN-3 | 실패 행을 찾지 못한다 |
| HC-117 | 읽는 순서 4: "`TIMING_<stem>.detail.csv`/`.table.csv`로 계획과 실측 비교." | 문서 05 §5 | 문서 명시 | hbs_hilbench / RUN-3, DIAG-6 | 실측 시간을 보여 주지 못한다 |
| HC-118 | 읽는 순서 5: "TRACE/snapshots/BLF로 증거 확인." | 문서 05 §5 | 문서 명시 | hbs_hilbench / RUN-3 | 증거로 이동하지 못한다 |
| HC-119 | 읽는 순서 6: "Batch는 BATCH_SUMMARY.md와 script별 verdict 확인." | 문서 05 §5 | 문서 명시 | hbs_hilbench / RUN-3, DOC-10 | Batch 결과를 보여 주지 못한다 |
| HC-120 | "SUMMARY의 test_cases와 command_results는 다른 집계 단위다." | 문서 05 §5 | 문서 명시 | hbs_hilbench, hbs_project / RUN-3 | TC 수와 명령 수를 섞어 표시한다 |
| HC-121 | "reporting_complete·warnings·잘림과 files.*.exists를 확인한다." | 문서 05 §5 | 문서 명시 | hbs_hilbench / RUN-3 | 보고 누락을 완전한 결과로 표시한다 |
| HC-122 | "같은 stem의 결과 폴더가 달라질 수 있어 실제 summary 경로를 쓴다." | 문서 05 §5 | 문서 명시 | hbs_hilbench / RUN-3 | 다른 실행의 결과를 연다 |
| HC-123 | "현재 편집본이 바뀌었으면 실행 스크립트 복사본을 기준으로 연결한다." | 문서 05 §5 | 문서 명시 | hbs_project / DOC-8, RUN-3 | 결과를 바뀐 편집본의 엉뚱한 행에 붙인다 |
| HC-124 | RESULT 헤더 예시: `TC#,Sequence,Command,Parameters,WindowTime,Description,Details,Result,ReasonCode`. "입력의 Params와 결과의 Parameters를 구분한다." | 문서 05 §6 | 문서 명시 | hbs_hilbench, 대역 / RUN-3 | 결과 컬럼을 잘못 읽는다 |
| HC-125 | 예시 행의 값: Details `Executed=No; Received=No`, Result `Fail`, ReasonCode `NO_FRAME_TIMEOUT`. "구조 설명용이며 실제 HW 결과가 아니다." | 문서 05 §6 | 문서 명시 | hbs_hilbench, 대역 | 예시 값을 전체 값 집합으로 쓴다 |
| HC-126 | "Expect Details의 Executed=No를 단순 미실행으로 해석하지 않는다." | 문서 05 §6 | 문서 명시 | hbs_project, hbs_view_*(결과) / RUN-3 | 미수신 실패를 미실행으로 표시한다 |
| HC-127 | "미수신/값 불일치/장비 접근 오류를 증거와 ReasonCode로 구분한다." | 문서 05 §6 | 문서 명시 | hbs_project / RUN-3 | 실패 원인을 구분하지 못한다 |
| HC-128 | "세부 설정/결과 schema는 대상 버전 KB 카드와 실제 응답으로 확인한다." | 문서 05 §7 말미 | 문서 명시 | hbs_hilbench | 인계 문서를 결과 schema의 전부로 본다 |

## 13. 설정·이미지·준비·Batch

| ID | 내용 | 출처 | 상태 | 소비처 | 틀렸을 때 영향 |
|---|---|---|---|---|---|
| HC-129 | "bench 정보는 장비 매핑, DUT 정보는 메시지·변수·기대 동작이다." "실제 serial/COM/주소/credential은 운영자가 별도 제공한다." | 문서 05 머리말 | 문서 명시 | fixture 전체, hbs_agent / NFR-7, AI-5 | private 값이 fixture나 AI 대화에 들어간다 |
| HC-130 | 설정 예시의 구조: `project_root`와 `can`·`relay`·`t32`·`dut` 각각의 `config` 포인터. "bench_default.yaml은 장비 포인터와 준비/로그 정책을 담는다." "이 예시는 완전한 벤치 설정이 아니다." | 문서 05 §1 | 문서 명시 | CFG-1(후순위) | 설정 구조 표시가 틀린다 |
| HC-131 | 장비 파일의 내용: "can.yaml: 논리 network/channel, Vector identity/물리 채널, CAN/FD 속도, tx_echo." 그 밖에 relay/psu, t32/ssh/serial, dut.yaml, eth/restbus(문서의 목록 그대로) | 문서 05 §1 | 문서 명시 | CFG-1 | 위와 같다 |
| HC-132 | "project_root는 상대 파일 간 조회 기준이며 ELF/BIN 추론 기준이 아니다." | 문서 05 §1 | 문서 명시 | hbs_project / CFG-2 | 이미지 경로를 추론해 채운다 |
| HC-133 | 설정 명령: `hilbench config setup --json`, `hilbench config probe --json`. "작성 화면을 열 때 setup/probe를 자동 실행하지 않는다." "--force 재생성, --live DUT 제어는 별도 사용자 동작이다." | 문서 05 §2 | 문서 명시 | hbs_hilbench / CFG-1 | 화면을 여는 것만으로 설정이나 DUT가 바뀐다 |
| HC-134 | "setup은 기존 파일 보존/누락 생성이 원칙이나 구형 PSU 9600/LF 전환 예외가 있다." "CONFIG CREATED/파일 생성은 HW PASS가 아니다." | 문서 05 §2 | 문서 명시 | CFG-1, RUN-4 | 설정 생성을 장비 확인으로 표시한다 |
| HC-135 | "run/batch는 base → local → 환경 override → --bench-config 순으로 병합한다." "mapping은 재귀 병합, scalar/list는 교체한다." "상대 포인터는 base 폴더, 장비 파일 내부 상대 경로는 그 파일 기준이다." | 문서 05 §2 | 문서 명시 | CFG-1 | overlay 주의 안내가 틀린다 |
| HC-136 | "probe는 지정 bench 파일을 그대로 읽어 run의 overlay 동작과 다르다." "probe의 실제 검사 범위·SKIP·strict 정책을 확인한다." | 문서 05 §2 | 문서 명시 | CFG-1 | probe 결과를 실행 설정의 확인으로 표시한다 |
| HC-137 | "resolved 자원 조회가 없으면 최종 설정을 확인한 것처럼 표시하지 않는다." | 문서 05 §2 | 문서 명시 | CFG-1 | 병합 결과를 확인된 것처럼 보여 준다 |
| HC-138 | "Attach는 elf=/--elf-path 또는 ELF 캐시를 쓰며 모두 없으면 실패한다." | 문서 05 §3 | 문서 명시 | hbs_project / CFG-2, RUN-5 | 실행 입력 안내가 틀린다 |
| HC-139 | "비-stub Flash 준비는 명시적 bin=/--bin-path가 필요하고 BIN 캐시로 대체하지 않는다." "t32/bench YAML에 이미지 경로를 고정하지 않는다." | 문서 05 §3 | 문서 명시 | hbs_project / CFG-2, RUN-5 | 위와 같다 |
| HC-140 | "prereq는 전원/T32, prereq_tp는 Tester Present 추가다." "TC의 요구에 맞춰 선택하고 기본적으로 모든 TC에 Tester Present를 켜지 않는다." | 문서 05 §3 | 문서 명시 | hbs_project / RUN-5 | 준비 옵션의 뜻을 잘못 안내한다 |
| HC-141 | "no_prereq와 batch_prerequisite 및 본문 Attach/Flash는 별개다." "no_prereq는 batch_prerequisite를 끄지 않는다." "준비 실패와 TC 실행 실패를 구분한다." | 문서 05 §3, 문서 02 §4 | 문서 명시 | hbs_project / RUN-3, RUN-5 | 준비 실패를 TC 실패로 표시한다 |
| HC-142 | Batch 예시의 키: `scripts_base_dir`, `default_report`, `scripts[].path`, `bench_id`, `no_prereq`. "이 예시는 자동 준비를 끄는 구조이며 실제 준비 정책을 확정한 값은 아니다." | 문서 02 §4 | 문서 명시 | hbs_doc / DOC-10 | Batch 파일 표시가 틀린다 |
| HC-143 | "상대 scripts_base_dir는 batch 폴더 기준, 없으면 script 상대 경로는 CWD 기준이다." | 문서 02 §4 | 문서 명시 | hbs_project / DOC-10 | Batch가 가리키는 script를 잘못 찾는다 |
| HC-144 | "include/override/준비/옵션 전체 우선순위는 KB batch:keys를 확인한다." | 문서 02 §4 | 문서 명시 | hbs_catalog / DOC-10 | Batch 키의 뜻을 Studio가 지어낸다 |
| HC-145 | "Pipeline은 op YAML로 BenchScript Command/Params 문법과 다르다." | 문서 02 §4 | 문서 명시 | hbs_doc / DOC-10 | Pipeline 파일을 TC로 열려고 한다 |

## 14. 인계 문서가 주지 않는 것 — 가정

아래는 hbstudio가 동작하려면 필요하지만 인계 문서에 없는 것이다. 문서의 예시나 문장에서 읽어 낸 것도 규칙으로 적혀 있지 않으면 여기에 둔다.

### 14.1 파일 문법과 시간 의미

| ID | 내용 | 출처 | 상태 | 소비처 | 틀렸을 때 영향 |
|---|---|---|---|---|---|
| HC-146 | 가정: 필드 구분자는 쉼표, 인용은 큰따옴표, 인용 안의 큰따옴표는 `""`로 쓴다. 이유: 셀 경계를 정해야 컬럼과 Params를 읽는다. 미정: 인용 안의 줄바꿈(여러 줄 셀), 열린 인용 안에서 줄 머리에 오는 `#`(주석인지 셀 내용인지), CRLF/LF 혼합. 줄 머리가 아닌 곳의 `#`는 인용 안에 있든 밖에 있든 주석 표시가 아니다: 문서의 헤더 `TC#`가 줄 중간에 `#`를 갖고(문서 02 §1), 주석은 앞 공백을 뺀 줄 머리의 `#`다(HC-022). 인코딩은 HC-186 (2026-11-16에 `#`의 범위를 좁혀 적음. T005 리뷰에서 인용된 헤더 `"TC#"`가 미정으로 처리되는 것이 드러남) | 문서에 없음(예시만: 문서 02 §1·§2). Q-18 | 가정 | hbs_doc / DOC-1 | 셀 경계가 달라져 구조 해석이 틀린다. 원문 보존은 영향이 없다 |
| HC-147 | 가정: 컬럼은 헤더 이름으로 식별하고 이름은 문서 표기와 같다. 이유: 컬럼 역할을 정해야 한다. 미정: 대소문자, 순서, 필수 컬럼, 모르는 추가 컬럼, `Timeout` 컬럼의 시간 의미, 다른 legacy 이름 | 문서에 없음(관련: 문서 02 §1). Q-19 | 가정 | hbs_doc / DOC-4 | 정상 파일을 헤더 오류로 표시하거나 컬럼을 잘못 읽는다 |
| HC-148 | 가정: 셀 전체가 `-`일 때만 해당하며 Params·WindowTime·Description 컬럼에서 빈 값과 같다. 이유: 값과 원문 표현을 구분해 보여 주려면 범위를 알아야 한다. 미정: TC#·Sequence·Command 컬럼의 `-` | 문서에 없음(관련: 문서 02 §1). Q-20 | 가정 | hbs_doc / DOC-4 | `-`를 값이나 빈 값으로 잘못 표시한다 |
| HC-149 | 가정: TC#와 Sequence는 10진 정수로 비교한다. 파일에서 떨어져 있어도 TC#/Sequence가 같으면 한 슬롯이다. 이유: 슬롯 묶기와 실행 순서 정렬. 미정: 0·음수·앞자리 0·빈 셀 | 문서에 없음(관련: 문서 02 §1, 문서 03 §1). Q-21 | 가정 | hbs_doc, hbs_plan / DOC-2, DIAG-1 | 슬롯 묶음이나 실행 순서가 틀린다 |
| HC-150 | 가정: Params의 쌍 구분은 `;`, 값 인용은 큰따옴표이고 바깥 따옴표는 값에 들지 않는다. 이유: 키와 값을 폼에 나눠 보여 준다. 미정: 인용 안의 큰따옴표 표기, 작은따옴표, 키·값 주변 공백, 끝의 `;`와 빈 쌍, 키 대소문자, 같은 키 반복 | 문서에 없음(예시만: 문서 02 §2). Q-22 | 가정 | hbs_doc / DOC-3 | 값 표시가 틀린다. 미정 부분은 판정하지 않고 원문을 보존한다 |
| HC-151 | 가정: "유효 Action 시간"은 슬롯 안 Action 행 각각의 CSV WindowTime(빈 값은 0)이다. 이유: 슬롯 대표 시간과 그것을 정하는 행을 보여 준다. 미정: "유효"가 빼거나 바꾸는 경우 | 문서에 없음(예시만: 문서 03 §1 "Action 100/300"). Q-23 | 가정 | hbs_plan / SLOT-4, DIAG-2 | 대표 시간과 결정 행이 틀린다 |
| HC-152 | 가정: "cycle 0"은 HC-151의 최댓값이 0인 슬롯이다. Action과 Expect가 모두 있으면 Expect의 WindowTime과 관계없이 관측 구간을 5ms로 계산한다. 이유: 5ms 규칙의 적용 조건. 미정: "최소"의 뜻(5ms보다 길어지는 경우) | 문서에 없음(관련: 문서 03 §1). Q-24 | 가정 | hbs_plan / DIAG-2 | 0ms 슬롯의 관측 구간이 틀린다 |
| HC-153 | 가정: Wait 행은 슬롯의 Action 순서 안에 놓이고, Wait 행의 WindowTime도 다른 Action처럼 공유 cycle에 든다. 이유: 직접 대기와 공유 창을 따로 그린다. 미정: waitTime이 없을 때 WindowTime이 직접 대기와 cycle에 모두 쓰이는지, "남은 창까지 진행"의 기준 시점, 슬롯에 다른 Action이 있을 때의 합성 | 문서에 없음(관련: 문서 03 §3, HC-053). Q-25 | 가정 | hbs_plan / DIAG-2, SLOT-5 | Wait가 있는 슬롯의 타임라인이 틀린다 |
| HC-154 | 가정: 명령마다 Action / Expect / Wait 계열 구분을 catalog 또는 KB에서 기계적으로 읽을 수 있다. 이유: 관측 구간 규칙(HC-043~047)이 이 구분에 달려 있다. 미정: 어느 필드인지. 문서는 lifecycle의 role을 지속 동작 맥락에서만 말한다. KB 본문에서 읽는다면 그 표기법(14.4절의 "KB 본문의 내부 구조"와 같은 미정). | 문서에 없음(관련: 문서 01 §5, 문서 03 §5). Q-03 | 가정 | hbs_catalog, hbs_plan, hbs_debug, 대역 / SLOT-1, DIAG-2, DBG-1 | 모든 행의 분류가 "미확정"이 되어 슬롯 대표 시간·다이어그램·계획 재생이 미확정으로 표시된다. 이름으로 추론하지 않는다 |
| HC-186 | 가정: TC 파일은 UTF-8로만 연다. 맨 앞의 BOM은 있는 그대로 보존한다. UTF-8이 아닌 파일은 변환하지 않고 열기를 거절한다. 이유: 원문을 바이트 단위로 보존하려면(I1) 인코딩을 추측해 바꿀 수 없다. 미정: hilbench가 받는 다른 인코딩(CP949 등)과 그 판별 방법 | 문서에 없음(관련: 문서 02 §1 "UTF-8/BOM을 읽고"). Q-18. T005 보고서의 제안 | 가정 | hbs_doc, hbs_project / DOC-1 | hilbench가 받는 파일을 hbstudio가 열지 못한다. 조용히 변환해 바이트를 바꾸는 일은 없다 |
| HC-187 | 가정: WindowTime 셀은 ASCII 숫자(0~9)만으로 되어 있을 때만 10진 정수(ms)로 읽는다. 앞자리 0이 있어도 10진으로 읽는다. 그 밖의 표기는 값으로 읽지 않고 미확정으로 둔다. 빈 셀을 0으로 치는 것(HC-020)은 실행 모델의 일이다. 이유: 슬롯 시간 계산과 폼 표시에 숫자가 필요하다. 미정: 부호, 소수, 둘레의 공백, 단위 접미사, 허용 범위 | 문서에 없음(관련: 문서 02 §1 "ms, 빈 값은 0"). Q-41. T005 보고서의 제안 | 가정 | hbs_doc, hbs_plan / SLOT-4, DIAG-2 | hilbench가 받는 표기를 미확정으로 표시하거나, 숫자로 읽은 값이 실제와 다르다. 원문은 바뀌지 않는다 |
| HC-188 | 가정: 명령 이름과 alias의 대소문자 무시는 ASCII 글자(A~Z, a~z)에만 적용한다. 그 밖의 글자는 글자 그대로 견주고 Unicode 정규화도 하지 않는다. 이유: 문서는 "대소문자 무시"만 말하고 ASCII 밖의 글자를 어떻게 견주는지 정하지 않았다. 견주는 범위를 정해야 조회와 충돌 판정이 결정적이다. 미정: hilbench가 ASCII 밖의 글자를 어떻게 견주는지(대소문자, 정규화) | 문서에 없음(관련: 문서 02 §1 "대소문자 무시"). Q-42. T008 지시서의 매니저 결정과 T008 보고서의 제안 | 가정 | hbs_catalog, hbs_doc(외부 참조의 행 찾기. T012 지시서의 매니저 결정) / CAT-1, CAT-2, LINT-3, RUN-3 | ASCII 밖의 글자가 든 이름이나 alias에서 조회 결과(없음, 유일, 모호)와 검색 범위가 hilbench와 달라진다. ASCII만 쓴 이름은 영향이 없다 |
| HC-189 | 가정: Wait의 `waitTime` 값은 ASCII 숫자(0~9)만으로 되어 있을 때만 10진 정수(ms)로 읽는다(HC-187과 같은 표기 규칙). 그 밖의 표기는 값으로 읽지 않고 미확정으로 둔다. 이유: 직접 대기 계산에 숫자가 필요하다. 문서는 "빈 값/비수치/0 이하면 build 오류"라고만 한다. 미정: 부호, 소수, 둘레의 공백, 단위 접미사, 허용 범위, 무엇이 "비수치"인지 | 문서에 없음(관련: 문서 03 §3 "waitTime Params가 있으면 직접 대기값", "빈 값/비수치/0 이하면 build 오류다"). Q-43. T013 지시서의 매니저 결정 | 가정 | hbs_plan / SLOT-4, DIAG-2 | hilbench가 받는 표기를 미확정으로 표시하거나, 숫자로 읽은 값이 실제와 다르다 |
| HC-191 | 가정: 명령 이름의 비교는 CSV 해석(HC-146) 뒤의 셀 값 전체로 한다. 둘레에 공백이 있는 값은 hilbench가 그 공백을 어떻게 다루는지 모르므로, Studio는 그 값을 이름으로 견주지 않고 "읽지 못함"으로 둔다. 공백의 정의는 번호의 둘레 공백(HC-149)과 같다. 참조로 온 이름도 같다. 이유: 외부 참조의 행 찾기는 이름이 같은지로 "정확"과 "모호"를 가른다. 공백이 붙은 셀을 다른 이름으로 단정하면 실제로는 모호한 참조를 "정확"으로 보이게 된다(T012 리뷰 F1). 미정: hilbench가 명령 셀 값의 앞뒤 공백을 지우는지, 지운다면 무엇을 공백으로 보는지(ASCII 공백과 탭만인지, Unicode 공백까지인지), 이름 안쪽 공백의 취급, alias와 명령 지식 쪽 이름의 공백 | 문서에 없음(관련: 문서 02 §1 L18, §5 L84). Q-44. T018 지시서의 매니저 결정과 T012 리뷰 F1 | 가정 | hbs_doc(외부 참조의 행 찾기) / LINT-3, RUN-3 | Studio는 어느 쪽으로도 단정하지 않으므로 잘못된 "정확"은 생기지 않는다. hilbench가 공백을 지운다면, 공백이 붙은 행이 있는 슬롯의 명령 찾기가 늘 불완전한 결과로 남는다. 지우지 않는다면 그런 행은 hilbench 쪽에서 오류일 수 있고, 그것은 hilbench 검사의 결과로 보인다 |
| HC-205 | 가정: 수신 증거의 "윈도우"(문서 03 §4 L55 "슬롯 시작부터 윈도우 끝까지")는 그 슬롯의 계획 공유 관측 창(HC-043~HC-047)이다. 계획의 수신 구간은 슬롯 시작부터 그 창의 끝까지이고, 창이 미확정이면 구간도 미확정이다. 이유: 수신을 구간으로 그리려면(문서 03 §2 L36) "윈도우 끝"이 필요하다. 문서는 §1의 공유 관측 창과 §4의 "윈도우"를 규칙으로 잇지 않고, §2의 그림만 수신 관측을 "공유 관측 300ms"의 0ms~300ms로 그린다. 미정: Expect 행 자신의 WindowTime이 수신 구간을 정하는 경우가 있는지(§1 L19 "Expect WindowTime은 구간을 늘리지 않는다"는 공유 관측 구간에 대한 문장이다), 5ms 규칙(HC-045)과 cycle 0인 슬롯에서의 끝, Action이 창보다 오래 걸릴 때(§5 L70) 수신이 언제 끝나는지 | 문서에 없음(예시만: 문서 03 §2 L27~L31. 관련: 문서 03 §1 L12~L20, §4 L55~L56). Q-52. T017 지시서의 매니저 결정 | 가정 | hbs_plan / DIAG-3 | 계획의 수신 구간 끝이 실행기와 다르다. 계획값이라 실제 프레임과 판정은 바뀌지 않지만, Expect를 옮길 때의 증거 범위 안내(HC-061)가 틀릴 수 있다 |
| HC-206 | 가정: 상태 확보의 "끝 부근"(문서 03 §4 L57)은 그 슬롯의 계획 공유 관측 창(HC-205와 같은 창)의 끝을 기준으로 한 자리다. Studio는 그 자리를 "창의 끝 부근"으로만 보이고 ms 값을 정하지 않는다. 창이 미확정이면 자리도 미확정이다. 이유: 상태 확보를 지점으로 그리려면(문서 03 §2 L36) 기준이 필요하다. 문서는 "끝 부근"이라고만 하고, §2의 그림만 상태 확보(◆)를 공유 관측 창의 끝(300ms)에 그린다. 미정: 끝보다 얼마나 앞인지, 무엇의 끝인지(공유 관측 창, Action의 완료, 슬롯의 실제 완료), 창이 0ms인 슬롯 | 문서에 없음(예시만: 문서 03 §2 L30~L31. 관련: 문서 03 §4 L57). Q-52. T017 지시서의 매니저 결정 | 가정 | hbs_plan / DIAG-3 | 상태 확보 지점의 기준이 실행기와 다르다. 계획값이라 실제 값과 판정은 바뀌지 않는다 |
| HC-213 | 가정: 명령마다 "대기 성격"을 catalog 또는 KB에서 기계적으로 읽을 수 있다. 갈래는 직접 대기와, 조건 대기(그 명령의 행에서 최대 대기 시간이 실린 Params 키의 이름과 함께)다. 대기 성격은 분류(HC-154)와 따로 공급되는 값이다. 이유: 문서는 조건 대기의 최대 timeout과 실제 조건 충족 시점을 구분하라고 하고(HC-057), 이름만으로 추론하는 것을 막는다(HC-059). 최대 시간을 보이려면 공급자가 명령마다 그 뜻과 키를 넘겨야 한다(HC-154·HC-190과 같은 모양). 미정: 어느 응답의 어느 필드인지와 값 집합, 목록이 완전한지, timeout이 필수인 명령의 범위(문서는 `WaitForCanSleep` 하나를 든다, HC-058), "자기 대기와 cycle 기여"의 규칙과 슬롯의 공유 관측 창과의 합성, timeout에 닿았을 때의 동작. 지금의 조회 응답(HC-196~HC-204)에는 이 정보가 없다. | 문서에 없음(관련: 문서 03 §3 L49~L51, §7 L92·L99~L100). Q-54. T034 지시서의 매니저 결정 2 | 가정 | hbs_catalog, hbs_plan, 대역 / DIAG-2 | 실제 연결에서는 늘 "제공 안 됨"이라 조건 대기 행의 최대 시간이 미확정으로 보인다. 다른 모양(예: 행마다의 값, 제안 P2)으로 오면 통로를 다시 만든다 |
| HC-214 | 가정: 조건 대기의 최대 대기 값(HC-213이 가리키는 Params 키의 값)은 HC-189와 같은 표기일 때만 정수로 읽는다. ASCII 숫자(0~9)만으로 되어 있고 양수여야 하며, 단위는 ms다. 그 밖의 표기와 0은 최대 대기 값으로 읽지 않고 미확정으로 둔다. 이 값은 상한이며 실제로 기다린 시간이 아니다(HC-057). 이유: 계획 최대 대기를 내려면 숫자와 단위가 필요하다. 문서의 다른 시간 값(WindowTime, waitTime)은 ms다(문서 02 §1 L20, 문서 03 §3 L45). 미정: 단위, 부호, 소수, 둘레의 공백, 범위, 0의 뜻 | 문서에 없음. Q-54. T034 지시서의 매니저 결정 2 | 가정 | hbs_plan / DIAG-2 | 단위나 표기가 다르면 최대 시간이 틀리게 그려지거나 미확정으로 보인다 |

### 14.2 조회 응답과 MCP

| ID | 내용 | 출처 | 상태 | 소비처 | 틀렸을 때 영향 |
|---|---|---|---|---|---|
| HC-155 | 가정: `hilbench.exe`는 argv를 표준 Windows 규칙으로 받는 실제 실행 파일이다(스크립트 shim이나 다른 프로세스를 다시 띄우는 래퍼가 아니다). 이유: 인자를 argv로만 넘기고 콘솔 창 없이 실행한다 | 문서에 없음(관련: 문서 04 머리말). Q-39 | 가정 | hbs_rpc / NFR-6 | 한글·공백 경로 인자가 깨지거나 프로세스 수명 추적이 틀린다 |
| HC-156 | 가정: `capabilities --json`도 stdout에 낸다(문서 04 §2의 표에 capabilities 행이 없다). 조회 명령의 stdout은 UTF-8 JSON 문서 하나다. 이유: 응답 해석 | 문서에 없음(관련: 문서 04 §1·§2). Q-01, Q-39 | 가정 | hbs_hilbench, 대역, 형태 probe | 조회가 전부 오류로 표시된다 |
| HC-157 | 가정: capabilities는 `schema`와 `features`를 담고, `features`에서 기능 이름으로 지원 여부를 판정할 수 있다. 이유: 기능 활성화. 미정: 두 키의 타입과 구조, envelope 사용 여부 | 문서에 없음(관련: 문서 04 §1). Q-01 | 가정 | hbs_hilbench, hbs_catalog, 대역 / CAT-6, DBG-2 | capability로 켜는 기능이 전부 비활성이 된다 |
| HC-158 | 가정: 실행기·KB·catalog의 버전 식별자를 capabilities·catalog·`kb status` 응답에서 읽을 수 있다. 이유: 버전 일치 표시, 결과에 도구 식별 정보 연결. 미정: 어느 응답의 어느 필드인지 | 문서에 없음(관련: 문서 01 §5). Q-07 | 가정 | hbs_hilbench, hbs_catalog / CAT-6, RUN-3 | 버전이 "제공 안 됨"으로 표시된다 |
| HC-159 | 가정: catalog의 `commands`에서 명령을 하나씩 열거할 수 있고 항목마다 이름, alias, 허용 Params 키, lifecycle(`role`/`family`/`context_param`), effect가 있다. 이유: 자동완성, 키 후보, 자원 트랙. 미정: 키 이름(`lifecycle`·`role`·`family`·`context_param` 외), 타입, `role`과 effect의 값 집합과 뜻, `tool`의 내용, lifecycle이 없는 명령의 표기 | 문서에 없음(관련: 문서 01 §5, 문서 03 §5, 문서 04 §2). Q-02, Q-04 | 가정 | hbs_hilbench, hbs_catalog, 대역 / CAT-1, CAT-2, DIAG-4 | 명령 목록을 읽지 못하거나 일부 항목이 "제공 안 됨"이 된다 |
| HC-160 | 가정: `hilbench_capabilities`·`hilbench_command_catalog`·`hilbench_kb_search`·`hilbench_kb_get`의 `data`는 같은 뜻의 CLI `--json` 출력과 같은 내용이고, 인자도 CLI와 같은 뜻(질의, kind, top-k, KB id)이다. 이유: 조회 경로를 하나로 둔다. 미정: 인자 키 이름 | 문서에 없음(관련: 문서 04 §1~§3). Q-09 | 가정 | hbs_hilbench, hbs_agent(조회 전용 통로), 대역 | MCP 조회 응답을 읽지 못한다 |
| HC-161 | 가정: KB search의 `data`는 결과 목록(KB id와 snippet), get의 `data`는 본문과, 남은 것이 있을 때의 `next_part` 또는 `next_offset`이다. 이유: 본문을 끝까지 읽어 보여 준다. 미정: 키 이름, `next_part`와 `next_offset`의 차이, 이어 읽는 호출 인자, 본문 형식, `--kind` 값 목록, `kb status`의 내용 | 문서에 없음(관련: 문서 01 §5, 문서 04 §2). Q-05 | 가정 | hbs_hilbench, hbs_catalog, 대역 / CAT-3, AI-3 | 본문이 잘린 채 "부분"으로 표시되거나 검색 결과를 읽지 못한다 |
| HC-162 | 가정: 명령 카드의 id는 `cmd:` + 명령 이름이다(예시 한 건에서 일반화했다). 이유: 선택한 명령의 카드를 바로 연다. 미정: alias로 조회되는지, 대소문자 | 문서에 없음(예시만: 문서 04 §1). Q-06 | 가정 | hbs_hilbench / CAT-3 | 카드를 찾지 못해 "카드 없음"으로 표시된다 |
| HC-163 | 가정: `mcp serve`는 `initialize` 절차를 쓰는 MCP 계열로 답한다. hbstudio의 MCP 연결은 개정 `2025-11-25`를 내고, 서버가 돌려준 개정이 받아들이는 목록(2025-11-25, 2025-06-18, 2024-11-05)에 있을 때만 연결한다. 목록과 넣거나 뺀 이유는 `docs\interfaces\hbs_rpc.md`의 MCP 절에 적고(T020), 바꾸는 곳은 `hbs_rpc`의 한 곳이다. 2025-03-26은 batch 수신이 MUST라서 뺐다. 2026-07-28 전용 서버는 `initialize`를 오류로 거절하므로 연결되지 않고 "사용 불가"와 그 오류의 원문을 보인다. 이유: 첫 요청부터 형식이 다르다. 타임아웃 없이 결정적으로 실패하는 쪽을 골랐다(T020 지시서의 매니저 결정). 미정: hilbench가 실제로 쓰는 개정과 계열 | 문서에 없음. Q-08 | 가정 | hbs_rpc(MCP 연결), 대역 | 실제 서버와 연결이 되지 않아 MCP 기능 전체가 "사용 불가"가 된다 |
| HC-164 | 가정: envelope은 MCP 도구 호출 결과 안에 JSON 하나로 실린다. 이유: 응답 해석. 미정: 텍스트 내용인지 구조화된 내용인지, 도구 실패가 MCP 오류인지 `ok:false`인지 | 문서에 없음(관련: 문서 04 §2). Q-10 | 가정 | hbs_hilbench, 대역 | 모든 도구 응답이 오류로 표시된다 |
| HC-165 | 가정: 취소 도구의 이름은 `hilbench_cancel_job`이고(문서는 `cancel_job`이라고만 쓴다), `hilbench_get_job`과 취소의 인자는 `job_id` 하나다. 이유: 실행 관찰과 취소. 미정: artifact/log 도구의 이름과 인자, 문서에 없는 그 밖의 도구 | 문서에 없음(관련: 문서 04 §3·§5). Q-09 | 가정 | hbs_hilbench, 대역 / RUN-1, RUN-3 | 취소·조회·로그 읽기가 실패한다 |
| HC-166 | 가정: inspect는 디스크의 파일 경로만 받는다. `errors`의 위치 객체는 메시지와 위치(파일 줄 또는 TC#/Sequence)를 담고, 응답에서 잘림 여부를 알 수 있다. 이유: 오류 위치로 이동, 잘린 결과 표시. 미정: 키 이름, 줄 번호 기준(1부터인지, 주석·빈 행을 세는지), 잘림 표시 방식, `command_samples`의 형태 | 문서에 없음(관련: 문서 02 §5, 문서 04 §3). Q-14, Q-15, Q-16 | 가정 | hbs_hilbench, hbs_doc(외부 참조의 행 찾기), 대역 / LINT-2, LINT-3 | 위치 이동이 비활성이 되거나 엉뚱한 줄로 간다 |
| HC-167 | 가정: 도구 인자의 경로는 예시처럼 슬래시 표기 절대 경로를 받는다. 이유: 파일을 가리킨다. 미정: 역슬래시, 상대 경로의 기준, workspace 밖 경로의 허용 | 문서에 없음(예시만: 문서 04 §3·§4). Q-13 | 가정 | hbs_hilbench | 검사·실행 요청이 거부된다 |
| HC-168 | 가정: `--workspace`가 같으면 서버를 다시 띄워도 이전 `job_id`를 조회할 수 있다. 이유: 재연결. 미정: state-dir의 위치와 지정 방법, 한 workspace에 서버 여러 개, 서버가 끝난 뒤 worker가 남는지 | 문서에 없음(관련: 문서 04 §5). Q-11, Q-12 | 가정 | hbs_hilbench, hbs_rpc, 대역 / RUN-1 | 재연결 뒤 실행을 찾지 못해 "결과 불명"이 된다 |
| HC-190 | 가정: 명령마다 지속 자원에서의 역할(시작, 끝), context에서의 역할(정함, 참조), 증거 종류(수신 구간, 상태 확보, 저장 결과 검사)를 catalog 또는 KB에서 기계적으로 읽을 수 있다. 이유: 자원과 context의 흐름, 증거의 표현을 명령 이름이나 `role` 문자열의 글자로 추측하지 않고 만들려면 공급자가 뜻을 정해 넘겨야 한다(HC-154와 같은 모양). 미정: 응답의 필드·타입·값 집합과 내부 갈래로의 대응, 한 명령의 역할이 여럿일 때와 목록의 완전성, 복합 증거와 명령 카드별 예외, 정보가 없는 명령의 표기. KB 본문에서 읽는다면 그 표기법(14.4절의 "KB 본문의 내부 구조"와 같은 미정). 문서는 "기계 판독 가능한 시간/evidence 계획"을 추가 계약이 필요한 것으로 적는다(문서 01 §5 L65, 문서 03 §7 L99). 지금의 설치본은 이 정보를 주지 않을 수 있다 | 문서에 없음(관련: 문서 01 §5, 문서 02 §3, 문서 03 §2·§4·§5). Q-04, Q-27, Q-48, 제안 P2. T016 보고서의 제안 | 가정 | hbs_hilbench, hbs_catalog, hbs_plan / SLOT-5, DIAG-3, DIAG-4 | 역할과 증거 종류가 "제공 안 됨"이나 "그 밖"으로 남아 자원·context 연결과 증거 표현이 미확정으로 표시된다. 이름, `role`, effect로 대신 추론하지 않는다 |
| HC-192 | 가정: `mcp serve`는 MCP 규격의 stdio 전송을 따른다. 메시지 하나가 한 줄이고("Messages are delimited by newlines, and MUST NOT contain embedded newlines"), stdout에는 MCP 메시지만 쓰며, 인코딩은 UTF-8이다. 이유: 접점 10이 LF로 메시지를 나눈다. 미정: 줄 끝이 LF인지 CRLF인지, 한 메시지의 최대 길이 | 문서에 없음(관련: 문서 04 §1 L20 "MCP는 stdio 프로토콜이며 stdout에 일반 로그를 섞지 않는다". 규격 2025-11-25 basic/transports). Q-08, Q-46 | 가정 | hbs_rpc(MCP 연결), 대역 | 메시지를 나누지 못해 모든 응답이 JSON 오류 사건이 되거나 응답 없이 끝난다. 한 줄이 접점 10의 한 줄 한도를 넘으면 연결이 끝난다 |
| HC-193 | 가정: `mcp serve`는 클라이언트에게 `ping` 말고는 요청을 보내지 않는다. hbstudio는 클라이언트 기능(roots, sampling, elicitation)을 선언하지 않는다. 이유: hbstudio는 `ping`에만 답하고, 다른 요청에는 JSON-RPC 오류로 답한다. 미정: 서버가 `ping`을 보내는지, 그 주기, 선언하지 않은 기능의 요청을 보내는지 | 문서에 없음(관련: 규격 2025-11-25 lifecycle "Only use capabilities that were successfully negotiated", ping "MUST respond promptly"). Q-08, Q-47 | 가정 | hbs_rpc(MCP 연결), 대역 | 서버가 다른 요청을 보내고 그 답을 기다리면, 오류 응답 때문에 그 도구 호출이 실패하거나 끝나지 않는다. 그 요청은 사건으로 보인다 |
| HC-194 | 가정: 명령 지식의 `context_param`은 그 명령을 쓴 행의 Params 키 이름을 가리킨다. 그 키의 값 하나가 그 행이 시작하거나 끝내는 지속 자원과, 정하거나 참조하는 context를 함께 가리킨다. `family`의 글자는 구분에 쓰지 않으므로, 종류가 다른 자원이 같은 값을 가지면 한 후보로 묶인다. 이유: 문서는 "context_param을 활용한다"고만 하고, 자원과 context를 가를 값을 얻을 해석이 필요하다. 미정: 실제 의미, 값의 경로와 간접 참조, 자원과 context에 같은 키를 쓰는지, 종류의 구분 | 문서에 없음(관련: 문서 03 §5 L66, 문서 02 §3 L52~L53). Q-27, Q-49. T015 보고서의 제안과 리뷰 | 가정 | hbs_plan / SLOT-5, DIAG-4 | 키를 읽지 못해 연결이 미확정이 되거나, 다른 자원·context를 한 후보로 묶거나 같은 것을 나눈다 |
| HC-195 | 가정: 자원과 context를 가르는 값은 HC-150으로 푼 Params 값의 글자를 그대로 견준다. 대소문자를 구분하고(명령 이름의 HC-188과 다르다), Unicode 정규화와 수치 변환을 하지 않는다(`0`과 `false`도 글자로 견준다). 인용된 값은 HC-150대로 푼 값으로 견준다. 둘레 공백이 있는 값은 HC-150에서 미확정이므로 견주지 않고 키 미확정으로 둔다. 이유: 같은 자원인지의 후보 계산이 결정적이어야 한다. 미정: hilbench의 실제 비교 규칙(대소문자, 공백, 정규화, 타입) | 문서에 없음(관련: 문서 03 §4 L61 "같은 channel/id", §5 L66). Q-27, Q-49. T015 보고서의 제안과 리뷰 | 가정 | hbs_plan / SLOT-5, DIAG-4 | 같은 자원을 나누거나 다른 자원을 묶어 겹침, 연결, 편집 영향을 잘못 보인다 |
| HC-196 | 가정: 조회 응답(HC-197~HC-203)은 아래 공통 규칙으로 읽는다. ① 응답은 JSON 객체 하나다(HC-156). ② 행이 필수라고 적은 키가 없으면 그 응답 전체가 형태 오류다. ③ 선택이라고 적은 키가 없으면 그 값은 "제공 안 됨"이다. 키가 있고 값이 비었으면(빈 문자열, 빈 배열) 빈 값이다. ④ 행이 정한 키의 값이 `null`이거나 정한 타입과 다르면 형태 오류다. `null`을 "없음"으로 바꾸지 않는다. ⑤ 행이 정하지 않은 다른 키는 있어도 오류가 아니고 해석하지 않는다. ⑥ 배열의 순서와 중복, 문자열의 글자는 그대로 둔다. ⑦ 해석기가 키를 읽는 객체(응답의 최상위와, 행이 구조를 정한 안쪽 객체) 안에 같은 키가 두 번 이상 있으면 그 응답 전체가 형태 오류다. 어느 값도 고르지 않는다. 행이 정하지 않은 키가 겹쳐도 같다. 같은 키인지는 JSON 문자열의 escape를 푼 값으로 본다. 원문 그대로 넘기는 값의 안쪽은 읽지 않으므로 해당하지 않는다(겹친 키는 원문에 그대로 남는다). 이유: 필수 schema 오류와 빈 출력을 기본값으로 채우지 않으면서(문서 04 §2 L33), 앞으로 더해질 키 때문에 조회 전체가 막히지 않게 한다. ⑦의 이유: 겹친 키 가운데 하나를 고르면 실패를 알린 응답이 성공으로 보이거나, 목록 하나가 사라진 응답이 완전하게 보일 수 있다. 미정: hilbench가 값이 없을 때 키를 빼는지 `null`을 주는지, 같은 키가 한 객체에 두 번 나오는 일이 있는지 | 문서에 없음(관련: 문서 04 §2 L33). Q-01, Q-02, Q-05. T022 지시서의 매니저 결정 d. ⑦은 T022 r1 리뷰 F1에 대한 매니저 결정(2026-11-17) | 가정 | hbs_hilbench(조회 해석), 대역 / NFR-4, CAT-1 | hilbench가 `null`이나 다른 타입을 쓰면 그 조회 전체가 형태 오류로 보인다. 다른 키를 필수로 쓰면 그 정보를 읽지 못한다. 한 객체에 같은 키를 두 번 내는 일이 있으면 그 조회 전체가 형태 오류로 보인다 |
| HC-197 | 가정: `capabilities --json`의 stdout은 envelope가 아닌 객체이고 키 `schema`(필수)와 `features`(필수)를 가진다(키 둘 다 문서의 글자). `schema`는 타입을 정하지 않고 원문 JSON을 그대로 보존하며, 값으로 받아들이거나 거절하지 않는다. `features`는 객체다(Studio 선택. 제안 P1 3절의 그림과 같은 꼴). 그 키 하나가 기능 이름 하나이고, 값은 타입을 정하지 않고 원문 JSON으로 보존한다. 기능 이름은 글자 그대로 견준다. 세 버전은 이 응답에서 읽지 않는다(HC-158의 위치 미정). 이유: 지원 여부를 capabilities로만 판단한다(문서 04 §1 L18). 문서는 capabilities와 catalog를 같은 꼴로 적는다("schema/features", "schema/tool/commands", L18~L19). 미정: envelope 여부, `schema`의 타입과 뜻, `features`가 배열인지 객체인지, 기능 항목 값의 모양, 버전의 위치 | 문서에 없음(관련: 문서 04 §1 L10·L18). HC-156·HC-157을 구체화한다. Q-01, Q-07. T022 지시서의 매니저 결정 g | 가정 | hbs_hilbench, 대역 / CAT-6, DBG-2 | 형태가 다르면 capabilities가 형태 오류가 되어, capability로 켜는 기능이 전부 이유와 함께 비활성으로 보인다 |
| HC-198 | 가정: `catalog --json`의 stdout은 envelope가 아닌 객체이고 키 `schema`, `tool`, `commands`가 모두 필수다(문서의 글자. 문서 04 §2 L26의 "schema/tool/commands"). `schema`와 `tool`은 타입을 정하지 않고 원문 JSON으로 보존하며 해석하지 않는다. 버전으로도 쓰지 않는다. `commands`는 배열이고 원소 하나가 명령 하나다(HC-199). 이유: 명령을 하나씩 열거한다(HC-159). 미정: `schema`와 `tool`의 타입과 뜻, `commands`가 배열이 아닌 다른 모양(이름을 키로 하는 객체 등)인지 | 문서 04 §2 L26(키 셋의 존재), 그 밖은 문서에 없음. HC-075·HC-159를 구체화한다. Q-02, Q-07 | 가정 | hbs_hilbench, 대역 / CAT-1 | 형태가 다르면 catalog 조회가 형태 오류가 되어 명령 후보 기능이 "사용 불가(이유)"로 보인다 |
| HC-199 | 가정: catalog `commands`의 원소는 객체이고 키는 아래와 같다. `name`: 필수, 문자열(Studio 선택). `aliases`: 선택, 문자열 배열(Studio 선택. 문서의 "alias"). `allowed_keys`: 선택, 문자열 배열. 그 명령의 허용 Params 키다(Studio 선택. 문서의 "허용 키"). `lifecycle`: 선택, 객체(문서의 글자). 그 안의 `role`, `family`, `context_param`은 각각 선택이고 문자열이다(문서의 글자. 문서 03 §5 L66). 값은 뜻을 정하지 않은 원문이다. `effect`: 선택, 문자열(문서의 글자). 뜻을 정하지 않는다. 원소 하나라도 형태가 틀리면 catalog 응답 전체가 형태 오류이고, 오류에 그 원소의 위치(배열 index)와 발췌가 붙는다. 나머지 원소로 만든 목록을 내지 않는다. 분류(HC-154)·역할과 증거 종류(HC-190)는 이 원소에서 읽지 않는다(어느 키인지 미정이므로 "제공 안 됨"). 예외는 제안 계약 P11이다: capabilities에 `command_classification`이 있으면 HC-226~HC-230으로 읽는다. 이유: 자동완성, Params 키 후보, lifecycle 원문 표시(문서 01 §5 L60, CAT-1·CAT-2). 미정: 실제 키 이름과 타입, alias와 허용 키가 다른 모양(객체 등)인지, lifecycle이 없는 명령의 표기, `role`과 effect의 값 집합과 뜻 | 문서에 없음(관련: 문서 01 §5 L60, 문서 03 §5 L66). HC-009·HC-159를 구체화한다. Q-02, Q-03, Q-04 | 가정 | hbs_hilbench, 대역 / CAT-1, CAT-2, DIAG-4 | Studio 선택 키가 실제와 다르면 `name`이 없다는 형태 오류로 catalog 전체를 읽지 못한다. 선택 키만 다르면 그 값이 모두 "제공 안 됨"으로 보인다 |
| HC-200 | 가정: KB 조회(`kb status`, `kb search`, `kb get`)의 stdout은 envelope 객체다. `schema_version`은 필수이고 JSON 정수 `1`만 안다. 다른 값, 문자열 `"1"`, `1.0`은 모르는 schema 버전이다. `ok`는 필수, 참/거짓이다. `ok`가 참이면 `data`가 필수이고 `error`가 있으면 형태 오류다. `ok`가 거짓이면 `error`가 필수이고 `data`가 있으면 형태 오류다. `error`는 객체이고 `code`(필수, 문자열)와 `message`(필수, 문자열)를 가진다. `code`의 값 집합은 정하지 않고 모르는 값도 원문 그대로 보인다. 키 이름은 모두 문서의 글자다. 이유: 문서 04 §2 L27의 "schema_version/ok/data 또는 error"와 §5 L67·L71의 예. 미정: `schema_version` 1 밖의 값, `error`의 다른 키, `ok:false`일 때의 종료 코드(HC-204) | 문서 04 §2 L27, §5 L67·L71(예시). "1만 안다"와 필수 규칙은 Studio 선택. HC-076·HC-081을 구체화한다. Q-05, Q-51 | 가정 | hbs_hilbench, 대역 / NFR-4, CAT-3 | hilbench가 다른 `schema_version`을 쓰면 KB 조회가 모두 "모르는 schema 버전" 오류로 보인다. 오류의 모양이 다르면 hilbench의 오류가 형태 오류로 보인다 |
| HC-201 | 가정: `kb status`의 `data`는 타입을 정하지 않고 원문 JSON으로 보존하며 해석하지 않는다. 버전도 이 응답에서 읽지 않는다(HC-158의 위치 미정). 이유: 문서는 호출 예만 준다(문서 04 §1 L12). 내용을 해석할 근거가 없다. 미정: 내용 전부, KB 버전이 여기 있는지 | 문서에 없음(관련: 문서 04 §1 L12). HC-161을 구체화한다. Q-05, Q-07 | 가정 | hbs_hilbench, 대역 / CAT-6 | KB 상태를 원문으로만 보인다. KB 버전이 여기 있으면 그것을 놓쳐 "제공 안 됨"으로 보인다 |
| HC-202 | 가정: `kb search`의 `data`는 객체이고 `results`(필수, 배열. Studio 선택)를 가진다. 원소는 객체이고 `id`(필수, 문자열. Studio 선택. 문서의 "KB id")와 `snippet`(필수, 문자열. 문서의 글자)을 가진다. 원소의 순서는 받은 그대로다. 결과가 요청한 개수(`--top-k`)로 잘렸는지 알리는 키는 가정하지 않는다. 그래서 결과는 언제나 "더 있는지 모름"이다. snippet은 본문이 아니다(문서 01 §5 L62). 이유: 검색 결과에서 카드를 연다(HC-084의 흐름과 같은 순서). 미정: 실제 키 이름, 점수나 kind 같은 다른 키, 잘림 표시, `--kind` 값 목록 | 문서에 없음(관련: 문서 01 §5 L62, 문서 04 §1 L13). HC-161을 구체화한다. Q-05 | 가정 | hbs_hilbench, 대역 / CAT-2, CAT-3 | 키가 다르면 검색이 형태 오류가 된다. 잘림 표시가 있어도 읽지 못해 "더 있는지 모름"으로 남는다 |
| HC-203 | 가정: `kb get`의 `data`는 객체이고 키는 아래와 같다. `body`: 필수, 문자열. 받은 그대로 보존한다(Studio 선택. 문서의 "본문"). `id`: 선택, 문자열(Studio 선택). `sources`: 선택, 문자열 배열. 원소는 `source:line` 꼴의 출처 식별자이고 파일 링크가 아니다(Studio 선택. HC-012). `next_part`, `next_offset`: 각각 선택(문서의 글자). 타입을 정하지 않고 원문 JSON으로 보존한다. 둘 중 하나라도 있으면 그 카드는 "부분"이다. 이어 읽는 호출은 하지 않는다(14.4절). 둘 다 없으면 "전부"로 둔다(HC-161의 "남은 것이 있을 때"). 이유: 명령 설명을 보이고, 다 읽지 못했으면 잘렸다고 표시한다(CAT-3). 미정: 실제 키 이름, 본문 형식, 두 키의 차이와 타입, 값이 없을 때 키를 빼는지 `null`을 주는지(`null`이면 HC-196에 따라 형태 오류), 이어 읽는 호출 방법 | 문서에 없음(관련: 문서 01 §5 L61~L63, 문서 04 §1 L14). HC-011·HC-161을 구체화한다. Q-05, Q-06 | 가정 | hbs_hilbench, 대역 / CAT-3, AI-3 | 키가 다르면 카드 조회가 형태 오류가 된다. 이어 읽기 키를 놓치면 부분 본문을 전부로 보인다 |
| HC-204 | 가정: 조회 명령(capabilities, catalog, `kb status`·`search`·`get`)이 성공 응답을 낼 때 종료 코드는 0이다. 0이 아닌 종료 코드의 뜻은 가정하지 않는다. 그래서 성공은 "종료 코드 0이면서 응답이 위 행의 형태(envelope면 `ok:true`)"일 때뿐이다. 다음 둘은 구분해 보인다. 0이 아닌 코드에 성공 형태의 응답이 오면 "어긋남" 오류다. 0이 아닌 코드에 `ok:false`가 오면 envelope의 오류이고 종료 코드를 원래 값으로 함께 보인다. bench의 0/1/2/4(HC-111)를 조회에 적용하지 않는다. 이유: 성공을 정하려면 종료 코드와 응답이 둘 다 필요하다. 문서는 bench의 종료 코드만 정의한다(HC-111). 미정: 조회의 0이 아닌 코드의 뜻, `ok:false`일 때의 코드, 조회에도 busy가 생기는지 | 문서에 없음(관련: 문서 05 §4, 문서 04 §6 L86). Q-50. T022 지시서의 매니저 결정 h | 가정 | hbs_hilbench, 대역 | 성공 응답에 0이 아닌 코드를 주는 hilbench라면 정상 조회가 "어긋남" 오류로 보인다 |
| HC-207 | 가정: MCP 도구 결과(`tools/call`의 결과)에서 envelope은 `content` 배열의 원소 하나에 실린다. 그 원소는 `type`이 `"text"`인 객체이고, 그 `text`가 envelope JSON 문서 하나다(Studio 선택. 받아들이는 세 개정에 모두 있는 모양). `content`가 비었거나 원소가 둘 이상이거나, 원소가 text가 아니거나, `text`가 JSON 문서 하나가 아니면 형태 오류다. 도구 결과 객체나 `content` 원소 안에 같은 키가 두 번 이상 있어도 형태 오류다(접점 10의 규칙, interfaces.md 4.10. HC-196 ⑦과 같은 이유). `structuredContent`는 원문으로 보존만 하고 읽지 않는다. `isError`가 참이면 도구 실패다. 그때 `text`에 envelope이 있으면 그 `error`도 원문으로 함께 보인다. `isError`가 없거나 거짓이라는 것만으로 성공으로 보지 않는다. 성공은 envelope의 `ok`로만 정한다(HC-082). 이유: hilbench가 도구 결과의 어디에 envelope을 싣는지 정하지 않으면 MCP 도구 응답을 읽을 수 없다. 미정: 텍스트 내용인지 구조화된 내용인지, 항목의 수, 도구 실패가 MCP 오류인지 `isError`인지 `ok:false`인지, hilbench의 MCP 서버가 그런 메시지(한 객체에 같은 키가 두 번)를 내는 일이 있는지 | 문서에 없음(관련: 문서 04 §2 L28 "MCP 도구 | 응답 envelope"). HC-164를 구체화한다. Q-10. T027 지시서의 매니저 결정 a | 가정 | hbs_hilbench(검사), 대역 / LINT-2 | 다른 자리에 실리면 모든 도구 응답이 형태 오류로 보이고 검사가 "사용 불가"처럼 된다. 서버가 같은 키를 두 번 내면 그 검사는 형태 오류로 보인다 |
| HC-208 | 가정: MCP 도구의 envelope은 KB 조회의 envelope(HC-200)과 같은 규칙으로 읽는다. `schema_version`은 JSON 정수 `1`만 알고, `ok`는 참/거짓, `ok`가 참이면 `data`, 거짓이면 `error`(`code`·`message` 문자열)가 필수다. 조회 응답의 공통 규칙 HC-196 ①~⑦도 그대로 적용한다(필수·선택, `null`, 다른 키, 겹친 키 등. ①의 "응답"은 HC-207의 `text`에 실린 envelope이다). 이유: 문서는 MCP 도구와 KB가 같은 envelope을 쓴다고 적는다(문서 04 §2 L27~L28). 미정: MCP 도구의 `schema_version` 범위(Q-51) | 문서 04 §2 L28, §5 L67·L71(예시). HC-077·HC-081을 구체화한다. T027 지시서의 매니저 결정 a | 가정 | hbs_hilbench(검사), 대역 / NFR-4, LINT-2 | 다른 규칙을 쓰면 검사 응답이 "모르는 schema 버전"이나 형태 오류로 보인다 |
| HC-209 | 가정: 검사 도구는 `tools/list`의 도구 가운데 이름이 `hilbench_inspect_script`인 것이고, 그 `inputSchema`의 `properties`에 `path`가 있을 때만 쓴다. `inputSchema.required`에 `path` 밖의 키가 있으면 쓰지 않는다(모르는 필수 인자를 채울 수 없다). 쓸 수 없으면 검사는 "사용 불가"이고 이유와 도구 목록의 원문을 보인다. 다른 도구나 이름이 비슷한 도구로 대신하지 않는다. 목록은 세션을 열 때 한 번 얻고, 목록 바뀜 알림으로 다시 얻지 않는다. 이유: "지원 도구와 인자는 대상 MCP 목록/KB 카드에서 확인한다." 미정: `path` 밖의 인자, 목록이 세션 중에 바뀌는지 | 문서 04 §3 L39(도구 이름과 인자의 예), §7 L100. HC-085·HC-095를 구체화한다. Q-09, Q-53 | 가정 | hbs_hilbench(검사), 대역 / LINT-2 | 실제 도구가 다른 필수 인자를 가지면 검사가 "사용 불가"로 남는다 |
| HC-210 | 가정: 검사 도구의 인자는 `{"path": "<절대 경로>"}` 하나다. 경로는 파일 시스템의 절대 경로에서 역슬래시를 슬래시로만 바꾼 글자이고, 한글·공백은 그대로 JSON 문자열에 싣는다. 검사할 파일은 `mcp serve --workspace`에 준 작업 폴더 안에 있어야 하고, 밖의 경로와 상대 경로는 서버에 보내지 않는다(안팎의 판정 방식은 `hbs_hilbench`의 설명 문서에 적는다). 이유: 문서의 예가 슬래시 표기 절대 경로이고(HC-167), 작업 폴더와 그 안의 파일을 쓴다(문서 04 §1 L15, §3 L39). 미정: 역슬래시와 상대 경로를 받는지, 작업 폴더 밖의 파일을 검사할 수 있는지 | 문서 04 §3 L39(예시). HC-166·HC-167을 구체화한다. Q-13, Q-14. T027 지시서의 매니저 결정 a·c | 가정 | hbs_hilbench(검사), 대역 / LINT-2 | 서버가 다른 표기를 요구하면 검사 요청이 거부된다. 작업 폴더 밖의 파일은 검사하지 못한다 |
| HC-211 | 가정: 검사 결과(`ok:true`)의 `data`는 객체이고 키는 아래와 같다. `errors`: 필수, 배열(문서의 글자). 원소는 문자열 또는 객체다. 문자열은 글자 그대로 보인다. 객체(위치 오류)는 늘 원문 전체를 보존한다. 키 이름은 문서에 없으므로 필수 키를 두지 않는다. 아는 키는 Studio가 고른 `message`(문자열), `line`(정수. 기준이 미정이라 이동에 쓰지 않는다), `tc`·`sequence`(정수 또는 문자열. 원래 글자를 꺼내 행 찾기에 넘긴다), `command`(문자열)다. 아는 키의 값이 정한 타입과 다르면 HC-196 ④대로 형태 오류다. `message`가 없으면 그 항목은 원문으로만 보인다. 그 밖의 원소(숫자, 배열 등)는 형태 오류다. `command_samples`: 선택(문서의 글자). 원문으로 보존하고 해석하지 않는다. `truncated`: 선택, 참/거짓(Studio 선택). 없으면 "잘림 여부 모름"이다. 빈 `errors`는 "inspect가 오류를 보고하지 않음"이지 통과가 아니다(HC-086, HC-109). 이유: 문서는 "errors는 초기 실패 문자열 또는 위치 객체일 수 있고 잘림을 처리해야 한다", "inspect command_samples는 제한된 샘플"이라고만 적는다(문서 02 §5 L85~L86). 미정: 위치 객체의 키와 타입, 줄 번호의 기준, 잘림의 표시, 오류가 없을 때 `errors`가 빈 배열인지 | 문서 02 §5 L85~L86(키 `errors`·`command_samples`). 그 밖은 문서에 없음. HC-087·HC-088·HC-166을 구체화한다. Q-15, Q-16, Q-53 | 가정 | hbs_hilbench(검사), hbs_project(행 찾기), 대역 / LINT-2, LINT-3 | 키가 다르면 위치 오류가 원문으로만 보이고 이동이 비활성이 된다. 잘림 표시를 읽지 못하면 결과가 늘 "잘림 여부 모름"이다 |
| HC-212 | 가정: `mcp serve`의 자식 환경은 조회(CLI)와 같다. 부모의 환경을 물려주고 `HILBENCH_BUSY_POLICY=fail`을 덮어쓴다. 이유: 문서는 CLI 직접 실행에 그 변수를 쓰라고 하고(문서 04 §6 L84), "MCP도 busy fail 정책을 사용"한다고 적는다(L85, HC-103). 값이 같으므로 두 경로의 환경 정책을 하나로 둔다. 미정: MCP 서버에도 그 변수가 필요한지(L84~L85는 말하지 않는다), 서버가 그 변수를 읽는지 | 문서 04 §6 L84~L85. HC-102·HC-103과 관련. Q-53. T027 지시서의 매니저 결정 g | 가정 | hbs_hilbench(검사), 대역 | 그 변수가 MCP 서버의 동작을 바꾼다면 busy 처리가 문서의 MCP 기본과 달라질 수 있다 |

### 14.3 실행·진행·결과

| ID | 내용 | 출처 | 상태 | 소비처 | 틀렸을 때 영향 |
|---|---|---|---|---|---|
| HC-169 | 가정: mock 실행은 `mode` 값 `mock`으로 요청한다(문서 예시는 `hardware`뿐이다). 이유: Studio의 mock 실행은 MCP mock만 쓴다. 미정: `mode`와 `report`의 값 목록, 준비·Flash 인자의 이름과 형태, `hilbench_start_batch`의 인자, mock이 지원하는 명령 범위 | 문서에 없음(관련: 문서 04 §4). Q-28 | 가정 | hbs_hilbench, 대역 / RUN-5 | mock 실행 요청이 거부된다 |
| HC-170 | 가정: job 조회의 `data`에 `job_id`와 `status`(HC-096의 일곱 값)가 있고, terminal이면 종료 코드와 오류 정보를 읽을 수 있다. 이유: 완료와 실패의 구분. 미정: 키 이름, 일곱 값 밖의 status, 결과 경로가 실리는지 | 문서에 없음(관련: 문서 04 §5, 문서 05 §5). Q-29 | 가정 | hbs_hilbench, 대역 / RUN-1, RUN-3 | 실행 상태를 읽지 못한다 |
| HC-171 | 가정: MCP로 시작한 실행에서도 실행 중에 슬롯 위치(`current_tc`, `current_sequence`)를 읽을 수 있다. "progress=100/reporting"은 `progress` 수치와 `phase` 값 `reporting`을 뜻한다. 이유: 실행 중 현재 슬롯 표시. 미정: 읽는 경로(job 조회 응답인지 진행 파일인지), `phase` 값 목록, 그 밖의 필드 | 문서에 없음(관련: 문서 04 §2·§5). Q-30 | 가정 | hbs_hilbench, hbs_debug, 대역 / RUN-2 | 슬롯 위치 없이 상태만 표시된다 |
| HC-172 | 가정: 취소가 받아들여지면 `cancelling`을 거쳐 `cancelled`로 끝난다. 이유: 취소와 끊김의 구분. 미정: 걸리는 시간의 한도, 다른 terminal로 끝나는 경우, 부분 결과의 표시 | 문서에 없음(관련: 문서 04 §5). Q-31 | 가정 | hbs_hilbench, 대역 / RUN-1 | 취소 뒤 상태 표시가 틀린다 |
| HC-173 | 가정: job 목록 조회나 시작 요청의 중복 방지 수단이 없다. 이유: 시작 응답을 잃었을 때의 처리를 정해야 한다 | 문서에 없음(관련: 문서 04 §5). Q-32 | 가정 | hbs_hilbench, hbs_project / RUN-1 | 있다면 "결과 불명" 상태를 조회로 풀 수 있다(제안 P8) |
| HC-174 | 가정: 문서가 든 이름(`run.passed`, `test_cases`, `command_results`, `reporting_complete`, `warnings`, `files.*.exists`)이 SUMMARY의 YAML 키 경로 그대로다. 이유: 판정과 보고 누락 표시. 미정: 실행 TC 수·준비 실패·도구와 이미지 식별 정보의 키, 각 값의 타입, 그 밖의 전부 | 문서에 없음(관련: 문서 05 §5). Q-34 | 가정 | hbs_hilbench, 대역 / RUN-3 | SUMMARY를 읽지 못해 결과가 오류로 표시된다 |
| HC-175 | 가정: RESULT의 헤더는 문서 05 §6의 예시와 같고 인용 규칙은 입력 CSV와 같다. 이유: 실패 행 표시. 미정: `Result`의 값 집합, `ReasonCode` 목록, `Details`의 문법, 행의 순서·수와 입력 행의 대응 | 문서에 없음(예시만: 문서 05 §6). Q-35 | 가정 | hbs_hilbench, 대역 / RUN-3 | 실패 행을 못 읽거나 원본 행 대응이 "없음"이 된다 |
| HC-176 | 가정: TIMING의 `.detail.csv`와 `.table.csv`는 CSV이고 계획값과 실측값을 함께 담는다. 이유: 계획과 실측의 비교. 미정: 컬럼, 단위, 행의 단위(슬롯인지 명령인지), 두 파일의 차이 | 문서에 없음(관련: 문서 05 §5). Q-36 | 가정 | hbs_hilbench, 대역 / RUN-3, DIAG-6 | 실측 시간이 "미확인"으로 표시된다 |
| HC-177 | 가정: 실제 SUMMARY 경로와 결과 폴더는 job 조회나 `hilbench_result_summary` 응답에서 얻는다. 이유: 같은 stem의 결과 폴더가 달라질 수 있다(HC-122). 미정: 필드, `<stem>`의 정의, `hilbench_result_summary`의 `data` 내용, hilbench가 남기는 실행 스크립트 복사본의 위치와 이름 | 문서에 없음(관련: 문서 04 §3, 문서 05 §5). Q-34, Q-37 | 가정 | hbs_hilbench, 대역 / RUN-3 | 결과 파일을 찾지 못한다 |
| HC-215 | 가정: 실행 도구(HC-216)의 결과는 검사 도구와 같은 자리와 규칙으로 읽는다. 자리는 HC-207(`content`의 text 원소 하나에 실린 envelope)이고, 규칙은 HC-208(HC-200과 HC-196 ①~⑦, 겹친 키 포함)이다. 아래 행의 `data` 키 규칙도 HC-196을 따른다. 이유: 문서는 MCP 도구가 모두 같은 envelope을 쓴다고 적는다(문서 04 §2 L28, §5 L67·L71). 미정: HC-207·HC-208과 같다 | 문서 04 §2 L28, §5 L66~L72. HC-207·HC-208을 실행 도구로 넓힌다 | 가정 | hbs_hilbench(job), 대역 / RUN-1~RUN-3 | 자리가 다르면 실행 도구의 모든 응답이 형태 오류로 보인다 |
| HC-216 | 가정: 실행 도구는 `hilbench_start_run`(HC-089), `hilbench_get_job`(HC-090), `hilbench_cancel_job`(HC-165), `hilbench_result_summary`(HC-091)다. 도구마다 HC-209와 같은 규칙으로 쓸 수 있는지 본다. 그 도구가 `tools/list`에 있어야 하고, 보낼 키가 `inputSchema.properties`에 있어야 하며, `required`에 모르는 키가 없어야 한다. 쓸 수 없는 도구가 맡은 기능은 "사용 불가(이유)"다. 다른 도구나 CLI로 대신하지 않는다(I6). artifact/log 도구는 이름이 문서에 없으므로 가정하지 않는다. 그래서 RESULT·TIMING·BATCH_SUMMARY의 내용은 도구로 받지 않고 "제공 안 됨"이다. RESULT의 해석(HC-225)은 바이트 fixture로 시험하고, 제품에서는 사용자가 고른 RESULT 파일에 쓴다(T101). 이유: "지원 도구와 인자는 대상 MCP 목록/KB 카드에서 확인한다." 미정: 도구 이름(취소는 HC-165의 가정), inputSchema, artifact/log 도구 | 문서 04 §3 L40~L42, §7 L100. HC-095·HC-165를 구체화한다. Q-09, Q-55. M6 가정 행의 매니저 결정 2·8 | 가정 | hbs_hilbench(job), 대역 / RUN-1, RUN-3 | 이름이나 인자가 다르면 그 기능이 "사용 불가"로 남는다 |
| HC-217 | 가정: `hilbench_start_run`의 인자는 객체다. `script`와 `mode`를 늘 싣는다. `script`는 검사의 `path`와 같은 표기의 절대 경로이고 작업 폴더 안이다(HC-210). `mode`는 `"mock"`이다(HC-169). `bench_config`, `elf_path`, `report`는 사용자가 그 값을 확정했고, 도구의 `inputSchema.properties`에 그 키가 있을 때만 싣는다(HB-6, RUN-5). 예시의 값을 기본값으로 쓰지 않는다. 다른 키를 지어내지 않는다. 준비·Flash 인자(HC-093)는 싣지 않는다. 시작 요청은 한 번만 보낸다(HC-099, I7). 이유: 실행 요청 예시의 키가 그것뿐이다(문서 04 §4 L49~L57). 미정: mock에 `bench_config`·`elf_path`가 필요한지, `report`의 값과 기본, `script`의 경로 표기 | 문서 04 §4 L49~L62. HC-092·HC-169를 구체화한다. Q-28. M6 가정 행의 매니저 결정 4 | 가정 | hbs_hilbench(job), hbs_project(입력 확정), 대역 / RUN-1, RUN-5 | 필수 인자가 다르면 시작이 거절된다. 표기가 다르면 다른 파일을 가리킬 수 있다 |
| HC-218 | 가정: `hilbench_start_run`의 `ok:true`의 `data`는 객체다. `job_id`(필수, 문자열, 문서의 글자)와 `status`(필수, 문자열, 문서의 글자)를 가진다. `job_id`는 해석하지 않는 불투명한 값으로 그대로 보관하고 다시 보낸다. `status`는 HC-096의 일곱 값 가운데 하나일 것으로 보지만, 다른 값도 원문 그대로 보존한다(FB-2). 그 밖의 키는 원문으로 남긴다. `ok:false`의 `error.code`가 `busy`이면 busy다(HC-103). 자동으로 다시 시작하지 않는다. 이유: 문서의 시작 응답 예시(문서 04 §5 L67·L71). 미정: `data`의 다른 키, `status`의 첫 값이 늘 `queued`인지, 오류 code 목록(Q-33) | 문서 04 §5 L66~L72. HC-089·HC-103·HC-107을 구체화한다 | 가정 | hbs_hilbench(job), 대역 / RUN-1 | 키가 다르면 시작이 결과 불명으로 보인다(HC-219) |
| HC-219 | 가정: 시작 요청의 결과는 셋으로 나뉜다. ① 시작됨: HC-218의 `ok:true`이고 `job_id`를 읽었다. ② 시작되지 않음: 형태가 맞는 `ok:false` envelope(busy와 그 밖의 code). ③ **결과 불명**: 그 밖의 모든 경우다. 응답 없이 연결이 끝남, 받은 응답이 형태 오류임(`ok:true`인데 `job_id`가 없거나 겹친 키가 있는 경우 포함), JSON-RPC 오류, envelope 없는 `isError`가 여기에 든다. `isError`가 참이어도 envelope이 실려 있으면 envelope으로 가른다: 형태가 맞는 `ok:false`는 ②이고, `ok:true`는 ③이다(`isError`가 참이면 도구 실패이므로 시작됨으로 보지 않는다. HC-207). ③이면 그 작업 폴더의 새 실행을 막는다(I7). 다시 보내지 않는다. 이유: 실행이 이미 시작됐을 수 있는 경우를 "시작되지 않음"으로 보면 중복 실행이 될 수 있다(문서 04 §5 L78). 미정: `ok:false`가 늘 "시작되지 않음"을 뜻하는지, JSON-RPC 오류일 때 서버가 실행을 시작했는지, 시작 응답을 잃었을 때의 복구 수단(Q-32, P8) | 문서에 없음(관련: 문서 04 §5 L74·L78). HC-099·HC-173과 관련. Q-32, Q-57. M6 가정 행의 매니저 결정 3 | 가정 | hbs_hilbench(job), hbs_project(실행 상태), 대역 / RUN-1 | `ok:false`인데 실행이 시작되는 경우가 있으면 중복 실행을 막지 못한다. 반대로 시작되지 않은 경우를 결과 불명으로 보이면 사용자가 풀어야 할 일이 늘어난다 |
| HC-220 | 가정: `hilbench_get_job`의 인자는 `{"job_id": <받은 값 그대로>}`이다(HC-165). `ok:true`의 `data`는 객체이고 키는 아래와 같다. `status`: 필수, 문자열(문서의 글자). HC-096의 active 셋과 terminal 넷만 안다. 다른 값은 "모르는 상태"로 보이고, 끝난 것으로도 진행 중으로도 단정하지 않는다. 그런 job은 조회를 이어 간다. `job_id`: 선택, 문자열. 있으면 보낸 값과 같아야 하고, 다르면 형태 오류다. `exit_code`: 선택, 정수(Studio 선택). 원래 값 그대로 보이고, bench의 종료 코드 뜻(HC-111)이나 PASS를 붙이지 않는다. `error`: 선택, 원문(Studio 선택). 그 밖의 키는 원문으로 남긴다. terminal이 아니면 `exit_code`·결과를 끝난 것으로 보이지 않는다(HB-7). `ok:false`의 `unknown_job`·`not_found`는 "job을 찾지 못함"이다. 끝남도 실패도 아니다(HC-107). 이유: 끝남과 실패, 취소를 구분한다(HC-090·HC-108). 미정: 키 이름, terminal일 때만 오는 키, 결과 경로가 실리는지(HC-177), 모르는 status | 문서에 없음(관련: 문서 04 §5 L75, 문서 05 §5 L68). HC-170을 구체화한다. Q-29. M6 가정 행의 매니저 결정 7 | 가정 | hbs_hilbench(job), hbs_project(조회 반복), 대역 / RUN-1, RUN-3 | 키가 다르면 상태·종료 코드가 "제공 안 됨"이나 형태 오류로 보인다 |
| HC-221 | 가정: 진행은 `hilbench_get_job`의 `data`에 실린다. 진행 파일은 읽지 않는다. 키는 모두 선택이다. `progress`(숫자, 문서의 글자)는 원래 값으로만 보이고 완료로 보지 않는다(HC-100). `phase`(문자열, 문서의 글자)는 원문으로 보이고, `reporting`이어도 완료가 아니다. `sequence`(문서의 글자)는 기록 순번이라 위치로 쓰지 않는다. `current_sequence`(문서의 글자)와 `current_tc`(Studio 선택)는 슬롯 위치다. 정수나 문자열이면 원래 글자를 꺼내 행 찾기(접점 1)에 넘긴다. 둘 다 있어야 위치를 낸다(HC-101). 이유: 실행 중 현재 슬롯 표시(RUN-2). 진행은 명령 단위 사건이 아니다. 미정: 진행이 응답에 실리는지 파일인지(HC-171), `current_tc`의 이름, 키의 타입, `phase`의 값 | 문서 04 §5 L79~L80, 문서 03 §6. HC-171을 구체화한다. Q-30. M6 가정 행의 매니저 결정 1 | 가정 | hbs_hilbench(job), hbs_project(위치), 대역 / RUN-2 | 다른 곳에 있으면 실행 중 위치가 늘 "제공 안 됨"이다 |
| HC-222 | 가정: `hilbench_cancel_job`의 인자는 `{"job_id": …}`이다(HC-165). `ok:true`는 "취소 요청이 받아들여짐"일 뿐 취소됨이 아니다(HC-098). 끝은 `hilbench_get_job`의 terminal로만 본다(HC-172). `data`는 원문으로 남긴다. 취소는 한 번만 보낸다(I7). 응답을 잃으면 "취소 요청의 결과 불명"이다. 다시 보내지 않고, 상태는 조회로 본다. 이것은 새 실행을 막지 않는다(job_id가 있어 조회할 수 있다). 이유: 취소와 끊김의 구분(RUN-1). 미정: 취소 도구의 이름과 결과, 걸리는 시간, 부분 결과(HC-172, P6) | 문서 04 §5 L77. HC-165·HC-172를 구체화한다. Q-31 | 가정 | hbs_hilbench(job), 대역 / RUN-1 | 이름이 다르면 취소가 "사용 불가"로 남는다 |
| HC-223 | 가정: `hilbench_result_summary`의 인자는 `{"job_id": …}`이다. `result_dir`와 함께 보내지 않는다(HC-106). terminal인 job에만 부른다. `ok:true`의 `data`는 SUMMARY의 내용을 HC-174의 키 경로 그대로 담은 JSON 객체다. 행 HC-224대로 읽는다. 이 도구는 SUMMARY만 준다. RESULT·TIMING·TRACE·BLF·BATCH_SUMMARY의 내용은 주지 않는다고 본다(HC-216). 이유: 결과를 도구로 받는다(문서 04 §3 L42). 미정: `data`의 모양 전부(JSON인지 YAML 원문인지, 경로만인지), 인자, Batch에서의 모양 | 문서에 없음(관련: 문서 04 §3 L42, 문서 05 §5 L69). HC-091·HC-177을 구체화한다. Q-37, Q-56, P5. M6 가정 행의 매니저 결정 1 | 가정 | hbs_hilbench(결과), 대역 / RUN-3 | 모양이 다르면 결과가 형태 오류로 보이고 판정을 보일 수 없다. 그래도 PASS로 바꾸지 않는다 |
| HC-224 | 가정: SUMMARY 내용(HC-223의 `data`)의 키는 아래와 같다. 모두 선택이다. 없으면 "제공 안 됨"이고, 판정으로 채우지 않는다. `run.passed`: 참/거짓. 판정의 원문이며, 실행이 PASS라는 뜻은 다른 확인과 함께 본다(HC-112). `test_cases`: 배열. 원소 하나가 실행 TC 하나이고 원소는 원문으로 보존한다. 실행 TC 수는 그 길이다. 0이면 "실행된 TC 없음"이고 PASS가 아니다(HC-113). `command_results`: 원문으로 보존한다. `test_cases`와 다른 집계 단위이고 수를 섞지 않는다(HC-120). `reporting_complete`: 참/거짓. 거짓이거나 없으면 "보고 완료 아님/모름"이다. `warnings`: 배열, 원문. `files`: 객체. 각 값은 객체이고 `exists`(참/거짓)를 가진다. 거짓이거나 없으면 그 파일은 없음/모름이다(HC-121). 도구·이미지 식별 정보, 준비 실패, 그 밖의 키는 원문으로만 보존한다. 이유: 판정과 보고 누락의 표시(RUN-3). 미정: 키의 타입, `test_cases`의 모양, 준비 실패와 식별 정보의 키, `files`의 키 이름(파일 종류) | 문서 05 §5 L69·L75~L76, §4 L63~L64. HC-174를 구체화한다. Q-34. M6 가정 행의 매니저 결정 5 | 가정 | hbs_hilbench(결과), 대역 / RUN-3 | 타입이 다르면 판정과 TC 수가 형태 오류로 보인다. 그래도 PASS로 채우지 않는다 |
| HC-225 | 가정: RESULT 파일의 바이트를 받으면 입력 CSV와 같은 읽기 규칙(HC-146·HC-150)으로 읽는다. hilbench가 RESULT를 넘기는 길은 아직 없다(HC-216). Studio는 사용자가 결과 폴더에서 고른 RESULT 파일을 읽고, 고른 파일과 그 실행의 연결은 미검증으로 보인다(T101). 헤더는 HC-124의 아홉 컬럼이다. 다르면 형태 오류이고 원문을 보인다. `Result`·`ReasonCode`·`Details`는 원문 그대로 보이고, 판정이나 증거로 바꾸지 않는다(HC-126·HC-127). `Parameters`는 입력의 `Params`와 다른 컬럼이다(HC-124). 결과 행과 실행 당시 행의 대응은 (`TC#`, `Sequence`, `Command`)로 행 찾기(접점 1)에 맡긴다. 여럿이 맞으면 "모호"다(문서 05 §6 L91, FB-8). 인코딩: Studio는 받은 RESULT 바이트를 UTF-8로만 읽고 맨 앞 BOM을 그대로 보존한다. UTF-8이 아니면 변환하지 않고 원본 바이트와 오류 위치를 가진 형태 오류로 남긴다. 이것은 Studio의 무손실 읽기 정책이고, 실제 hilbench RESULT의 인코딩은 미확정이다. TC 파일의 HC-186을 RESULT의 인코딩 사실로 넓히지 않는다(T092). 이유: 실패 행과 증거로 이동한다(RUN-3). 미정: `Result`의 값 집합, `ReasonCode` 목록, `Details`의 문법, 행의 순서·수와 입력 행의 대응(HC-175) | 문서 05 §6 L82~L91. HC-175를 구체화한다. Q-35. M6 가정 행의 매니저 결정 2 | 가정 | hbs_hilbench(결과 해석), hbs_project(행 대응) / RUN-3 | 헤더나 인용이 다르면 결과 행이 형태 오류로 보인다 |

### 14.4 가정하지 않는 것

인계 문서에 없고 hbstudio가 기대지도 않는 것이다. 답을 받기 전에는 "미확정"·"제공 안 됨"으로 두거나 원문 그대로 보여 준다. 여기에 기대는 코드가 필요해지면 먼저 위 표에 행을 만든다.

- 조회 명령의 0이 아닌 종료 코드의 뜻(HC-204)과 설정 명령의 종료 코드의 뜻. 문서는 bench의 0/1/2/4만 정의한다(HC-111).
- `kb get`의 이어 읽기 호출의 인자(HC-161 미정). Studio는 호출하지 않고 카드를 "부분"으로 두며 `next_part`/`next_offset`의 원문을 보존한다(HC-203). MCP 도구 목록에서 `kb get`의 인자 모양을 볼 수 있게 되면 다시 본다(T022 결정 j).
- `kb search` 결과가 요청한 개수로 잘렸는지의 표시(HC-202). 결과는 언제나 "더 있는지 모름"이다.
- 실행기·KB·catalog 버전의 위치(HC-158 미정). capabilities, catalog, `kb status` 어디에서도 버전을 읽지 않고 셋 다 "제공 안 됨"으로 둔다(HC-197·HC-198·HC-201). `schema`나 `tool`을 버전으로 짐작하지 않는다.
- KB 본문의 내부 구조(절 제목, 필수 Params와 Action/Expect 조합의 표기법)(Q-05). build 검사 결과를 실행 없이 받는 방법(Q-17).
- legacy `Timeout` 컬럼의 시간 의미(Q-19). `Wait`·`WaitTime`·`WaitForCanSleep` 외 Wait* 명령과 조건 대기 명령의 시간 규칙(HC-059, Q-26).
- (HC-190으로 옮겼다: 명령의 증거 종류와 역할을 기계적으로 읽는 것. 받는 통로를 만들면서 가정으로 올렸고, 응답의 필드와 값은 여전히 미정이다.)
- CLI로 실행하는 하위 명령의 이름과 인자, 최종 상태 파일과 진행 파일에서 문서가 "등"으로 줄인 필드(Q-30). 진행 파일의 위치와 모양도 가정하지 않는다. 진행은 job 조회 응답에서만 읽는다(HC-221).
- error code와 `ReasonCode`의 전체 목록(Q-33, Q-35). 모르는 값은 그대로 보여 준다.
- TRACE·snapshots·BLF의 파일 이름과 형식, `BATCH_SUMMARY.md`의 구조(Q-38), Batch YAML과 bench 설정 파일에서 예시 밖의 키. TRACE·snapshots·BLF는 있는지만 `files.*.exists`로 본다(HC-121·HC-224). 그 내용과 `BATCH_SUMMARY.md`는 받는 길이 생기면 원문으로만 보인다(HC-216).
- TIMING 파일의 컬럼·단위·행의 단위(Q-36). 실측 시간은 "미확인"이다(문서 05 §7 L98, 문서 03 §6).
- MCP job의 종료 코드(`exit_code`, HC-220)의 뜻. bench CLI의 0/1/2/4(HC-111)를 적용하지 않는다.

## 15. 제안에만 있는 것

| ID | 내용 | 출처 | 상태 | 소비처 | 틀렸을 때 영향 |
|---|---|---|---|---|---|
| HC-178 | 디버그 제어: capabilities에 지원 표시, 슬롯 경계 정지, breakpoint(TC#, Sequence), continue·다음 슬롯·다음 TC·pause, 순번이 붙은 명령 단위 이벤트 조회. 자세한 꼴은 HC-231~HC-235 | 제안 P1 | 제안 | hbs_debug, hbs_hilbench, 대역 / DBG-2 | 수용되지 않으면 live 제어는 이유와 함께 비활성이다. 계획 재생과 관찰은 그대로 동작한다 |
| HC-179 | 슬롯별 기계 판독 계획: 관측 창, 근거 행과 규칙, 실행상의 구분과 지속 자원·context 역할, 직접 대기, 증거 종류 | 제안 P2 | 제안 | hbs_plan, hbs_hilbench, 대역 / DIAG-2, DIAG-3 | Studio 계산값을 "계획(Studio 계산)"으로 계속 표시한다 |
| HC-180 | catalog의 Params schema(타입, 단위, 필수, 조건) | 제안 P3 | 제안 | hbs_catalog, 대역 / CAT-5 | Params는 자유 입력과 KB 카드 표시로 남는다 |
| HC-181 | 검사 오류·진행·이벤트·결과에 원본 행 식별자와 스크립트 해시. 자세한 꼴은 HC-236~HC-240 | 제안 P4 | 제안 | hbs_hilbench, hbs_doc(외부 참조의 행 찾기), 대역 / RUN-3, LINT-3 | 행 대응을 "정확/모호(후보 목록)/슬롯까지/없음"으로 구분해 보여 준다 |
| HC-182 | SUMMARY와 같은 내용의 JSON 결과 | 제안 P5 | 제안 | hbs_hilbench, 대역 / RUN-3 | SUMMARY YAML 파일을 읽는다 |
| HC-183 | 안전한 중단: 종료 상태, 시간 한도, 부분 결과 표시 | 제안 P6 | 제안 | hbs_hilbench, 대역 / RUN-1 | 취소 뒤의 상태와 부분 결과를 HC-172의 가정대로만 표시한다 |
| HC-184 | AI 에이전트용 읽기 전용 MCP 범위 | 제안 P7 | 제안 | hbs_agent / AI-3 | hbstudio의 조회 전용 통로만 쓴다. hilbench MCP 서버를 에이전트에 넘기지 않는다 |
| HC-185 | 실행 시작의 중복 방지 키 | 제안 P8 | 제안 | hbs_hilbench, 대역 / RUN-1 | 응답 유실 때 "결과 불명"으로 두고 그 작업 폴더의 새 실행을 막는다 |
| HC-226 | 제안 계약(P11): capabilities `features`에 키 `command_classification`이 있으면, hilbench가 catalog의 명령 원소에 분류 키(HC-227~HC-230)를 준다는 뜻이다. 그 값은 객체이고 키 `schema`(필수, JSON 정수)를 가진다. Studio가 아는 값은 `1`뿐이다(`1.0`, `1e0`은 모르는 값이다). 읽는 규칙: ① `command_classification`이 없으면 catalog 원소에 HC-227~HC-230의 키가 있어도 읽지 않는다(HC-196 ⑤의 다른 키로 다룬다). ② 값이 객체가 아니거나, `schema`가 없거나, `schema`가 두 번 이상 있거나, `schema`의 원문이 JSON 수 `1`(그 글자 그대로)이 아니면 그 키들을 읽지 않는다. 어느 값도 고르지 않는다. 이때 capabilities 응답은 오류가 아니고, 그 값은 원문으로 보존한다(HC-197). ③ 읽을 때 네 키는 명령 원소마다 선택이다. 키가 없으면 그 필드는 "제공 안 됨"이다(HC-196 ③). ④ HC-196의 나머지 규칙(`null`과 다른 타입은 형태 오류, 겹친 키, 순서와 글자의 보존)을 그대로 적용한다. 형태 오류인 원소가 하나라도 있으면 catalog 응답 전체가 그 원소의 위치와 발췌를 단 형태 오류다(HC-199와 같다). ⑤ 읽은 값은 미검증이다. 근거에 이 행과 해당 키의 행을 붙인다. ⑥ 값 `"undetermined"`(hilbench가 정할 수 없다고 답한 것)와 키 없음은 둘 다 "제공 안 됨"이다. 접점 5의 "제공 안 됨"은 이유를 갖지 않으므로 둘의 구분은 남지 않는다. 이 행과 HC-227~HC-230의 키 이름과 값의 글자는 모두 hbstudio가 고른 것이다. 이유: 분류(HC-154), 대기 성격(HC-213), 역할과 증거 종류(HC-190)를 이름으로 추측하지 않고 읽을 자리를 제안한다. capability로 문을 열어, 실제 설치본에 같은 이름의 다른 키가 있어도 읽지 않는다. 미정: hilbench가 받아들일지, 다른 이름과 꼴을 쓸지 | 제안 P11. Q-03, Q-04, Q-48 | 제안 | hbs_hilbench(조회 해석), 대역 / CAT-1, SLOT-4, DIAG-2~4 | 받아들여지지 않거나 다른 이름이면 capability가 없으므로 지금처럼 모든 명령의 분류가 "제공 안 됨"이다. 대역의 화면만 이 행에 기댄다 |
| HC-227 | 제안 계약(P11): 명령 원소의 `kind`는 문자열이고 그 명령의 분류다(HC-154). `"action"`은 Action, `"expect"`는 Expect, `"wait"`는 Wait다(접점 5의 `CommandKind`). 대소문자를 바꾸지 않고 글자 그대로 견준다. `"undetermined"`는 "제공 안 됨"이다(HC-226 ⑥). 그 밖의 문자열(빈 문자열 포함)은 `Other`로 원문을 보존한다. 문자열이 아니면 형태 오류다(HC-196 ④). 이유: 공유 관측 창(문서 03 §1)과 직접 대기(§3)의 규칙이 이 구분에 달려 있다. 미정: Wait가 아닌 조건 대기 명령의 분류(그 명령의 대기 성격은 HC-228) | 제안 P11. Q-03 | 제안 | hbs_hilbench, 대역 / SLOT-1, SLOT-4, DIAG-1, DIAG-2 | HC-226과 같다 |
| HC-228 | 제안 계약(P11): 명령 원소의 `wait`는 객체이고 그 명령의 대기 성격이다(HC-213). 키 `kind`(필수, 문자열)가 `"direct"`면 직접 대기, `"conditional"`이면 조건 대기다. 조건 대기면 키 `timeout_param`(필수, 문자열)이 그 명령의 행에서 최대 대기 값이 실린 Params 키 이름이다. 받은 글자 그대로 보존한다(빈 문자열 포함. 그 값의 읽기는 HC-214). `kind`가 `"conditional"`이 아니면 `timeout_param`은 읽지 않는다. `kind`가 `"undetermined"`면 "제공 안 됨"이고, 그 밖의 문자열은 `Other`로 원문을 보존한다. 객체가 아니거나, `kind`가 없거나 문자열이 아니거나, 조건 대기인데 `timeout_param`이 없거나 문자열이 아니면 형태 오류다. 이유: 조건 대기의 계획 상한(접점 6 문서 6.1절)과 직접 대기를 구분한다. 미정: 조건이 둘 이상인 명령, 최대 대기 값의 단위 | 제안 P11. Q-04 | 제안 | hbs_hilbench, 대역 / SLOT-4, DIAG-2 | HC-226과 같다 |
| HC-229 | 제안 계약(P11): 명령 원소의 `roles`는 객체이고 그 명령의 지속 자원·context 역할이다(HC-190). 키 `items`(필수, 문자열 배열)와 `complete`(필수, 참/거짓)를 가진다. `items`의 원소 `"resource_start"`, `"resource_stop"`, `"context_define"`, `"context_reference"`는 각각 접점 5의 `ResourceStart`, `ResourceStop`, `ContextDefinition`, `ContextReference`이고, 그 밖의 문자열은 `Other`로 원문을 보존한다. 순서와 중복을 그대로 둔다(HC-196 ⑥). `complete`가 참이면 hilbench가 그 목록을 그 명령의 역할 전부라고 답한 것이다(Q-48의 "역할 없음"). 지금의 접점 5는 이 완전함을 나타내지 않는다. 그래서 Studio는 `complete`의 형태만 확인하고 계산에는 쓰지 않는다. 빈 목록은 지금처럼 완전하다고 보지 않는다(접점 6 문서 10절의 `EmptyRolesNotExhaustive`). 완전함을 계산에 쓰는 것은 접점 5를 바꾸는 별도 작업이다. 역할을 정할 수 없으면 hilbench는 키를 뺀다. 객체가 아니거나 두 키가 없거나 타입이 다르면 형태 오류다. 이유: 자원 띠와 context 흐름(문서 03 §2·§5)을 이름이나 `role` 글자로 추측하지 않는다. 미정: 역할마다 다른 자원 키, 한 명령이 여러 자원에 걸치는 경우 | 제안 P11. Q-48 | 제안 | hbs_hilbench, 대역 / DIAG-4 | HC-226과 같다. 완전함이 계산에 쓰이기 전까지 자원·context 연결의 상태는 지금처럼 미확정이 남을 수 있다 |
| HC-230 | 제안 계약(P11): 명령 원소의 `evidence`는 문자열이고 그 명령의 증거 종류다(HC-190). `"reception_window"`는 수신 구간, `"state_capture"`는 상태 확보, `"stored_result"`는 저장 결과 검사다(접점 5의 `EvidenceKind`). `"undetermined"`는 "제공 안 됨"이고, 그 밖의 문자열은 `Other`로 원문을 보존한다. 문자열이 아니면 형태 오류다. 이유: 증거를 종류마다 다르게 그린다(문서 03 §2·§4). 미정: 명령별 예외(문서 03 §4의 native T32 배열 읽기 등)를 이 값으로 다 나타낼 수 있는지 | 제안 P11. Q-04 | 제안 | hbs_hilbench, 대역 / SLOT-4, DIAG-3 | HC-226과 같다 |
| HC-231 | 제안 계약(P1): capabilities `features`의 키 `debug_control`이 있으면 hilbench가 디버그 제어(HC-232~HC-235)를 준다는 뜻이다. 값은 객체이고 키는 `schema`(필수, JSON 정수), `pause_points`(필수, 문자열 배열), `modes`(필수, 문자열 배열), `max_pause_ms`(선택, 0 이상의 JSON 정수)다. Studio가 아는 `schema`는 원문 `1`뿐이다. 읽는 규칙: ① 키가 없으면 디버그 제어는 "사용 불가(이 hilbench는 디버그 제어를 알리지 않음)"다. ② 값이 객체가 아니거나, 필수 키가 없거나 두 번 이상 있거나, 타입이 다르거나, `schema`가 `1`이 아니면 사용 불가와 그 이유다. capabilities 응답은 오류가 아니고 값은 원문으로 보존한다(HC-197). ③ `pause_points`에 정확한 글자 `slot_start`가 없으면 사용 불가다. 다른 글자는 보존하고 해석하지 않는다. ④ 실행 모드의 글자(HC-169의 `mock`)가 `modes`에 정확히 없으면 그 모드에서 사용 불가다. ⑤ `max_pause_ms`는 정지 한 번의 한도로 보이기만 하고 Studio가 시간을 재지 않는다. ⑥ 이 capability가 있어도 MCP 도구 목록에 HC-233·HC-235의 도구가 없으면 사용 불가다(도구 이름은 글자 그대로 견준다). 이 행과 HC-232~HC-235의 이름·키·값은 모두 P1의 제안 글자다. 이유: live 제어를 지원 표시가 있을 때만 켜고, 없으면 이유와 함께 비활성으로 둔다(DBG-2). 미정: hilbench가 받아들일지, 다른 이름·꼴을 쓸지(P1 13절 9), mock을 허용할지(P1 13절 4) | 제안 P1 3절. HC-178을 구체화한다 | 제안 | hbs_hilbench(조회·MCP), 대역 / DBG-2 | 받아들여지지 않거나 다른 꼴이면 capability가 없으므로 live 제어는 이유와 함께 비활성이다. 대역의 화면만 이 행에 기댄다 |
| HC-232 | 제안 계약(P1): 디버그 실행은 `hilbench_start_run`(HC-216)의 arguments에 선택 객체 `debug`를 더해 시작한다. Studio는 사용자가 디버그 실행을 고른 때만 보내고, 정식 실행에는 보내지 않는다. `debug` 안의 키: `pause_on_entry`(선택, 참/거짓. Studio는 늘 보낸다), `breakpoints`(선택, 배열. Studio는 늘 보낸다. 원소는 `tc`(필수, 0 이상 JSON 정수)와 `sequence`(필수, 0 이상 JSON 정수)의 객체). 번호는 Studio가 계획에서 읽은 정수 그대로다. 시작 도구의 `inputSchema.properties`에 `debug`가 없으면 보내기 전에 사용 불가다(지금의 `ArgumentAbsent` 규칙). 응답은 HC-216~HC-219와 같은 시작 결과이고, data의 `debug` 객체는 HC-234로 읽는다. 스크립트에 없는 슬롯의 breakpoint는 오류가 아니고 `verified:false`로 온다. 이유: 정지할 슬롯을 시작 때 정한다. 미정: 받아들여질지, Batch 시작에의 적용(P1 13절 8) | 제안 P1 4절 | 제안 | hbs_hilbench, 대역 / DBG-2 | HC-231과 같다 |
| HC-233 | 제안 계약(P1): 제어 도구 넷이다. `hilbench_debug_continue`(arguments `job_id`, `pause_seq`), `hilbench_debug_step`(`job_id`, `pause_seq`, `unit`: `"slot"` 또는 `"tc"`), `hilbench_debug_pause`(`job_id`), `hilbench_debug_set_breakpoints`(`job_id`, `breakpoints`: HC-232와 같은 원소). `job_id`는 HC-165처럼 받은 글자 그대로, `pause_seq`는 HC-234에서 읽은 정수 그대로 보낸다. 응답은 job 도구와 같은 carrier·envelope 규칙(HC-215·HC-219)이다. `ok:true`의 data는 `job_id`(선택 문자열, 있으면 요청과 같아야 함), `status`(필수 문자열, HC-096의 값), `debug`(필수, HC-234)를 가진다. `ok:true`는 요청을 받았다는 뜻이고 슬롯 실행이 끝났다는 뜻이 아니다. `ok:false`의 code는 글자 그대로 견준다: `stale_pause`(그 정지가 지금 정지가 아님. 진행하지 않음), `not_paused`, `debug_not_enabled`, `debug_unsupported_mode`. 그 밖의 code(`invalid_request`, `unknown_job` 등)는 원문 그대로다. Studio는 각 제어를 한 번만 보낸다. 응답을 잃으면 다시 보내지 않고 HC-234의 조회로 적용 여부(`state`가 running이거나 `pause_seq`가 늘었는지)를 확인한다. 취소는 새 도구 없이 기존 `hilbench_cancel_job`(HC-222)이다. 이유: 정지를 풀고 다음 슬롯·TC까지 가거나 다음 경계에서 서게 한다. 중복 요청이 두 번 진행하지 않게 순번을 보낸다. 미정: 도구 이름과 오류 code의 관례(P1 13절 9), 마지막 슬롯에서 step의 결과 | 제안 P1 5절·10절 | 제안 | hbs_hilbench, 대역 / DBG-2 | HC-231과 같다 |
| HC-234 | 제안 계약(P1): 디버그 실행 job의 `hilbench_get_job`(HC-220) data와 HC-233 응답의 data에 객체 `debug`가 있다. 정식 실행 job에는 없다(있으면 그 job은 디버그 실행이다). 키: `schema`(선택, JSON 정수), `state`(필수, 문자열. `"running"`·`"paused"`가 아닌 글자는 원문으로 보존하고 정지·실행으로 읽지 않는다), `pause_seq`(필수, 0 이상 JSON 정수. 0은 아직 정지한 적 없음), `reason`(선택, 문자열. `entry`·`breakpoint`·`step`·`pause_request` 밖의 글자도 원문), `next_slot`(선택, `tc`·`sequence`가 필수 정수인 객체), `paused_ms`(선택, 0 이상 JSON 정수), `max_pause_ms`(선택, 0 이상 JSON 정수), `pending_stop`(선택, 문자열. `none`·`slot`·`tc` 밖은 원문), `breakpoints`(선택, 원소가 `tc`·`sequence`(필수 정수)와 `verified`(필수 참/거짓)인 배열), `last_event_seq`(선택, 0 이상 JSON 정수). HC-196의 공통 규칙(필수 누락·`null`·다른 타입·겹친 키는 그 응답 전체가 형태 오류, 정하지 않은 키는 해석하지 않음)을 따른다. job `status`는 기존 값만 쓴다. 정지 중인 job의 status는 `running`이다(HC-096). `paused_ms`는 조회 때 hilbench가 준 값이고, Studio가 시계로 늘리지 않는다. job이 terminal이면 `state`·`reason`·`next_slot`·`pending_stop`이 없을 수 있다. 정지 한도를 넘어 끝난 job의 terminal 값과 사유는 정하지 않았다(P1 13절 5). 받은 status와 data의 원문을 그대로 보인다. 이유: 정지 위치·순번·예약·breakpoint의 맞음을 보인다. 미정: 받아들여질지, 한도 초과의 표기 | 제안 P1 6절·8절 | 제안 | hbs_hilbench, hbs_debug, 대역 / DBG-2, DBG-3 | HC-231과 같다 |
| HC-235 | 제안 계약(P1): 도구 `hilbench_get_job_events`의 arguments는 `job_id`, `after_seq`(0 이상 JSON 정수), 선택 `limit`(1 이상 JSON 정수), 선택 `wait_ms`(0 이상 JSON 정수)다. Studio는 `limit`·`wait_ms`를 호출자가 준 때만 보낸다. `ok:true`의 data는 `events`(필수 배열), `last_seq`(필수, 0 이상 JSON 정수), `more`(필수, 참/거짓)다. 이벤트 원소는 객체이고 `seq`(필수, 1 이상 JSON 정수), `t_ms`(필수, 0 이상 JSON 정수), `kind`(필수, 문자열)를 가진다. 원소의 `seq`가 `after_seq`보다 크고 빠짐없이 1씩 늘지 않으면 그 응답 전체가 형태 오류다. kind별 키(`tc`, `sequence`, `command`, `evidence_kind`, `resource`, `pause_seq`, `reason`, `next_slot`, `paused_ms`)는 모두 선택이고, 있으면 P1 7절의 뜻이다. Studio는 `tc`와 `sequence`가 둘 다 음이 아닌 JSON 정수 토큰일 때만 그 이벤트를 슬롯에 잇는다. 그 밖(하나만 있음, 정수 토큰이 아님)에는 이유와 원문을 보존하고 슬롯에 잇지 않는다. 이것은 Studio의 소비 규칙이고, hilbench가 두 값의 타입을 보장하는지는 미확정이다(T091). 모르는 `kind`는 원소의 원문으로 보존한다. `source_line`은 capability `source_locator`가 `events`를 알릴 때만 HC-239로 읽는다. 그 밖에는 원문 JSON으로 보존하고 행으로 잇지 않는다(HC-181). 같은 `after_seq`를 다시 물으면 같은 이벤트가 같은 순서로 온다고 본다. 이벤트는 관찰이고 판정이 아니다. `t_ms`는 실측 시간으로 보이되 TIMING과 같은 시계라고 보지 않는다(P1 13절 7). 이유: 슬롯 안의 명령 진행을 정지 없이 보인다. 미정: 받아들여질지, 보존 기간과 크기 한도·대기형 조회(P1 13절 6) | 제안 P1 7절 | 제안 | hbs_hilbench, hbs_debug, 대역 / DBG-2, DBG-3 | HC-231과 같다 |
| HC-236 | 제안 계약(P4): capabilities `features`의 키 `source_locator`가 있으면 hilbench가 원본 행 식별자와 스크립트 해시(HC-237~HC-240)를 준다는 뜻이다. 값은 객체이고 키는 `schema`(필수, JSON 정수)와 `attached`(필수, 문자열 배열)다. Studio가 아는 `schema`는 원문 `1`뿐이다. `attached`의 글자는 붙인 곳이다: `"inspect"`(HC-237), `"progress"`(HC-238), `"events"`(HC-239), `"results"`(HC-240). 읽는 규칙: ① 키가 없으면 네 곳 모두 "사용 불가(이 hilbench는 원본 행 식별자를 알리지 않음)"이고, 행은 지금처럼 TC#·Sequence·명령 이름으로만 찾는다(P4 "없을 때"). ② 값이 객체가 아니거나, 필수 키가 없거나 두 번 이상 있거나, 타입이 다르거나, `schema`가 `1`이 아니면 네 곳 모두 사용 불가와 그 이유다. capabilities 응답은 오류가 아니고 값은 원문으로 보존한다(HC-197). ③ 네 글자 가운데 `attached`에 정확히 있는 곳만 쓴다. 다른 글자는 보존하고 해석하지 않는다. ④ 이 capability는 그 응답을 낸 MCP 서버와 같은 실행 파일의 것이어야 한다. ⑤ 알리지 않은 곳의 응답에 같은 이름의 키가 있어도 지금처럼 원문으로만 보존하고 읽지 않는다. 키가 보인다는 사실로 capability를 짐작하지 않는다. 값의 꼴(네 곳 공통): `source_line`은 1 이상의 JSON 정수(CSV에서는 같은 수의 10진 글자)이고, hilbench가 읽은 스크립트 파일에서 그 행이 시작하는 물리 줄 번호다. 1부터 세고 헤더·빈 행·주석 행도 센다. Studio는 숫자 글자를 그대로 보관하고 크기를 줄이지 않는다. `script_sha256`은 hilbench가 읽은 스크립트 파일 바이트 전체(BOM과 줄바꿈 그대로)의 SHA-256을 소문자 16진 64글자로 쓴 문자열이다. 알리는 곳에서 두 키는 선택이고, 없으면 "제공 안 됨"이다. 있는데 이 꼴이 아니면 형태 오류다(범위는 각 행). 줄 번호는 같은 해시의 바이트에서만 행을 가리킨다. Studio는 해시가 자기가 보관한 바이트의 해시와 같을 때만 줄 번호로 행을 잇고(HC-123), 다르거나 없으면 줄 번호를 쓰지 않고 그 사실을 보인다. 그때 TC#·Sequence·명령 이름의 행 찾기로 대신하지 않는다. 행 찾기는 capability가 그곳을 알리지 않을 때의 길이다. 이 행과 HC-237~HC-240의 이름·키·값은 모두 P4의 제안 글자와 Studio가 정한 꼴이다. 이유: 같은 슬롯의 반복 명령은 TC#·Sequence·명령 이름만으로 행을 유일하게 가리키지 못한다(문서 02 §5, 문서 05 §6 L91). 미정: hilbench가 받아들일지, 다른 이름·꼴을 쓸지, 여러 줄 셀의 줄 기준, Batch·include에서 파일을 가리키는 법, FUNC처럼 변환을 거치는 입력(P4 열린 질문 1·3·4) | 제안 P4 "최소 요청"·"capability". HC-181을 구체화한다 | 제안 | hbs_hilbench(조회·검사·job·결과), 대역 / RUN-3, LINT-3 | 받아들여지지 않거나 다른 꼴이면 capability가 없으므로 지금처럼 TC#·Sequence·명령 이름으로 찾는다(정확/모호/슬롯까지/없음). 대역의 화면만 이 행에 기댄다 |
| HC-237 | 제안 계약(P4): `source_locator`가 `inspect`를 알리면 `hilbench_inspect_script`(HC-209)의 `ok:true` data에 선택 키 `script_sha256`이 한 번 있고, `errors`의 위치 객체(HC-166)에 선택 키 `source_line`이 있다. 꼴은 HC-236이다. 문자열 오류에는 붙지 않는다. 위치 객체의 기존 키 `line`과 별개다. `line`은 기준이 미정이므로 계속 행 이동에 쓰지 않고(HC-166), `source_line`을 `line`으로 채우거나 그 반대로 하지 않는다. 형태 오류는 검사 결과 전체의 형태 오류다(HC-211과 같다). 이유: 검사 오류에서 행으로 정확히 간다(LINT-3). 미정: 위치 객체의 다른 키(P4 열린 질문 6) | 제안 P4 "최소 요청". HC-236 | 제안 | hbs_hilbench(검사), 대역 / LINT-3 | HC-236과 같다 |
| HC-238 | 제안 계약(P4): `source_locator`가 `progress`를 알리면 `hilbench_get_job`(HC-220)의 data에 선택 키 `source_line`과 `script_sha256`이 있다. 꼴은 HC-236이다. `source_line`은 hilbench가 지금 실행하는 행을 알 때만 있다. 없으면 "제공 안 됨"이고 `current_tc`·`current_sequence`(HC-221)로 채우지 않는다. 있어도 그 조회 때의 위치이고 명령 단위 실행 사건이 아니다(문서 03 §6). 형태 오류는 그 조회 응답의 형태 오류다(HC-220과 같다). 이유: 실행 중의 위치를 행으로 보인다(RUN-2). 미정: 슬롯 경계 사이와 terminal 응답에서의 뜻 | 제안 P4 "최소 요청". HC-236 | 제안 | hbs_hilbench(job), 대역 / RUN-2 | HC-236과 같다 |
| HC-239 | 제안 계약(P4): `source_locator`가 `events`를 알리면 `hilbench_get_job_events`(HC-235)의 data에 선택 키 `script_sha256`이 한 번 있고, 이벤트 원소의 선택 키 `source_line`은 HC-236의 꼴이다. 행을 가리키지 않는 이벤트(예: `paused`, `resumed`)에는 없을 수 있다. 원소의 `source_line`과 `tc`·`sequence`는 따로 보존하고 서로 고치지 않는다. 형태 오류는 그 이벤트 응답 전체의 형태 오류다(HC-235와 같다). 알리지 않으면 `source_line`은 HC-235대로 원문으로 보존한다. 이유: 슬롯 안의 반복 명령 가운데 어느 행인지 보인다(DBG-3). 미정: `source_line`과 `tc`·`sequence`가 어긋날 때의 뜻 | 제안 P4 "최소 요청", 제안 P1 7절. HC-236 | 제안 | hbs_hilbench(디버그), hbs_debug, 대역 / DBG-3 | HC-236과 같다 |
| HC-240 | 제안 계약(P4): `source_locator`가 `results`를 알리면 RESULT CSV(HC-225)의 헤더 끝에 열 `SourceLine`이 하나 더 있다. 헤더는 `TC#,Sequence,Command,Parameters,WindowTime,Description,Details,Result,ReasonCode,SourceLine`이고, 다르면 HC-225와 같은 형태 오류다. 셀은 HC-236의 `source_line`을 10진 글자로 쓴 것이거나 빈 셀("제공 안 됨")이다. 그 밖의 글자는 그 행의 문제로 원문과 함께 남기고, 나머지 아홉 셀은 그대로 읽는다. 알리지 않으면 아홉 열 헤더(HC-225) 그대로이고, 열 번째 열이 있으면 형태 오류다. SUMMARY(HC-224)의 data에는 선택 키 `script_sha256`(HC-236의 꼴)이 있다. 알리지 않으면 HC-224의 "그 밖의 키"처럼 원문으로만 보존한다. RESULT를 받는 길은 여전히 없다(HC-216). 이유: 실패 결과에서 실행 당시 행으로 정확히 간다(AC-1.7, 문서 01 §7). 미정: 열 대신 별도 파일이 나은지(P4 열린 질문 5), 실행 스크립트 복사본의 위치(P4 열린 질문 2) | 제안 P4 "최소 요청". HC-236, HC-225 | 제안 | hbs_hilbench(결과), 대역 / RUN-3 | HC-236과 같다 |

## 16. 상태를 바꾸는 규칙

- `확인됨`으로 바꾸는 것은 근거를 인용한 커밋에서만 한다. 근거는 둘뿐이다: hilbench 소유자의 답변(질문 번호와 받은 날짜), 형태 probe 보고(hilbench 버전과 보고 파일). 커밋 메시지에 HC ID와 근거를 적고 행의 출처 칸에도 덧붙인다.
- 답이 행과 다르면 내용을 답대로 고친 다음 `확인됨`으로 바꾼다. 행을 지우지 않는다.
- 형태 probe로는 형태에 관한 행만 확인할 수 있다. 동작에 관한 행(실행 순서, 시간 규칙, 취소 등)은 소유자 답변이 있어야 한다.
- `제안`은 hilbench가 수용하고 실제 응답에서 확인됐을 때 `확인됨`이 된다. 거절되면 행을 지우지 않고 내용 끝에 "거절"과 근거를 적는다. 그 기능은 계속 비활성이다.
- `문서 명시`와 `가정` 사이를 옮기는 것은 인계 문서를 다시 읽어 분류가 틀렸음을 알았을 때만 하고, 커밋 메시지에 문서 절을 적는다.
- 행이 바뀌면 매니저가 소비처를 보고 작업을 배분한다. 응답 형태(8~13절, 14.2·14.3절)는 `hbs_hilbench`의 해석 모듈 한 곳과 대역의 fixture만 고치면 되어야 한다. 그렇지 않다면 계층 규칙이 깨진 것이다. 문법과 시간 의미(2~7절, 14.1절)는 `hbs_doc`·`hbs_plan`의 기준 테스트가 문서 절을 인용해 고정하므로 그 기대값부터 고친다.
- 이 파일은 매니저만 고친다. 개발자와 리뷰어는 필요한 행이나 틀린 행을 보고서·리뷰에 적는다.

## 17. 화면의 "연동 미검증" 표시

- 대상은 hilbench에서 받은 값(조회, 검사, job, 결과)과 그 값으로 만든 화면 요소다.
- 그 값을 읽는 데 쓰인 행 가운데 상태가 `확인됨`이 아닌 행이 하나라도 있으면 "연동 미검증"을 붙인다. 행이 모두 `확인됨`이 되면 표시가 사라진다. 코드에서 따로 끄지 않는다.
- 해석 모듈은 자신이 읽는 형태마다 근거 HC ID와 상태를 알고 있어야 한다. 그 방식은 담당 개발자가 설계한다. 이 파일과 코드의 상태가 다르면 이 파일이 맞다.
- 2~7절과 14.1절의 행은 hilbench 응답이 아니라 Studio 계산의 근거다. 그 계산 결과는 "계획(Studio 계산)"으로 출처를 표시한다. 계산에 hilbench에서 받은 값(예: 명령 분류, 지속 자원·context 역할, 증거 종류, `context_param`)이 들어가면 그 값의 "연동 미검증"이 함께 따라온다.
- 대역을 쓰고 있다는 표시는 이것과 별개이며 대역 사용 중에는 항상 보인다.
- `docs\spec`의 수용 기준 점검에서 실제 hilbench로 확인하지 못한 항목은 "연동 미검증(이유)"로 남기고 완료로 세지 않는다. 이유에는 HC ID를 적는다.

## 18. 에이전트 실행의 고정 값 (ST-7)

**이 절은 hilbench가 아니라 에이전트 실행의 가정이다.** `quality-rules.md` ST-7은 에이전트를 띄울 때 넘기는 고정 인자·환경 변수·ACP `_meta` 가운데 실행으로 확인하지 않은 값을 이 목록에 올리게 한다. 이 절의 행은 hilbench가 아니라 에이전트 어댑터의 값이다. 출처는 T003 스파이크의 관측(2026-11-16, 조율 폴더 `tasks\T003-acp-spike\report-r1.md`)과 참고서(`docs\spec\zed-reference.md`)가 인용한 벤더 문서·어댑터 소스다. 상태는 `가정`이다. 16절의 `확인됨` 근거(hilbench 소유자 답변, 형태 probe)는 hilbench의 것이라 이 절에 맞지 않는다. 이 절의 행을 `확인됨`으로 바꾸는 규칙은 아직 없고, 정할 때까지 `가정`이다. 사용자가 제품에서 한 점검(ADR 0012 결정 4)도 격리의 증거로 쓰지 않는다.

| ID | 내용 | 출처 | 상태 | 소비처 | 틀렸을 때 영향 |
|---|---|---|---|---|---|
| HC-241 | 가정: Claude의 설정 2는 claude-agent-acp 어댑터의 네이티브 실행 파일(`claude-agent-acp.exe`)이다. 실행 줄은 그 파일 하나이고 인자가 없다. 어댑터는 Claude CLI로 환경 변수 `CLAUDE_CODE_EXECUTABLE`이 가리키는 파일을, 없으면 같은 폴더의 `claude.exe`를 쓰고, 둘 다 없으면 오류다. Studio는 그 변수를 넣지 않고, 같은 폴더의 파일을 찾거나 확인하지 않는다. 부모 환경에 그 변수가 있으면 자식이 물려받는다(Studio는 환경 변수를 읽지 않는다, ST-4). 이유: 설정 하나로 Claude를 띄운다(ADR 0011 결정 3, ADR 0015 결정 4). 미정: 어댑터의 판이 바뀔 때의 규칙 | T003 관측(실행 argv가 어댑터 exe 하나, 어댑터 0.107.2). 참고서 3.4절(claude-agent-acp v0.107.2 `src/claude-cli.ts`, `src/binary-entry.ts`), 4.4절(ACP Registry의 Windows x64 바이너리) | 가정 | hbs_agent(실행 줄), hbs_project / AI-2 | 다른 꼴이면 Claude가 뜨지 않고 어댑터의 오류가 원문으로 보인다 |
| HC-242 | 가정: Claude의 `session/new`에 `_meta`로 `{"claudeCode":{"options":{"strictMcpConfig":true}}}`를 넘기면 어댑터가 그 값을 Agent SDK 옵션에 펼친다. Studio는 이 값만 넘기고 `settingSources`는 넘기지 않는다(ADR 0012 결정 3). 넘긴 사실을 격리로 보이지 않는다(ADR 0012 결정 1). 이유: 공개 수단을 넘겨 위험을 줄인다. 미정: 실제로 듣는지, 관리형 `managed-mcp.json`이 있을 때 시작이 실패하는지 | 참고서 4.5절(claude-agent-acp v0.107.2 소스, Agent SDK 문서의 `strictMcpConfig`). 실행으로 확인하지 않았다(T050은 세션 전에 멈춤) | 가정 | hbs_agent(실행 줄), hbs_project(확인 화면) / AI-3 | 듣지 않으면 사용자 설정의 MCP 서버가 함께 뜬다. 제품 책임자가 받아들인 위험이다(ADR 0012) |
| HC-243 | 가정: Codex의 실행 줄은 `[설정 3(node.exe), 설정 4(진입 파일)]`이고 인자가 더 없다. 환경 변수 `CODEX_PATH`에 설정 9를, `CODEX_HOME`에 Local AppData 아래 `hbstudio\`의 Codex 전용 폴더를 넣는다(ADR 0015 결정 2·3). codex-acp 2.6.0의 배포 파일은 `CODEX_PATH`가 있으면 그 파일을 직접 띄우고(Windows에서는 cross-spawn), 인자는 `app-server`와 어댑터의 시작 인자다. 없으면 `node`로 패키지 안의 `@openai/codex/bin/codex.js`를 띄운다(T003이 본 것). 어댑터는 `CODEX_HOME`을 바꾸지 않고, CLI는 어댑터의 환경을 물려받는다. 그 폴더는 띄우기 전에 있어야 하고, 사용자가 그 폴더로 따로 로그인해야 Codex가 동작한다. 로그인이 필요하면 `session/new`가 ACP 오류 `-32000`("Authentication required")으로 끝난다(환경 변수 `DEFAULT_AUTH_REQUEST`가 없을 때). 계정 읽기가 답 없이 실패하면 세션은 열리고 첫 턴이 CLI의 원래 오류로 실패한다. 어댑터가 읽는 다른 환경 변수(`CODEX_API_KEY`, `OPENAI_API_KEY`, `CODEX_CONFIG`, `MODEL_PROVIDER`, `DEFAULT_AUTH_REQUEST`, `INITIAL_AGENT_MODE`, `NO_BROWSER`, `APP_SERVER_LOGS`)는 Studio가 넣지 않는다. 부모 환경에 있으면 자식이 물려받는다(ST-4). 이유: 사용자가 고른 CLI와 Studio 전용 설정 폴더로 띄운다(ADR 0012 결정 3). 미정: 설정 9의 CLI 판이 어댑터가 기대하는 판(패키지 의존 `@openai/codex` `^0.166.0`)과 다를 때의 동작, 사용자가 그 폴더로 로그인하는 길(ACP `authenticate`, 어댑터의 `login` 하위 명령, CLI의 로그인 가운데 무엇을 안내할지) | T003 관측(실행 argv가 node와 `dist/index.js`, 어댑터 2.6.0). codex-acp 2.6.0(Apache-2.0) 배포본: `README.md` L44~47·L60~66·L72~77, `dist/index.js` L28132~28141(`startCodexConnection`), L55715~55741(`startAcpServer`), L51317~51335(`checkAuthorization`), L26448~26450(`authRequired`의 code `-32000`), L40722~40735(광고하는 인증 방법), L55384~55450(`login` 하위 명령), `package.json` L72. 실행으로 확인하지 않았다 | 가정 | hbs_agent(실행 줄), hbs_project / AI-2, AI-3 | 듣지 않으면 다른 CLI가 뜨거나 사용자의 Codex 설정을 읽는다. 어댑터의 오류는 원문으로 보인다 |
| HC-244 | 가정: Copilot의 실행 줄은 아직 정하지 않는다. ACP Registry는 npm 패키지 `@github/copilot`을 인자 `--acp`로 띄운다고 적는다. 이 PC에 설치되지 않아 관측하지 않았다. 네이티브 실행 파일 하나로 띄울 수 있는지 모르므로 Copilot은 "사용 불가(실행 줄 미정)"다(ADR 0011 "위험"). 격리 옵션은 넘기지 않는다(ADR 0012 결정 3). 이유: 설정 하나(5번)로 띄울 수 있는지 근거가 없다. 미정: 설치 형태, 로그인 상태를 알리는 방법 | 참고서 4.4절(ACP Registry), T003 보고 3절(미설치·미관측) | 가정 | hbs_agent(실행 줄), hbs_project / AI-2 | 설치 형태가 Node 패키지뿐이면 설정 5 하나로 띄울 수 없어 새 ADR이 필요하다 |
