# T092 RESULT 파일 읽기: 결과 행을 원문 그대로 (`hbs_hilbench`)
- task: T092-result-read | assignee: dev-a | worktree: D:\hbstudio-wt\dev-a
- branch: task/T092-result-read | base: main@90952884b0b3af4f9058135c329f023d6d3bdcb5 | Instruction-Rev: 13
- 리뷰: reviewer-hbstudio-2 | 리뷰 깊이: 전체

기준 main에는 T091(hilbench 글자를 `hbs_hilbench` 한 곳으로)이 있어야 한다. 같은 `hbs_hilbench`의 wire 모듈을 고친다.

나눔: TIMING은 컬럼이 문서에 없어(HC-176, Q-36) 지금 읽을 수 없다. 그래서 이 작업은 RESULT 하나다. 결과 행을 실행 당시 행에 잇는 것과 화면은 뒤의 `hbs_project`·UI 작업이다.

## 문제

1. **결과 행을 읽을 수 없다.**
   - 문서 05 §5의 읽는 차례는 job 상태 → SUMMARY → RESULT → TIMING → 증거다(L68~L72).
   - 앞의 둘은 있다: job 조회(접점 7 문서 10절), SUMMARY(11절, T041).
   - RESULT는 "실패 TC/Sequence/명령·Details/ReasonCode"를 보는 곳이다(L70, HC-116). 그런데 해석기가 없다. 접점 7 문서 11.4절이 "RESULT 바이트 해석기 … 는 없다(결정 B)"고 적었다.
2. **받는 길도 아직 없다.**
   - RESULT를 주는 도구는 가정하지 않았다(HC-216).
   - 결과 폴더와 파일 경로를 응답의 어느 필드에서 얻는지도 미정이다(HC-177).
   - HC-225는 "바이트를 받으면 이렇게 읽는다"까지만 정했다. 이 작업이 그 해석기다. 받는 길은 범위 밖이다.
3. **지금 표면**(main의 코드와 접점 문서로 대조했다)
   - `ResultSummary.unavailable`에는 늘 `ResultRows`·`Timing` 등 여섯 종류가 `NoRetrievalToolAssumed`로 들어 있다(접점 7 문서 11.4절).
   - CSV 읽기 규칙(HC-146)은 `hbs_doc`에 있다.
     - 공개 표면: `Document::parse`, `header()`, `lines()`(물리 행과 Blank·Comment·Header·Data·Unresolved), `rows()`. `Row.cells`의 `Cell::decoded`·`span`도 공개다.
     - 헤더 정책(접점 1 문서 4절): 첫 셀이 알려진 이름이면 헤더 후보다. 이름이 다르면 진단과 원문을 남기고, 아래 데이터는 원문 셀까지만 읽는다.
     - 토큰화 함수 자체는 crate 안에만 있다.
   - `hbs_hilbench`는 `hbs_doc`에 의존하지 않는다. gate의 의존 방향표는 이 의존을 허용한다(`hbs_hilbench = 순수 + hbs_rpc`).
   - 행 찾기(접점 1 문서 9.1절)는 `ExternalReference { tc, sequence, command }`에 **CSV 인용을 푼 글자**를 받는다. 번호 읽기와 둘레 공백 판정은 행 찾기가 한다(9.2절).
   - 외부 `csv` 크레이트는 기각됐다(무손실 불가, `dependencies.md`).

정해진 것(다시 정하지 않는다)
- **RESULT의 모양**: 헤더는 HC-124의 아홉 컬럼 `TC#,Sequence,Command,Parameters,WindowTime,Description,Details,Result,ReasonCode`이다. 다르면 형태 오류이고 원문을 보인다(HC-225).
- **값은 원문 그대로다**: `Result`·`ReasonCode`·`Details`를 판정이나 증거로 바꾸지 않는다(HC-125~127). `Parameters`는 입력의 `Params`와 다른 컬럼이다(HC-124).
- **행 대응은 행 찾기에 맡긴다**: (`TC#`, `Sequence`, `Command`)로 접점 1의 행 찾기를 쓴다. 여럿이 맞으면 "모호"다(문서 05 §6 L91). 잇는 일은 뒤의 모델 작업이다.

