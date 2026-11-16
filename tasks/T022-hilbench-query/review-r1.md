# T022 r1 리뷰
- task: T022-hilbench-query | round: 1 | reviewed_commit: 7d35924403d630efc8b927c34442e23b652118d0
- main_at_review: 551da0b44770c9e166ed547a9cb793e419498b06 | merge_tree: affd5166b6165a9991c398232071c2f25f66a13c | conflict: 없음
- gate_on_merge: PASS(`missing process identifier` 없음) | verdict: 수정 필요 (주요 1)
- reviewer: reviewer-hbstudio-2 (review worktree `D:\hbstudio-wt\review-2`. 매니저 결정 `decision-1.md`를 수용 기준 3의 경계로 보았다)
- 앞선 시험 병합: 처음에는 main 2183a738e891f64c906979dcc411ba8d605cc870 위에서 했다(merge_tree `21841191c52ee6f2f620b7050119c8f785bb35d4`, gate PASS, 시험 234개). 그 뒤 main이 551da0b로 움직였다(T019 병합과 접점 8 기록). 매니저의 요청대로 551da0b 위에서 시험 병합과 gate를 다시 했고, 머리의 값은 그 결과다.

## 수행한 검증

1. **3절 절차** (`$wt = D:\hbstudio-wt\review-2`)
   - 0단계: `status --porcelain` → 비어 있음.
   - 1단계: main = `551da0b44770c9e166ed547a9cb793e419498b06`(매니저가 알린 값과 같다). 브랜치의 기준은 c4bbb62이고 커밋은 하나다.
   - 2~4단계: `switch --detach 551da0b` → `merge --no-ff --no-edit 7d35924` 충돌 없음. 시험 병합 커밋은 `c92b60417b67e317eee9b1d610dd5a54c83e29bc`, `HEAD^{tree}`는 `affd5166b6165a9991c398232071c2f25f66a13c`다.
   - Cargo.lock은 두 작업이 다른 항목을 고쳤고 자동으로 합쳐졌다. 병합 결과에서 `hbs_debug`의 의존은 hbs_catalog, hbs_doc, hbs_plan, proptest이고, `hbs_hilbench`의 의존은 hbs_catalog, hbs_rpc, serde_json이다. 둘 다 각 작업의 것과 같다.
   - 5단계: 같은 PowerShell 호출 안에서 `D:\hbstudio\ops\env.ps1`(→ `hbstudio env OK: release: 1.98.1, host: x86_64-pc-windows-msvc, cwd=D:\hbstudio-wt\review-2`)을 돌린 뒤 main의 `tools\gate.ps1 -Tree $wt -Brief …\T022-hilbench-query\brief.md -ChangeBase 551da0b…`를 돌렸다. 시작 전 여유 commit은 13.5 GiB였다.
     - 결과: PASS, exit 0. 통과한 시험은 256개이고, hbs_hilbench는 queries 13, properties 2다.
     - 기준 뒤에 main에 들어온 T020(hbs_rpc)·T019(hbs_debug)와 함께 컴파일되고 통과한다.
     - `query owned tree: missing process identifier`는 나오지 않았다.
   - 6단계: `git diff --stat 551da0b...7d35924` → 19개 파일이다. `Cargo.lock`, `crates/hbs_hilbench/**`(Cargo.toml, fixtures 10, src 4, tests 2), `docs/interfaces/hbs_hilbench.md`가 바뀌었다. 모두 수정 가능 경로와 허용된 보호 경로 안이다. 바뀐 파일은 모두 `i/lf w/lf`다.
