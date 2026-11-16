# 확인: YAML 읽기 크레이트 후보 serde-saphyr (dependencies.md 3장)

- 작성: reviewer-hbstudio-1, 2026-11-17. 요청: manager-hbstudio(M6 나눔 결정 3).
- 방법: 공개 문서와 저장소 페이지, crates.io API만 읽었다. 내려받거나 빌드하지 않았다.
- 대상 판: **2.1.1**(crates.io 최신, 2026-11-05 게시).
- 질문: FB-9와 HC-196의 엄격함을 YAML에서도 지킬 수 있는가.
  - FB-9: 겹친 키 가운데 하나를 고르지 않는다.
  - HC-196: 필수·선택, `null`은 형태 오류, 원문 보존.

## 1. 출처(모두 2026-11-17에 읽음)

| 출처 | URL |
|---|---|
| crates.io 크레이트 정보 | https://crates.io/api/v1/crates/serde-saphyr |
| 2.1.1의 기능과 메타데이터 | https://crates.io/api/v1/crates/serde-saphyr/2.1.1 |
| 2.1.1의 의존 | https://crates.io/api/v1/crates/serde-saphyr/2.1.1/dependencies |
| API 문서(첫 쪽, `DuplicateKeyPolicy`, `Options`, `Spanned`, `Span`, `Location`, `Error`) | https://docs.rs/serde-saphyr/2.1.1/serde_saphyr/ 와 그 아래 각 항목 쪽 |
| 저장소 README | https://github.com/bourumir-wyngs/serde-saphyr |
| 전이 의존의 정보 | https://crates.io/api/v1/crates/{granit-parser, annotate-snippets, encoding_rs_io, encoding_rs, arraydeque, unicode-width, anstyle, smallvec} 와 그 판의 `/dependencies` |

docs.rs 첫 쪽은 앞의 10만 자만 읽었다(전체 약 10.3만 자).

## 2. 결과 요약

