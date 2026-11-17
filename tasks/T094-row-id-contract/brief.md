# T094 P4 원본 행 식별자의 제안 계약: 클라이언트 읽기, 대역 시나리오, 계약 시험 (`hbs_hilbench`, `hbs_hilbench_double`)
- task: T094-row-id-contract | assignee: dev-a | worktree: D:\hbstudio-wt\dev-a
- branch: task/T094-row-id-contract | base: main@e63c6b7930bbf4fcc03f53b99d04f471b9c4b9a6 | Instruction-Rev: 13
- 리뷰: reviewer-hbstudio-2 | 리뷰 깊이: 전체

기준 main에는 다음이 있어야 한다.
- 가정 행 HC-236~HC-240과 고친 P4 제안서(같은 폴더의 `docs-p4\`를 매니저가 병합한 커밋)
- T092(RESULT 바이트 읽기), T091(이벤트 슬롯), T087(P1 클라이언트), T041(결과 요약). 모두 main a97c71d에 있다.

이 초안은 main a97c71d의 코드와 접점 7 문서(9.3·9.4·10.3·11·13.4·15절), 대역 README와 대조했다.

## 문제

1. **같은 슬롯의 반복 명령은 행을 정확히 가리킬 수 없다.**
   - TC#·Sequence·명령 이름만으로는 행이 유일하지 않다(문서 02 §5, 문서 05 §6 L91).
   - 그래서 검사 오류·진행·이벤트·결과에서 실행 당시 행으로 가는 길이 "모호(후보 목록)"에서 멈춘다(HC-181, AC-1.7).
   - P4는 hilbench에 `source_line`(읽은 파일의 물리 줄 번호)과 `script_sha256`(읽은 바이트의 해시)을 네 곳에 붙여 달라고 한다. 같은 꼴로 Studio가 가정한 꼴이 HC-236~HC-240이다.
2. **지금 표면**(main a97c71d와 대조했다)
   - **capabilities**: `features`의 키 하나가 기능 하나이고 값은 원문으로 보존한다(HC-197). P1의 `debug_control`은 `DebugAvailability::assess(&Capabilities, &ToolList)`가 읽는다. capabilities는 같은 실행 파일의 것이어야 한다(접점 7 문서 13.1절).
   - **검사**: `InspectLocation`은 원문, 선택 `message`, `line`(정수 토큰, 기준 미정이라 행 이동에 쓰지 않음), `tc`·`sequence`·`command`를 갖는다(9.3·9.4절). 알려진 키의 null·다른 타입은 검사 결과 전체의 형태 오류다.
   - **진행**: `JobProgress`는 `progress`, `phase`, `sequence`(RawJson), `current_tc`·`current_sequence`, `row_reference()`를 갖는다(10.3절).
   - **이벤트**: `DebugEvent.source_line`은 원문(`RawJson`) 보존뿐이다(13.4절, HC-235). 대역은 `{"placeholder-row":"opaque"}`를 낸다.
   - **결과**
     - `SummaryFacts`는 HC-224의 키를 읽고 나머지는 `facts.data` 원문이다(11.3절).
     - `ResultFile::parse(&[u8])`는 9열 헤더만 정상으로 본다(15절).
     - RESULT를 받는 길은 없다(HC-216).
   - **대역**: 스크립트 파일을 읽지 않는다(대역 README "MCP 검사·실행 서버"). 응답은 가정 행에서 손으로 옮긴다(R6).

정해진 것(다시 정하지 않는다)
- **capability가 없으면 지금 그대로다.** 행은 TC#·Sequence·명령 이름으로만 찾는다(P4 "없을 때", HC-236 ①).
- **알리지 않은 곳의 키는 읽지 않는다**(HC-236 ⑤). 응답에 `source_line`이 보여도 capability가 그곳을 알리지 않으면 지금처럼 원문 보존이다. 키가 있다는 사실로 capability를 짐작하지 않는다.
- **줄 번호를 행으로 잇는 것은 이 작업이 아니다.** 해시를 Studio가 보관한 바이트와 견주는 것(HC-236, HC-123)은 뒤의 `hbs_project` 작업이다.

## 목표

1. 클라이언트가 `source_locator`를 읽어 네 곳마다 쓸 수 있는지와 이유를 준다.
2. 알리는 곳에서 `source_line`과 `script_sha256`을 타입이 있는 값으로 준다. 꼴이 다르면 형태 오류이고 원문이 남는다.
3. 대역이 그 계약대로 답하는 시나리오를 갖고, 계약 시험이 실제 대역 실행 파일로 확인한다.

## 매니저 결정

1. **wire 키는 HC-236~HC-240의 글자다.** 키 이름, 값의 꼴, 필수·선택, 형태 오류의 범위는 그 행이 정한 대로다. 행에 없는 것은 정하지 않고 멈춰 보고한다.
2. **나눔**
   - 이 작업: 클라이언트(`hbs_hilbench`)의 읽기, 대역의 제안 계약 시나리오, 계약 시험, 접점 7 문서와 대역 README
   - 다음 작업들
     - 모델 계층(`hbs_project`)의 행 잇기: 해시 비교, 줄 번호로 행 찾기, 낡음 표시
     - 화면(UI)
   - `hbs_project`(T093이 고치는 중), `hbs_doc`, `hbs_debug`, `hbs_rpc`는 바꾸지 않는다. 모자라면 멈추고 보고한다.
   - SHA-256을 계산하지 않는다. 클라이언트는 글자를 읽고, 대역은 고정된 가짜 값을 낸다.
3. **사용 가능 여부**(HC-236)
   - CLI capabilities의 `source_locator`를 읽어 네 곳(`inspect`, `progress`, `events`, `results`)마다 사용 가능 또는 사용 불가와 이유를 준다.
   - 키 없음, 값이 객체가 아님, 필수 키 없음·겹침·다른 타입, 모르는 `schema`는 각각 다른 이유다. capabilities 응답은 오류가 아니고 원문은 보존한다.
   - `attached`의 모르는 글자는 보존하고 해석하지 않는다.
   - capabilities는 그 응답을 낸 MCP 서버와 같은 실행 파일의 것이어야 한다(HC-236 ④). 어떻게 묶어 받을지는 네가 정한다. `DebugAvailability`의 방식을 참고한다.
4. **두 값의 꼴**(HC-236)
   - `source_line`: 1 이상의 JSON 정수다. 숫자 글자를 그대로 보관하고 크기를 줄이지 않는다. 0·음수·소수·지수·문자열은 형태 오류다.
   - `script_sha256`: 소문자 16진 64글자 문자열이다. 길이가 다르거나, 대문자이거나, 16진이 아닌 글자가 있으면 형태 오류다.
   - 타입의 모양은 네가 정한다. 두 값은 각자 원문을 잃지 않는다.
5. **네 곳**
   - **검사**(HC-237)
     - 알리면 data의 `script_sha256`과 위치 객체의 `source_line`을 읽는다.
     - 기존 `line`과 따로 둔다. 하나로 다른 것을 채우지 않는다.
     - 형태 오류는 검사 결과 전체의 형태 오류다(지금 규칙과 같다).
   - **진행**(HC-238)
     - 알리면 조회 data의 `source_line`·`script_sha256`을 읽는다.
     - `source_line`이 없으면 "제공 안 됨"이다. `current_tc`·`current_sequence`로 채우지 않는다. `row_reference()`의 뜻은 그대로다.
   - **이벤트**(HC-239)
     - 알리면 data의 `script_sha256`과 원소의 `source_line`을 HC-236의 꼴로 읽는다. 형태 오류는 그 이벤트 응답 전체의 것이다.
     - 알리지 않으면 지금처럼 `source_line`은 원문 보존이다.
     - 원소의 `tc`·`sequence`로 읽은 슬롯(T091)과 `source_line`을 서로 고치지 않는다.
   - **결과**(HC-240)
     - 알리면 RESULT의 헤더는 열 번째 열 `SourceLine`까지 정확히 열 개다. 알리지 않으면 지금의 9열이고, 열 번째 열은 형태 오류다.
     - 어느 헤더를 기대할지는 호출자가 준 사용 가능 여부로 정한다. 헤더를 보고 고르지 않는다.
     - `SourceLine` 셀이 1 이상의 10진 글자(앞자리 0 없음)이면 값이다. 빈 셀이면 "제공 안 됨"이다. 그 밖이면 그 줄의 문제로 원문과 함께 남기고, 아홉 값은 그대로 읽는다.
     - SUMMARY data의 `script_sha256`을 알리는 경우에만 읽는다. 알리지 않으면 지금처럼 `facts.data`의 원문이다.
     - 해석기를 둘 두지 않는다. 지금의 해석기 하나가 기대 헤더를 입력으로 받는 꼴이다(`AGENTS.md` 8절).
6. **근거**
   - 새 값과 그 형태 오류에는 기존 근거 목록에 HC-181·HC-236과 그곳의 행(HC-237~HC-240)이 "제안" 상태로 더해진다.
   - Confirmed로 올리지 않는다. 화면에는 "제안 포함·연동 미검증"으로 드러난다.
7. **대역 시나리오**
   - 이름은 네가 정해 README에 적는다(예: 검사·job·디버그 이벤트 각각의 `-locator` 접미사).
   - **capabilities**: 그 시나리오의 CLI capabilities에 `source_locator`(`schema` 1, 그 시나리오가 붙인 곳의 `attached`)를 싣는다. 기존 시나리오의 capabilities와 응답 바이트는 바꾸지 않는다.
   - **값**
     - 대역은 파일을 읽지 않으므로 `source_line`은 README에 적은 고정 가짜 줄 번호다. 검사 오류마다, 진행의 가짜 슬롯마다, 디버그 이벤트의 명령 이벤트마다 둔다.
     - `script_sha256`은 고정 가짜 값 하나다. 어떤 실제 바이트의 해시도 아니라는 것을 README에 적는다.
   - **결과 요약**: 알리는 시나리오의 `hilbench_result_summary` data에 `script_sha256`을 싣는다. RESULT는 도구로 주지 않는다(HC-216). 결과의 열 번째 열은 클라이언트 쪽 바이트 fixture로만 시험한다.
   - **주입 시나리오**(정상과 따로)
     - capability 값의 깨짐(객체 아님, 필수 키 없음, 모르는 `schema`)
     - `attached`가 일부만인데 알리지 않은 곳의 응답에 같은 이름의 키가 있음(읽히지 않아야 한다)
     - `source_line`의 다른 꼴(0, 음수, 문자열)
     - `script_sha256`의 다른 꼴(대문자, 길이 63)
   - 대역의 경계(R6)는 그대로다. 응답은 가정 행에서 손으로 만들고, 클라이언트의 해석 코드나 타입으로 만들지 않는다. 프로세스를 띄우지 않고 네트워크를 쓰지 않는다.
8. **계약 시험**
   - 지금의 대역↔클라이언트 계약 시험의 방식이다(실제 대역 실행 파일을 띄움).
   - 시험할 것
     - 네 곳의 사용 가능 판정과 각 이유
     - 검사·진행·이벤트·결과 요약에서 값 읽기
     - 주입 시나리오의 각 갈래
     - 알리지 않은 곳의 키가 원문 그대로임
   - RESULT의 열 번째 열은 손으로 쓴 바이트 fixture로 시험한다(T092의 fixture와 같은 방식, README의 표에 더한다).
   - 기존 시나리오의 시험은 뜻을 바꾸지 않고 통과한다.
9. **담당과 리뷰.** 담당은 dev-a(코어·연동)다. 리뷰는 reviewer-hbstudio-2이고 깊이는 전체다. 초안을 쓴 reviewer-hbstudio-1은 리뷰하지 않는다.

## 필독

- `AGENTS.md`(Instruction-Rev 13): 2절, 4절 규칙 3·6, 8절, 9절
- `docs\contracts\proposals\P4-source-row-locator.md` 전부
- `docs\contracts\assumed-contract.md`
  - 새 행 HC-236~HC-240과 HC-181
  - 각 곳의 기존 행: HC-166·HC-197·HC-209·HC-211(검사), HC-220·HC-221(진행), HC-235(이벤트), HC-216·HC-224·HC-225(결과)
- `docs\interfaces\hbs_hilbench.md` 9.3·9.4·10.3·11·13·15절
- `crates\hbs_hilbench_double\README.md`의 MCP 서버, 결과 요약, P1 디버그 시나리오 절
- `docs\architecture\overview.md` 5장(R3, R6)

## 제약

### 수정 가능 경로
- crates/hbs_hilbench/**
- crates/hbs_hilbench_double/**
- docs/interfaces/hbs_hilbench.md

### 이번에 허용하는 보호 경로
- docs/interfaces/hbs_hilbench.md (P4 원본 행 식별자의 절을 더하고, 9.4·10.3·13.4·15절에서 바뀐 사실을 가리키는 문장만 고친다. 앞 작업이 쓴 나머지는 그대로)

### 접점
- 쓰는 접점: 프로세스·JSON-RPC 바닥(접점 10, 그대로), 문서의 CSV 읽기(접점 1 §11, 그대로)
- 제안할 접점: 접점 7에 원본 행 식별자의 사용 가능 판정과 네 곳의 값(더하기). 결과 해석의 기대 헤더 입력(바꾸기. 지금 호출자는 `hbs_hilbench` 안의 시험뿐이다)

### 승인된 의존성 변경
- 없음. 매니페스트와 lock은 바꾸지 않는다.

### 범위 밖
- 모델 계층의 행 잇기와 해시 비교, 화면
- SHA-256 계산
- RESULT를 받는 길(HC-216)
- Batch·include에서 파일을 가리키는 것(P4 열린 질문 3)
- 가정 대장과 제안서의 고치기(매니저의 문서 커밋)

### 그 밖의 제약
- **실제 설치본의 동작이 바뀌지 않는다.** capability가 없으면 네 곳 모두 지금과 같다. 같은 응답 바이트에서 같은 결과와 같은 원문이 나온다는 것을 시험이 단정한다.
- **숨은 fallback이 없다**(FB-1). `line`·`current_tc`·`tc`로 `source_line`을 채우지 않는다. 형태 오류를 "제공 안 됨"으로 바꾸지 않는다.
- **시험**: 실제 hilbench·네트워크·장비·sleep을 쓰지 않는다(TS-6). 대역의 응답 바이트와 기대값은 HC 행과 P4에서 손으로 정한다(TS-5).
- **fixture**: 가짜 명령·가짜 경로·자리표시 값만 쓴다(`AGENTS.md` 3절). 가짜 해시는 명백한 자리표시 값이다.
- **빌드**: gate는 그대로(이제 `-j 2`), gate 밖에서 직접 돌리는 cargo도 `-j 2`다. cargo는 한 번에 하나다. gate와 시험은 PowerShell 도구에서 직접 돌린다.
- 표면의 모양은 네가 정한다. 아래 수용 기준은 관찰되는 결과만 말한다.

## 수용 기준

1. 변경은 수정 가능 경로뿐이다. 매니페스트와 lock이 그대로다. 기존 시험이 뜻을 바꾸지 않고 통과한다. 기존 대역 시나리오의 응답 바이트가 그대로다.
2. **사용 가능 여부**(결정 3)
   - 키 없음, 객체 아님, 필수 키 없음, 겹친 키, 다른 타입, 모르는 `schema`가 각각 다른 이유의 사용 불가다.
   - `attached`가 일부면 그곳만 사용 가능이다.
   - 모르는 글자는 원문으로 남는다.
3. **알리지 않음**(정해진 것): 알리지 않은 곳의 응답에 `source_line`·`script_sha256`이 있어도 타입이 있는 값이 없고, 원문은 지금과 같은 자리에 같은 바이트로 남는다. 대역의 주입 시나리오로 확인한다.
4. **꼴**(결정 4)
   - `source_line`의 1, 큰 정수(u64를 넘는 수 포함)가 글자 그대로 값이다.
   - 0, 음수, 소수, 지수, 문자열, null은 형태 오류이고 필드 경로가 있다.
   - `script_sha256`의 소문자 64글자는 값이다. 대문자, 63·65글자, 16진 밖 글자는 형태 오류다.
5. **네 곳**(결정 5)
   - 검사: 위치 객체의 `source_line`과 `line`이 따로 나온다.
   - 진행: `source_line`이 없으면 "제공 안 됨"이고, `current_tc`·`current_sequence`와 `row_reference()`가 지금과 같다.
   - 이벤트: 알리면 원소의 `source_line`이 값이고, 슬롯(T091)은 그대로다. 알리지 않으면 T087의 원문 보존 시험이 그대로 통과한다.
   - 결과
     - 알리면 10열 헤더가 정상이고 9열 헤더는 형태 오류다. 알리지 않으면 그 반대다.
     - `SourceLine` 셀의 값, 빈 셀, 잘못된 글자가 각각 값, "제공 안 됨", 그 줄의 문제로 나온다. 잘못된 글자의 줄에서도 아홉 값은 읽힌다.
     - SUMMARY의 `script_sha256`이 알리는 경우에만 값이다.
6. **근거**(결정 6): 새 값과 그 형태 오류의 근거 목록에 HC-181·HC-236과 그곳의 행이 "제안"으로 있다. Confirmed가 없다.
7. **대역과 계약 시험**(결정 7·8): README에 시나리오와 고정 가짜 값의 표가 있다. 계약 시험이 실제 대역 실행 파일로 각 갈래를 확인한다. gate의 R6 검사가 통과한다.
8. 접점 문서: 접점 7에 P4의 절이 있다. 9.4·10.3·13.4·15절의 문장이 새 절을 가리킨다.
9. 시험의 수와 시간, gate의 시간을 적는다. gate가 통과한다. 커밋된 변경은 "수정 가능 경로"의 파일뿐이다.

## 추측 금지

- hilbench가 P4를 받아들였다거나 이 꼴이라고 쓰지 않는다(P4 상태: 초안, 미전달).
- `source_line`이 inspect의 `line`이나 HC-166의 줄 번호와 같은 기준이라고 쓰지 않는다.
- 줄 번호만으로 행을 가리킬 수 있다고 쓰지 않는다. 해시가 같은 바이트에서만이다(HC-236).
- 대역의 가짜 해시가 어떤 바이트의 해시라고 쓰지 않는다.
- 여러 줄 셀, Batch·include, FUNC 입력에서의 뜻을 정하지 않는다(P4 열린 질문 1·3·4).

## 보고

- 파일: D:\hbstudio-wt\coord\tasks\T094-row-id-contract\report-r1.md (형식: docs\process\workflow.md 5.2)
- 검증: gate. `. .\ops\env.ps1` 뒤 `powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T094-row-id-contract\brief.md`
- 창의 마지막 줄: `REPORT T094 r1 <커밋> gate=PASS|FAIL`
