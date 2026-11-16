# T008 명령 지식 모델과 접점 제안
- task: T008-catalog | assignee: dev-c | worktree: D:\hbstudio-wt\dev-c
- branch: task/T008-catalog | base: main@<T005 병합 뒤의 main 커밋 — 매니저가 채운다> | Instruction-Rev: 5

## 문제

hbstudio의 자동완성, Params 키 후보, 명령 설명 패널, 실행 계획은 모두 "명령 지식"을 읽는다. 명령 지식은 명령의 이름, alias, 허용 키, lifecycle, effect, KB 본문이다. 그 지식을 담는 모듈이 아직 없다. `hbs_catalog`은 빈 뼈대다.

- 명령 이름·alias·허용 키·수명·effect는 hilbench의 catalog에서 온다. 설명·필수 Params·형식·Action/Expect 조합은 KB 본문에서 온다(문서 01 §5 L60~L61).
- 전체 명령 목록을 Studio에 복제하지 않는다. 대상 설치본에서 조회한다(문서 01 §7 L96, CAT-1).
- 명령 이름과 alias는 대소문자를 무시한다(문서 02 §1 L18). 예: `WaitTime`은 Wait 명령의 alias다(문서 02 §1 L29).
- catalog는 완전한 Params 타입 schema가 아니다(문서 04 §1 L19). 값 타입·단위·조건부 입력은 catalog만으로 알 수 없다(문서 01 §5 L64, CAT-5).
- KB 본문은 `next_part`/`next_offset`으로 끝까지 읽어야 한다. snippet만으로 쓰지 않는다(문서 01 §5 L62). KB의 `source:line`은 출처 식별자이며 로컬 파일이 아니다(문서 01 §5 L63).
- 실행기·KB·catalog의 버전을 맞추고 미지원 기능을 숨기지 않는다(문서 01 §5 L66, CAT-6).
- 명령의 Action/Expect/Wait 구분을 catalog나 KB가 기계적으로 주는지는 문서에 없다(HC-154의 가정과 미정). 이름으로 추론하면 안 된다(문서 03 §3, HC-059, I4).
- lifecycle의 `role`/`family`/`context_param`은 지속 동작에 쓰이지만 모든 자원 key가 catalog에 정의된 것은 아니다(문서 03 §5 L66~L67).

이 모듈 위에 실행 계획(`hbs_plan`), hilbench 클라이언트(`hbs_hilbench`), 에이전트 백엔드, 명령 설명·슬롯 뷰가 선다. 접점이 확정되기 전에는 그 작업들이 이 지식을 쓸 수 없다(`docs\architecture\interfaces.md` 접점 5).

요구사항 CAT-1~CAT-6(`docs\spec\requirements.md` 1.5), 불변식 I4·I6(`docs\architecture\overview.md` 6장)의 바탕이다.

## 목표

1. 접점 5 "명령 지식"을 제안한다(`interfaces.md` 2장). 세 가지를 함께 낸다: 설명 문서, 컴파일되는 공개 표면, 다른 작업이 쓸 fixture.
2. 접점의 보장(`interfaces.md` 4.5)을 구현하고 테스트로 보인다.
   - 바뀌지 않는 스냅샷과 버전 식별
   - 대소문자를 무시하는 이름·alias 조회
   - 항목마다 "알려짐 / 제공 안 됨 / 미검증" 구분
   - 원문 그대로의 KB 본문과 출처, 끝까지 읽었는지의 구분
   - 지어내지 않는 값 타입
   - IO와 hilbench JSON 형식을 모르는 조회와 검색
3. 이 모듈은 명령 지식의 **내부 모델과 조회·검색**만 맡는다. hilbench 응답(JSON)을 읽어 이 모델을 채우는 일은 `hbs_hilbench`의 다음 작업이다. 이번에는 그 쪽이 무엇을 넘기면 되는지를 설명 문서에 적는다.

## 필독

