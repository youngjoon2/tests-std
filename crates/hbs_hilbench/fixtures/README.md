# T022 조회 바이트 fixture

모두 **가짜 개발 자료**다. 실제 설치본·장비에서 얻은 값이 없고, 해석 코드나 Rust 타입으로 생성하지 않았다. 가정 대장 14.2절을 읽어 JSON을 손으로 썼다. 제품 소스는 이 파일을 포함하거나 읽지 않는다. T023은 같은 가정 행에서 독립적으로 응답을 만들며, T024는 이 바이트와 공개 `Query::decode`/`Request` 표면을 참고할 수 있다.

공통: HC-156·HC-196의 UTF-8 JSON 객체 하나, HC-204의 종료 코드 정책. 파일은 UTF-8, BOM 없음, LF 끝이다. 본문 내부 CRLF는 JSON escape로 명시했으며 시험에서 디코딩한 바이트를 확인한다. 기본 시험 종료 코드는 0, stderr는 빈 바이트이며 오류 조합 시험이 이를 명시적으로 바꾼다.

| 파일 | 직접 옮긴 행 / 기대값 |
|---|---|
| capabilities.json | HC-157·HC-197. schema와 기능 값 원문, 미래 기능 이름. 기능 값의 null은 고정 필드 null과 다르며 기능 값은 해석하지 않는다. |
| capabilities-surrogate.json | HC-197 + 접점 7의 Studio 대역 계약. 시나리오 fake-query-complete. |
| catalog.json | HC-075·HC-159·HC-198·HC-199. 네 항목 순서·중복·빈 값·미제공. 문서 예시 이름 Wait/WaitTime/ExpectCanRx도 가짜 metadata와 짝지었다. 추가 의미 필드는 해석하지 않는다(HC-154·HC-190). |
| catalog-invalid.json | HC-196·HC-199. commands[1].aliases의 null 때문에 전체 오류. |
| kb-status.json | HC-076·HC-200·HC-201. data 원문, 버전 추론 금지. |
| kb-search.json | HC-200·HC-202. 결과 순서·중복, 더 있는지 모름. |
| kb-get-complete.json | HC-011·HC-012·HC-161·HC-200·HC-203. 본문·출처 원문과 전부. |
| kb-get-partial.json | HC-200·HC-203. 부분, 두 continuation 원문, 빈 id·sources. |
| kb-error.json | HC-200·HC-204. 알려지지 않은 code·message 보존. 종료 코드 0/0 아님 모두 envelope 오류. |

`tests/queries.rs`의 작은 JSON 리터럴도 각 시험 옆의 행에서 손으로 옮긴 부정 fixture다. `tests/properties.rs`는 바이트와 종료 코드를 생성하며 실제 프로세스를 띄우지 않는다.

## T078 명령 분류 제안 fixture

`classification-capabilities.json`은 HC-226의 `command_classification.schema:1`을
선언한다. `classification-invalid.json`은 HC-228의 조건 대기에서 문자열이어야 하는
`commands[1].wait.timeout_param`을 null로 둔다. 둘 다 가짜 이름만 사용한 수기 응답이다.
`tests/classification.rs`와 모델의 명령 지식 공급 시험이 함께 사용한다. capability가
있으면 `KnowledgeSnapshot::new`가 원소 위치·발췌가 있는 형태 오류를 반환하고,
없으면 같은 catalog가 성공하며 네 의미 필드는 제공 안 됨이다. 나머지 P11 경계 입력도
`tests/classification.rs`에 손으로 썼다. 대역은 이 fixture를 참조하지 않는다.

## T041 결과 요약 fixture

이 파일들도 가정 행을 읽어 손으로 쓴 가짜 자료다. `files`의 이름과 배열 원소는 뜻을 가정하지 않는 자리표시이며, 실제 결과가 아니다. T037 대역은 이 fixture를 읽지 않고 같은 가정 행에서 독립적으로 응답을 만든다. 두 구현의 대조는 후속 계약 시험이다. 모든 파일은 UTF-8, BOM 없음, LF 끝이다.

