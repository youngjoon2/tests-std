# T041 hilbench 클라이언트 4차: 결과 요약 (`hbs_hilbench`, 접점 7에 더하기)
- task: T041-hilbench-result | assignee: dev-a | worktree: D:\hbstudio-wt\dev-a
- branch: task/T041-hilbench-result | base: main@__MAIN__ | Instruction-Rev: 9

> 초안(reviewer-hbstudio-1, 2026-11-17). 리뷰는 reviewer-hbstudio-2.
> 매니저가 정해야 하는 것을 바로 아래 0절에 모았다. 정한 뒤 "매니저 결정"으로 옮기고 0절은 지운다.

---

## 0. 매니저가 정해야 하는 것(선택지와 권고)

| # | 무엇 | 선택지 | 권고와 이유 |
|---|---|---|---|
| A | **얻을 수 없는 것의 경계.** RESULT·TIMING·TRACE·snapshots·BLF의 내용과 BATCH_SUMMARY(HC-216: 받는 도구를 가정하지 않음) | (가) 이 모듈의 결과 값에 둔다. 종류마다 "SUMMARY가 말한 있음/없음/모름"(`files.*.exists`)과 "내용: 얻을 수 없음(이유)"를 함께 낸다. (나) 결과 값에는 두지 않고 접점 문서에만 적는다 | **(가).** 정직성 규칙 5(없는 데이터는 없다고 보여 준다)를 화면이 지키려면 "왜 없는지"가 값으로 와야 한다. (나)이면 화면이 빈칸이나 0으로 그릴 자리가 생긴다. 지금은 이유가 늘 같은 상수지만, Q-37의 답이 오면 바뀌는 자리가 이 모듈 하나로 모인다. 값을 지어내는 것이 아니라 "얻을 수 없음"이라는 사실이다 |
| B | **RESULT 바이트 해석기(HC-225)를 지금 만드는가** | (가) 만든다. 바이트 fixture로만 시험한다. (나) 만들지 않는다. 받는 길이 생기는 작업(Q-37의 답 뒤)에서 만든다 | **(나).** 제품에서 부르는 곳이 없는 해석기는 `AGENTS.md` 8절의 "쓰지 않는 코드"다. 받는 길(도구, 파일)에 따라 입력이 경로인지, 바이트인지, 잘린 내용인지가 달라질 수 있다(HC-177, Q-37). HC-225는 대장에 그대로 남는다 |
| C | **terminal이 아닌 job의 요약 요청** | (가) 이 모듈이 막는다. 호출에 job 조회 결과(`JobSnapshot`)를 받고, 상태가 terminal이 아니면(active, 모르는 상태) 보내기 전에 거절한다. (나) 호출자의 책임으로 문서에만 적고, `JobId`만 받는다 | **(가).** HC-223은 "terminal인 job에만 부른다"이고, 문서 05 §5의 읽는 순서는 1(job/status)이 먼저다. 타입으로 막으면 그 순서를 건너뛸 수 없다. 재연결 뒤에도 조회가 먼저라서 호출자의 부담은 없다 |
| D | **SUMMARY 안의 알려진 키의 형태가 틀렸을 때** | (가) 요약 전체가 형태 오류다(원문 보존). T036의 `data` 규칙, HC-196과 같다. (나) 그 키만 형태 오류이고 나머지 키는 읽는다 | **(가).** 받는 쪽의 엄격함이 접점 7 전체에서 같아진다. 형태가 틀린 응답의 일부를 믿고 보이는 길이 없어진다. 원문은 남으므로 사람이 볼 수 있다 |
| E | **"완전한 결과로 볼 수 없는 이유"를 어디서 정하나** | (가) 이 모듈이 사실과 함께 이유의 목록을 낸다. 판정(PASS)은 내지 않는다. 화면 표시와 실행 상태는 모델 계층(R5)이 정한다. (나) 이 모듈은 사실만 내고, 이유의 판단도 모델 계층이 한다. (다) 이 모듈이 종합 판정(통과/실패/정할 수 없음)까지 낸다 | **(가).** wire의 뜻(HC-112·113·121·224)을 아는 곳이 이 모듈 하나라서, "TC 0개", "보고 미완", "판정 없음" 같은 이유를 여기서 정하면 해석이 한 곳에 모인다. (다)는 mock 결과를 "PASS"라는 이름으로 내게 되어 상태를 섞을 위험이 있다(`AGENTS.md` 2절 4) |

