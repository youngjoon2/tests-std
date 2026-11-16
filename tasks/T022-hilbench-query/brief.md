# T022 hilbench 클라이언트 1차: 명령 지식 조회와 스냅샷 공급 (`hbs_hilbench`, 접점 7의 첫 제안)
- task: T022-hilbench-query | assignee: dev-a | worktree: D:\hbstudio-wt\dev-a
- branch: task/T022-hilbench-query | base: main@c4bbb62ca55312dcf9d4a11c7fa0a15003d3d0c9 | Instruction-Rev: 8

이 작업은 hilbench 조회의 해석 쪽이다. 대역은 다른 개발자가 T023에서, 대역을 띄운 계약 시험은 T024에서 만든다(매니저 결정 c). 둘 다 같은 가정 행에서 따로 옮긴다.

## 문제

화면이 쓰는 명령 지식(접점 5, `hbs_catalog`)은 메모리로 받은 스냅샷만 다룬다. 그 스냅샷을 hilbench에서 받아 채우는 쪽이 아직 없다. 근거는 다음과 같다.
- CAT-1: "지원 명령은 hilbench와 약속된 인터페이스로 조회(`capabilities`, `catalog`: 이름·alias·허용 키·lifecycle·effect, KB). 전체 명령 목록을 Studio에 복제하지 않는다"
- `hbs_catalog.md` 1절: 실제 응답에서 읽어 채우는 것과 KB 이어 읽기는 "`hbs_hilbench`의 후속 작업"
- `hbs_catalog.md` 4절: `hbs_hilbench`가 넘겨야 하는 것
- 로드맵 M4의 앞부분
- hilbench 클라이언트 접점(접점 7, `interfaces.md` 4.7)은 아직 제안되지 않았다. `crates\hbs_hilbench`에는 빈 뼈대만 있다.

문서가 정한 것:
- **조회 명령.** 호출 예 그대로다(문서 04 §1 L10~L14, HC-004).
  - `capabilities --json`
  - `catalog --json`
  - `kb status --json`
  - `kb search '<질의>' --kind command --top-k 5 --json`
  - `kb get '<id>' --json`
- **출력의 구분**(문서 04 §2 L26~L27):
  - catalog는 "stdout, schema/tool/commands"이다(HC-075).
  - KB는 "stdout, schema_version/ok/data 또는 error"이다(HC-076).
- **해석의 원칙.**
  - "필수 schema 오류/빈 stdout을 정상 기본값으로 채우지 않는다"(L33, HC-080).
  - "ok는 요청 성공이지 TC PASS가 아니다"(§5 L74, HC-082).
  - "capabilities로 schema/features를 확인하고 버전만으로 지원을 추측하지 않는다"(§1 L18, HC-006).
  - "catalog는 … 완전한 Params 타입 schema가 아니다"(L19).
- **명령 지식의 출처.**
  - 명령 이름·alias·허용 키·수명·effect는 catalog를, 설명·필수 Params·형식·Action/Expect 조합은 KB 본문을 읽는다(문서 01 §5 L60~L61, HC-009·HC-010).
  - "검색 snippet만으로 생성하지 않고 next_part/next_offset을 처리한다"(L62, HC-011).
  - "KB source:line은 출처 식별자"다(L63, HC-012).
- **CLI 실행.** "CLI 직접 실행은 shell 문자열 대신 argv, HILBENCH_BUSY_POLICY=fail을 쓴다"(문서 04 §6 L84, HC-102).

문서가 정하지 않아 가정 대장에 둔 것(이 작업이 기대는 행):
- 조회 응답의 공통 읽기 규칙(HC-196)
- capabilities의 형태(HC-197)
- catalog의 최상위와 명령 항목의 키(HC-198, HC-199)
- KB envelope(HC-200)
- `kb status`·`search`·`get`의 `data`(HC-201~HC-203)
- 조회 명령의 종료 코드(HC-204)
- 그 밖에 HC-155(실행 파일), HC-156(stdout의 JSON 문서 하나), HC-157·HC-159·HC-161(이 행들이 구체화한 원래 행), HC-162(KB id 조립)

