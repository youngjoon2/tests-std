# T099 hilbench 검사 서비스 1차: 저장된 파일의 검사, revision에 묶은 결과, 행 잇기 (`hbs_project`)
- task: T099-inspect-service | assignee: dev-a | worktree: D:\hbstudio-wt\dev-a
- branch: task/T099-inspect-service | base: main@778cabdfb1bcf99f7cdf7c768ee68ed6fe2760e6 | Instruction-Rev: 13
- 리뷰: reviewer-hbstudio-2 | 리뷰 깊이: 전체
- 판: v2(2026-11-18). v1과 다른 것은 수정 가능 경로 두 줄(`crates/hbs_hilbench/**`, 접점 7 문서)과 보호 경로 한 줄뿐이다(r1 막힘, fix-r2, 결정 기록 52).

기준은 T098(결과·검사의 행 잇기)을 병합한 main이다. 이 초안은 main 937e097의 코드와 접점 문서(접점 7 문서 9절, 접점 2 문서 9·10.4·10.6·15.11·16.1절, T098 지시서)와 대조했다.

## 문제

1. **모델에 hilbench 검사 서비스가 없다**(LINT-1~3, AC-2.5, AC-4.3)
   - 클라이언트에는 검사가 있다: `Session::inspect(path)`가 `InspectPending`을 주고, 결과는 `InspectResponse { request, outcome, Message, contracts }`다(접점 7 문서 9.1~9.3절).
   - 그것을 부르고, 요청 당시 revision에 묶어 보관하고, 낡음을 보이고, 행에 잇는 곳이 모델에 없다. 그래서 문제 목록 화면을 만들 수 없다.
2. **한 작업 폴더에는 MCP 세션이 하나다.**
   - "호출자는 작업 폴더마다 한 Session을 보관하고 검사와 job에 같이 쓴다. 같은 작업 폴더로 중복 connect하지 않는 것은 모델 계층의 책임이다"(접점 7 문서 9.1절, HC-168, Q-11).
   - 그 세션은 지금 실행 모델(`RunModel`)이 가진다. 연결은 사용자 동작 `connect(executable)`이다(접점 2 문서 9.1절).
3. **지금 표면**(main 937e097과 대조했다)
   - **세션·준비**: `SessionReady.inspect`는 검사 도구를 쓸 수 있는지와 이유다. 검사 도구가 없어도 job 도구는 쓴다.
   - **검사 호출**
     - `Session::inspect(path)`는 준비 전, 검사 사용 불가, 작업 폴더 밖이나 잘못된 경로면 보내기 전에 `Unavailable`이다(9.2절).
     - 응답 future는 세션을 빌리지 않는다. 사건 스트림은 호출자가 계속 구동한다(9.1절. 실행 모델의 `EventDriver`가 이미 구동한다).
   - **결과**
     - `InspectOutcome`은 Inspection, Envelope, ToolFailure, Invalid, Mcp이다.
     - `Inspection`은 errors(Text 또는 Location, 순서·중복 유지), `InspectTruncation`(Truncated, NotTruncated, Unknown), command_samples(원문), `limitation()`이다(9.3절).
   - **실행 모델**
     - `start_availability(disk, document)`는 저장본 일치·바깥 변경·연결·기능을 판정한다.
     - `RunService::execute`는 조작을 차례로 처리한다. 한 조작이 응답을 기다리면 뒤의 조작도 기다린다(10.6절).
     - 취소는 보내기(`request_cancel`)와 받기(`finish_cancel`)를 나눠 job 조회와 함께 구동한다(9.1절).
   - **형식 실행**: `authoring_start_availability`는 dirty면 UnsavedSource, 계획 오류면 NoPlan, 산출물이 Matches가 아니면 Artifact다(15.11절). 형식 문서의 생성 CSV에는 편집·반영이 거절된다(15절).
   - **디버그의 지식 판정**: capability는 지식 공급의 것이고, 연결한 실행 파일과 다르면 `ExecutableMismatch { knowledge, connected }`다(16.1절).
   - **결과 보관 자리**: `RevisionBound<T> { stamp, value }`는 freshness를 조회해도 값을 지우지 않는다(10.4절).
   - **행 잇기**: T098이 검사 응답·검사한 바이트·P4 판정으로 검사 오류를 잇는 핵심을 준다.