| 볼 것 | 결과 | 근거 |
|---|---|---|
| 겹친 키 | **기본이 거절이다.** `DuplicateKeyPolicy::Error`가 기본이고, 오류는 `Error::DuplicateMappingKey { key: Option<String>, location }`다. 다른 정책은 `FirstWins`, `LastWins`, `PassThrough`(겹친 항목을 모두 호출자의 visitor에 넘김)다. 정수 키는 값으로 비교한다(`0xB`와 `11`은 겹침) | docs.rs `DuplicateKeyPolicy`, `Error`, README |
| 같은 키의 판단(escape를 푼 값) | **문서로 확인하지 못했다.** 문서는 정수 키의 값 비교만 말한다. plain `a`와 `"a"`, `"\x61"`을 같은 키로 보는지는 적혀 있지 않다. `PassThrough`로 받아 우리 visitor가 키를 풀린 문자열로 비교하면 우리가 규칙을 정할 수 있다 | 같음 |
| `null`과 빈 값 | `hi:`, `hi: ~`, `hi: null`은 모두 YAML null이다. 원래 표기는 남지 않는다. `String` 필드에 null이면 `Error::NullIntoString`이다. null은 빈 시퀀스·매핑이 되지 않는다(1.x에서 고침). `""`는 빈 문자열이라 null과 구분된다. 직접 쓴 visitor는 키를 하나씩 받으므로 "키 없음"과 "키 있음 + null"을 나눌 수 있다고 보지만, 문서가 명시하지는 않는다 | docs.rs 첫 쪽, README |
| 원문 조각 | **없다.** serde_json의 `RawValue` 같은 원문 타입이 문서에 없다. `Spanned<T>`가 값의 `Location`(행·열과 `span()`)을 주고, 문자열 입력이면 `Span::byte_offset()`/`byte_len()`이 있다. 하지만 그 span이 매핑·시퀀스 노드 전체를 덮는지는 문서에 없다. 그래서 값마다의 원문 보존은 확인되지 않았다. 문서 전체의 원문은 우리가 받은 바이트로 늘 갖고 있다 | docs.rs `Spanned`, `Span`, `Location` |
| 위치 | 오류는 `location()`(`Option<Location>`)을 준다. `Location`은 1부터 세는 문자 기준 행·열이다 | docs.rs `Error`, `Location` |
| 그 밖의 엄격함 옵션 | `merge_keys`(기본 `Merge`. `Error`로 `<<`를 거절할 수 있다). `strict_booleans`(기본 거짓. 참이면 `yes`/`on`이 참/거짓이 아니다). `no_schema`. `reject_unsupported_tags`. 여러 문서는 `MultipleDocuments` 오류이고, 여러 문서용 함수가 따로 있다. 문자열·바이트 입력은 UTF-8만 받는다(`InvalidUtf8Input`) | docs.rs `Options`, `Error`, 첫 쪽 |
| alias·anchor | 읽을 때 펼친다. 끌 수 있다는 말은 없다. `alias_limits`와 `budget`(사건 수, 재생 수 등)이 있고 기본값은 "의도적으로 꽤 너그럽다" | docs.rs 첫 쪽, `Options` |
| 견고함 | "fuzz-tested and designed not to panic on malformed YAML"(OOM과 사용자 콜백 제외). 라이브러리 빌드는 `unsafe`를 금지한다(전이 의존 제외). YAML Test Suite v2022-01-17의 사례를 담았다고 한다 | README |
| 읽기만 켜는 구성 | `default-features = false, features = ["deserialize"]`. 기본(`serialize`, `deserialize`, `comments`)을 끄고 읽기만 켠다. 둘 다 끄면 컴파일 오류다 | crates.io 2.1.1 기능 표, docs.rs |
| 일반 의존(읽기만) | 아래 3절. 직접 일반 의존은 `serde_core`(필수)와, `deserialize`가 켜는 다섯이다. 전이 의존을 합쳐 lock에 새로 들어올 패키지는 9개다. build 의존은 없다 | crates.io dependencies |
| 라이선스 | 크레이트는 MIT OR Apache-2.0이다(`LICENSE-APACHE`, `LICENSE-MIT`). 전이 의존은 모두 허용 목록 안이다. `encoding_rs`만 "(Apache-2.0 OR MIT) AND BSD-3-Clause"이고 BSD-3-Clause도 허용이다(`deny.toml`) | 3절 |
| 유지 상태 | 2025-09-27에 처음 게시했고 지금까지 40판이다. 2.0.0(2026-10-13)이 주 판 올림이다. 2.1.0(2026-11-03)은 yanked이고 2.1.1이 최신이다. 최근 내려받기는 약 1,528만이다. 저장소의 커밋은 1,231개, 이슈와 PR은 각 3개(열린 수로 표시)다. MSRV는 1.89다(우리는 1.98.1) | crates.io, README |

## 3. 읽기만 켰을 때의 일반 의존(전이 포함)

| 패키지 | 들어오는 이유 | 라이선스 | 지금 lock에 |
|---|---|---|---|
| serde-saphyr 2.1.1 | 본체 | MIT OR Apache-2.0 | 없음 |
| serde_core ^1 | 필수 | MIT OR Apache-2.0 | 있음(1.0.229. serde와 같은 것) |
| num-traits | `deserialize` | MIT OR Apache-2.0 | 있음(0.2.19) |
| granit-parser ^2.1.0(`std`, `error_messages`) | `deserialize`. YAML 파서. 같은 작성자의 저장소, 2026-05-01 처음 게시, 17판 | MIT OR Apache-2.0 | 없음 |
| arraydeque ^0.5.1 | granit-parser | MIT/Apache-2.0 | 없음 |
| smallvec 1.x | `deserialize`, granit-parser | MIT OR Apache-2.0 | 없음 |
| annotate-snippets ^0.12 | `deserialize`(오류 표시) | MIT OR Apache-2.0 | 없음 |
| anstyle, unicode-width | annotate-snippets | 둘 다 MIT OR Apache-2.0 | 없음 |
| encoding_rs_io ^0.1 | `deserialize`(reader 입력의 BOM 처리) | MIT OR Apache-2.0 | 없음 |
| encoding_rs ^0.8 | encoding_rs_io | (Apache-2.0 OR MIT) AND BSD-3-Clause | 없음 |
| cfg-if | encoding_rs | MIT OR Apache-2.0 | 있음 |