2. **구현을 읽기 전에 가정 행에서 정한 기대값**
   - argv(HC-004)
     - `capabilities --json`
     - `catalog --json`
     - `kb status --json`
     - `kb search <질의> --kind <kind> --top-k <k> --json`
     - `kb get <id> --json`
   - 환경: 부모를 물려받고 `HILBENCH_BUSY_POLICY=fail`만 덮어쓴다(HC-102).
   - capabilities(HC-197): `schema`(필수, 원문), `features`(필수, 객체, 이름 → 원문)다. 버전은 읽지 않는다.
   - catalog(HC-198·HC-199)
     - `schema`, `tool`, `commands`가 필수다. 앞의 둘은 원문이고 `commands`는 배열이다.
     - 원소: `name`은 필수 문자열이다. `aliases`, `allowed_keys`는 선택 문자열 배열이다. `lifecycle`은 선택 객체이고, 그 안의 세 키는 선택 문자열이다. `effect`는 선택 문자열이다.
     - 원소 하나라도 틀리면 전체가 오류이고, 그 index와 발췌가 붙는다.
   - KB envelope(HC-200)
     - `schema_version`은 필수이고 정수 `1`만 받는다. `"1"`, `1.0`은 모르는 버전이다.
     - `ok`는 필수 boolean이다. 참이면 `data`가 필수이고 `error`는 있으면 안 된다. 거짓이면 그 반대다.
     - `error`는 `code`·`message`(필수 문자열)를 가진 객체다.
   - 조회별 data
     - `kb status`: `data` 원문(HC-201)
     - `kb search`: `data.results` 배열의 원소마다 `id`·`snippet`(필수 문자열). 늘 "더 있는지 모름"이다(HC-202).
     - `kb get`: `body`(필수 문자열), `id`(선택 문자열), `sources`(선택 문자열 배열), `next_part`·`next_offset`(선택 원문). 둘 중 하나라도 있으면 "부분"이다(HC-203).
   - 공통 규칙(HC-196): 필수 누락, `null`, 타입 다름은 형태 오류다. 선택 키가 없으면 "제공 안 됨"이다. 다른 키는 무시한다. 배열의 순서와 중복은 그대로다. **같은 키가 한 객체에 두 번 나오는 경우는 미정**이다.
   - 종료 코드(HC-204): 성공은 0이면서 형태가 맞을 때뿐이다. 0이 아닌 코드에 성공 형태면 어긋남이다. `ok:false`는 코드와 상관없이 envelope 오류이고 코드를 함께 보인다.
3. **코드 읽기** (diff 전체와 병합 상태의 파일)
   - 해석 순서(`wire.rs:decode_inner`): 캡처 한도 → 빈 stdout(공백만 있는 경우 포함) → UTF-8 → `RawValue`로 JSON 문서 하나 → 최상위 객체 → 조회별 형태 → 종료 코드.
   - 형태 오류와 envelope 오류는 종료 코드 확인보다 먼저 정해지고, 종료 코드가 함께 실린다.
   - 위 기대값과 견주었다: HC-197~HC-204의 키 이름, 필수와 선택, 타입이 한 글자씩 같다. HC-196 ①~⑥도 같다.
   - 예외가 하나 있다. 객체는 `serde_json::from_str::<BTreeMap<String, &RawValue>>`로 읽는다(`wire.rs:279`). 그래서 같은 키가 두 번 오면 앞의 값이 버려진다(F1).
   - 연동 문자열
     - 인자, 필드 이름, `HILBENCH_BUSY_POLICY`, schema 버전 값, `cmd:`, 대역 표시 키는 모두 `src/wire.rs`의 상수에 있고, 줄마다 HC 근거가 붙어 있다.
     - `lib.rs`, `model.rs`, `error.rs`에 있는 문자열은 `error.rs`의 표시 형식 하나뿐이다.
     - 제품 소스를 검색했다. 환경 변수 읽기, 파일, PATH, 프로세스 API가 없다. `wire.rs:423`의 `Command::new`는 `hbs_catalog`의 명령 레코드다.
   - 분류, 역할, 증거 종류, 세 버전
     - `hbs_catalog::Command::new`는 `kind`, `roles`, `evidence_kind`, `kb_cards`를 모두 `NotProvided`로 둔다(`hbs_catalog/src/model.rs:106~121`). `command_inner`는 그 넷을 건드리지 않는다.
     - `KnowledgeSnapshot::new`는 세 버전을 늘 `NotProvided`로 만든다.
     - 값이나 이름에서 이 넷을 만드는 경로가 없다.
   - 진단
     - 캡처된 출력의 오류에는 stdout·stderr 각 512바이트 발췌와 잘림 표시, 원래의 `Exit`가 붙는다.
     - 실행 실패(`finish`의 `Err`)는 원래 `hbs_rpc::Error`를 보존하고, 세 진단을 `None`으로 둔다. decision-1의 경계와 같다.
   - 기준 8의 HC 목록은 `wire.rs:contracts` 한 곳에 있다. 초안 `assumed-query-shapes.md` 3.3절의 표에 모든 조회의 HC-102를 더한 것과 같다. 시험(`all_response_contract_lists_include_route_shape_and_unverified_status`)은 목록을 따로 손으로 적었고, 그것을 `contracts()`와 응답의 Evidence 양쪽과 견준다.
   - fixture
     - 9개 JSON과 README가 있다. 값은 `FAKE`, `fake:`, 문서의 예시 이름(Wait, WaitTime, ExpectCanRx)뿐이다. 사용자 경로, 포트, 주소, 계정, 장비 값은 없다.
     - 시험 안의 경로도 `C:\FAKE-ONLY\…`의 가짜다.