정해진 것(다시 정하지 않는다)
- **검사는 저장된 파일이 대상이다.** 저장하지 않은 편집이 있으면 그 사실을 드러내고 "저장 후 검사"로 진행한다. 숨은 자동 저장은 없다(I9, 계획 5.3, `ux.md` 4절·8절 9).
- **Studio 검사와 hilbench 검사를 섞지 않는다**(LINT-1, 문서 02 §6).
- **검사 결과는 문서 revision에 묶고, 낡은 결과를 구분한다**(문서 02 §5 L87, DOC-8).
- **errors는 문자열이거나 위치 객체이고 잘릴 수 있다. inspect는 제한된 정적 검사다**(문서 02 §5 L86, 문서 04 §3 L44~45, LINT-2).
- **응답 유실은 다시 보내지 않는다**(FB-6).

## 목표

1. 열린 문서 하나를 hilbench로 검사하라는 요청을 보낼 수 있고, 안 되면 이유가 나온다.
2. 결과가 요청 당시 revision과 검사한 바이트에 묶여 원문 그대로 남고, 지금 문서와의 낡음이 보인다.
3. 검사 오류가 T098의 핵심으로 행에 이어지고, 화면이 그것을 프로세스 없이 시험할 수 있다.

## 매니저 결정

1. **세션은 실행 모델의 것을 쓴다**
   - 검사는 실행 모델이 가진 그 세션으로 보낸다. 검사 서비스가 따로 connect하지 않는다. 연결이 없으면 "사용 불가(연결 안 됨)"이고, 연결은 지금처럼 사용자 동작이다.
   - **보내기와 받기를 나눈다.** 검사 응답을 기다리는 동안에도 job 조회·취소·다른 실행 조작이 막히지 않는다. 반대로 job 조작이 검사 응답 처리를 막지 않는다. 모양은 네가 정한다(`request_cancel`·`finish_cancel`을 참고).
   - 다시 연결하면(이전 세션 회수) 이전 세션에서 기다리던 검사는 그 세션의 결과(응답 또는 전송 종료)로 끝난다. 새 세션으로 다시 보내지 않는다.
2. **대상과 저장**
   - 검사할 수 있는 것은 저장본과 같은 문서뿐이다.
     - dirty면 "사용 불가(저장하지 않은 편집 있음: 저장 후 검사)"다.
     - 디스크가 문서와 다르면(바깥 변경) 그 사실로 사용 불가다. 판정은 `start_availability`의 저장본 일치·바깥 변경과 같은 규칙이다. 두 번째 판정을 만들지 않는다.
   - **저장은 사용자의 명시적 동작으로만 한다.** "저장 후 검사"를 한 동작으로 둘지, 저장과 검사 둘로 둘지는 네가 정한다. 어느 쪽이든 검사가 스스로 저장하지 않는다.
   - 요청할 때 디스크의 바이트를 붙잡는다. 그것이 결과의 "검사한 바이트"이고 행 잇기의 입력이다. 그 뒤 파일이 바뀌어도 결과의 바이트는 그대로다.
   - 보낸 뒤 hilbench가 읽기 전에 파일이 바뀌었는지는 알 수 없다. 그렇게 적는다(9.6절과 같다).
3. **저작 형식(`.hbtc`)**
   - 형식 문서는 생성 CSV를 검사한다. 조건은 형식 실행의 시작 조건과 같다: dirty면 UnsavedSource, 계획 오류면 NoPlan, 산출물 관찰이 Matches가 아니면 Artifact(관찰 그대로). 두 번째 판정을 만들지 않는다.
   - 검사한 바이트는 생성 CSV의 디스크 바이트다. 결과에 형식 원천의 경로와 바이트도 함께 둔다(15.11절의 실행 기록과 같은 꼴).
   - 형식 원천의 줄로 잇는 것은 범위 밖이다(AC-F.3).
