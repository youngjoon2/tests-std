# T078 명령 분류의 제안 계약(P11): catalog의 분류·대기 성격·역할·증거 종류 읽기와 대역 시나리오 (`hbs_hilbench`, `hbs_hilbench_double`, 접점 7에 더하기)
- task: T078-classification-contract | assignee: dev-a | worktree: D:\hbstudio-wt\dev-a
- branch: task/T078-classification-contract | base: main@ba6351cc809b921c05d0010b41dc5afcdf865e8e | Instruction-Rev: 12
- 리뷰: reviewer-hbstudio-2 | 리뷰 깊이: 전체

기준 main에는 다음이 있어야 한다.
- 제안서 P11(`docs\contracts\proposals\P11-command-classification.md`)
- 가정 행 HC-226~HC-230(`docs\contracts\assumed-contract.md`). HC-226이 capability와 읽는 규칙, HC-227~HC-230이 키 넷이다. HC-199에 그 예외를 가리키는 문장이 있다

- 명령 지식 공급(T074): 모델 계층의 공급 서비스와 `crates/hbs_project/src/knowledge/`

앞의 둘은 매니저의 문서 커밋으로 먼저 들어간다. 조사는 조율 폴더 `notes\drafts\classification-supply.md`다.

## 문제

1. **불러온 명령 지식에 분류가 없다.**
   - 명령 지식 공급(T074)으로 설치본의 catalog를 불러와도, 명령마다의 분류(Action/Expect/Wait), 대기 성격, 지속 자원·context의 역할, 증거 종류는 "제공 안 됨"이다.
   - 지금의 catalog 계약(HC-199)이 이것을 읽지 않기 때문이다. 문서 01~05에 그 필드가 없다(문서 01 §5).
   - 그래서 슬롯의 대표 시간, 공유 관측 창, 다이어그램의 증거가 실행 파일에서 늘 미확정이다(문서 03 §3의 정직성 규칙대로).
2. **제안 P11**이 catalog에 그 값을 달라고 hilbench에 요청한다. capability `command_classification`이 있을 때만이다. 이 작업은 그 제안 계약을 클라이언트와 대역에 넣는다.
   - 실제 설치본에는 그 capability가 없으므로 동작이 지금과 같다.
   - 대역으로는 문서 03의 시간 모델을 실행 파일에서 볼 수 있게 된다(사용자 점검).
   - 앞선 예: P1 디버그 제어의 대역 상대 계약(DBG-2).
3. **지금 표면**(main의 코드와 대조했다)
   - **접점 5**(`hbs_catalog`): `Command`에 다음 필드가 있다. 각 필드는 상태(알려짐·제공 안 됨·미검증)와 근거를 갖는다. 이 작업은 `hbs_catalog`를 바꾸지 않는다.
     - `kind`(`CommandKind`)
     - `wait_behavior`
     - `roles`
     - `evidence_kind`
   - **접점 7**(`hbs_hilbench`)
     - capabilities의 `features`는 기능 이름 → 원문 값이다(HC-197).
     - catalog 원소의 해석은 HC-199이고, 분류·역할·증거 종류·대기 성격을 읽지 않는다.
     - 가정한 형식은 그 해석 모듈 한 곳에만 있다(R3).
     - catalog 조회의 해석(`Query::Catalog`)은 capabilities를 보지 않는다. 셋을 묶는 것은 `KnowledgeSnapshot::new(capabilities, catalog, kb_status)`이고 그 `catalog()`가 접점 5의 `Catalog`다(접점 7 문서 2절).
     - `KnowledgeSnapshot::new`는 실패하지 않는다(`Self`를 돌려준다).
     - `CatalogReply`의 `commands`는 접점 5의 `Command`다. 원소의 다른 키를 담을 자리가 없다.
   - **명령 지식 공급**(T074): 모델 계층(`crates/hbs_project/src/knowledge/backend.rs`)이 세 조회를 차례로 하고 `KnowledgeSnapshot::new`로 묶어 그 `Catalog`를 프로젝트에 넣는다. 조회가 실패하면 `KnowledgeFailure`(조회 종류, 오류, 설명)를 돌려주고, 상태 항목이 그것을 보인다.
   - **대역**(`hbs_hilbench_double`)
     - 시나리오는 실행 파일 이름의 접미사로 고른다(대역 README).
     - capabilities에 `hbstudio_surrogate`를 싣는다.
     - 응답은 가정 대장에서 만들고, 클라이언트의 해석 코드를 쓰지 않는다(R6).