4. **찔러 보기** (review worktree 안의 임시 시험 `crates/hbs_hilbench/tests/zz_review_probe.rs`. 지금은 지웠다. 종료 코드는 모두 0)

   | 입력(stdout) | 조회 | 결과 |
   |---|---|---|
   | `{"schema_version":1,"ok":false,"ok":true,"data":{}}` | kb status | **성공** (`data={}`) |
   | `{"schema_version":1,"ok":true,"ok":false,"error":{"code":"x","message":"y"}}` | kb status | Envelope 오류 |
   | `{"schema_version":2,"schema_version":1,"ok":true,"data":{}}` | kb status | **성공** |
   | `{"schema_version":1,"ok":true,"data":{"a":1},"data":{"b":2}}` | kb status | **성공**, `data={"b":2}` |
   | `{"schema":1,"features":{"fake":true,"fake":false}}` | capabilities | **성공**, features `[("fake","false")]` |
   | `{"schema":1,"features":{},"hbstudio_surrogate":{"scenario":"a"},"hbstudio_surrogate":{"scenario":"b"}}` | capabilities | **성공**, `Declared { scenario: "b" }` |
   | `{"schema":1,"tool":1,"commands":[{"name":"A"}],"commands":[{"name":"B"}]}` | catalog | **성공**, 명령 `["B"]` |
   | `{"schema":1,"tool":1,"commands":[{"name":"A","name":"B"}]}` | catalog | **성공**, 명령 `["B"]` |
   | `{"schema_version" :  1  ,"ok":true,"data":{}}` | kb status | 성공(값 둘레의 공백) |
   | 앞뒤에 공백·개행이 있는 정상 envelope | kb status | 성공 |
   | `"schema_version":-0` | kb status | UnknownSchema |
   | `"body":"\ud800"`(짝 없는 surrogate escape) | kb get | Shape(ExpectedString). 원문 발췌가 붙는다 |

