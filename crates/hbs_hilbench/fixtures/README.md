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
