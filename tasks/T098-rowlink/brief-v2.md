# T098 결과·검사의 행 잇기 1차: RESULT 행과 hilbench 검사 오류를 실행·검사 당시 행에 (`hbs_project`)
- task: T098-rowlink | assignee: dev-a | worktree: D:\hbstudio-wt\dev-a
- branch: task/T098-rowlink | base: main@937e097f74908dd841863adedfb2b9b08e73bb13 | Instruction-Rev: 13
- 리뷰: reviewer-hbstudio-2 | 리뷰 깊이: 전체
- 판: v2(2026-11-18). v1과 다른 것은 수정 가능 경로 두 줄(`crates/hbs_doc/**`, 접점 1 문서)과 보호 경로 한 줄뿐이다(r1 막힘, fix-r2, 결정 기록 51).

기준은 T097(에이전트 실행 줄, `hbs_agent`·`hbs_project`)을 병합한 main 위에, 같은 폴더의 `docs-rowlink\`(`sha2` 허용, HC-236 한 문장, P4 제안서 한 줄)를 매니저가 병합한 커밋이다. T092(RESULT 읽기)와 T094(P4 클라이언트)는 main ec7886d에 있다.

이 초안은 main ec7886d의 코드와 접점 문서(접점 1 문서 9절, 접점 2 문서 9.6·10.5·15.11절, 접점 7 문서 9.3·9.4·15·16절)와 대조했다.

## 문제

1. **실패 결과와 검사 오류에서 행으로 갈 수 없다**(AC-1.7, RUN-3)
   - RESULT 바이트는 읽을 수 있다(T092). 그러나 그 행을 실행 당시 행에 잇는 곳이 없다.
   - hilbench 검사 오류의 위치(`InspectLocation::row_reference()`)도 행에 잇는 곳이 없다.
   - 모델의 `SelectionModel::navigate`는 **지금 문서**에서 행을 찾는다(접점 2 문서 10.5절). 실행 당시 바이트가 아니다(HC-123).
2. **지금 표면**(main ec7886d와 대조했다)
   - **실행 당시 바이트**: `RunSource`가 시작할 때의 저장 바이트를 보관한다. 뒤의 편집·저장으로 바뀌지 않는다(9.6절). 형식 실행은 그 CSV 바이트다(15.11절).
   - **결과 요약**: 실행 기록에 결과 요약의 원래 응답이 있다.
   - **검사**: 모델에 hilbench 검사 결과를 보관하는 서비스는 아직 없다. 검사한 바이트도 모델이 따로 갖지 않는다.
   - **RESULT**: `ResultFile::parse(bytes, ResultHeader)`. 정상 Row의 `values()`는 아홉 셀의 글자이고, `source_line`은 결과에 P4가 붙었을 때만 있다(접점 7 문서 15·16.3절).
   - **P4**(T094)
     - `SourceLocatorAvailability::assess(&Capabilities).at(place)`가 그곳마다 쓸 수 있는지를 준다.
     - `read_inspection`과 `read_summary`가 `SourceLocatorData { script_sha256, source_lines }`를 준다.
     - capabilities는 그 응답을 낸 실행 파일의 것이어야 하고, 그 동일성은 호출자의 책임이다(16.1절).
   - **행 찾기**: `Document::lookup(ExternalReference { tc, sequence, command })`는 Exact, Ambiguous(후보 전부, 파일 순서), SlotOnly, NotFound, LookupError를 준다. 글자는 인용을 푼 그대로 넘긴다(접점 1 문서 9.1·9.2절).
   - **물리 줄**: `Document::lines()`는 1부터의 물리 줄 번호와 종류(Blank, Comment, Header, Data(RowId), Unresolved)를 준다.
   - **SHA-256**: 쓸 수 있는 수단이 없었다. `docs-rowlink`가 `sha2` =0.10.9를 `hbs_project`에 허용한다.

정해진 것(다시 정하지 않는다)
- **찾은 결과는 네 가지로 나눈다**: 정확, 모호(후보 목록), 슬롯까지, 없음. 첫 일치를 고르지 않는다(계획 4장, FB-8).
- **P4의 줄 번호는 해시가 같을 때만 쓴다.** 다르거나 없으면 쓰지 않고 그 사실을 보이며, 행 찾기로 대신하지 않는다(HC-236).
- **원문이 단일 원천이다.** RESULT의 글자, 검사 위치의 글자, Details·ReasonCode를 고치거나 해석하지 않는다(HC-225·126·127).

## 목표

1. RESULT의 행과 hilbench 검사 오류마다, 실행·검사 당시 바이트의 어느 행인지(또는 왜 잇지 못하는지)가 나온다.
2. P4가 있는 곳과 없는 곳이 각자 하나의 길로 이어지고, 어느 길인지와 그 한계가 보인다.
3. 지금 문서가 그 바이트와 같을 때만 지금 문서의 행으로도 갈 수 있다.

## 매니저 결정

1. **입력과 범위**
   - **RESULT**: 호출자가 준 RESULT 바이트와 그 실행의 기록(실행 당시 바이트, 결과 요약의 응답), 그 실행 파일의 P4 판정
     - 그 파일이 그 실행의 것이라는 것은 호출자의 주장이다. 결과에 그렇게 적는다(HC-122·177).
   - **검사**: 호출자가 준 검사 응답과 검사한 바이트(검사를 요청할 때의 저장 바이트), 그 실행 파일의 P4 판정
   - P4 판정이 없으면(그 실행 파일의 capabilities를 갖지 않음) 행 찾기 길이다. 그 사실을 이유로 남긴다.
   - **이 작업에 없는 것**: RESULT를 받는 길, 검사 서비스(검사를 부르고 보관하는 일), 화면, 진행·P1 이벤트의 행 잇기, 형식(`.hbtc`) 원천 줄로 가기(AC-F.3)
2. **길은 그곳마다 하나다**
   - RESULT는 `Results`, 검사는 `Inspect`의 판정으로 정한다. 알리면 P4 길, 알리지 않으면 행 찾기 길이다.
   - 행마다 길을 바꾸지 않는다.
   - RESULT를 읽는 기대 헤더도 같은 판정에서 나온다(`ResultHeader::from_availability`).
3. **P4 길**
   - 해시는 실행·검사 당시 바이트 전체(BOM·줄바꿈 그대로)의 SHA-256을 소문자 16진으로 쓴 것이다. 받은 `ScriptSha256`의 글자와 견준다(HC-236). 계산은 백그라운드에서 입력마다 한 번이다.
   - RESULT의 해시는 그 실행의 결과 요약에서 읽는다(HC-240. RESULT 파일에는 해시가 없다).
   - **갈래**
     - 해시 같음, 줄 번호 있음, 그 줄이 데이터 행: **정확(줄 번호)**이다.
       - 그 행의 TC#·Sequence·명령이 결과의 값과 다르면 "어긋남"과 두 원문을 함께 둔다. 어느 쪽도 고치지 않는다.
     - 해시 다름: 모든 행이 "잇지 못함(실행된 바이트가 보관한 바이트와 다름)"이다.
     - 해시 없음(제공 안 됨, 결과 요약 없음·실패): "잇지 못함(해시 제공 안 됨)"과 그 원인이다.
     - 줄 번호 없음: "잇지 못함(줄 번호 제공 안 됨)"이다.
     - 그 줄이 범위 밖, 데이터 행이 아님(헤더·주석·빈 줄), 미확정 구역(열린 인용 등): "잇지 못함(그 이유)"이다.
   - 어느 경우에도 행 찾기로 대신하지 않는다(정해진 것). TC#·Sequence·명령의 원문은 그대로 보인다.
4. **행 찾기 길**
   - RESULT 행의 `values()`의 tc·sequence·command, 검사 위치의 `row_reference()`를 그대로 `ExternalReference`로 넘긴다. 다듬거나 번호를 읽지 않는다. 행 찾기가 읽는다.
   - 결과는 행 찾기의 갈래 그대로다: 정확, 모호(후보 전부, 파일 순서), 슬롯까지, 없음, 읽지 못함(LookupError의 사유).
   - 이 길의 결과에는 "hilbench가 같은 바이트를 읽었는지 확인할 수 없다(P4 없음)"를 함께 둔다(P4 "없을 때").
   - 검사 위치에 TC#나 Sequence가 없으면 "위치 없음"이다. 빈 글자나 0으로 채우지 않는다. 검사 위치의 `line`은 쓰지 않는다(HC-166).
5. **잇지 않는 것**
   - RESULT의 헤더·Broken·Unbound·NonRow 줄과 형태 오류의 파일은 잇지 않는다. T092의 사유와 원문 그대로다.
   - 검사의 문자열 오류는 잇지 않는다.
   - 응답이 오류(형태 오류, envelope 거절 등)면 잇지 않고 그 오류를 보인다.
6. **실행 당시 행과 지금 문서의 행**
   - 실행·검사 당시 바이트는 따로 해석한다. 그 행 ID는 그 결과 안에서만 쓴다. 편집기의 행 ID와 견주지 않는다(15.11절과 같다).
   - 결과에는 그 바이트의 물리 줄 번호와 행의 원문이 있다.
   - 호출자가 지금 문서를 주고 그 바이트가 실행·검사 당시 바이트와 **같을 때만** 지금 문서의 행도 준다. 다르면 "지금 문서와 다름: 실행 당시 행만"이다.
7. **SHA-256**: `sha2` =0.10.9(기본 기능)를 `hbs_project`의 일반 의존에 더한다(`docs-rowlink`의 의존 대장 행). 다른 해시 수단을 만들지 않는다.
8. **근거**
   - 결과에는 쓰인 근거가 있다: P4 읽기의 contracts(T094), RESULT 읽기의 근거(T092), 행 찾기의 가정(`ROW_LOOKUP_ASSUMPTIONS`), HC-123.
   - Confirmed로 올리지 않는다. 화면에는 "연동 미검증"으로 드러난다.
9. **비용**: 해석·해시·행 찾기는 백그라운드다. 입력 크기에 선형이다. 시험 입력은 작게 둔다.
10. **접점 문서**: `docs\interfaces\hbs_project.md`에 새 절(17절 뒤)로 입력, 두 길, 갈래와 이유, 지금 문서의 행, 호출자가 가정하면 안 되는 것을 적는다.
11. **담당과 리뷰.** 담당은 dev-a(코어·연동)다. 리뷰는 reviewer-hbstudio-2이고 깊이는 전체다. 초안을 쓴 reviewer-hbstudio-1은 리뷰하지 않는다.

## 필독

- `AGENTS.md`(Instruction-Rev 13): 2절, 3절(fallback 금지, 외부 크레이트), 4절, 8절, 9절
- `docs\plan.md` 4장의 "결과 행 ↔ 원본 행" 행
- `docs\architecture\quality-rules.md` 3장(FB-4·FB-5·FB-7·FB-8), TS-5
- `docs\architecture\dependencies.md`의 `sha2` 행(`docs-rowlink`)
- `docs\contracts\assumed-contract.md` HC-122·123·166·175·225·236·237·240
- `docs\contracts\proposals\P4-source-row-locator.md`("hbstudio가 이것으로 하는 일", "없을 때")
- `docs\interfaces\hbs_doc.md` 2절(`lines()`), 9절(행 찾기)
- `docs\interfaces\hbs_hilbench.md` 9.3·9.4·15·16절
- `docs\interfaces\hbs_project.md` 9.6·10.5·15.11절

## 제약

### 수정 가능 경로
- crates/hbs_project/**
- docs/interfaces/hbs_project.md
- Cargo.lock
- crates/hbs_doc/** (결정 기록 51: 접점 1에 더하기만)
- docs/interfaces/hbs_doc.md (결정 기록 51: 새 절 하나)

### 이번에 허용하는 보호 경로
- crates/hbs_project/Cargo.toml (`[dependencies]`에 `sha2 = "=0.10.9"` 한 줄)
- Cargo.lock (`hbs_project`의 의존 목록에 `sha2`가 더해지는 것만. 새 패키지는 없다)
- docs/interfaces/hbs_project.md (새 절 하나. 앞 절은 그대로)
- docs/interfaces/hbs_doc.md (결정 기록 51: 접점 1에 더하는 새 절 하나. 다른 절은 그대로)

### 접점
- 쓰는 접점: 문서(접점 1: `lines()`, 행 찾기), hilbench 클라이언트(접점 7: RESULT 읽기, P4 판정과 읽기), 실행 기록(접점 2 9.6절)
- 제안할 접점: 접점 2에 결과·검사의 행 잇기(더하기)

### 승인된 의존성 변경
- `hbs_project` → `sha2` =0.10.9(외부 크레이트. `docs-rowlink`의 의존 대장 행)

### 범위 밖
- `hbs_hilbench`, `hbs_doc`의 변경. 모자라면 멈추고 보고한다
- RESULT를 받는 길, 검사 서비스, 화면과 위치로 이동의 연결
- 진행·P1 이벤트의 행 잇기, 형식 원천 줄로 가기(AC-F.3)
- `ReasonCode`·`Details`·`Result`의 해석

### 그 밖의 제약
- **숨은 fallback이 없다**(FB-4, `AGENTS.md` 3절). P4 길의 실패를 행 찾기로 바꾸지 않는다. 모호를 정확으로, 슬롯까지를 정확으로 올리지 않는다.
- **시험**
  - 실제 hilbench·네트워크·장비·sleep을 쓰지 않는다(TS-6).
  - 해시의 기대값은 구현에서 베끼지 않는다(TS-5). 공개된 SHA-256 시험 벡터(예: FIPS 180-2의 "abc")로 해시를 확인한다.
  - 일치 시험의 해시는 시험이 손으로 정한 바이트와 그 벡터로 맞춘다.
  - RESULT·검사 응답은 손으로 쓴 바이트다. T092·T094의 fixture를 쓸 수 있다.
- **빌드**: gate는 그대로(이제 `-j 2`), gate 밖에서 직접 돌리는 cargo도 `-j 2`다. cargo는 한 번에 하나다. gate와 시험은 PowerShell 도구에서 직접 돌린다.
- 타입과 함수의 모양은 네가 정한다. 아래 수용 기준은 관찰되는 결과만 말한다.

## 수용 기준

1. 변경은 수정 가능 경로뿐이다. 매니페스트 변경은 `sha2` 한 줄과 lock의 그 의존뿐이다. lock에 새 패키지가 없다. 기존 시험이 뜻을 바꾸지 않고 통과한다.
2. **행 찾기 길**(결정 4)
   - 한 슬롯에 같은 명령이 두 번 있는 실행 바이트와 그 슬롯의 RESULT 행이면 "모호"이고 후보 둘이 파일 순서로 나온다. 첫 후보를 고르지 않는다.
   - 하나뿐이면 정확, 이름이 맞지 않으면 슬롯까지, 슬롯이 없으면 없음이다.
   - 둘레 공백이 있는 명령 셀은 읽지 못함과 그 사유다.
   - 결과에 "같은 바이트를 읽었는지 확인할 수 없다"가 있다.
   - 검사 위치에 Sequence가 없으면 "위치 없음"이다.
3. **P4 길**(결정 3)
   - 해시가 같고 줄 번호가 데이터 행이면 정확이다. 같은 명령이 되풀이된 슬롯에서도 그 줄의 행 하나다.
   - 해시가 다르면 모든 행이 잇지 못함이고, 행 찾기를 하지 않는다. 같은 입력을 행 찾기 길로 주면 모호가 나오는 경우로 확인한다.
   - 해시 없음, 결과 요약 없음, 줄 번호 없음, 헤더·주석 줄, 범위 밖이 각각 다른 이유다.
   - 줄의 행과 결과의 TC#가 다르면 정확과 "어긋남"이 함께 있다.
4. **잇지 않는 것**(결정 5): RESULT의 Broken·Unbound 줄, 검사의 문자열 오류, 형태 오류 응답은 잇지 않고 원래 사유가 있다.
5. **지금 문서**(결정 6): 지금 문서의 바이트가 같으면 지금 문서의 행이 있고, 한 바이트라도 다르면 "실행 당시 행만"이다.
6. **해시**(결정 7): FIPS 180-2 "abc" 벡터의 값이 나온다. BOM·CRLF가 든 바이트도 바꾸지 않고 해시한다.
7. **근거**(결정 8): 결과에 근거 목록이 있다. Confirmed가 없다.
8. 접점 문서(결정 10)가 있다.
9. 시험의 수와 시간, gate의 시간을 적는다. gate가 통과한다(cargo-deny의 라이선스 검사 포함). 커밋된 변경은 "수정 가능 경로"의 파일뿐이다.

## 추측 금지

- 해시가 같으면 hilbench가 그 바이트로 실행했다고 쓰지 않는다. hilbench가 그렇게 알렸다는 뜻이고, 연동 미검증이다(HC-236).
- RESULT 행의 순서·수가 입력 행과 대응한다고 쓰지 않는다(HC-175·225). n번째 행을 n번째 행에 잇지 않는다.
- 호출자가 준 RESULT 파일이 그 실행의 것이라고 확인됐다고 쓰지 않는다.
- 여러 줄 셀, Batch·include, FUNC 입력에서의 뜻을 정하지 않는다(P4 열린 질문 1·3·4).

## 보고

- 파일: D:\hbstudio-wt\coord\tasks\T098-rowlink\report-r1.md (형식: docs\process\workflow.md 5.2)
- 검증: gate. `. .\ops\env.ps1` 뒤 `powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T098-rowlink\brief.md`
- 창의 마지막 줄: `REPORT T098 r1 <커밋> gate=PASS|FAIL`