정해진 것(다시 정하지 않는다)
- **이름이나 글자로 추론하지 않는다.** 분류·역할·증거 종류·대기 성격을 명령 이름, alias, Params 키, lifecycle, effect, KB 본문에서 만들지 않는다(접점 5 문서 2·4절, HC-154).
- **제안 계약은 미검증이다.** 읽은 값에는 P11의 가정 행을 근거로 붙이고, 알려짐이 아니라 미검증으로 둔다(접점 5의 "미검증" 상태, 화면의 "연동 미검증").
- **대역은 대역이다.** 대역에서 온 지식에는 공급 쪽이 "대역"을 늘 보인다(T074). 이 작업은 그 표시를 바꾸지 않는다.

## 목표

1. capabilities에 `command_classification`이 있으면 클라이언트가 catalog 원소의 P11 키를 읽어 접점 5의 네 필드에 넣는다. 없으면 지금처럼 네 필드가 "제공 안 됨"이다.
2. 대역에 새 시나리오 하나가 생긴다. capability와 P11 키를 내고, 문서 03의 예시를 따라갈 수 있는 가짜 명령 집합과 견본 CSV를 둔다.
3. 대역과 클라이언트의 계약 시험이 그 시나리오를 덮는다.
4. 접점 7 문서와 대역 README에 이것을 적는다.

## 매니저 결정

1. **wire 키**: P11과 가정 행 HC-226~HC-230의 글자를 쓴다. 키 이름, 값의 글자, 필수·선택은 그 행이 정한 대로다. 행에 없는 것은 정하지 않고 멈춰 보고한다.
2. **capability가 문을 연다**
   - `features`에 `command_classification`이 없으면 catalog 원소에 P11 키가 있어도 읽지 않는다(지금 동작 그대로). 이유: 실제 설치본의 같은 이름의 키가 다른 뜻일 수 있다.
   - 있으면 읽는다. 그 기능 값은 지금처럼 원문으로 보존한다(HC-197). HC-226 ②에 맞지 않으면(모르는 `schema` 등) 읽지 않는다. 그때 capabilities 응답은 오류가 아니다.
   - **분류는 T074의 경로에서 보인다.** 세 조회 → 스냅샷 생성 → `catalog()`다. 공개 표면을 바꾸면 접점 7 문서에 적는다.
   - **형태 오류가 나올 자리.**
     - capability가 있을 때 P11 값의 형태가 틀리면 catalog 응답 전체가 형태 오류다(HC-226 ④).
     - 지금 표면으로는 이 오류를 낼 곳이 없다. catalog의 해석은 capabilities를 모르고, 스냅샷 생성은 실패하지 않는다.
     - 그래서 capabilities와 catalog를 묶는 생성이 이 오류로 실패할 수 있게 한다. 기존 생성자를 바꾸고, 같은 일을 하는 두 번째 생성자를 남기지 않는다(`AGENTS.md` 8절).
     - T074의 호출 한 곳은 그 실패를 지금의 불러오기 실패(`KnowledgeFailure`, 조회 종류 catalog, 오류 원문)로 돌려준다. 공급의 다른 동작은 바꾸지 않는다.
     - capability가 없으면 지금처럼 늘 성공한다. P11 키의 형태가 틀려도 그렇다(HC-226 ①).
3. **값을 옮기는 규칙**
   - **알려진 글자는 접점 5의 내부 의미로 옮긴다.** 분류는 Action/Expect/Wait, 대기는 Direct/Conditional(최대 대기 키 이름), 역할은 넷, 증거는 셋이다.
   - **모르는 글자**는 `Other(원문)`으로 보존한다.
   - **`"undetermined"`와 키가 없는 것**은 둘 다 그 필드의 "제공 안 됨"이다(HC-226 ⑥). 접점 5의 "제공 안 됨"은 이유를 갖지 않는다. 그 구분을 남기려고 접점 5를 바꾸지 않는다.
   - **역할 목록의 완전함**(`complete`)은 HC-229대로 형태만 확인하고 접점 5에 옮기지 않는다. 완전함을 계산에 쓰는 것은 접점 5를 바꾸는 별도 작업이다.
   - **형태가 틀린 원소**는 지금의 catalog 해석 규칙(HC-196·HC-199)과 같다. 그 응답 전체가 원소의 위치와 발췌를 단 형태 오류다. 나머지로 만든 목록을 내지 않는다.
   - **근거**: 읽은 모든 값의 근거에 HC-226과 해당 키의 행(HC-227~HC-230)을 붙인다.