## 목표

1. `hbs_hilbench`가 RESULT 바이트를 읽어 헤더 판정, 행마다 아홉 셀의 글자와 원문 위치, 깨진 줄, 완전하다고 볼 수 없는 이유를 준다.
2. 뒤의 행 잇기 작업이 셀 글자를 그대로 행 찾기에 넘길 수 있다.
3. RESULT 한 파일만으로 PASS·실패·미실행·완전함을 말하지 않는다.

## 매니저 결정

1. **입력과 범위**
   - 입력은 호출자가 준 RESULT 바이트다. 이 작업에는 파일 IO, 경로, 도구 호출이 없다.
   - 출력은 어느 job·결과 폴더의 파일인지 주장하지 않는다(HC-122·HC-177). 잇는 것은 호출자의 몫이다.
   - SUMMARY 경로(T041)는 그대로다. `ResultSummary.unavailable`의 `ResultRows`도 그대로 `NoRetrievalToolAssumed`다. 도구로 받는 길은 여전히 없기 때문이다.
   - TIMING, TRACE, snapshots, BLF, BATCH_SUMMARY는 읽지 않는다. 실측 시간은 계속 "미확인"이다(문서 05 §7 L98).
2. **CSV 읽기는 `hbs_doc`와 하나다**
   - RESULT는 입력 CSV와 같은 규칙으로 읽는다(HC-225 → HC-146). 두 번째 토큰화를 만들지 않는다(`AGENTS.md` 8절).
   - 나누는 방법은 네가 정한다.
     - 지금의 공개 표면(`Document::parse`와 `header`·`lines`·`rows`의 셀)으로 되는지 먼저 본다.
     - 모자라면 `hbs_doc`에 형식에 묶이지 않는 셀 읽기를 더하는 접점 1 추가를 제안한다. `Document`의 동작과 기존 시험은 그대로다.
   - `hbs_doc`의 **입력 전용 뜻**(입력 헤더 정책의 진단, 슬롯, `Reading<u64>`, Params 쌍, `-`의 뜻)을 RESULT의 사실로 내지 않는다. RESULT에서 쓰는 것은 줄과 셀의 경계, 인용을 푼 글자, 원문 위치, 미확정 사유뿐이다.
   - 맨 앞 BOM, 줄바꿈 종류, 열린 인용의 처리는 입력과 같다.
   - **UTF-8이 아닌 바이트**는 변환하지 않고 형태 오류다. RESULT의 인코딩은 문서에 없다(HC-186은 TC 파일의 가정이다). 가정 행에 적을 문장을 보고서에 제안한다.
3. **헤더**
   - 아홉 이름과 순서가 정확히 같을 때만 정상이다. 대소문자, 순서, 빠짐, 더함, `Params`로 적힌 넷째 컬럼은 모두 형태 오류다.
   - 형태 오류에는 헤더 원문과 어느 자리가 다른지가 있다. 그때 행의 셀은 원문까지만 주고, 컬럼에 잇지 않는다.
   - 헤더를 찾지 못하면(빈 바이트, 주석·빈 줄뿐) 형태 오류다.
   - 아홉 이름과 RESULT 형식의 글자는 wire 모듈에만 있다(`AGENTS.md` 4절 규칙 3).