## 목표

1. 호출자가 준 hilbench 실행 파일 경로로 조회 다섯을 CLI `--json`으로 실행하는 요청을 만든다. 다섯은 capabilities, catalog, `kb status`·`search`·`get`이다. 받은 출력을 가정 행대로 엄격하게 해석해, 값 또는 원문이 붙은 구분되는 오류로 돌려준다.
2. capabilities·catalog·KB의 결과로 명령 지식 스냅샷(접점 5)을 만든다.
   - 가정 행이 주는 것만 채우고 나머지는 "제공 안 됨"이다.
   - 채운 값마다 근거가 된 가정 행이 따라간다.
3. hilbench 클라이언트 접점(접점 7)의 설명 문서와 공개 표면을 처음으로 제안한다. 범위는 조회다.
4. hilbench 연동 문자열(인자, 필드 이름, 환경 변수 이름, schema 버전 값)은 이 모듈 안의 한 곳에만 있다(R3, HB-9).
5. 대역(T023)과 계약 시험(T024)이 쓸 수 있는 공개 표면과 fixture를 낸다.

## 필독

- `AGENTS.md` (Instruction-Rev 8. 3절의 hilbench 금지 사항, 5절의 메모리 주의)
- `docs\04_CLI_MCP_연동_핵심.md` 전부, `docs\01_개발_범위와_사용자_경험.md` §5(L58~L66)·§7
- `docs\contracts\assumed-contract.md`
  - 0절(읽는 법과 대역 표시의 메모)
  - 1절(HC-001~HC-013), 8절(HC-075~HC-082), 11절의 HC-102
  - 14.2절(HC-155~HC-162, HC-190, HC-196~HC-204)
  - 14.4절, 16절, 17절
- `docs\contracts\questions-for-hilbench.md` Q-01~Q-07, Q-39, Q-50, Q-51
- `docs\architecture\interfaces.md` 1·2장, 4.5, 4.7, 4.10
- `docs\interfaces\hbs_catalog.md` 전부. 특히 2절(`Knowledge`, `Evidence`, `ContractId`), 2.1, 4절(넘겨야 하는 것), 5절
- `docs\interfaces\hbs_rpc.md`의 실행 규칙과 종료 정책. 이 작업은 끝까지 실행해 출력 받기만 쓴다
- `docs\architecture\overview.md` 4장의 `hbs_hilbench` 행과 "개발 전용" 행, 5장(R3과 보충), 6장 I6·I8·I10
- `docs\architecture\quality-rules.md`
  - ST 표의 설정 1, ST-4·ST-5·ST-7
  - FB-1·FB-2·FB-5
  - ER-1·ER-5
  - HB-1~HB-9
  - TS-1·TS-6·TS-7·TS-10
  - FX-2·FX-3
- `docs\spec\requirements.md` CAT-1~CAT-6과 그 수용 기준, NFR-4·NFR-6

## 제약