- lock에 새로 들어올 것은 9개다: serde-saphyr, granit-parser, arraydeque, smallvec, annotate-snippets, anstyle, unicode-width, encoding_rs_io, encoding_rs.
- annotate-snippets의 `memchr`은 선택 의존이라 켜지지 않는다. 다만 lock에는 이미 있다.
- 판 범위로 본 것이다. 실제로 풀리는 판과 그 판의 전이 의존은 승인 뒤 `cargo` 실행에서 확인해야 한다(내려받지 않았으므로 확인하지 않았다).

## 4. FB-9와 HC-196의 엄격함을 지킬 수 있는가

| 규칙 | 지킬 수 있는가 | 남은 것 |
|---|---|---|
| 겹친 키를 고르지 않음(FB-9, ⑦) | 지킬 수 있다. 기본 정책이 거절이고, 오류에 키와 위치가 있다 | "escape를 푼 같은 키"의 판단이 문서에 없다. `PassThrough`로 받아 우리 visitor가 풀린 문자열을 비교하면 규칙을 우리가 쥔다. 다만 그때는 크레이트의 정수 값 비교가 빠진다. `Error` 정책에 우리 비교를 겹쳐 둘 다 쓸 수 있는지는 확인하지 않았다 |
| 필수·선택(②③) | 지킬 수 있다. 직접 쓴 visitor가 키를 하나씩 받는다(우리는 derive를 쓰지 않는다. T022 결정 k) | 없음 |
| 아는 키의 `null`은 형태 오류(④) | 대체로 지킬 수 있다. null은 null로 오고, 빈 컬렉션으로 바뀌지 않는다 | `hi:`(빈 값)도 null이다. 빈 값과 `~`·`null`은 구분되지 않는다(YAML의 뜻이 같다). visitor에서 null이 어떤 콜백으로 오는지는 문서로 확인하지 않았다 |
| 모르는 키 허용(⑤) | 지킬 수 있다 | 없음 |
| 원문 보존(①·⑥의 원문 조각, HC-224의 "원문으로 보존") | **문서로 확인되지 않았다.** 원문 타입이 없다. span이 노드 전체를 덮는지가 문서에 없다 | 값마다의 원문은 span 바이트로 잘라 낼 수 있는지 시험으로 확인해야 한다. 안 되면 "문서 전체의 원문 + 키 경로"로만 보존하고 값은 해석된 모양으로 보인다 |
| 문서 하나(①) | 지킬 수 있다. 하나만 읽는 함수가 있고 여러 문서는 오류다 | `from_str`가 여러 문서를 오류로 내는지는 문서가 직접 말하지 않는다. `from_slice`는 "a single YAML document"를 다룬다고 적혀 있다 |
| UTF-8 | 지킬 수 있다. 바이트 입력은 UTF-8만 받는다 | 없음 |
| YAML 1.1의 너그러움(`yes`/`on`, `<<`) | 옵션으로 막을 수 있다(`strict_booleans`, `merge_keys: Error`) | 어느 옵션을 켤지는 hilbench가 무엇을 쓰는지 모르므로(Q-34) 가정이 하나 더 든다 |

## 5. 판단에 쓸 사실

- 겹친 키의 핵심 요구는 기본 동작으로 충족된다.
- 확인되지 않은 것이 둘 있다. 승인하더라도 R3 지시서에서 작은 시험으로 먼저 확인할 일이다.
  - (1) escape를 푼 같은 키
  - (2) 값마다의 원문 조각
- 위험 요소
  - 주 판 올림(2.0.0)이 한 달 전이고, 최신 판은 12일 전 것이다(2.1.0은 yanked). 판을 `=`로 고정해야 한다.
  - YAML 파서(granit-parser)는 같은 작성자의 비교적 새 크레이트다(2026-05 처음 게시).
- 이것이 필요한지는 결과를 얻는 길에 달려 있다(assumed-run-shapes.md 선택 1). `hilbench_result_summary`가 JSON을 주는 쪽(권고 (가))이면 M6에는 YAML 읽기가 필요 없다. YAML 원문이나 디스크의 `SUMMARY_<stem>.yaml`을 읽게 될 때 필요하다.