| 파일 | 뜻과 근거 |
|---|---|
| summary-tools.json | 검사·시작·조회·취소·요약 도구 목록. 정확한 이름, properties와 required 확인(HC-209·216) |
| summary-normal.json | 선택 키가 제공된 SUMMARY. TC 둘과 별도 명령 집계, 큰 수·소수·지수·한글·BMP 밖 글자. 파일 있음과 내용 획득 불가는 별개(HC-223·224·120, 결정 A·E) |
| summary-empty-tc.json | 빈 TC 배열의 수는 0, 실행된 TC 없음이며 PASS 아님(HC-113·224) |
| summary-incomplete.json | 보고 미완, 경고, 파일 없음과 모름을 각각 유지(HC-121·224) |
| summary-empty.json | data 빈 객체: 선택 값 전부 제공 안 됨. 0/false/빈 배열로 채우지 않음(HC-196·224) |
| summary-not-found.json | not_found와 가짜 메시지를 보존하고 job 완료/TC 실패로 바꾸지 않음(HC-107·223) |

envelope 자리는 HC-215·207·208이며, 시험에서 위 JSON을 content의 단일 text에 넣는다. `tests/summary_decode.rs`는 프로세스 없는 해석·속성 시험, `src/summary_tests.rs`는 T027 test-only peer와 T040 대기 상한을 쓰는 송신·수명 시험이다.

## T092 RESULT 바이트 fixture

직접 쓴 가짜 자료다. 예시 한 행은 문서 05 §6 L83~84를 옮긴 구조 설명용이며
실제 HW 결과가 아니다(L87). 나머지는 명백한 Fake 값이다. 받는 도구·job·경로를
가정하지 않는다. HC-124·175·225의 **연동 미검증** 해석과 뒤의 행 대응 작업이 쓴다.
`tests/result_read.rs`는 `include_bytes!`로 읽고, 아래 바이트 성질을 검사한다.

| 파일 | 내용 | 바이트 성질 |
|---|---|---|
| result-example.csv | 문서 예시. Details·Result·ReasonCode는 글자 그대로 | UTF-8, BOM 없음, LF, 끝 LF |
| result-repeated.csv | 같은 TC#/Sequence/Command 두 행, 서로 다른 설명. 유일 대응하지 않음(문서 05 §6 L91) | UTF-8, BOM 없음, LF, 끝 LF |
| result-quoted.csv | u64 초과 번호, 둘레 공백, 빈 셀, dash, 쉼표·이중 인용·한글·BMP 밖 문자. 내부 Params/Details 문법은 읽지 않음 | UTF-8, BOM 없음, LF, 끝 LF |
| result-bom-crlf.csv | 맨 앞 BOM과 두 물리 행 | UTF-8 BOM, CRLF 두 개, 끝 CRLF |
| result-header-only.csv | 헤더만 있음. 행 없음은 PASS나 실패 없음이 아님 | UTF-8, BOM 없음, 줄바꿈 없음 |
| result-header-params.csv | 넷째 이름 Params 오류, 아래 행은 컬럼 연결 없음 | UTF-8, BOM 없음, LF, 끝 LF |
| result-header-order.csv | 앞 두 이름 순서 오류 | UTF-8, BOM 없음, LF, 끝 LF |
| result-broken.csv | 셀 수 부족, 인용 위치 오류 두 종류, 주석처럼 보이는 줄·빈 줄·공백 줄 | UTF-8, BOM 없음, LF, 끝 LF |
| result-open-quote.csv | 마지막 물리 행에서 열린 인용. 잘림으로 단정하지 않음 | UTF-8, BOM 없음, LF 하나, 끝 줄바꿈 없음 |
| result-continuation.csv | 열린 인용 다음의 #·빈 줄·데이터처럼 보이는 줄도 미확정 구역 | UTF-8, BOM 없음, LF/CRLF/CR 혼합, 끝 단독 CR |

같은 시험 파일의 작은 리터럴은 전체 인용 헤더, 대소문자·누락·추가·모르는 첫
이름, 비 UTF-8, 잘못된 헤더의 열린 인용, 셀 수 초과를 추가한다. 외부 파일 IO나
실제 hilbench 실행은 없다. fixture를 입력 행과 연결하는 구현은 이번 범위 밖이다.
## P4 source locator fixture (T094)

| 파일 | 출처와 독립 기대값 | 바이트 성질 |
|---|---|---|
| `result-locator.csv` | HC-236·240/P4. 열 번째 SourceLine: 1, u64 초과 정수, 빈 값, 잘못된 01, fake-line. 마지막 두 행도 아홉 값은 보존 | UTF-8, BOM 없음, LF, 마지막 LF 있음. 실제 결과가 아닌 가짜 값 |

`tests/source_locator.rs`가 명시적 기대 헤더, 원문 보존, 값/미제공/행 문제 및 제안
근거를 확인한다. RESULT를 받는 도구는 없으며(HC-216), fixture를 바이트로만 읽는다.