---

이 작업은 M6 나눔(`notes\drafts\M6-run-results-split.md`)의 R3(결과 해석)과 R4(결과 얻기)를 하나로 한다. 결과를 얻는 길은 MCP 도구 `hilbench_result_summary` 하나다(`assumed-run-shapes.md` 선택 1의 (가), HC-216). 다음은 뒤 작업이다.
- 모델 계층의 실행 상태와 결과 표시(R5)
- 대역의 job 쪽(R6 = T037)과 계약 시험 3(R7)

## 문제

1. **RUN-3을 받칠 hilbench 클라이언트가 없다.**
   - RUN-3: 결과에서 판정, 실행 TC 수, 보고 누락, 실패 행과 증거로 간다.
   - T036이 job의 시작, 조회, 취소를 만들었다. 결과 요약은 그 표면에 없다(접점 7 문서 10절 머리).
2. **결과를 "통과"로 잘못 보이기 쉽다.** 문서가 여러 번 경고한다.
   - "ok는 요청 성공이지 TC PASS가 아니다."(문서 04 §5 L74)
   - "exit 0이어도 실제 TC 수와 SUMMARY 판정을 확인한다."(문서 05 §4, HC-112)
   - "취소·not_run·빈 TC·누락 결과는 실행된 PASS가 아니다."(문서 05 §4, HC-113)
   - "reporting_complete·warnings·잘림과 files.*.exists를 확인한다."(문서 05 §5, HC-121)
   - "보고 누락/부분 BLF를 완전한 증거로 표시하지 않는다." "실측 없는 시간은 0이 아닌 미확인으로 표시한다."(문서 05 §7)
3. **SUMMARY 말고는 받을 길이 없다.**
   - artifact/log 도구의 이름이 문서에 없다. 그래서 RESULT·TIMING·TRACE·snapshots·BLF의 내용과 BATCH_SUMMARY는 지금의 가정으로 얻을 수 없다(HC-216).
   - 그래도 "없다"가 "0"이나 "빈 목록"으로 보이면 안 된다.

문서가 정한 것:
- **흐름**: "job_id 보관 → hilbench_get_job 조회 → terminal 확인. hilbench_result_summary와 artifact/log 도구로 결과를 확인한다."(문서 04 §3 L41~L42, HC-090·HC-091)
- **읽는 순서**: 1 job/status로 terminal·exit code·error, 2 SUMMARY로 run.passed·실행 TC 수·준비 실패, 3 RESULT, 4 TIMING, 5 TRACE/snapshots/BLF, 6 Batch(문서 05 §5, HC-114~HC-119)
- **집계 단위**: "SUMMARY의 test_cases와 command_results는 다른 집계 단위다."(HC-120)
- **결과 폴더**: "같은 stem의 결과 폴더가 달라질 수 있어 실제 summary 경로를 쓴다."(HC-122)
- **검사·mock·HW의 구분**: "정적 검사≠build/HW 준비 완료≠mock 결과≠실장비 PASS."(문서 05 §4)
- **오류**: "invalid_request/not_found/unknown_job/access_denied 등의 원인을 표시한다." "도구 오류와 TC 실패를 구분한다."(문서 04 §6 L89~L90, HC-107·HC-108)

문서가 정하지 않아 가정 대장에 둔 것(이 작업이 기대는 행):

| 행 | 내용 |
|---|---|
| HC-215 | 실행 도구의 결과 자리와 규칙(HC-207·HC-208과 같음) |
| HC-216 | 실행 도구와 쓸 수 있는지의 확인. artifact/log 도구는 가정하지 않음 |
| HC-223 | 결과 요약의 인자(`{"job_id"}`), terminal에만, `data`는 SUMMARY 내용의 JSON |
| HC-224 | SUMMARY의 키(`run.passed`, `test_cases`, `command_results`, `reporting_complete`, `warnings`, `files.*.exists`) |