5. **변이 시험** (한 번에 하나씩. 매번 `crates/hbs_hilbench/src`를 되돌리고 `cargo test -j 4 -p hbs_hilbench --test queries --test properties`. 2183a73 병합 트리에서 했다. 스크립트는 scratchpad의 `t022r1_mutate.py`, `t022r1_mutate.ps1`)

   | 변이 | 내용 | 결과 |
   |---|---|---|
   | exit_check_removed | 종료 코드 확인 없음 | 잡힘 |
   | exit_none_success | `Exit { code: None }`을 성공으로 | 잡힘 |
   | version_lenient | `1.0`, `"1"`을 1로 | 잡힘 |
   | forbidden_removed | `ok`와 `data`/`error`의 배타 검사 없음 | 잡힘 |
   | optional_allows_null | 선택 키의 `null` 허용 | 잡힘 |
   | required_allows_null | 필수 키의 `null` 허용 | 잡힘(2) |
   | partial_only_next_part | `next_offset`만 있으면 "전부" | 잡힘 |
   | catalog_skip_bad | 틀린 원소를 빼고 나머지로 catalog | 잡힘(2) |
   | surrogate_ignored | 대역 표시를 읽지 않음 | 잡힘 |
   | argv_kind_dropped | `--kind`와 그 값 빠짐 | 잡힘 |
   | env_no_override | busy 정책을 덮어쓰지 않음 | 잡힘 |
   | caps_drop_hc102 | capabilities 근거에서 HC-102 빠짐 | 잡힘 |
   | whitespace_not_empty | 공백만 있는 stdout을 빈 출력으로 보지 않음 | 잡힘 |
   | aliases_swapped | aliases와 allowed_keys를 바꿔 읽음 | 잡힘 |
   | hc162_always | id를 조립하지 않아도 HC-162 | 잡힘(2) |
   | diag_stderr_dropped | 오류의 stderr 발췌를 비움 | 잡힘(6) |
   | excerpt_larger | 발췌 한도 512 → 4096 | 잡힘(3) |
   | element_excerpt_parent | catalog 원소 오류의 발췌가 원소가 아님 | 잡힘 |

   - 18개가 모두 잡혔다. 괄호가 없으면 실패한 시험은 하나다. 끝난 뒤 `git status --porcelain`은 비어 있다.

## 수용 기준 대조

| 기준 | 판정 | 근거 |
|---|---|---|
| 1 | 확인됨 | argv 다섯, 경로와 CWD, 한글·공백·따옴표·빈 문자열·`007`, 상속과 덮어쓰기, Cooperative. 변이 argv_kind_dropped, env_no_override |
| 2 | 확인됨 | 경로 없음·빈 경로 → MissingExecutable. RPC 오류 세 종류의 원본 보존. 소스 검색(수행한 검증 3) |
| 3 | 확인됨(decision-1의 경계) | 캡처된 출력의 오류: 구분되는 종류 여덟과 진단 셋. 실행 실패: 원본 보존과 `None` |
| 4 | 확인됨 | 세 KB 조회 × 종료 코드 7가지(0, 1, 2, 4, 0xffffffff, −7, 없음) × 성공/`ok:false`. capabilities·catalog의 어긋남. 변이 둘 |
| 5 | 확인됨 | 2/−1/0/1.0/1e0/"1"/true/{}/[] → UnknownSchema, 누락 → Missing, null → Null. 설명 문서 4절에 어느 쪽인지 적었다 |
| 6 | 확인됨 | 필수, 선택, 빈 값, null, 타입, 추가 키, 순서·중복·글자 |
| 7 | **미충족(F1)** | 모르는 값의 원문 보존은 확인됨. 다만 같은 이름의 기능이 두 번 오면 하나가 버려진다 |
| 8 | 확인됨 | 수행한 검증 3 |
| 9 | 확인됨 | `src/wire.rs` 한 곳. 보고서에 `ALLOWED_KEYS`(31줄)를 적었다 |
| 10 | 확인됨 | 순서·글자·중복 보존, 미제공과 빈 값의 구분, 값마다의 근거, 세 버전 미제공 |
| 11 | 확인됨 | 이름이 Wait/WaitTime/ExpectCanRx이고 `role`이 "ResourceStart", effect가 "Expect ReceptionWindow"인 가짜 명령. 추가 키 `classification`, `roles`, `evidence_kind`에도 넷 모두 미제공 |
| 12 | 확인됨 | `commands[1]`의 오류, 원소 발췌, stdout 접두사 밖의 원소. 변이 catalog_skip_bad |
| 13 | 확인됨 | 순서·중복·원문, `requested_top_k` 원문("03"), 늘 MoreUnknown |
| 14 | 확인됨 | 본문 CRLF, 출처, id, continuation 원문, false/0/빈 문자열도 "부분", HC-162의 전파 |
| 15 | 확인됨 | `data` 원문 보존 |
| 16 | 확인됨 | schema 원문, 기능 이름과 원문 값, 버전·schema로 지원을 판단하는 API 없음 |
| 17 | 확인됨 | 설명 문서 6절. 표시가 있는 fixture와 없는 fixture, 잘못된 표시 넷 |
| 18 | 확인됨 | 속성 시험(고정 seed 22, 1,024회 × 다섯 조회)과 정상 fixture의 모든 접두사·한 바이트 손상 |
| 19 | 확인됨 | 같은 시험 |
| 20 | 확인됨 | 설명 문서 1~8절. 기준이 든 "가정하면 안 되는 것" 일곱이 모두 8절에 있다 |
| 21 | 확인됨 | 일반 의존 셋(hbs_rpc, hbs_catalog, serde_json `=1.0.154` + raw_value). gate의 Architecture PASS |