4. **사용 불가의 이유**
   - 화면이 요청 전에 읽을 수 있다.
   - 이유: 연결 없음·끊김(연결 상태 그대로), 검사 도구 사용 불가(`SessionReady.inspect`의 이유와 목록 원문), 경로(작업 폴더 밖 등 `Session::inspect`의 이유 그대로), 저장하지 않은 편집, 바깥 변경, 형식 조건, 같은 문서의 검사가 진행 중
   - 이유를 바꾸거나 합치지 않는다. 다른 길(CLI 검사 등)로 대신하지 않는다(FB-4).
5. **결과의 보관과 낡음**
   - 결과는 요청 당시의 `RevisionStamp`에 묶는다(`RevisionBound`). 결과 갈래(`InspectOutcome`), 원래 `Message`, 요청 기록, 검사한 바이트, 근거를 그대로 둔다.
   - 낡음은 그 문서의 지금 stamp로 본다. 낡아도 결과를 지우거나 바꾸지 않는다.
   - 문서마다 마지막 결과 하나와 진행 중인 요청 하나를 둔다. 새 결과가 오면 앞의 결과를 바꾼다. 같은 문서의 검사가 진행 중이면 새 요청은 이유와 함께 거절한다. 줄을 세우지 않는다.
   - 응답 없이 전송이 끝나면 "결과 불명"(원래 오류)이다. 다시 보내지 않는다.
   - 결과는 메모리에만 둔다. 앱을 다시 열면 없다. 그렇게 적는다.
6. **오류와 잘림**
   - errors의 순서·중복·원문을 지킨다. 문자열 오류는 글자 그대로, 위치 객체는 원문과 알려진 값이다.
   - 잘림은 `Truncated`, `NotTruncated`, `Unknown` 셋 그대로다. `NotTruncated`도 검사가 완전하다는 뜻이 아니다.
   - `limitation()`(제한된 정적 검사, 필수값·build·HW 준비를 보장하지 않음, Batch는 참조를 따라가지 않음)을 결과마다 둔다(HC-086).
   - command_samples는 원문이고 해석하지 않는다(HC-087).
   - Envelope(busy·모르는 code), ToolFailure, Invalid, Mcp는 각자의 갈래와 원문 그대로다.
7. **행 잇기**
   - 성공한 검사의 오류는 T098의 핵심으로 검사한 바이트에 잇는다. 지금 문서의 행은 T098의 규칙대로 바이트가 같을 때만이다.
   - P4 판정(`Inspect` 자리)은 지식 공급의 capabilities로 정한다. 지식의 실행 파일과 연결한 실행 파일이 같을 때만 쓴다(16.1절의 `ExecutableMismatch`와 같은 규칙).
   - 다르거나 지식이 없으면 "판정 없음"이고, T098의 규칙대로 행 찾기 길과 그 이유다.
   - P4 값을 읽는 것은 `SourceLocatorAvailability::read_inspection`이다. 해석을 두 번 만들지 않는다.
8. **Studio 검사와 섞지 않는다**
   - hilbench 검사의 상태와 결과는 Studio 검사(파생 계산)와 다른 자리에 둔다.
   - 진단마다 출처("hilbench 검사(inspect)")가 있다. 두 출처를 한 목록으로 합쳐 내지 않는다. 같은 행의 두 진단을 하나로 합치지 않는다.
   - Studio 검사의 결과와 시험은 바뀌지 않는다.