4. **대역 시나리오**
   - 이름은 네가 정해 README에 적는다(예: `classified`).
   - capability와 P11 키를 낸다. 다른 조회는 정상 시나리오와 같다.
   - **가짜 명령 집합**: 문서 03 §1의 네 규칙, §3의 직접 대기 둘(waitTime 50/WindowTime 100, waitTime 100/WindowTime 0)과 조건 대기, §2·§4의 증거 셋을 견본 CSV에서 따라갈 수 있게 둔다.
     - 이름은 가짜 이름만 쓴다(`AGENTS.md` 3절).
     - 가짜 명령에 대해서만 값을 내고, 그 밖의 명령은 키를 뺀다.
   - **견본 CSV**: 그 명령들로 문서 03 §1·§3의 예시를 쓴 파일 하나를 대역 패키지 안에 둔다.
     - 원문을 손으로 쓴다.
     - 각 행 옆(주석 줄)에 문서의 절과 줄을 적는다.
5. **대역의 경계**(R6, 대역 README)
   - 응답은 가정 대장의 행으로 만든다. 클라이언트의 해석 코드나 타입으로 응답을 만들지 않는다.
   - 대역은 프로세스를 띄우지 않고 네트워크를 쓰지 않는다.
6. **계약 시험**
   - 기존 대역↔클라이언트 계약 시험의 방식으로, 새 시나리오의 catalog를 클라이언트가 읽은 결과를 단정한다. 각 가짜 명령의 네 필드가 기대값이고 상태는 미검증이다.
   - 정상 시나리오(capability 없음)에서는 네 필드가 그대로 "제공 안 됨"이다.
   - capability가 없는데 P11 키가 있는 응답, HC-226 ②의 읽지 않는 경우(모르는 `schema`, 두 번 나온 `schema`), 모르는 글자, `"undetermined"`, 형태가 틀린 원소를 각각 시험한다. 응답 바이트는 시험에 손으로 쓴다.
7. **담당과 리뷰.** 담당은 dev-a(코어·연동)다. 리뷰는 reviewer-hbstudio-2이고 깊이는 전체다. 초안을 쓴 reviewer-hbstudio-1은 리뷰하지 않는다.

## 필독

- `AGENTS.md`(Instruction-Rev 12. 2절, 3절의 fixture 규칙, 4절 규칙 1·3·6, 9절)
- `docs\01_개발_범위와_사용자_경험.md` §5, `docs\03_슬롯_시간_증거_표시.md` §1~§5, `docs\04_CLI_MCP_연동_핵심.md` §1·§2
- `docs\contracts\proposals\P11-command-classification.md`, `P1-debug-control.md`(제안 계약을 대역으로 시험한 예)
- `docs\contracts\assumed-contract.md` HC-154, HC-190, HC-196~HC-199, HC-213, HC-226~HC-230
- `docs\interfaces\hbs_catalog.md` 2절, 2.1절, 2.3절, 4절
- `docs\interfaces\hbs_hilbench.md` 1~8절
- `docs\interfaces\hbs_project.md`의 명령 지식 공급 절(T074)
- `crates\hbs_hilbench_double\README.md`
- `docs\architecture\overview.md` 5장(대역의 의존 규칙)
- `docs\architecture\quality-rules.md` FB-1, TS-1·TS-5·TS-6

## 제약