## 결함

F1 [주요] `crates/hbs_hilbench/src/wire.rs:277~286`(`object`: `serde_json::from_str`로 `BTreeMap<String, &RawValue>`를 읽음). 설명 문서 `docs/interfaces/hbs_hilbench.md` 3절의 "필드 접근은 serde_json의 map 읽기 결과를 따른다"도 해당한다.
- 어긴 요구
  - 수용 기준 7: "기능 이름과 그 값 … 바꾸거나 버리지 않는다"
  - 지시서 "그 밖의 제약": "응답 일부가 깨졌을 때 나머지로 만든 결과를 완전한 것처럼 내지 않는다"
  - HC-196의 미정("같은 키가 한 객체에 두 번 나오는지")과 가정 대장 0절("`미정:` 뒤는 가정조차 하지 않은 것")
  - `AGENTS.md` 2절 2항(문서에 없는 것을 추측으로 채우지 않는다)
- 실패 방식: 한 JSON 객체 안에 같은 키가 두 번 오면 앞의 값이 아무 표시 없이 버려진다. 결과는 성공 값이고, 근거와 진단 어디에도 그 사실이 없다(수행한 검증 4). 예는 다음과 같다.
  - `{"schema_version":1,"ok":false,"ok":true,"data":{}}`는 kb status **성공**이다. 실패를 알렸을 수도 있는 응답이 정상으로 보인다.
  - `{"schema_version":2,"schema_version":1,…}`는 모르는 schema 버전 검사를 지나간다.
  - `"features":{"fake":true,"fake":false}`는 기능 하나(`false`)로 줄어든다.
  - `"commands":[…A…],"commands":[…B…]`는 명령 목록 하나가 통째로 사라진다. 그런데 catalog는 완전한 목록처럼 나온다.
  - 대역 표시가 둘이면 뒤의 시나리오만 남는다.
- 기대: 가정 대장이 뜻을 정하지 않은 입력이다. 그런 입력이 어느 한 값으로 정해진 정상 결과로 보이지 않아야 한다.
- 설명 문서는 "이 작업은 중복 객체 키의 의미를 확정하지 않는다"고 적는다. 하지만 코드는 "뒤의 값"으로 확정하고, 호출자는 그것을 알 수 없다. 시험은 이 입력을 쓰지 않는다.
- 실제 hilbench가 중복 키를 낼 가능성은 낮다고 본다. 하지만 등급은 결과로 정했다. 실패를 알릴 수 있는 응답이 성공으로 보이고, 목록 일부가 버려진 catalog가 완전하게 보인다.

## 지시서의 문제

- HC-196은 "같은 키가 한 객체에 두 번 나오는지"를 미정으로 두면서, 답을 받기 전에 hbstudio가 어떻게 할지는 적지 않았다. 지시서도 이 경우를 따로 말하지 않는다. F1은 일반 원칙(미정은 가정하지 않는다, 나머지로 만든 결과를 완전한 것처럼 내지 않는다)으로 셌다. 질문 목록 Q-01·Q-02·Q-05의 "답 전까지" 칸에도 이 경우가 없다.
- 수용 기준 3의 경계는 매니저가 decision-1로 정했다(실행 실패에서는 붙일 진단이 없다). 그 결정대로 보았다.

## 대역 표시의 모양(매니저 요청 5)