그 밖에 HC-174·HC-177과 Q-34·Q-37·Q-38·Q-56, 제안 P5(JSON 결과)가 있다.

## 목표

1. 작업 폴더의 공용 세션(T036)에 기능 "결과 요약"을 더한다. 도구 `hilbench_result_summary`를 HC-216의 규칙으로 확인하고, 쓸 수 없으면 그 기능만 "사용 불가(이유)"다.
2. terminal인 job 하나에 결과 요약을 한 번 요청하고, 답을 엄격하게 해석해 돌려준다(HC-223·HC-224).
3. 결과는 판정을 지어내지 않는다. 요약이 말한 사실과, 그 결과를 완전한 결과로 볼 수 없는 이유를 함께 낸다(결정 E).
4. 지금 얻을 수 없는 것(RESULT·TIMING·TRACE·snapshots·BLF의 내용, BATCH_SUMMARY)은 "얻을 수 없음(이유)"로 드러낸다(결정 A).
5. 접점 7 설명 문서에 결과 요약 절을 더한다.

## 매니저 결정

(0절을 정한 뒤 옮긴다.)

1. **결과를 얻는 길은 MCP 도구다**(HC-216, `assumed-run-shapes.md` 선택 1의 (가)). 디스크에서 결과 파일을 읽지 않는다. 그래서 YAML 읽기 크레이트가 필요 없다(`notes\yaml-crate-check.md` 5절). serde-saphyr는 승인하지 않은 채 둔다.
2. **Batch는 범위 밖이다.** T036처럼 mock 실행 하나의 job만 다룬다. Batch 요약의 모양은 미정이다(HC-223, Q-38).
3. **담당과 리뷰.** 담당은 dev-a(T036을 한 쪽)다. 리뷰는 reviewer-hbstudio-2가 한다. 대역 쪽 짝은 T037이다.

## 필독

- `AGENTS.md` (Instruction-Rev 9. 2절, 3절의 hilbench 금지 사항, 4절의 규칙 3, 5절)
- `docs\04_CLI_MCP_연동_핵심.md` §3 L40~L42, §5 L74~L80, §6 L85~L90
- `docs\05_HW_설정과_결과_핵심.md` §4~§7
- `docs\contracts\assumed-contract.md`: HC-089~HC-091, HC-107·HC-108, HC-110~HC-128, HC-174·HC-177, HC-196·HC-200, HC-207~HC-209, HC-215·HC-216·HC-220·HC-223·HC-224, 그리고 "가정하지 않는 것"의 결과 파일 줄
- `docs\contracts\questions-for-hilbench.md` Q-34·Q-37·Q-38·Q-56, 제안 P5
- `docs\interfaces\hbs_hilbench.md` 4절(오류·원문·한도), 9절(공용 세션), 10절(job) 전부
- `docs\interfaces\hbs_rpc.md`의 MCP 클라이언트와 `object_fields`(겹친 키)
- `docs\architecture\quality-rules.md` FB-1·FB-2·FB-5, ER-1·ER-5, HB-7·HB-9, ST-3
- `docs\spec\requirements.md` RUN-3과 수용 기준
- `D:\hbstudio-wt\coord\notes\drafts\T037-double-job-brief-final.md`의 결과 요약 항목과 시나리오 표(빈 TC, 보고 미완, 결과 요약 없음)

## 제약