### 수정 가능 경로
- crates/hbs_hilbench/**
- crates/hbs_hilbench_double/**
- docs/interfaces/hbs_hilbench.md
- crates/hbs_project/src/knowledge/backend.rs (스냅샷 생성의 실패를 불러오기 실패로 잇는 한 곳만. 매니저 결정 2)
- crates/hbs_project/src/knowledge/tests.rs (그 실패의 시험만)

### 이번에 허용하는 보호 경로
- docs/interfaces/hbs_hilbench.md (P11 제안 계약의 절을 더한다. 앞 작업이 쓴 절은 그대로)

### 접점
- 쓰는 접점: 명령 지식(접점 5의 네 필드와 상태·근거), 모델 계층의 명령 지식 공급(T074의 실패 갈래)
- 제안할 접점: 접점 7에 P11 제안 계약의 읽기

### 승인된 의존성 변경
- 없음. 매니페스트와 lock은 바꾸지 않는다.

### 범위 밖
- `hbs_catalog`, `hbs_plan`, 화면의 변경. `hbs_project`는 결정 2의 한 곳과 그 시험뿐이다
- MCP의 catalog 조회(지금 클라이언트에 없다)
- 프로필(P9)별 값
- 가정 대장과 제안서의 고치기(매니저의 문서 커밋)

### 그 밖의 제약
- **실제 설치본의 동작이 바뀌지 않는다.** capability가 없으면 지금과 같은 결과다. 이것을 시험이 단정한다.
- **숨은 fallback이 없다.** 읽지 못한 값을 기본 분류로 바꾸지 않는다(FB-1).
- **fixture.** 견본 CSV와 응답 바이트에 실제 장비 값, 명령 이름, 사용자 환경 정보를 넣지 않는다. 가짜 이름만 쓴다(`AGENTS.md` 3절).
- **시험**
  - 시험은 실제 hilbench, 네트워크, 장비, sleep을 쓰지 않는다(TS-6).
  - 기대값은 P11·가정 행과 문서 03에서 손으로 계산한다(TS-5).
- **빌드.** gate는 `tools\gate.ps1`을 바꾸지 않고 그대로 돌린다(그 안의 `-j 4`). gate 밖에서 직접 돌리는 cargo는 `-j 2`다(이 PC에서 다른 큰 프로그램이 돌고 있어 메모리를 아낀다). cargo는 한 번에 하나다. gate와 시험은 PowerShell 도구에서 직접 돌린다.
- 해석의 모양은 네가 정한다. 아래 수용 기준은 관찰되는 결과만 말한다.

## 수용 기준

1. capability가 없는 catalog 응답(정상 시나리오와 손으로 쓴 바이트)에서 네 필드가 "제공 안 됨"이다. P11 키가 들어 있어도 같다.
2. capability가 있는 응답에서 가짜 명령마다 네 필드가 P11의 값이고, 상태는 미검증이며, 근거에 HC-226과 해당 키의 행이 있다. T074의 경로(`KnowledgeSnapshot::new` → `catalog()`)로 읽은 결과다.
3. 모르는 글자는 `Other(원문)`, `"undetermined"`와 키 없음은 "제공 안 됨"이다. HC-226 ②에 맞지 않는 capability면 읽지 않고, capabilities는 성공이다.
4. 형태가 틀린 원소
   - capability가 있고 P11 값의 형태가 틀린 원소가 있으면, 응답 전체가 형태 오류이고 원소의 위치와 발췌가 있다.
   - T074의 경로로 불러오면 catalog 조회의 불러오기 실패로 보인다(모델 계층의 시험).
   - 같은 바이트를 capability 없이 주면 성공하고, 네 필드는 "제공 안 됨"이다.
5. 대역의 새 시나리오가 capability와 P11 키를 내고, 계약 시험이 클라이언트로 읽은 결과를 단정한다.
6. 대역 README에 견본 CSV의 표가 있다: 행마다 쓴 가짜 명령, 그 명령의 네 값, 따라가는 문서 03의 예(절과 줄)
   - 대역의 dev 의존은 `hbs_hilbench`·`hbs_catalog`뿐이다(gate의 dev-only 규칙 2). 그래서 이 작업은 계획 계산(`hbs_plan`)을 시험하지 않는다.
   - 화면에서 문서 03의 값이 나오는지는 사용자 점검이다(결정 4, 기준 9).
7. 대역이 클라이언트의 해석 코드에 의존하지 않는다(gate의 구조 검사).
8. 접점 7 문서에 P11 절이 있다. 적을 것: capability, 키와 옮기는 규칙, 미검증, 실제 설치본에서는 동작이 그대로라는 것, 가정하면 안 되는 것. 가정하면 안 되는 것에는 적어도 다음이 든다.
   - 대역의 분류가 실제 명령의 분류다
   - capability가 없으면 분류가 없다는 뜻이다(정보가 없을 뿐이다)
9. 보고서에 사용자 점검의 순서를 적는다. 대역 실행 파일의 복사 이름, 설정 1번, 견본 CSV를 열고 슬롯 화면과 다이어그램에서 볼 것이다. 실행은 K와 조립 2차가 병합된 뒤다.
10. gate가 통과한다. 커밋된 변경은 "수정 가능 경로"의 파일뿐이다.

## 추측 금지

- hilbench가 P11을 받아들인다거나, 같은 키 이름을 쓴다고 쓰지 않는다.
- 명령별 예외(문서 03 §4)를 이 키로 다 나타낼 수 있다고 쓰지 않는다.
- 대역의 시간 모델 화면이 실제 실행과 같다고 쓰지 않는다(HC-151~HC-153의 가정 위에 있다).

## 보고

- 파일: D:\hbstudio-wt\coord\tasks\T078-classification-contract\report-r1.md (형식: docs\process\workflow.md 5.2)
- 검증: gate. `. .\ops\env.ps1` 뒤 `powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T078-classification-contract\brief.md`
- 창의 마지막 줄: `REPORT T078 r1 <커밋> gate=PASS|FAIL`