- `AGENTS.md` (Instruction-Rev 5)
- `docs\architecture\interfaces.md` 1·2장, 3장의 접점 5 행, 4.5
- `docs\architecture\overview.md` 4장(`hbs_catalog` 행과 "하지 않는 것"), 5장(R1), 6장(I4, I6), 7장 8번(외부 참조는 첫 일치를 고르지 않는다)
- `docs\01_개발_범위와_사용자_경험.md` §5, §7 말미(L96~L99)
- `docs\02_CSV_Params_Batch_핵심.md` §1(L18, L29)
- `docs\03_슬롯_시간_증거_표시.md` §3(이름으로 추론하지 않는다), §5(L66~L68)
- `docs\04_CLI_MCP_연동_핵심.md` §1·§2
- `docs\contracts\assumed-contract.md` 0절, 1절(HC-006~HC-013), 14.1의 HC-154, 14.2의 HC-157~HC-162, 14.4, 16·17절
- `docs\spec\requirements.md` 1.5(CAT-1~CAT-6와 수용 문장)
- `docs\architecture\quality-rules.md` 3장(FB-2, FB-5), 4장(ER-1, ER-5), 5장(TS-1, TS-5), 6장 WU-7, 8장(FX)
- `docs\architecture\dependencies.md` 1·2장(proptest)
- 본보기: 병합된 문서 접점 `docs\interfaces\hbs_doc.md`(설명 문서의 짜임과 가정 표시 방식)

## 제약