4. **행**
   - 데이터 행마다 다음을 파일 순서대로 준다.
     - 아홉 셀의 인용을 푼 글자. 다듬지 않는다(둘레 공백, `-`, 빈 셀 그대로).
     - 셀과 행의 원문 범위, 물리 행 번호
   - **번호를 읽지 않는다.** `TC#`·`Sequence`는 글자다. 번호 읽기는 행 찾기가 한다(HC-149, 중복 금지).
   - **`Result`·`ReasonCode`·`Details`**는 글자뿐이다.
     - 값 집합이 미정이다(HC-225).
     - PASS·FAIL·미실행·준비 실패 같은 값이나 갈래를 만들지 않는다.
     - `Details`의 `Executed=No`를 미실행으로 읽지 않는다(HC-126). `Details`를 `;`나 `=`로 나누지 않는다.
   - **`Parameters`**는 셀 글자다. 쌍으로 나누지 않는다. 나누는 일은 보이는 작업이 HC-150의 규칙으로 할 일이다.
   - **`WindowTime`**은 셀 글자다. 실측 시간이 아니고, RESULT에서의 뜻(입력을 옮긴 값인지)도 미정이다. 시간 값으로 바꾸지 않는다.
   - **깨진 줄**은 버리거나 고치지 않는다. 원문과 사유를 함께 준다.
     - 셀 수가 아홉이 아님, 인용의 자리 오류, 열린 인용, 그 뒤의 미확정 구역
     - 그 행의 셀을 컬럼에 잇지 않는다.
   - **헤더 뒤의 주석·빈 줄처럼 보이는 줄**도 버리지 않는다. 행이 아닌 줄로 원문과 함께 준다. RESULT에 주석이 있는지는 문서에 없다.
5. **완전하다고 볼 수 없는 이유**
   - 해석 결과는 이유 목록을 갖는다. 모양은 네가 정한다(T041의 `SummaryLimitation`을 참고).
   - **늘 들어가는 것**
     - 행의 수·순서와 입력 행·실행 TC의 대응이 미정이다(HC-175·HC-225). 행 수는 실행 TC 수가 아니다.
     - 보고가 완료됐는지는 이 파일에 없다. SUMMARY의 `reporting_complete`·`files.*.exists`와 함께 봐야 한다(HC-121).
   - **경우에 따라 들어가는 것**: 행 없음(헤더만), 깨진 줄 있음, 파일 끝까지 열린 인용, 행이 아닌 줄 있음
     - "행 없음"은 실패 없음도 PASS도 아니다(HC-113).
     - 파일 끝의 열린 인용을 "잘림"이라고 단정하지 않는다.
   - 이유의 순서는 판정 순서가 아니다. 목록이 비면 완전하다는 뜻으로 쓰지 않는다(늘 들어가는 둘이 있다).
6. **근거**
   - 해석 결과와 형태 오류는 근거 목록(`ContractId`)을 갖는다.
   - 들 것: 문서 명시 HC-116·124~128과, 가정 HC-146·175·225. 인코딩 판단에 기대면 그 근거도 든다.
   - Confirmed로 올리지 않는다. 화면에는 "연동 미검증"으로 드러난다.