### 수정 가능 경로
- crates/hbs_hilbench/**
- docs/interfaces/hbs_hilbench.md

### 이번에 허용하는 보호 경로
- docs/interfaces/hbs_hilbench.md (접점 7 설명 문서에 결과 요약 절을 더하고 10절 머리의 범위 문장을 고친다)

### 접점
- 쓰는 접점: 프로세스·JSON-RPC 바닥(접점 10. MCP 클라이언트, `object_fields`)
- 제안할 접점: hilbench 클라이언트(접점 7)의 결과 요약 부분. 9절·10절의 확정된 표면에는 더하기만 한다. 기능 목록에 결과 요약을 더하는 것처럼 기존 타입에 갈래가 늘면, 보고서 "접점" 절에 전과 후를 적는다

### 승인된 의존성 변경
- 없음. `hbs_hilbench`의 지금 의존만 쓴다. YAML 크레이트를 더하지 않는다(결정 1).

### 범위 밖
- RESULT 바이트 해석기(결정 B)
- 결과 파일을 디스크에서 읽는 것, artifact/log 도구의 이름이나 인자를 지어내는 것
- Batch(결정 2), hardware 실행
- 모델 계층의 실행 상태, 결과 표시, 실행 복사본·revision 연결(R5)
- 대역(T037)과 계약 시험 3(R7)
- 조회 반복과 재연결의 흐름(호출자의 일. 접점 7 문서 10.4)

### 그 밖의 제약
- **PASS를 만들지 않는다.** 이 모듈의 어떤 값도 "통과", "PASS", "성공"이라는 판정이 아니다.
  - `ok:true`, job 상태 `passed`, 종료 코드 0, `run.passed: true` 가운데 어느 것도, 그리고 그 조합도 TC PASS로 바꾸지 않는다(문서 04 §5 L74, HC-112).
  - `run.passed`는 원래 값(참/거짓)으로만 보인다.
- **없는 값은 없다고 둔다.** 키가 없으면 "제공 안 됨"이다. 0, 빈 배열, 거짓, 기본값으로 채우지 않는다.
  - 실행 TC 수는 `test_cases`가 배열로 왔을 때만 그 길이다. 없으면 "제공 안 됨"이고, 0이 아니다.
  - 실측 시간은 늘 "얻을 수 없음"이다(문서 05 §7).
- **모르는 값은 원문과 함께 "모르는 값"이다**(FB-2). 모르는 키, `test_cases`와 `command_results`의 원소, `warnings`의 원소, `files`의 다른 키는 원문으로 남는다.
- **집계 단위를 섞지 않는다**(HC-120). `command_results`로 TC 수를 세거나 `test_cases`를 보완하지 않는다.
- **한 번만 보낸다.** 결과 요약 요청은 호출마다 한 번이다. 실패해도 다시 보내지 않는다. 다른 도구나 CLI로 대신하지 않는다(I6, I7).
- **엄격한 해석.** 결과의 자리와 envelope는 T036과 같은 함수로 읽는다(HC-215). 이 모듈이 키를 읽는 객체(`data`, `run`, `files`와 그 값)의 겹친 키는 `hbs_rpc::object_fields`로 거절한다. 읽지 않는 값의 안쪽은 다시 해석하지 않고 보존한다.
- **연동 문자열은 `src/wire.rs` 한 모듈에만 둔다**(R3, HB-9). 도구 이름, 인자 키, SUMMARY의 키 이름이 그 대상이다.
- **hilbench를 찾거나 실행하지 않는다.** 시험은 접점 7의 test-only peer(T027·T036의 방식)나 프로세스 없는 해석 시험으로 한다. 대역 패키지에 의존하지 않는다(규칙 6).
- **fixture의 값은 가짜다**(FX-1·FX-2). job_id, 메시지, `files`의 키, SUMMARY 안의 값은 누가 봐도 지어낸 값이다.
- 외부 입력으로 panic하지 않는다(ER-5). 속성 시험의 입력은 작게 둔다(`AGENTS.md` 5절).
- 접점의 모양(타입, 함수, 이유의 표현)은 네가 정한다. 아래 수용 기준은 관찰되는 결과만 말한다.

## 수용 기준

gate가 도는 시험과 보고서로 확인할 수 있어야 한다. 기대값 옆에 근거(문서 절과 줄, HC ID, 결정 번호)를 적는다.

도구와 호출

1. 준비에서 `hilbench_result_summary`를 HC-216의 규칙으로 확인한다.
   - 쓸 수 있으려면 이름이 정확히 같은 도구가 하나 있어야 한다. `inputSchema.properties`에 `job_id`가 있어야 하고, `required`에 모르는 키가 없어야 한다.
   - 쓸 수 없으면 결과 요약 기능만 "사용 불가(이유)"다. 이유는 없음, 둘, 인자 없음, 모르는 필수 인자로 구분된다. 검사, 시작, 조회, 취소는 그대로 쓸 수 있다. 시험이 각 경우를 확인한다.
2. 결과 요약 요청은 `{"job_id": <보관한 문자열 그대로>}` 하나만 보내고, 한 번만 보낸다(HC-223). `result_dir`나 다른 키를 싣지 않는다. 시험이 보낸 요청의 수와 바이트를 확인한다.
3. 결정 C에 따라 terminal이 아닌 job(active, 모르는 상태)의 요약 요청은 보내기 전에 거절된다. 아무것도 보내지 않는다. 시험이 active 셋과 모르는 상태 하나로 확인한다.

결과의 갈래

4. 답은 서로 구분되는 갈래로 나온다. 시험이 각각을 확인한다.
   - **요약**: 유효한 `ok:true`의 `data` 객체(아래 5)
   - **job을 찾지 못함**: `ok:false`의 `unknown_job` 또는 `not_found`. 끝남이나 실패로 바꾸지 않는다(HC-107)
   - **그 밖의 거절**: `ok:false`의 code와 message 원문. 모르는 code도 원문 그대로
   - **실패**: 형태 오류, 도구 실패(`isError`), JSON-RPC 오류, 응답 없이 연결 끝남. 세부 종류와 원문 증거가 남는다
   - 어느 갈래에도 "완료", "통과"가 없다.

SUMMARY 해석(HC-224)

5. 알려진 키를 다음처럼 읽는다. 모두 선택이다. 없으면 "제공 안 됨"이다.
   - `run`: 객체. 그 안의 `passed`: 참/거짓. 원래 값으로만 보인다. `run`의 다른 키는 원문이다
   - `test_cases`: 배열. 원소는 원문이고, 실행 TC 수는 그 길이다
   - `command_results`: 원문. TC 수와 섞지 않는다(HC-120)
   - `reporting_complete`: 참/거짓
   - `warnings`: 배열. 원소는 원문이다
   - `files`: 객체. 각 값은 객체이고 `exists`(참/거짓)를 가진다. `exists`가 없으면 그 파일은 "모름"이다. 다른 키는 원문이다
   - 그 밖의 키(도구·이미지 식별 정보, 준비 실패 등)는 원문으로만 보존한다
   - 알려진 키의 타입이 틀리거나 `null`이면 결정 D대로다. 시험이 키마다 확인한다
   - 이 모듈이 읽는 객체의 겹친 키(escape를 푼 같은 키 포함)는 형태 오류이고, 원문과 키가 남는다
6. 숫자와 문자열은 원래 글자를 잃지 않는다. 큰 수, 소수, 지수, 한글·BMP 밖 글자를 시험한다.

완전한 결과로 볼 수 없는 이유(결정 E)

7. 요약 결과에 "완전한 결과로 볼 수 없는 이유"의 목록이 있다. 다음 각 경우에 해당 이유가 들고, 시험이 하나씩 확인한다.
   - `test_cases`가 빈 배열: "실행된 TC 없음"(HC-113). 실행 TC 수 0은 이때만 나온다
   - `test_cases`가 없음: "실행 TC 수 제공 안 됨"
   - `run.passed`가 없음: "판정 제공 안 됨"
   - `reporting_complete`가 거짓: "보고 미완". 없음: "보고 완료 여부 제공 안 됨"(HC-121)
   - `files`의 값 가운데 `exists`가 거짓이거나 없음: 그 파일 이름과 함께 "파일 없음/모름"
   - `warnings`가 비어 있지 않음: "경고 있음"(원소는 원문)
   - `data`가 빈 객체: 위의 "제공 안 됨"이 모두 든다
   - job 상태가 `passed`가 아님(`failed`, `error`, `cancelled`). 그 상태와 요약의 `run.passed`가 다르면 둘 다 그대로 보이고, 한쪽으로 고치지 않는다
   - 실측 시간, RESULT의 실패 행, 증거 파일의 내용: "얻을 수 없음"(아래 8)
   - 이유가 하나도 없는 결과는 없다. 실측이 늘 "얻을 수 없음"이기 때문이다. 그래도 이 목록이 비었다는 것을 PASS로 쓰지 않는다(접점 문서에 적는다)
8. 결정 A에 따라 RESULT·TIMING·TRACE·snapshots·BLF의 내용과 BATCH_SUMMARY는 "얻을 수 없음(이유: 받는 도구를 가정하지 않음, HC-216)"이다.
   - SUMMARY의 `files`가 그 파일의 있음/없음을 말하면 그것은 따로 보인다. "있음"이어도 내용은 "얻을 수 없음"이다.
   - 시험이 "있음 + 얻을 수 없음"과 "없음 + 얻을 수 없음"을 확인한다.

결과의 성질과 접점

9. 같은 답이면 같은 결과다. 어떤 바이트에도 panic하지 않는다. 작은 임의 입력의 속성 시험으로 확인한다.
10. job 조회의 결과(T036)와 결과 요약의 결과가 서로를 바꾸지 않는다. 요약은 job의 종료 코드에 뜻을 붙이지 않는다(HC-111을 적용하지 않음, HC-220).
11. 미검증 근거: 결과 요약의 모든 갈래와 사용 불가가 근거 목록을 가진다. HC-215·HC-216·HC-223·HC-224와 문서 행 HC-091·HC-112·HC-113·HC-120·HC-121이 든다. `Confirmed`로 올리지 않는다.
12. `docs\interfaces\hbs_hilbench.md`에 결과 요약 절이 있다. 다음이 들어간다.
    - 표면과 사용 순서(조회 → terminal 확인 → 요약), 갈래, SUMMARY 키의 읽기, 이유의 목록, 얻을 수 없는 것
    - 10절 머리의 "결과 요약·파일 읽기 … 이 표면에 없다"를 고친 범위
    - 호출자가 가정하면 안 되는 것. 적어도 다음을 적는다
      - `ok:true`, 상태 `passed`, 종료 코드 0, `run.passed: true`가 TC PASS다
      - 이유 목록이 비었으면 PASS다
      - 실행 TC 수가 "제공 안 됨"이면 0이다
      - `files`의 `exists: true`면 그 내용을 얻을 수 있다
      - 요약은 mock 결과이며 실장비 결과가 아니다(문서 05 §4)
      - 실제 hilbench의 `data`가 이 모양이다(Q-37·Q-56. 연동 미검증)
13. 상대 트랙(T037 대역, 계약 시험)이 쓸 손으로 쓴 fixture가 있다: 도구 목록에 결과 요약이 든 것, 정상 요약, 빈 TC, 보고 미완, `data: {}`, `not_found`. 값은 가짜다. README에 각 fixture의 뜻과 근거 행을 적는다.
14. `hbs_hilbench`의 의존은 바뀌지 않는다. gate가 통과한다.

## 추측 금지

- `test_cases` 원소의 모양, TC 상태 값(예: not_run)의 철자, 준비 실패와 식별 정보의 키를 지어내지 않는다. 원소와 그 키들은 원문으로만 둔다(HC-224의 미정).
- `files`의 키 이름(파일 종류)을 RESULT·TIMING 같은 이름으로 읽지 않는다. 키 이름은 원문이다. 결정 A의 "얻을 수 없음"은 파일 종류의 목록(문서 05 §5의 RESULT·TIMING·TRACE·snapshots·BLF·BATCH_SUMMARY)에 붙이고, `files`의 키와 맞추지 않는다.
- `data`가 YAML 원문이거나 경로일 가능성(Q-56)을 해석으로 메우지 않는다. 객체가 아니면 형태 오류다.
- bench의 종료 코드 0/1/2/4(HC-111)를 MCP job의 종료 코드에 적용하지 않는다.

## 보고

- 파일: D:\hbstudio-wt\coord\tasks\T041-hilbench-result\report-r1.md (형식: docs\process\workflow.md 5.2)
- 검증: gate. `. .\ops\env.ps1` 뒤 `powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T041-hilbench-result\brief.md`
- 보고서의 "접점" 절에 다음을 적는다.
  - 더한 표면과, 기존 타입에 늘어난 갈래의 전과 후
  - SUMMARY 키의 읽기 표와 이유의 목록
  - 얻을 수 없는 것의 표현
- 창의 마지막 줄: `REPORT T041 r1 <커밋> gate=PASS|FAIL`