### 수정 가능 경로
- crates/hbs_hilbench/**
- docs/interfaces/hbs_hilbench.md
- Cargo.lock

### 이번에 허용하는 보호 경로
- crates/hbs_hilbench/Cargo.toml (아래 의존 추가)
- Cargo.lock (워크스페이스 안의 의존과 이미 lock에 있는 serde_json 연결만. 새 외부 패키지는 없다)
- docs/interfaces/hbs_hilbench.md (새 접점 설명 문서)

### 접점
- 쓰는 접점: 프로세스·JSON-RPC 바닥(접점 10, T014 확정. 끝까지 실행해 출력 받기), 명령 지식(접점 5, T008·T011·T016 확정)
- 제안할 접점: hilbench 클라이언트(접점 7)의 조회 부분

### 승인된 의존성 변경
- 일반 의존에 `hbs_catalog`(워크스페이스)과 `serde_json`(=1.0.154. `dependencies.md` 1장 허용. 이미 lock에 있다)을 더한다.
- serde derive는 쓰지 않는다(매니저 결정 k).
- 다른 외부 의존은 없다.

### 범위 밖
- **MCP**: `mcp serve`, 도구 호출. 조회도 MCP로 하지 않는다(매니저 결정 a).
- **실행 관련**:
  - 검사(inspect), job, 결과
  - 실행 시작·취소, CLI `bench`
  - CLI `--mock`은 어떤 형태로도 쓰지 않는다(I10, HB-3)
- **대역과 계약 시험**: 대역 패키지(T023)와, 대역을 띄운 계약 시험(T024)은 이 작업 밖이다.
  - 이 작업의 시험은 손으로 쓴 응답 바이트로 한다.
  - 실제 프로세스를 띄우는 시험은 없다.
  - gate의 "개발 전용" 분류(T025)는 이 작업에 필요 없다.
- **모델 계층의 일**: 설정 1을 읽는 것, 비었을 때 기본 설치 위치(HC-002)를 해석하는 것, 조회를 언제 다시 할지, 결과를 보관하는 것, 백그라운드 조율, 화면.
- **다른 모듈의 일**:
  - `hbs_agent`의 조회 전용 통로
  - `hbs_plan`이 분류를 쓰는 일
- **해석하지 않는 것**: KB 본문의 내부 구조(14.4절)
- **제안**: 제안 P1~P8의 필드(TS-7의 "제안 포함" 구성)
- **`hbs_rpc`, `hbs_catalog`의 수정**: 바꿀 것이 있으면 보고서에 요청한다.

### 그 밖의 제약
- **이 PC에서 hilbench를 찾거나 실행하지 않는다**(AGENTS.md 3절). 시험은 손으로 쓴 응답 바이트만 쓴다.
- **실행 파일을 찾지 않는다.**
  - 경로는 호출자가 준다.
  - 이 모듈은 설정 파일, 환경 변수, PATH, 기본 설치 위치를 읽지 않는다(ST-4, I6).
  - 준 경로가 실패하면 다른 경로나 다른 수단(MCP, 캐시, fixture)으로 대신하지 않는다.
- **hilbench 프로세스는 강제 종료하지 않는 종류로만 띄운다**(I8, HB-1, 접점 10).
  - 조회를 다시 보내지 않는다. 실패한 조회를 이 모듈이 재시도하지 않는다.
  - 타임아웃이 없다(ST-3). 끝나지 않는 조회는 끝나지 않는다. 호출자가 가정하면 안 되는 것에 적는다.
- **해석은 엄격하다**(`interfaces.md` 4.7, 문서 04 §2 L33, FB-1).
  - 공통 규칙은 HC-196이다. 필수 키 누락, 타입 다름, `null`, 모르는 schema 버전, 빈 출력, UTF-8이 아닌 출력, JSON 문서 하나가 아닌 출력은 원문 발췌가 붙은 구분되는 오류다.
  - 기본값으로 채우지 않는다.
  - 응답 일부가 깨졌을 때 나머지로 만든 결과를 완전한 것처럼 내지 않는다.
- **모르는 값은 보존한다**(FB-2). 예: 오류 `code`, 기능 이름, lifecycle 문자열, `schema`·`tool`의 원문.
- **뜻을 지어내지 않는다.**
  - 버전 문자열이나 `schema` 값으로 기능 지원을 추측하지 않는다(HC-006, HB-8).
  - 명령 이름, alias, `role`·`family`·`context_param`, effect, KB 본문에서 분류·역할·증거 종류를 만들지 않는다(`hbs_catalog.md` 2.1·4절, HC-154, HC-190).
- **연동 문자열은 한 모듈에만 둔다**(R3, HB-9). 대상은 인자, 필드 이름, 환경 변수 이름, schema 버전 값이다.
  - 쓰는 문자열마다 그 근거인 가정 행 ID를 단다.
  - 가정 대장에 없는 형태가 필요해지면 구현하지 말고 보고서에 행을 제안한다(가정 대장 0절 마지막 줄).
- **외부 입력으로 panic하지 않는다**(ER-5). 외부 입력은 어떤 바이트, 어떤 종료 코드, 어떤 stderr다.
- **메모리**(`AGENTS.md` 5절): 출력 한도는 접점 10의 캡처 한도를 따른다. 응답 크기의 제곱으로 늘어나는 계산을 만들지 않는다. 시험 입력은 작게 둔다.
- 접점의 모양(타입, 함수, 오류 표현, 모듈 나눔)은 네가 정한다. 아래 수용 기준은 관찰되는 결과만 말한다.

### 매니저 결정
1. **조회 경로**(a): 조회 다섯은 모두 CLI `--json`이다. 한 조회에 경로는 하나이고, 실패해도 다른 경로(MCP 등)로 대신하지 않는다.
2. **작업 나눔**(c): 이 작업은 해석과 스냅샷 공급이다.
   - 대역은 T023, 계약 시험은 T024다.
   - 해석과 대역은 다른 개발자가 같은 가정 행에서 따로 옮긴다. 대역의 위치와 구조 규칙(b)은 T023·T025의 일이다.
3. **가정 행**(d): 조회 응답의 형태는 가정 대장 14.2절의 HC-196~HC-204다. 해석은 그 행대로 한다.
   - 코드의 HC 목록을 가정 대장 파일과 대조하는 시험은 두지 않는다. 리뷰어가 본다.
4. **분류·역할·증거 종류**(e): 문서와 가정 행으로는 채울 수 없다. 모두 "제공 안 됨"이다.
   - `role` 문자열을 역할로 옮기는 표를 만들지 않는다.
   - "제안 포함" 구성은 뒤 작업이다.
5. **대역 표시**(f): 대역은 capabilities에서 자신을 밝힌다. 그 모양(시나리오 이름 포함)은 이 작업이 접점 7 설명 문서에 정한다. hilbench의 행이 아니다(가정 대장 0절의 메모).
   - 해석기는 표시를 드러내기만 한다.
6. **capabilities와 버전**(g):
   - capabilities는 `schema`와 `features`를 가진 객체로 읽는다(HC-197).
   - `schema`의 값은 필수이되 판단하지 않고 원문으로 준다.
   - 세 버전은 "제공 안 됨"이다.
7. **종료 코드**(h): 성공은 종료 코드 0이면서 응답이 가정 형태일 때뿐이다(HC-204). 0이 아닌 코드에 뜻을 붙이지 않는다.
8. **자식 환경**(i): 부모의 환경을 물려주고 `HILBENCH_BUSY_POLICY=fail`을 덮어쓴다(HC-102).
9. **KB 이어 읽기**(j): 호출하지 않는다. 카드를 "부분"으로 두고 `next_part`·`next_offset`의 원문을 보존한다(HC-203). 나중에 MCP 도구 목록에서 `kb get`의 인자 모양을 볼 수 있으면 다시 본다.
10. **serde derive**(k): 쓰지 않는다.

## 수용 기준

gate가 도는 시험과 보고서로 확인할 수 있어야 한다. 기대값 옆에 근거(문서 절과 줄, HC ID)를 적는다. 응답 바이트 fixture는 가정 행에서 손으로 옮긴 것이고, 각 fixture가 어느 행에서 왔는지 알 수 있다(FX-3과 같은 원칙). 이 모듈의 해석 코드나 타입으로 fixture를 만들지 않는다.

요청

1. 다섯 조회 각각에 대해, 호출자가 준 실행 파일 경로와 작업 폴더로 hilbench를 한 번 실행하는 요청을 만든다.
   - 인자는 문서 04 §1 L10~L14의 모양 그대로인 argv 목록이다(HC-004).
   - 질의, kind, top-k, KB id는 호출자가 준 값이 그대로 인자가 된다. 한글, 공백, 따옴표, 빈 문자열을 시험한다(NFR-6).
   - 자식은 부모 환경을 물려받고 `HILBENCH_BUSY_POLICY=fail`을 덮어쓴다(매니저 결정 8).
   - 실행은 강제 종료하지 않는 종류다.
   - 시험은 실제 프로세스 없이 다섯 요청의 인자 목록과 환경 정책을 확인한다.
2. 경로를 받지 않으면 요청을 만들지 않는다. 실행이 실패하면(접점 10의 실행 전 거절이나 실행 오류) 그 오류가 구분되는 결과로 올라온다. 다른 실행 파일이나 수단을 시도하지 않는다(I6).
   - 제품 소스에 환경 변수 읽기, 설정 읽기, 실행 파일 탐색이 없다. 리뷰어가 검색으로 확인한다.

해석

3. 조회의 결과는 값 또는 구분되는 오류다. 오류는 적어도 다음을 구분한다.
   - 실행 실패
   - 빈 stdout
   - UTF-8이 아님
   - JSON 문서 하나가 아님
   - 형태 오류(어느 키가 빠졌거나 타입이 다르거나 `null`인지. HC-196)
   - 모르는 schema 버전
   - envelope의 `ok:false`(`error`의 `code`와 `message` 원문)
   - 종료 코드와 응답의 어긋남(HC-204)

   모든 오류에 다음이 붙는다(FB-1).
   - 한도가 있는 원문 발췌
   - 원래 값 그대로의 종료 코드
   - stderr 발췌
4. 종료 코드는 HC-204대로 다룬다.
   - 성공은 "종료 코드 0이면서 행의 형태"일 때뿐이다.
   - 0이 아닌 코드에 성공 형태가 오면 어긋남 오류다.
   - 0이 아닌 코드에 `ok:false`가 오면 envelope의 오류이고 종료 코드가 함께 실린다.
   - bench의 0/1/2/4(HC-111)를 적용하지 않는다.
   - 시험이 네 조합(0/0 아님 × 성공/`ok:false`)을 확인한다.
5. KB 조회의 `schema_version`은 JSON 정수 `1`만 받는다(HC-200).
   - 다른 정수, `"1"`, `1.0`, 누락은 모르는 schema 버전 또는 형태 오류다. 어느 쪽인지 설명 문서에 적는다.
   - `ok:true`를 판정이나 성공 증명으로 내놓지 않는다(HC-082).
6. HC-196의 공통 규칙을 시험한다.
   - 필수 키 누락
   - 선택 키 누락은 "제공 안 됨", 빈 값은 빈 값
   - `null`은 형태 오류
   - 타입 다름
   - 행이 정하지 않은 다른 키는 오류가 아님
   - 배열의 순서·중복과 문자열의 글자 보존
7. 모르는 값을 보존한다(FB-2). 다음은 받은 글자나 원문 JSON 그대로다. 바꾸거나 버리지 않는다.
   - 오류 `code`
   - 기능 이름과 그 값
   - lifecycle의 세 문자열, effect
   - catalog·capabilities의 `schema`, catalog의 `tool`
   - `kb status`의 `data`
8. 응답 종류마다 해석에 쓴 가정 행 ID와 그 상태(지금은 모두 미검증)를 호출자가 알 수 있다(4.7, 가정 대장 17절).
   - 목록은 `assumed-query-shapes` 초안 3.3절의 표와 같다. 경로의 행(HC-004, HC-075/076, HC-102, HC-155)과 형태의 행을 모두 포함한다.
   - 그 목록은 이 모듈의 한 곳에 있다.
   - 시험이 응답 종류마다 목록을 확인한다.
9. 연동 문자열은 이 모듈 안의 한 모듈(파일)에만 있다(R3, HB-9). 대상은 인자, 필드 이름, `HILBENCH_BUSY_POLICY`, schema 버전 값이다.
   - 가정 행 하나가 바뀌면 고칠 곳이 그 한 곳과 fixture뿐이다(가정 대장 16절).
   - 보고서에 그 위치와, 예로 HC-199의 `allowed_keys`가 다른 이름으로 바뀔 때 고칠 줄을 적는다.

명령 지식 스냅샷

10. capabilities·catalog·`kb status`의 결과로 접점 5의 스냅샷을 만든다.
    - **명령 레코드**: HC-199의 키로 읽은 이름, alias, 허용 Params 키, lifecycle의 세 문자열, effect다.
      - 받은 순서, 글자, 중복을 그대로 둔다.
      - 값마다 미검증 근거로 경로의 행과 형태의 행을 함께 단다(`hbs_catalog.md` 4절 예).
      - 응답에 그 키가 없으면 "제공 안 됨"이다. 있는데 비었으면 빈 값이다.
    - **세 버전**: 모두 "제공 안 됨"이다(매니저 결정 6, HC-158). `schema`, `tool`, `kb status`의 내용을 버전으로 짐작하지 않는다.
11. 분류(Action/Expect/Wait), 지속 자원·context 역할, 증거 종류는 "제공 안 됨"이다(매니저 결정 4).
    - 이름, alias, lifecycle 문자열, effect, KB 본문으로 채우지 않는다.
    - 시험에 `Wait`, `WaitTime`, `ExpectCanRx`처럼 이름이 뜻을 암시하는 가짜 명령과, `role`이 뜻을 암시하는 가짜 값을 넣어 확인한다(문서 03 §3 L51, HC-059).
12. catalog의 명령 항목 하나라도 형태가 틀리면 catalog 조회 전체가 오류다(HC-199).
    - 오류는 그 원소의 위치(배열 index)와 발췌를 가진다.
    - 나머지 항목으로 만든 스냅샷을 내지 않는다.
    - catalog를 받지 못하면 스냅샷도 없다. 빈 스냅샷이나 내장 목록으로 대신하지 않는다(`hbs_catalog.md` 3·4절, CAT-1 수용 기준).

KB

13. `kb search`의 결과는 결과 목록이다(HC-202).
    - 받은 순서대로 각 결과의 id와 snippet을 원문 그대로 준다.
    - 결과는 언제나 "더 있는지 모름"이다. 요청한 top-k와 함께 준다. 결과 목록을 "전부"로 주지 않는다(4.7의 잘림·페이지).
    - snippet은 본문이 아니다(문서 01 §5 L62).
14. `kb get`의 결과는 KB 카드로 접점 5에 넘길 수 있다(HC-203).
    - 본문과 출처(`source:line`)는 원문 그대로다(HC-012).
    - id는 받은 그대로다. `cmd:` + 이름으로 id를 만들어 조회했다면 그 근거에 HC-162가 붙는다.
    - `next_part`나 `next_offset`이 있으면 카드는 "부분"이고, 그 원문 JSON을 보존해 호출자에게 준다. 이어 읽기는 호출하지 않는다(매니저 결정 9).
    - 둘 다 없으면 "전부"이고, 그 근거에 HC-161·HC-203이 붙는다.
15. `kb status`의 `data`는 원문으로 보존하고 해석하지 않는다(HC-201).

capabilities와 대역 표시

16. capabilities의 결과는 `schema`의 원문과 기능 목록(기능 이름과 원문 값)을 준다(HC-197).
    - 지원 여부는 이 결과에서만 판단할 수 있다(HC-006, HB-8). 버전 문자열이나 `schema` 값으로 판단하는 길이 없다.
    - 모르는 기능 이름도 보존한다.
17. 대역 표시의 모양을 이 작업이 정해 접점 7 설명 문서에 적는다. 대역 표시에는 시나리오 이름이 들어간다(매니저 결정 5).
    - capabilities에 그 표시가 있으면 결과가 대역 여부와 시나리오 이름을 드러낸다.
    - 대역 표시가 없다는 것은 "실제 hilbench로 확인됨"이 아니다. 설명 문서에 적는다.
    - 대역 표시는 해석 규칙을 바꾸지 않는다. 대역의 응답도 같은 엄격함으로 읽는다(4.7: "호출자는 둘을 다르게 다루지 않는다").
    - 시험: 표시가 있는 capabilities와 없는 capabilities의 바이트 fixture로 확인한다.

결과의 성질

18. 어떤 stdout 바이트, 종료 코드, stderr에도 panic하지 않는다(ER-5). 속성 테스트가 임의의 작은 바이트로 다섯 조회의 해석을 확인한다.
19. 같은 입력 바이트면 같은 결과다.

접점

20. `docs\interfaces\hbs_hilbench.md`가 있다. 다음이 들어간다.
    - 범위와 아직 아닌 것. `interfaces.md` 4.7의 줄마다 대조한다
    - 공개 표면과 쓰는 법
    - 조회 표: 조회마다 인자, 기대 형태, 근거 HC, 오류
    - 오류 종류 목록
    - 가정 표
    - 대역 표시의 모양(17번)
    - T023·T024가 쓸 fixture. 가짜임을 밝힌다
    - 호출자가 가정하면 안 되는 것. 적어도 다음을 적는다
      - 조회는 끝난다(타임아웃이 없다)
      - `ok:true`는 판정이다
      - "제공 안 됨"은 그 명령에 그 성질이 없다는 뜻이다
      - search 결과가 전부다
      - snippet이 본문이다
      - 대역 표시가 없으면 실제로 확인된 것이다
      - 세 버전이 "제공 안 됨"이면 버전이 같다
21. `hbs_hilbench`의 일반 의존은 `hbs_rpc`, `hbs_catalog`, `serde_json`뿐이다. gate가 통과한다.

## 추측 금지

- 문서 01~05와 가정 대장에 없는 필드, 인자, 값을 쓰지 않는다. 필요하면 구현하지 말고 보고서에 가정 행을 제안한다.
- 문서의 예시값(`'CAN 수신 확인'`, `--top-k 5`, `cmd:ExpectCanRx`)은 형태를 보이는 것이다. 고정값으로 쓰지 않는다.
  - `--kind`의 값 목록은 미정이다(HC-161, HC-202).
- 조회 명령의 0이 아닌 종료 코드에 뜻을 주지 않는다(HC-204, 14.4절).
- 이어 읽는 호출의 인자를 지어내지 않는다(14.4절).
- capabilities의 기능 이름으로 hbstudio의 기능 켜기·끄기를 이 작업에서 정하지 않는다. 그것은 화면 쪽 작업이다.

## 보고

- 파일: D:\hbstudio-wt\coord\tasks\T022-hilbench-query\report-r1.md (형식: docs\process\workflow.md 5.2)
- 검증: gate. `. .\ops\env.ps1` 뒤 `powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T022-hilbench-query\brief.md`
- 기준 main에는 `hbs_rpc`의 알려진 간헐 실패가 있다: `crates/hbs_rpc/tests/transport.rs`의 `malformed_input_is_visible_and_connection_continues`가 가끔 `query owned tree: missing process identifier`로 실패한다. 고친 것이 T020에서 리뷰 중이다. gate가 이 시험 하나만 이 오류로 실패하면 `hbs_rpc`를 고치지 말고 gate를 다시 돌려 통과를 확인하고, 만난 횟수와 출력을 보고서의 "gate 출력"에 적는다. 다른 실패는 평소대로 다룬다.
- 보고서의 "접점" 절에 다음을 적는다.
  - 제안한 표면
  - fixture의 위치
  - 연동 문자열이 있는 한 곳
  - 대역 표시의 모양
- "'연동 미검증'으로 둔 가정"에 응답 종류별 HC 목록을 적는다.
- 창의 마지막 줄: `REPORT T022 r1 <커밋> gate=PASS|FAIL`