7. **fixture**(뒤의 행 잇기 작업이 쓴다)
   - `crates\hbs_hilbench\fixtures\` 아래에 손으로 쓴 가짜 RESULT 바이트를 두고 README에 하나씩 적는다.
   - 들 것
     - 문서 05 §6 L83~L84의 예시
     - 한 슬롯에 같은 명령이 되풀이되는 행(L91의 모호)
     - 쉼표·`""`·한글·BMP 밖 글자가 든 인용 셀, 둘레 공백 셀
     - BOM과 CRLF
     - 헤더만 있는 파일
     - 넷째 컬럼이 `Params`인 헤더, 순서가 바뀐 헤더
     - 셀 수가 틀린 행, 파일 끝의 열린 인용
   - 바이트 성질(BOM, CRLF, 끝 줄바꿈 유무)을 확인하는 시험을 둔다(`AGENTS.md` 6절).
   - 실제 장비 값·DUT 값을 넣지 않는다(문서 05 §7 L99). 예시값과 명백한 가짜 값만 쓴다.
8. **규칙 3의 확인**: T091이 보고서에 적은 두 확인 명령을 이 브랜치에서 다시 돌려 출력을 붙인다. wire 모듈에 더한 글자 때문에 `hbs_project`와의 겹침이 새로 생기면 위치와 판정을 적는다(`hbs_project`는 이 작업에서 바뀌지 않는다).
9. **담당과 리뷰.** 담당은 dev-a(코어·연동)다. 리뷰는 reviewer-hbstudio-2이고 깊이는 전체다. 초안을 쓴 reviewer-hbstudio-1은 리뷰하지 않는다.

## 필독

- `AGENTS.md`(Instruction-Rev 13): 2절, 4절 규칙 3, 6절, 8절, 9절
- 문서 05 §4~§7 전부(L57~L101)
- `docs\contracts\assumed-contract.md`
  - 문서 명시: HC-111~128
  - 가정: HC-146·149·174~177·186·216·223~225
  - 열린 질문의 TIMING·ReasonCode 줄
- `docs\interfaces\hbs_hilbench.md` 11절(T041 결과 요약)과 T091이 고친 절
- `docs\interfaces\hbs_doc.md` 2~4절, 9.1~9.2절
- `docs\architecture\dependencies.md`의 `csv` 기각 줄
- `docs\architecture\quality-rules.md`의 시험 규칙(TS)

## 제약

### 수정 가능 경로
- crates/hbs_hilbench/**
- crates/hbs_doc/** (결정 2에서 접점 1 추가를 고를 때만)
- docs/interfaces/hbs_hilbench.md
- docs/interfaces/hbs_doc.md (결정 2에서 접점 1 추가를 고를 때만)
- Cargo.lock

### 이번에 허용하는 보호 경로
- crates/hbs_hilbench/Cargo.toml (`[dependencies]`에 `hbs_doc.workspace = true` 한 줄)
- Cargo.lock (`hbs_hilbench`의 의존 목록에 `hbs_doc`이 더해지는 것만)
- docs/interfaces/hbs_hilbench.md (RESULT 읽기의 새 절. 11.4절의 "RESULT 바이트 해석기 … 없다" 문장은 새 절을 가리키게 고친다. 다른 절은 그대로)
- docs/interfaces/hbs_doc.md (접점 1 추가를 고를 때만, 새 절 하나)

### 접점
- 쓰는 접점: 문서(접점 1, 읽기 쪽)
- 제안할 접점: 접점 7에 RESULT 읽기(더하기). 결정 2에서 고르면 접점 1에 형식에 묶이지 않는 셀 읽기(더하기)

### 승인된 의존성 변경
- `hbs_hilbench` → `hbs_doc`(워크스페이스 경로 의존. 외부 크레이트 없음)

### 범위 밖
- RESULT를 받는 길: 도구, 응답 필드의 경로, 파일 고르기
- 결과 행을 실행 당시 행에 잇기, 결과 화면(뒤의 `hbs_project`·UI 작업)
- TIMING·TRACE·snapshots·BLF·BATCH_SUMMARY의 내용
- SUMMARY 경로(T041)와 `ResultSummary`의 변경
- 대역(`hbs_hilbench_double`). RESULT를 주는 도구가 없으니 대역도 주지 않는다
- 가정 행의 고치기(매니저의 문서 커밋. 보고서에 제안만)

### 그 밖의 제약
- **원문이 단일 원천이다**: 해석 결과가 내는 줄 범위(헤더, 행, 깨진 줄, 행이 아닌 줄, BOM)를 순서대로 이으면 입력 바이트 전체다. 속성 시험으로 확인한다(`AGENTS.md` 9절).
- **비용**: 해석은 입력 크기에 선형이다. 시험의 입력은 작게 둔다. 입력 크기에 비례해 메모리를 크게 쓰는 시험을 만들지 않는다(`AGENTS.md` 5절).
- **빌드**: gate는 그대로(이제 `-j 2`), gate 밖에서 직접 돌리는 cargo도 `-j 2`다. cargo는 한 번에 하나다. gate와 시험은 PowerShell 도구에서 직접 돌린다.
- 시험에서 hilbench, 네트워크, 장비, 파일 읽기를 쓰지 않는다. 바이트는 시험 코드나 fixture의 `include_bytes!`로 준다.
- 타입과 함수의 모양은 네가 정한다. 아래 수용 기준은 관찰되는 결과만 말한다.

## 수용 기준

1. 변경은 수정 가능 경로뿐이다. 매니페스트 변경은 허용한 한 줄과 lock의 그 의존뿐이다. 기존 시험(T041 결과 요약, `hbs_doc` 전부)이 뜻을 바꾸지 않고 통과한다.
2. 헤더(결정 3)
   - 아홉 이름이 정확하면 정상이다. 모든 셀을 인용한 헤더도 입력 규칙대로 정상이다(HC-146).
   - 넷째가 `Params`, 순서 바뀜, 대소문자 다름, 하나 빠짐·더함, 빈 바이트는 각각 형태 오류다. 오류에 헤더 원문과 다른 자리가 있다.
   - UTF-8이 아닌 바이트는 형태 오류이고 바이트를 바꾸지 않는다.
3. 행(결정 4)
   - 문서 05 §6의 예시 행이 아홉 셀의 글자로 나온다: `Details`는 `Executed=No; Received=No`, `Result`는 `Fail`, `ReasonCode`는 `NO_FRAME_TIMEOUT`. 판정·미실행·실패 같은 갈래 값은 없다.
   - 둘레 공백, `-`, 빈 셀, `""`, 한글, BMP 밖 글자, u64를 넘는 수가 글자 그대로다.
   - 같은 명령이 되풀이된 행은 파일 순서대로 따로 나온다.
4. 깨진 줄(결정 4): 셀 수가 틀린 행, 인용 자리 오류, 열린 인용과 그 뒤 구역, 헤더 뒤의 주석·빈 줄처럼 보이는 줄이 각각 원문과 사유로 나온다. 버려지는 줄이 없다(그 밖의 제약의 속성 시험).
5. 이유(결정 5)
   - 늘 들어가는 둘이 모든 정상 해석에 있다.
   - 헤더만 있는 파일은 "행 없음"이 더해진다.
   - 깨진 줄·열린 인용·행이 아닌 줄이 있으면 각각 더해진다.
6. 근거(결정 6): 해석 결과와 형태 오류에 근거 목록이 있다. Confirmed인 것이 없다.
7. fixture(결정 7): README에 있고, 바이트 성질 시험이 있다. 실제 장비·DUT 값이 없다.
8. CSV가 하나다(결정 2): `hbs_hilbench`에 RESULT를 위해 따옴표·쉼표·줄바꿈을 직접 훑는 코드가 없다. 접점 1을 더했다면 `Document`의 기존 시험이 그대로 통과한다.
9. 규칙 3(결정 8): 두 확인 명령의 출력이 보고서에 있다. 새 겹침이 있으면 위치와 판정이 적혀 있다.
10. 접점 문서: 접점 7에 RESULT 읽기의 절이 있다. 11.4절의 문장이 새 절을 가리킨다. 접점 1을 더했다면 그 절이 있다.
11. 시험의 수와 시간, gate의 시간을 적는다. gate가 통과한다. 커밋된 변경은 "수정 가능 경로"의 파일뿐이다.

## 추측 금지

- `Result`의 값(`Fail` 밖), `ReasonCode` 목록, `Details`의 문법을 정하지 않는다(HC-225 미정, Q-35).
- RESULT의 행이 실패 행만인지, 모든 명령의 행인지, 실행 순서인지 쓰지 않는다(HC-175 미정).
- 결과의 n번째 행을 입력의 n번째 행에 대응시키지 않는다(접점 1 문서 9.1절).
- RESULT의 `WindowTime`을 실측이나 계획 시간이라고 쓰지 않는다.
- 이 해석기가 실제 hilbench의 RESULT로 확인됐다고 쓰지 않는다. fixture는 가짜이고, 예시는 "구조 설명용"이다(문서 05 §6 L87).

## 보고

- 파일: D:\hbstudio-wt\coord\tasks\T092-result-read\report-r1.md (형식: docs\process\workflow.md 5.2)
- 검증: gate. `. .\ops\env.ps1` 뒤 `powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T092-result-read\brief.md`
- 창의 마지막 줄: `REPORT T092 r1 <커밋> gate=PASS|FAIL`