9. **화면이 쓸 표면과 fixture**
   - 화면은 문서마다 상태(사용 불가와 이유, 진행 중, 결과, 결과 불명), 결과의 낡음, 행 잇기, 잘림과 한계를 읽고 관찰한다. 요청과 "저장 후 검사"를 보낸다.
   - 프로세스 없이 이 상태를 만드는 주입 자리를 둔다(`KnowledgeSupply::with_backend`와 같은 꼴). 제품 조립은 쓰지 않는다.
   - 화면 작업이 쓸 손작성 가짜 fixture를 둔다.
     - 문자열 오류, 위치 오류(TC#·Sequence가 있는 것과 없는 것), 반복 명령의 모호
     - 잘림 셋, busy envelope, isError, 형태 오류, 결과 불명
     - 낡은 결과, 형식 문서의 결과
10. **접점 문서**: `docs\interfaces\hbs_project.md`에 새 절로 세션의 공유, 요청 조건과 이유, 결과·낡음, 행 잇기, Studio 검사와의 구분, 주입 자리와 fixture, 호출자가 가정하면 안 되는 것을 적는다.
11. **담당과 리뷰.** 담당은 dev-a(코어·연동)다. 리뷰는 reviewer-hbstudio-2이고 깊이는 전체다. 초안을 쓴 reviewer-hbstudio-1은 리뷰하지 않는다.

## 필독

- `AGENTS.md`(Instruction-Rev 13): 2절, 3절, 4절, 8절, 9절
- 문서 02 §5·§6, 문서 04 §3, 문서 01 §2
- `docs\spec\requirements.md` LINT-1~3, AC-2.5, AC-4.3
- `docs\architecture\overview.md` I9, `docs\plan.md` 5.3
- `docs\architecture\quality-rules.md` 3장(FB-1·FB-4·FB-5·FB-6), PF-1·PF-3, TS-6·TS-11
- `docs\contracts\assumed-contract.md` HC-086·087·166·168·207~211·236·237
- `docs\interfaces\hbs_hilbench.md` 9절, 16절
- `docs\interfaces\hbs_project.md` 9.1·9.5·9.6·10.4·10.6·15.11·16.1절, T098의 절
- `docs\spec\ux.md` 4절(저장하지 않은 편집의 표시), 8절 9("저장 후 검사")

## 제약

### 수정 가능 경로
- crates/hbs_project/**
- docs/interfaces/hbs_project.md
- crates/hbs_hilbench/** (결정 기록 52: 접점 7에 송신 없는 검사 사전 판정을 더하기만)
- docs/interfaces/hbs_hilbench.md (결정 기록 52: 새 절 하나)

### 이번에 허용하는 보호 경로
- docs/interfaces/hbs_project.md (새 절 하나. 실행 모델의 절에는 검사를 더한 사실의 문장만)
- docs/interfaces/hbs_hilbench.md (결정 기록 52: 접점 7에 더하는 새 절 하나. 다른 절은 그대로)

### 접점
- 쓰는 접점: hilbench 클라이언트(접점 7: 세션, 검사, P4 판정과 읽기), 실행 모델(접점 2 9·10.6절), 형식 문서(접점 2 15절), 행 잇기(T098), 명령 지식 공급(접점 2 13절)
- 제안할 접점: 접점 2에 hilbench 검사 서비스(더하기). 실행 모델에 검사 보내기·받기(더하기)

### 승인된 의존성 변경
- 없음. 매니페스트와 lock은 바꾸지 않는다.

### 범위 밖
- `hbs_hilbench`, `hbs_doc`의 변경. 모자라면 멈추고 보고한다
- 문제 목록 화면, 위치로 이동의 화면 연결, 조립
- Batch 검사, CLI 검사
- 결과의 영구 보관
- 형식 원천 줄로 잇기(AC-F.3)

### 그 밖의 제약
- **숨은 자동 저장이 없다**(I9). 검사가 저장을 부르지 않는다.
- **숨은 fallback이 없다**(FB-4). 세션이 없으면 새로 띄우지 않는다. 검사 도구가 없으면 다른 도구로 대신하지 않는다.
- **시험**
  - 실제 hilbench·네트워크·장비·sleep을 쓰지 않는다(TS-6).
  - 기존 실행 서비스 시험의 방식(시험 전용 상대, 메모리 사건)을 쓴다. 자식을 기다리는 시험에는 시험 쪽 상한을 둔다(TS-11).
  - 검사 응답은 손으로 쓴 바이트다.
- **비용**: 파일 읽기·응답 해석·행 잇기는 백그라운드다. 포그라운드는 준비된 값의 게시뿐이다(PF-1·PF-3).
- **빌드**: gate는 그대로(이제 `-j 2`), gate 밖에서 직접 돌리는 cargo도 `-j 2`다. cargo는 한 번에 하나다. gate와 시험은 PowerShell 도구에서 직접 돌린다.
- 타입과 함수의 모양은 네가 정한다. 아래 수용 기준은 관찰되는 결과만 말한다.

## 수용 기준

1. 변경은 수정 가능 경로뿐이다. 매니페스트와 lock이 그대로다. 기존 시험(실행 서비스, 디버그, 형식 문서, Studio 검사, T098)이 뜻을 바꾸지 않고 통과한다.
2. **세션**(결정 1)
   - 검사는 실행 모델의 세션으로 나간다. 검사 때문에 connect가 더 일어나지 않는다(시험 상대의 연결 수로 확인).
   - 검사 응답을 기다리는 동안 job 조회가 끝까지 진행된다.
   - 연결이 없으면 사용 불가(연결 안 됨)이고 요청이 없다.
3. **저장**(결정 2)
   - dirty인 문서는 사용 불가(저장 후 검사)이고, 요청도 저장도 없다.
   - 바깥 변경이면 사용 불가다.
   - 사용자가 저장한 뒤의 검사는 그 저장 바이트로 나간다. 결과의 검사한 바이트가 그 바이트다.
4. **형식**(결정 3): 산출물이 Matches면 생성 CSV의 경로로 나간다. Matches가 아니면 그 관찰로 막힌다. 원천이 dirty면 막힌다.
5. **이유**(결정 4): 검사 도구 사용 불가, 작업 폴더 밖 경로, 진행 중인 같은 문서의 검사가 각각 다른 이유이고, 요청이 없다.
6. **결과**(결정 5·6)
   - 결과에 요청 당시 stamp가 있고, 그 뒤 편집하면 낡음이다. 결과는 남는다.
   - 문자열 오류와 위치 오류가 순서·중복대로 있다. 잘림 셋이 각각 그대로다.
   - limitation이 모든 결과에 있다.
   - busy envelope, isError, 형태 오류가 각자의 갈래와 원문이다.
   - 응답 없는 전송 종료는 결과 불명이고 다시 보내지 않는다(시험 상대의 수신 수로 확인).
7. **행 잇기**(결정 7)
   - TC#·Sequence가 있는 위치 오류가 T098의 갈래로 이어진다. 반복 명령이면 모호다.
   - 지식과 연결의 실행 파일이 같고 P4가 Inspect를 알리면 P4 길이다. 다르면 판정 없음과 그 이유다.
8. **구분**(결정 8): hilbench 검사의 진단마다 출처가 있고, Studio 검사의 결과가 그대로다.
9. **표면과 fixture**(결정 9): 프로세스 없이 화면 상태를 만드는 시험이 있다. fixture 목록이 접점 문서에 있다.
10. 접점 문서(결정 10)가 있다.
11. 시험의 수와 시간, gate의 시간을 적는다. gate가 통과한다. 커밋된 변경은 "수정 가능 경로"의 파일뿐이다.

## 추측 금지

- 검사 결과를 실행 가능·PASS·build 성공으로 쓰지 않는다. inspect는 제한된 정적 검사다(문서 04 §3 L44).
- 오류가 없거나 `NotTruncated`이면 문서에 문제가 없다고 쓰지 않는다.
- 위치 객체의 `line`을 행 번호로 쓰지 않는다(HC-166).
- hilbench가 요청 당시의 바이트를 읽었다고 쓰지 않는다. 보낸 뒤의 파일 변화는 알 수 없다.
- Batch inspect가 참조를 따라 검사한다고 쓰지 않는다(문서 04 §3 L45).

## 보고

- 파일: D:\hbstudio-wt\coord\tasks\T099-inspect-service\report-r1.md (형식: docs\process\workflow.md 5.2)
- 검증: gate. `. .\ops\env.ps1` 뒤 `powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T099-inspect-service\brief.md`
- 창의 마지막 줄: `REPORT T099 r1 <커밋> gate=PASS|FAIL`