설명 문서 6절에 정해져 있다. capabilities 최상위의 선택 키 `hbstudio_surrogate`이고, 값은 객체, `scenario`는 필수 문자열이다. 모양 자체에 결함은 없다고 본다. 이유는 다음과 같다.
- hilbench의 `features` 이름 공간과 섞이지 않는다.
- 이름이 `hbstudio_`로 시작해 실제 응답의 키와 겹칠 가능성이 낮다.
- 대역 표시도 다른 키처럼 엄격하게 읽는다(null, 타입, `scenario` 누락은 형태 오류). 대역의 실수가 드러난다.

T023을 위한 메모 둘이다.
- 표시는 capabilities에만 있다. catalog와 KB 응답에는 없고, 파서도 거기서는 읽지 않는다(HC-196 ⑤에 따라 다른 키는 무시).
  - `KnowledgeSnapshot`은 capabilities를 함께 묶으므로 대역 여부가 보인다.
  - 하지만 `kb search`·`kb get`의 결과 하나만으로는 대역에서 온 것인지 알 수 없다. 같은 실행 파일에서 온 응답을 묶는 일은 모델 계층에 있다(설명 문서 2절과 6절).
- F1 때문에 표시 키가 두 번 오면 뒤의 것이 이긴다.

## 확인하지 못한 것과 이유

- 실제 hilbench가 필요한 모든 것: 응답 JSON의 실제 키와 타입, 종료 코드, `--kind` 값, KB id 규칙. 이 PC에 설치본이 없다. 모든 해석은 가정 행에 기대며 연동 미검증이다.
- 실제 프로세스를 띄운 조회: 이번 시험은 손으로 쓴 바이트만 쓴다(지시서대로). `Request::execute`는 `hbs_rpc::run` 한 번 호출임을 코드 읽기로 확인했다. 대역을 띄운 계약 시험은 T024다.
- 큰 응답의 성능: 해석은 future를 poll하는 실행기에서 돈다. 백그라운드에 두는 것은 모델 계층의 일이다(설명 문서 2절). 측정하지 않았다.
- 짝 없는 surrogate escape(`"\ud800"`)가 든 문자열은 `ExpectedString`으로 거절된다. 문자열이 아니라서가 아니라 Rust 문자열로 나타낼 수 없어서다. 원문 발췌가 붙으므로 결함으로 세지 않았다.

## gate 출력

551da0b 위 시험 병합 트리. main 사본(`D:\hbstudio\tools\gate.ps1`)으로 돌렸다. 전체 로그는 `D:\hbstudio-wt\review-2\target\t022r1-gate-551da0b.log`다.

```text
[gate] START inputs
> git merge-base --is-ancestor c4bbb62ca55312dcf9d4a11c7fa0a15003d3d0c9 HEAD
> git merge-base --is-ancestor 551da0b44770c9e166ed547a9cb793e419498b06 HEAD
[gate] Brief=D:\hbstudio-wt\coord\tasks\T022-hilbench-query\brief.md; change-base=551da0b44770c9e166ed547a9cb793e419498b06
[gate] START toolchain
> rustc -vV
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc; tree=D:\hbstudio-wt\review-2
[gate] START format
[gate] START clippy
[gate] START tests
...
     Running tests\properties.rs (target\debug\deps\properties-641eb72d053544a3.exe)
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.08s
     Running tests\queries.rs (target\debug\deps\queries-26b7cc22eb5957b3.exe)
test result: ok. 13 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
...
(전체 256개 통과, 실패 0)
[gate] START dependencies
> cargo metadata --format-version 1 --all-features --locked
[gate] Architecture: 7 workspace modules; R1 and dependency directions PASS
[gate] Licenses: 50 external packages checked regardless of publication restrictions; workspace membership uses exact Cargo IDs
> cargo deny --manifest-path D:\hbstudio-wt\review-2\Cargo.toml --metadata-path D:\hbstudio-wt\review-2\target\gate-dependencies-3ccedabbc35040079308c4d32c752183.json --workspace --all-features --locked --config D:\hbstudio\deny.toml check licenses sources
licenses ok, sources ok
[gate] START paths
[gate] Paths: 19 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
```