### 수정 가능 경로
- crates/hbs_catalog/**
- docs/interfaces/hbs_catalog.md
- Cargo.lock

### 이번에 허용하는 보호 경로
- crates/hbs_catalog/Cargo.toml (proptest를 dev 의존으로 추가하는 경우에만)
- Cargo.lock (위의 경우에 `hbs_catalog` 항목의 의존 목록이 바뀐다)
- docs/interfaces/hbs_catalog.md (접점 설명 문서를 새로 쓴다)

### 접점
- 쓰는 접점: 없음 | 제안할 접점: 명령 지식(`interfaces.md` 접점 5)

### 승인된 의존성 변경
- proptest: `hbs_catalog`의 dev 의존으로만(`dependencies.md` 1장). 버전은 lock에 이미 있는 것(`hbs_doc`이 쓰는 `=1.12.0`)과 같게 해서 새 패키지가 lock에 들어오지 않게 한다. feature는 필요한 것만 켠다. 쓰지 않아도 된다.
- 일반 의존은 추가하지 않는다. `hbs_catalog`은 순수 계층이다(R1). 다른 `hbs_*` 모듈에도 의존하지 않는다(gate의 의존 방향 규칙).

### 범위 밖
- hilbench의 capabilities·catalog·KB 응답(JSON)을 읽는 일, 프로세스·MCP 호출, KB를 `next_part`/`next_offset`으로 이어 읽는 호출. `hbs_hilbench`의 일이다. 이 모듈은 이어 읽은 결과를 담고 "끝까지인지"를 구분할 뿐이다.
- KB 본문을 해석해 필수 Params, 형식, Action/Expect 조합, Expect 후보를 뽑는 일(CAT-3의 표시, CAT-4). 본문의 어느 부분에서 읽는지가 문서에 없다(HC-161 미정, 요구 1.5의 수용 문장).
- "목적"으로 찾기(CAT-2의 일부). 목적이 어느 데이터에 있는지 문서에 없다. 이번 검색은 이름과 alias만이다.
- Params 값의 타입·단위·조건부 입력. 어느 작업에서도 지어내지 않는다(CAT-5).
- 실행 계획, 자원 트랙, start/stop 연결(문서 03 §5. `hbs_plan`의 일).
- 문서(`hbs_doc`)의 Command 셀과 명령 지식을 잇는 일. 모델 계층이나 실행 계획의 일이다.
- 다른 `crates\*`, `tools\`, `deny.toml`, `docs\`의 나머지.

### 그 밖의 제약
- **제품에 명령 목록을 넣지 않는다(CAT-1, 문서 01 §7 L96).**
  - 제품 코드에 명령 이름, alias, 키를 데이터로 두지 않는다.
  - 조회할 지식이 없을 때 fixture나 내장 목록으로 대신하지 않는다(I6). fixture는 테스트와 다른 작업의 개발을 위한 것이다.
- **추측하지 않는다.**
  - 인계 문서가 정한 것은 그대로 구현하고 근거를 `(문서 NN §N L행)`으로 남긴다.
  - 가정 목록의 `가정:`(HC-154, HC-157~HC-162)에 기댄 항목은 호출자가 그 가정 ID를 알 수 있게 한다. 화면이 "연동 미검증"을 붙이는 근거가 된다(가정 목록 17절).
  - `미정:`인 것은 값으로 채우지 않고 "미확정"이나 "제공 안 됨"으로 둔다(`AGENTS.md` 2절, I4).
- **이름으로 추론하지 않는다.** Action/Expect/Wait 구분, 지속 동작 여부, 시간 의미를 명령 이름이나 alias의 글자에서 끌어내지 않는다(문서 03 §3, HC-059). 예: `Expect…`, `Wait…`, `Send…`로 시작한다는 사실.
- **모르는 값은 그대로 보존한다(FB-2).** `role`, `family`, effect처럼 값 집합이 문서에 없는 항목(HC-159 미정)은 받은 글자를 그대로 보존한다. 가까운 값으로 바꾸거나 버리지 않는다.
- 대소문자 무시는 명령 이름과 alias에만 적용한다(문서 02 §1 L18, WU-7). Params 키, `role`, effect, KB id는 받은 글자 그대로 다룬다.
- 검색의 부분 일치와 일치 위치는 바이트가 아니라 문자 단위다. 한글 음절이 쪼개지지 않는다(WU-7).
- 외부 입력으로 panic하지 않는다(ER-5). 모듈 경계를 넘는 결과와 오류는 호출자가 종류를 구분할 수 있는 값이다. 메시지 문자열을 비교해 분기하게 만들지 않는다(ER-1).
- fixture의 값은 인계 문서의 예시나 명백한 가짜다(FX-1, FX-2).
  - 명령 이름은 문서의 예시(`SendCanMsgOnce`, `ExpectCanRx`, `SetContextValue`, `ExpectContextValue`, `Wait`와 alias `WaitTime`)나 `Fake…` 같은 가짜를 쓴다.
  - 허용 키, lifecycle, effect, KB 본문, 버전 문자열은 가짜다. fixture가 가짜라는 것을 fixture와 설명 문서에 적는다.
  - fixture의 내용을 hilbench의 실제 catalog처럼 쓰지 않는다.
- 접점의 모양(타입, 함수, 모듈 나눔)은 네가 정한다. 아래 수용 기준은 관찰되는 결과만 말한다.

## 수용 기준

gate가 도는 테스트와 보고서로 확인할 수 있어야 한다. 테스트의 기대값 옆에 근거(문서 절과 행, HC ID)를 적는다. 기대값은 문서에서 계산한다. 구현 출력을 복사해 기대값으로 삼지 않는다(TS-5).

스냅샷과 버전

1. 호출자가 메모리의 데이터로 명령 지식 하나를 만들 수 있다. 이 모듈은 파일·프로세스·네트워크를 쓰지 않는다(R1, `interfaces.md` 4.5). 만들어진 지식은 바뀌지 않는다. 다른 지식이 필요하면 새로 만든다.
2. 지식은 실행기·catalog·KB의 버전 식별을 각각 가진다(HC-007).
   - 버전을 받지 못했으면 그 버전은 "제공 안 됨"이다. 빈 문자열이나 기본값으로 채우지 않는다(FB-5).
   - 버전을 어디서 읽는지는 가정(HC-158)이고 이 모듈은 받은 것만 담는다.
   - 세 버전이 서로 "맞는지"는 문서가 정의하지 않았으므로 판정하지 않는다. 설명 문서에 그렇게 적는다.

명령 항목

3. 명령 항목마다 다음이 각각 "알려짐 / 제공 안 됨 / 미검증" 가운데 하나로 구분되어 조회된다(`interfaces.md` 4.5, 요구 1.5 수용 문장): alias 목록, 허용 Params 키 목록, lifecycle의 `role`·`family`·`context_param`, effect, Action/Expect/Wait 구분, KB 카드. 가정에 기대어 채워진 항목은 그 가정의 HC ID를 조회할 수 있다.
4. "제공되었고 비어 있음"과 "제공 안 됨"이 다르게 조회된다. 예: 허용 키가 0개라고 받은 명령과 허용 키 정보를 받지 못한 명령.
5. `role`·`family`·effect의 값은 받은 글자 그대로 조회된다. 가짜 값 `FakeRoleX` 같은, 이 모듈이 모르는 값도 바뀌거나 버려지지 않는다(FB-2, HC-159 미정).

이름·alias 조회

6. 이름이나 alias로 명령을 찾을 수 있고 대소문자를 무시한다(문서 02 §1 L18). fixture에 Wait 명령과 alias `WaitTime`(문서 02 §1 L29)이 있을 때, `Wait`, `wait`, `WAIT`, `WaitTime`, `waittime`, `wAiTtImE`가 모두 그 명령을 찾는다. 결과에는 명령의 원래 철자와 어느 이름·alias로 일치했는지가 보인다. 입력한 철자로 바뀌지 않는다.
7. 한 입력이 둘 이상의 명령에 일치하면 결과는 "모호"이고 후보 전체가 나온다. 첫 번째 일치를 고르지 않는다(`overview.md` 7장 8번과 같은 원칙). 예: 대소문자만 다른 두 이름, 한 명령의 alias가 다른 명령의 이름과 같은 경우. 일치가 없으면 "없음"이다. 세 결과가 서로 구분된다.
8. 대소문자 무시의 범위를 설명 문서에 적고 테스트로 보인다. ASCII 글자의 대소문자 차이는 무시된다. ASCII 밖 글자의 대소문자를 어떻게 다루는지는 문서에 없다. 무시하면 그 결정을, 무시하지 않으면 그 사실을 적는다. 어느 쪽이든 한글은 바뀌지 않는다.
9. 명령 이름으로 Action/Expect/Wait 구분을 추론하지 않는다(문서 03 §3, HC-059, I4). fixture의 `ExpectCanRx`, `SendCanMsgOnce`, `WaitForFake`처럼 이름이 구분을 암시하는 명령이라도 구분 데이터를 받지 않았으면 구분은 "미확정"이다. 이를 확인하는 테스트가 있다.

Params 키와 값 타입

10. 선택한 명령의 허용 Params 키가 받은 순서와 철자 그대로 조회된다(CAT-2, HC-159의 가정).
11. 값 타입·단위·조건부 입력은 이 모듈이 지어내 내놓지 않는다(CAT-5, 문서 01 §5 L64, 문서 04 §1 L19). 설명 문서가 이것을 호출자가 가정하면 안 되는 것으로 적는다.

KB 카드

12. KB 카드는 받은 본문 텍스트를 바꾸지 않고 그대로 조회된다(한글, CRLF 포함). 출처 식별자(문서 01 §5 L63의 `source:line`)도 받은 그대로다. 이 모듈은 그 식별자를 파일 경로로 다루지 않는다(HC-012).
13. 카드마다 끝까지 읽은 것인지, 일부인지(이어 읽을 표시가 남은 것), 모르는지가 구분된다(문서 01 §5 L62, HC-161의 가정). 일부인 카드를 끝까지 읽은 카드처럼 조회할 수 없다.

검색

14. 이름과 alias에서 부분 문자열로 명령을 찾을 수 있다. 대소문자를 무시한다(문서 02 §1 L18, CAT-2). 결과마다 어느 이름·alias의 어느 위치가 일치했는지가 문자 단위로 나온다(WU-7). 한글과 BMP 밖 문자가 든 가짜 alias로 위치가 문자 경계에 놓이는 것을 테스트가 보인다. 이 테스트는 hilbench가 한글 alias를 쓴다는 주장이 아니다.
15. 같은 지식과 같은 질의는 늘 같은 순서의 결과를 낸다. 순서의 규칙과 빈 질의일 때의 결과를 설명 문서에 적는다.

접점 제안

16. `docs\interfaces\hbs_catalog.md`가 있다. 담는 것:
    - 접점이 보장하는 것. `interfaces.md` 4.5의 항목마다 "이번에 테스트로 보임" 또는 "다음 작업"을 적는다.
    - 호출자가 가정하면 안 되는 것. 예: 버전이 늘 있다, 구분이 늘 알려져 있다, 이름의 글자로 구분할 수 있다, KB 카드가 끝까지 있다.
    - 표현을 그렇게 고른 이유.
    - `hbs_hilbench`가 이 모델을 채울 때 넘겨야 하는 것과, 각 항목이 기대는 가정의 HC ID. 이 모듈이 hilbench JSON의 키 이름을 모른다는 것.
    - 가정에 기댄 해석과 미확정으로 둔 것의 목록(HC ID와 함께).
17. 다른 작업이 쓸 fixture의 위치와 쓰는 법이 설명 문서에 있다. 실행 계획·뷰·hilbench 클라이언트 작업이 이 모듈의 내부를 몰라도 fixture로 지식을 만들어 쓸 수 있다. fixture는 "제공 안 됨"과 "미확정"이 섞인 명령을 포함한다.
18. 제품 코드(테스트·fixture 밖)에 명령 이름이나 alias가 데이터로 들어 있지 않다(CAT-1). fixture로 만든 지식은 가짜 버전 식별을 가져 실제 조회 결과와 구분된다.

공통

19. 임의의 입력(빈 문자열, 아주 긴 문자열, 제어 문자, 한글·BMP 밖 문자가 든 이름·alias·질의)에 대해 조회와 검색이 panic하지 않는다. 속성 테스트나 그에 준하는 생성 입력 테스트가 확인한다(ER-5).
20. `hbs_catalog`의 일반 의존은 0개다. gate가 통과한다.
21. 보고서에 명령 2,000개 규모의 가짜 지식에서 이름 조회와 부분 문자열 검색의 시간이 있다(release 빌드, 측정 방법 포함). 통과 기준은 아니다. 자동완성에 쓸 수 있는지 판단할 수치를 얻으려는 것이다. 시간을 단정하는 테스트는 두지 않는다.

## 추측 금지

- hilbench catalog의 키 이름, 값 집합, lifecycle이 없는 명령의 표기는 문서에 없다(HC-159 미정). 이 모듈은 JSON을 다루지 않으므로 키 이름을 적을 일이 없다. 값 집합을 정한 enum을 만들어 모르는 값을 버리거나 바꾸지 않는다.
- Action/Expect/Wait 구분이 catalog·KB의 어느 필드에 있는지는 문서에 없다(HC-154). 구분 데이터가 오는 길만 열어 두고 비어 있으면 미확정이다.
- 버전 일치의 의미, `next_part`와 `next_offset`의 차이, KB 본문 형식은 문서에 없다(HC-158, HC-161). 판정하지 않는다.
- 가정 목록에 없는데 필요한 가정이 생기면 조용히 구현에 넣지 않는다. 보고서의 "'연동 미검증'으로 둔 가정"에 행으로 제안한다(내용, 이유, 미정, 틀렸을 때 영향). 그 가정 없이 진행할 수 없으면 멈추고 묻는다.

## 보고

- 파일: D:\hbstudio-wt\coord\tasks\T008-catalog\report-r1.md (형식: docs\process\workflow.md 5.2)
- 검증: gate. `. .\ops\env.ps1` 뒤 `powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T008-catalog\brief.md`
- 보고서의 "접점" 절에 공개 표면의 요약과 fixture 위치를 적는다. "'연동 미검증'으로 둔 가정" 절에 가정 목록에 올릴 제안을 적는다.
- 창의 마지막 줄: `REPORT T008 r1 <커밋> gate=PASS|FAIL`

---

## 매니저가 정해야 하는 것 (초안 작성자: reviewer-hbstudio-1)

1. **기준 커밋.** 요청서대로 "T005가 병합된 뒤의 main"으로 비워 두었다.
   - 코드로는 `hbs_doc`에 의존하지 않는다(gate의 의존 방향: `hbs_catalog`는 의존 없음). T005를 기다릴 이유는 lock(proptest)과 설명 문서의 본보기 둘이다.
   - proptest를 쓰지 않고 본보기를 필독에서 빼면 지금 main(77ecbca)에서 바로 시작할 수도 있다.
2. **lock 동시 변경.** 이 작업은 `Cargo.lock`의 `hbs_catalog` 항목을 바꿀 수 있다. 같은 때 lock을 건드리는 작업이 없어야 한다(`dependencies.md` 2장). 지금 보이는 T006 지시서는 lock을 수정 가능 경로에 두지 않았다.
3. **접점 5의 담당.** `interfaces.md` 3장 표에는 접점 5의 담당이 dev-a로 적혀 있다. Instruction-Rev 5에서 "dev-a"는 코어·연동 트랙을 뜻하게 됐다. dev-c가 맡는다는 것을 표나 지시서에 적을지 정해야 한다.
4. **ASCII 밖 글자의 대소문자.** 문서 02 §1 L18은 "대소문자 무시"만 말한다. 초안은 ASCII는 무시하고 그 밖은 개발자가 정해 적게 했다(수용 기준 8). 매니저가 정하거나 가정 목록에 행으로 올릴지 결정해야 한다(예: "명령 이름과 alias의 대소문자 무시는 ASCII 글자에만 적용한다").
5. **"목적"으로 찾기(CAT-2).** 범위 밖으로 뺐다. 목적이 KB 본문에 있다면 hilbench의 `kb search`(IO, `hbs_hilbench`)를 쓸지, Studio가 받아 둔 KB 본문을 검색할지 정해야 한다. 정해지면 별도 작업이다.
6. **fixture의 위치.** T005는 fixture를 제품 크레이트의 공개 모듈로 냈다. 명령 지식의 fixture가 제품 크레이트의 공개 표면에 있으면 "제품에 명령 목록을 넣지 않는다"(CAT-1)와 부딪힐 수 있다. 초안은 "fixture로 만든 지식은 가짜 버전 식별로 구분된다"(수용 기준 18)로만 묶었다. fixture를 테스트 전용 경로에만 두라고 할지 정해야 한다.
7. **문서가 이름으로 정한 명령.** 문서 02 §1 L29와 문서 03 §3은 `Wait`·`WaitTime`을 이름으로 말한다. BOARD의 열린 결정("실행 모델이 문서가 이름으로 규정한 명령을 코드에 알고 있어도 되는지", M2 전)이 아직 남아 있다. 초안은 이 모듈에 어떤 이름도 내장하지 않게 했다(fixture에만 있다). 그 결정이 "알아도 된다"로 나면 그 지식은 `hbs_plan`에 둘지 이 모듈에 둘지도 정해야 한다.
8. **리뷰 담당.** 이 지시서는 reviewer-hbstudio-1이 초안을 썼으므로 이 작업의 리뷰는 reviewer-hbstudio-2가 맡는다(`reviewer.md` 2절).
