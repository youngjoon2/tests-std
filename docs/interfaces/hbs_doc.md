# 문서 접점 제안 — hbs_doc

- 상태: 읽기 쪽은 T005, 편집 쪽은 T006, 행 비교·적용과 외부 참조 찾기는 T012 병합으로 확정. T018 r1은 확정된 접점 1의 명령 이름 둘레 공백 처리 변경과 행별 이름 판독 추가 제안이며, 리뷰·병합 전에는 이 변경이 확정 접점이 아니다.
- T070 r1 추가 제안: `Revision`의 `Display` 구현(6.3절). 동등성·순서·발급·낡음 판정은 바꾸지 않는다. 리뷰·병합 전에는 이 표시 접점이 확정 접점이 아니다.
- T076 r1 추가 제안: `RowPosition::After(RowId)`(6.2절). 기존 공개 서명과 Before/End의 뜻은 그대로다. 리뷰·병합 전에는 이 위치 접점이 확정 접점이 아니다.
- T083 r2 추가 제안: 호출자 원천 키로 실제 RowId를 잇고 같은 키의 재등장에도 최초 ID를 복원하는 `GeneratedDocument<K>`(10절). 기존 Document·Editor의 서명·편집 정책은 그대로다. 리뷰·병합 전에는 이 생성 경로가 확정 접점이 아니다.
- 범위: UTF-8 원문의 무손실 읽기, 원문·폼 편집, 묶음 이력, revision, 행 비교·선택 적용과 외부 참조 찾기. 일반 의존성 0개, IO·명령 지식·실행 의미 없음.
- 근거: 문서 02 §1 L9~L30, §2 L35~L46, §5 L82~L88; `interfaces.md` 4.1; HC-146~HC-150, HC-186~HC-188, HC-191. T018의 명령 이름 둘레 공백 규칙은 HC-191에 기대며 연동 미검증이다.

## 1. 보장과 구현 범위

`interfaces.md` 4.1의 보장별 상태:

| 보장 | 이번 제안 |
|---|---|
| 모든 UTF-8의 바이트 동일 round-trip | **이번에 테스트로 보임.** 원본 String을 소유하며 직렬화는 원본의 바이트 복사다. BOM, CR/LF/CRLF, 주석, 빈 행, 깨진 입력도 보존한다. |
| 해석은 실패하지 않고 비 UTF-8만 명시적 오류 | **이번에 테스트로 보임.** `ParseError::InvalidUtf8`만 문서 생성을 거부한다. 형식 문제는 문서 안의 typed diagnostic으로 남긴다. |
| 편집 국소성, 원문·폼의 공통 이력, 전부 undo 시 원본 | **T006에서 테스트로 보임.** `Editor::apply`의 원문 치환, 원자적 묶음, 공통 undo/redo. |
| 행 ID의 독립성과 편집을 넘는 안정성 | **T005/T006에서 테스트로 보임.** 셀·Params·이동은 ID 유지, 삽입·복제는 새 ID, 삭제 후 재사용 없음, undo/redo는 ID 대응도 복원. 원문 분할·병합은 6.4절 정책. |
| edit/undo/redo의 revision, 내용 동등성 | **T006에서 테스트로 보임.** `Revision`과 바이트 동일성 `Document::same_content`를 분리. 무변경 처리는 6.3절. |
| 생략·빈 값·0·false·빈 셀·dash 구분 | **이번에 테스트로 보임.** `ParamLookup`, `Input`, `ParamValue`와 셀 원문으로 구분한다. |
| CSV 다음 Params, 인용 구분자 보존, 첫 =, 깨진 쌍 진단 | **이번에 테스트로 보임.** CSV 인용을 푼 다음 Params를 읽고 원래 CSV 바이트 범위로 진단한다. |
| 외부 참조를 정확/모호/슬롯까지/없음으로 대응 | **T012에서 테스트로 보임.** `Document::lookup`은 완전한 조회일 때 네 결과를 반환한다. 단정할 수 없는 참조·행은 별도 typed error와 후보·사유로 드러낸다(9절). |
| 행 단위 비교 적용 시 대상 바이트 재현 | **T012에서 테스트로 보임.** `Document::diff`, `Editor::apply_diff`. 임의의 작은 두 문서의 전체·빈·부분 선택을 속성 테스트로 확인한다(8절). |
| 인접 행, 정수 입력, 실행 순서에 의존하지 않음 | **이번에 테스트로 보임.** 떨어진 슬롯 행을 묶고, 정수 미확정은 슬롯에 넣지 않으며, TC·슬롯·행은 파일의 첫 등장 순서다. |

실제 hilbench 연동 검증은 하지 않았다. 읽힌 값이 hilbench 검사 성공·실행 가능·HW PASS를 뜻하지 않는다.

## 2. 공개 표면과 사용

제품의 진입점은 `Document::parse(&[u8]) -> Result<Document, ParseError>`다. 이미 UTF-8인 호출자는 `Document::from_text(&str) -> Document`를 쓸 수 있다. 파일 경로나 파일 IO는 받지 않는다.

| 공개 표면 | 의미 |
|---|---|
| `source()`, `as_bytes()`, `serialize()` | 원문 문자열, 원문 바이트 대여, 원문 바이트의 소유 복사. 재인용·정규화 없음. |
| `text(Span)` | 원문의 반개구간. 범위 밖·뒤집힌 범위·UTF-8 문자 중간 위치는 `None`. |
| `bom()`, `lines()` | BOM 별도 범위, 물리 행의 내용/전체 범위·줄바꿈 종류·일련번호·종류. |
| `header()` | 후보 헤더의 원문 셀, 정확한 이름으로 인식된 컬럼, canonical/legacy/unresolved 상태. |
| `rows()`, `row(RowId)` | 물리 데이터 후보 행과 `LineKind::Unresolved`의 행. 열린 인용 이후의 주석/빈 행처럼 보이는 줄, 공백만 있는 줄도 미확정 후보로 포함. |
| `test_cases()` | 양쪽 번호를 읽을 수 있는 행의 TC→슬롯→RowId 색인. 파일 순서 보존. |
| `diagnostics()` | `DiagnosticKind`, `Severity`, 물리 행 번호, 원문 `Span`. 메시지 문자열 분기 불필요. |
| `Cell::span/decoded/input/column/assumptions` | CSV 원문 범위, 인용을 푼 텍스트 또는 미확정, 입력 상태, 컬럼 역할, 적용 가정. |
| `Row::tc/sequence/window_time` | `Reading<u64>`: 읽힌 정수 또는 Empty/DashAsEmpty/Unresolved와 근거 가정. |
| `Row::command_name()` | `Result<&str, LookupUncertainty>`: CSV 해석 뒤의 이름 또는 읽지 못한 이유. 행 찾기와 같은 판단이며 기존 셀 값·진단은 바꾸지 않는다(T018 제안, 9.2절). |
| `Row::params`, `Params::lookup` | 순서 있는 쌍 전체, 키 존재·유일성·대소문자 모호성을 구분한 조회 결과. |
| `ParamPair` | 쌍·키·값의 원문 범위, 키 텍스트, 값 상태. 오류 쌍도 남는다. |

`Span`은 **원문 전체에서의 UTF-8 바이트 위치**다. 행 번호는 1부터 시작한다. UTF-16 IME 위치나 문자 수와 혼용하면 안 된다. Params 위치도 CSV 인용 해제 후의 오프셋이 아니라 원본 파일의 오프셋이다. 이중 큰따옴표와 한글·BMP 밖 문자로 테스트한다.

`Input::Empty`와 `DashAsEmpty`는 다르다. 후자는 원문과 `Cell::decoded()`에 `-`를 남기면서 HC-148을 명시한다. Params의 `0`과 `false`는 각각 `ParamValue::ZeroLiteral`, `FalseLiteral`인 **문자 그대로의 입력 상태**이며 숫자/불리언 타입 판정은 아니다. 다른 값은 `Text`이며 진법·단위·context·network·path를 변환하지 않는다(문서 02 §2 L44~L46).

`Params::lookup`의 결과는 Missing / Unique / Ambiguous / Unresolved다. 같은 철자의 키가 반복되면 모두 남기고 Ambiguous이며 어느 쪽도 채택하지 않는다. `Key=one;key=two`처럼 대소문자만 다른 후보가 함께 있으면 Params 입력과 해당 쌍의 값은 `Unresolved(ParamKeyCase)`이고 문서 진단도 생긴다. `Key`, `key`, `KEY` 어느 조회도 Unique나 Missing으로 단정하지 않는다(HC-150).

`WaitTime=100`만 있고 `waitTime`을 조회한 경우에도 결과는 Unresolved다. 이 경우 모호성은 **요청한 키와 입력 키 사이에서** 생기므로 조회 결과가 사유·후보 쌍·원문 위치 진단을 함께 반환한다. 원래 `Params.input`은 이 입력만으로는 충돌이 없어 Value이고, 정확한 철자 `WaitTime`의 존재는 Unique로 조회할 수 있다. 조회 시점의 진단은 `ParamLookup::Unresolved { reason, candidates, diagnostics }`에서 받으며 불변 Document의 진단 목록을 변경하지 않는다. 소비자는 조회 결과의 Unresolved를 기본값이나 키 부재로 바꾸면 안 된다. 문법 미확정으로 부재를 판단할 수 없는 경우도 Missing을 주지 않는다.

후보 비교에는 Rust 문자열의 Unicode 대문자→소문자 대응을 사용한다. 이는 대소문자 차이의 **가능성을 감지해 미확정을 내는 용도**이며 hilbench의 동등성이나 키 정규화 규칙이 아니다. 키 원문을 바꾸지 않고, 변환한 이름으로 값을 선택하지 않는다. 정확한 철자 하나만 있고 다른 대소문자 후보가 없으면 Unique, 무관한 키가 없고 파싱 불확실성도 없으면 Missing이다.

`RowId`는 문서 내의 불투명 ID다. 동등 비교와 Hash만 제공하고 PartialOrd/Ord는 제공하지 않는다. **ID에는 파일 순서·실행 순서의 의미가 없다.** 현재 발급 순서나 Debug 표현으로 정렬하면 안 된다. 파일 순서는 `Document::rows()` 또는 `Slot::rows`의 순서를 사용한다. 향후 행을 옮겨도 ID는 유지되어야 하므로 ID와 위치는 별개다. 번호·명령·텍스트 해시로 만들지 않으며 CSV에 넣지 않는다. 다른 Document의 ID를 넘기거나 문서를 다시 파싱한 뒤 ID가 같은 행이라고 가정하면 안 된다. 이번의 새 문서 읽기는 처음부터 독립적인 ID를 발급한다.

## 3. 파싱·복구 정책

원문 하나가 단일 원천이고 나머지는 읽기용 파생 상태다. 공개 메서드는 불변 참조만 내보낸다. 공개 DTO를 복제해서 바꿔도 Document 원문·색인이 바뀌지 않는다.

1. UTF-8 검사 후 원문을 소유한다. 맨 앞 BOM만 별도 범위로 기록한다. 중간 BOM 문자를 없애지 않는다.
2. CRLF, LF, CR로 물리 행을 찾고 원래 구분자를 기록한다. 끝 줄바꿈 뒤에 가상의 빈 행을 만들지 않는다. **열린 인용의 모호성이 없는 곳에서만** 실제 빈 물리 행과 앞 공백을 제외하고 `#`로 시작하는 물리 행을 각각 Blank와 Comment로 분류한다(문서 02 §1 L27). 공백만 있는 비어 있지 않은 행은 `LineKind::Unresolved { reason: WhitespaceOnlyLine, row }`로 남기고 오류나 빈 행으로 단정하지 않는다. 현재 주석의 앞 공백 판별은 Rust `str::trim_start()`의 Unicode whitespace 범위(탭, U+3000 등 포함)다. 문서가 이 범위를 정한 것은 아니며 r2에서 변경하지 않았다. 매니저가 가정 범위를 정한 후속 작업에서 다룬다.
3. 쉼표·큰따옴표·`""`는 HC-146으로 해석한다. 인용이 첫 글자에 있지 않거나 닫는 인용 뒤에 다른 문자가 붙으면 임의 수정하지 않는다. 해당 셀은 미확정이고 원문으로 남는다.
4. **여러 줄 CSV 레코드를 가정하지 않는다.** 물리 행 끝까지 인용이 열리면 시작 행부터 파일 끝까지 `LineKind::Unresolved { reason: QuotedLineBreak, row }`로 남긴다. 이 모호성은 줄 머리 `#`나 빈 행 판정보다 우선한다. 해당 범위를 독립 CSV 행으로 다시 토큰화하거나 열 수 오류로 판정하지 않고 슬롯 해석도 중단한다. 시작 행에서 이미 읽은 부분 셀은 남기지만 의미 컬럼을 연결하지 않으며, 이후 행은 셀 분리 없이 원문 범위로 조회한다. 닫는 인용처럼 보이는 문자를 찾아 확정적으로 복구하지 않는다. 뒤쪽 줄이 새 행인지 인용의 연속인지 알 수 없기 때문이다. 앞선 여러 줄 모호성이 없는 단일 물리 행에서 EOF까지 인용이 닫히지 않았을 때만 `UnclosedCsvQuote` 오류가 된다.
5. 혼합 줄바꿈과 단독 CR은 물리 위치를 계산하되 hilbench 수용 여부는 각각 `MixedLineEndings`, `LoneCarriageReturn` 미확정 진단으로 보인다. **줄 머리가 아닌 `#`는 인용 안팎에서 일반 내용이다**(수정된 HC-146). 모든 셀을 인용한 `"TC#","Sequence",…` 헤더도 HC-146/147로 읽힌다. 열린 인용 이후 줄 머리의 `#`는 위 4번의 미확정이다.
6. 데이터 행의 열 수가 맞지 않거나 셀 경계를 확정할 수 없으면 그 행의 의미 컬럼을 연결하지 않는다. 번호 두 개가 읽히지 않는 행은 슬롯에 넣지 않는다. 번호는 유효하지만 Params만 오류이면 해당 슬롯 안에 오류 행으로 남긴다.

이 정책은 Studio의 부분 조회 범위를 정한 것이며, hilbench가 같은 복구를 하거나 그 문법을 거부한다는 주장이 아니다.

## 4. 헤더 정책

지원 형태는 문서 02 §1 L9의 여섯 이름·순서와, 그 중 WindowTime만 Timeout으로 바꾼 legacy 형태다. **역할은 정확한 이름으로** 찾는다(HC-147). Command 값은 바꾸거나 정규화하지 않는다.

주석·빈 행·공백만 있는 미확정 행을 지나 처음 셀 경계를 읽는 행의 **첫 셀**이 알려진 헤더 이름이면 헤더 후보로 읽는다. 선행 공백 행은 미확정 후보와 진단으로 남으므로 뒤의 헤더가 읽혀도 그 행의 허용 여부가 확정되는 것은 아니다. 열린 인용의 모호성이 시작됐다면 헤더 탐색도 재개하지 않는다. 오탈자 진단을 위해 이름의 ASCII 대소문자만 다른 경우도 후보로 감지하지만 **그 이름을 컬럼에 연결하지 않는다**. 후보가 없으면 MissingHeader를 내고 첫 행도 데이터 후보로 보존한다. 첫 이름이 전혀 알려지지 않은 헤더는 헤더 없음과 구별할 근거가 없어 같은 보수적 처리를 한다. 다른 셀의 Command/Description 텍스트가 우연히 헤더 이름과 같다는 이유로 데이터 행을 헤더로 소비하지 않는다.

대소문자 차이, 순서 차이, 누락·추가·중복 이름은 별도 종류의 진단과 원문으로 남기며, 아래 데이터는 원문 셀까지만 읽는다. 어떤 위치를 어떤 컬럼으로 볼지 추정하지 않는다. 이 때문에 단순 순서 변경도 이번에는 슬롯 조회가 비활성이다. 요구사항이 없는 입력을 정상으로 인정하는 것보다 구조를 미확정으로 남기는 쪽을 택했다.

WindowTime과 Timeout 동시 사용은 Error다(문서 02 §1 L28). Timeout은 이름과 셀 원문을 조회할 수 있지만 `window_time`은 `LegacyTimeoutMeaning` 미확정이다(가정 목록 14.4). WaitTime은 모르는 컬럼이며 시간 컬럼으로 연결하지 않는다(문서 02 §1 L29).

## 5. 적용 가정과 미확정

`Assumption`은 모두 실제 연동으로 확인되지 않은 근거다. 모든 항목은 `contract_id() -> &'static str`로 등록된 HC ID를 준다. 호출자는 가정에 기댄 값을 검증된 hilbench 값으로 표시하면 안 된다. `Reading`·셀·헤더·Params·구조 색인에 근거를 내보내고 미확정 사유는 `Uncertainty` enum으로 준다.

| 근거 | 사용하는 가정 | 판정하지 않는 것 |
|---|---|---|
| HC-186 / `Hc186Utf8Only` | UTF-8만 열며 맨 앞 BOM을 보존. 비 UTF-8은 변환 없이 명시적 거절 | CP949 등 다른 인코딩의 hilbench 지원 여부와 판별 방법. |
| HC-146 | 쉼표·큰따옴표·CSV `""`. 줄 머리가 아닌 `#`는 인용 안팎의 내용 | 인용 내 줄바꿈과 열린 인용 안의 줄 머리 `#`, 혼합 줄바꿈. 단독 CR 및 비정형 인용도 확정하지 않음. |
| HC-147 | 정확한 헤더 이름으로 컬럼 식별 | 대소문자·순서·필수/추가 컬럼을 임의 허용하지 않음. Timeout 시간 의미·다른 legacy 이름. |
| HC-148 | 셀 전체의 `-`는 Params/WindowTime/Description에서만 빈 값과 같음 | TC#/Sequence/Command의 `-`는 `DashIdentity`. 다른 컬럼에 확장하지 않음. |
| HC-149 | 양의 표준 10진 표기의 번호를 비교해 떨어진 행도 묶음 | 0·음수·양수 부호·앞자리 0·빈 번호·둘레 공백. 공백을 trim하지 않고 `SurroundingWhitespace`로 남김. 숫자가 아닌 것은 진단, u64 범위 초과는 읽지 못함. |
| HC-150 | `;`로 쌍, 첫 `=`로 키/값, 큰따옴표로 감싼 값은 바깥 인용 제거 | 작은따옴표, 인용 안 인용 표기, 키·값 주변 공백, 끝 `;`/빈 쌍, 키 대소문자 동등성, 같은 키 반복. |
| HC-187 / `Hc187WindowTimeDigits` | ASCII 0~9만 있는 셀을 10진 정수(ms)로 읽음. 앞자리 0도 10진으로 읽음. Studio 표현 한도는 u64 | 부호·소수·둘레 공백·단위 접미사·다른 숫자 문자·허용 범위. 범위 초과는 미확정. 빈 값→0(HC-020)은 실행 모델의 일. |

u64는 Studio 읽기 결과의 표현 한도이며 hilbench의 허용 범위라는 뜻이 아니다. `IntegerOverflow`에도 원문은 남는다. 실행 순서, Action/Expect/Wait, 시간 합산, command/alias 유효성은 이 모듈의 일이 아니다.

## 6. 편집 접점 (T006 확정)

### 6.1 소유권과 호출

`Document`는 계속 불변 원문과 읽기용 구조다. 기존 읽기 메서드의 서명은 바꾸지 않았다. `Editor::new(Document)`가 문서 하나의 이력과 ID 발급을 소유한다. `document() -> &Document`는 현재 상태, `snapshot() -> Arc<Document>`는 저렴한 불변 스냅샷이다. 원문은 각 스냅샷의 String 하나이며 폼 뒤에 별도 가변 셀 모델을 두지 않는다. 파생 구조에서 CSV를 재조립하지 않는다.

| 표면 | 계약 |
|---|---|
| `apply(&[Edit]) -> Result<EditOutcome, EditError>` | 순서대로 적용한 묶음을 한 이력 단계로 공개. 중간 결과는 내부에만 있고 하나라도 거절되면 원문·ID·revision·undo·redo 모두 그대로다. |
| `revision() -> Revision` | 이 Editor에서 성공한 상태 전환의 단조 식별자. 전역 ID나 내용 해시가 아니다. |
| `Revision: std::fmt::Display` | `format!("{revision}")` 또는 `revision.to_string()`으로 사람이 읽을 표시를 얻는다. `r0`, `r1`, … 형식이며 복원용 형식이 아니다(T070 제안, 6.3절). |
| `undo()/redo() -> Result<EditOutcome, EditError>` | 원문과 구조·행 ID의 대응을 함께 복원하고 새 revision을 발급한다. |
| `can_undo()/can_redo()` | 가능한 이력 단계 유무. |
| `Document::same_content(&Document)` | 원문 바이트의 정확한 동등성. 행 ID·revision과 독립. 저장 스냅샷과 비교할 수 있다. |
| `EditOutcome { changed, revision }` | 변경 유무와 호출 후 현재 revision. |

```rust
use hbs_doc::{Column, Document, Edit, Editor};

fn edit_example() -> Result<(), hbs_doc::EditError> {
    let mut editor = Editor::new(Document::from_text(
        "TC#,Sequence,Command,Params,WindowTime,Description\n1,1,Fake,key=0,0,fake\n"
    ));
    let saved = editor.snapshot();
    if let Some(row) = saved.rows().first() {
        editor.apply(&[
            Edit::SetCell { row: row.id, column: Column::Description, value: "설명, 한글😀".into() },
            Edit::SetParamValue { row: row.id, index: 0, value: "a;b=c".into() },
        ])?;
        editor.undo()?; // 묶음 전체와 행 ID를 한 번에 복원
        assert!(editor.document().same_content(&saved));
    }
    Ok(())
}
```

`Edit`의 Span·RowId·쌍 인덱스는 **바로 앞 명령이 끝난 상태**를 가리킨다. Params 인덱스는 0부터다. 첫 명령 때문에 위치가 바뀌면 두 번째 원문 Span도 바뀐 좌표를 써야 한다. 이전 revision의 좌표를 자동 보정하지 않는다. UI는 오래된 작업의 기준 revision을 검사한 뒤 적용해야 한다. `Editor::new`로 새 편집 세션을 만들거나 다시 파싱하면 이전 세션의 revision/ID와 비교하지 않는다.

### 6.2 편집 종류와 지역성

| Edit | 입력과 치환 범위 |
|---|---|
| `Replace { span, text }` | 임의 UTF-8 범위를 그대로 치환. 깨진 문서와 미정 표기도 허용. 범위 역전·초과·문자 중간은 `InvalidSpan`. |
| `SetCell { row, column, value }` | TC/Sequence/Command/WindowTime/Description의 디코딩된 값. 해당 셀만 HC-146으로 인용한다. 기존 CSV 인용은 유지하며 다른 셀은 건드리지 않는다. 첫 컬럼의 `#`는 행 전체가 주석이 되지 않도록 인용한다. |
| `SetParamValue` / `RenameParam` | 지정한 쌍의 값/키 원문 범위만 치환. 기존 CSV 인용 안에서는 삽입하는 큰따옴표만 CSV 이중 인용한다. |
| `InsertParam { index, key, value }` | index 앞에 삽입, 쌍 수와 같은 index는 끝에 추가. 빈 셀/`-`는 새 쌍으로 교체. 구분자 `;`는 새 쌍과 함께 넣는다. |
| `RemoveParam { index }` | 다음 쌍이 있으면 뒤쪽 `;`, 마지막 쌍이면 앞쪽 `;`를 함께 삭제. 유일한 쌍이면 빈 Params 셀이 된다. `key=`로 비우기와 다르다. |
| `InsertRow { at, values, separator }` | values는 헤더 순서의 여섯 디코딩 문자열. Params 항목은 HC-150 문법의 텍스트다. 번호를 생성·보정하지 않는다. |
| `DeleteRow { row }` | 해당 물리 행의 내용과 그 뒤 줄바꿈만 삭제. 앞 행의 줄바꿈은 그대로다. |
| `DuplicateRow` / `MoveRow` | 물리 행 바이트와 기존 줄바꿈을 복사/이동한다. Move는 원문 삭제와 삽입 두 범위로 귀결된다. 내용이 같은 행도 ID로 구별한다. |

Params 값에 `;`나 `=`가 있으면 HC-150의 큰따옴표로 감싼다. CSV 인용이 새로 필요하면 **그 Params 셀에만** 바깥 CSV 인용을 추가한다. 이미 인용된 셀은 다른 쌍의 재인용을 하지 않는다. 기존 비인용 셀에는 CSV 큰따옴표가 없으므로 바깥 인용을 추가하더라도 다른 쌍의 원문은 그대로다. Command의 지원 여부, TC/Sequence/WindowTime의 실행 의미는 검사하거나 수정하지 않는다. 빈 값·`0`·`false`·`-`는 호출한 문자열 그대로이며 기본값을 보충하지 않는다.

줄바꿈 정책은 Studio의 바이트 편집 정책이다. hilbench의 혼합 줄바꿈 수용 여부를 확정하지 않는다(HC-146).

- `RowPosition::Before(RowId)`, `After(RowId)` 또는 `End`로 삽입 위치를 지정한다. Before는 해당 행의 시작, After는 해당 행의 줄바꿈까지 포함한 물리 행 끝 바로 뒤다. End는 마지막 주석/빈 행 뒤 EOF다. 지정한 물리 위치가 확정된 행 경계인지는 별도로 검사한다(6.5절).
- 행 추가/복제/이동의 `separator`는 호출자가 반드시 LF 또는 CRLF를 지정한다. 파일에서 다수결로 추측하지 않는다. None/단독 CR 지정은 `InvalidSeparator`다.
- InsertRow는 지정한 separator로 끝나는 새 행을 삽입한다. 복제·이동은 원본의 기존 줄바꿈(LF/CRLF/CR)을 그대로 가져간다.
- 끝 줄바꿈 없는 원본 행을 중간으로 복제·이동하면 뒤에 separator를 추가한다. EOF로 옮기거나 복제하면 그 행의 끝 줄바꿈 없음은 유지한다.
- 기존 EOF 행에 줄바꿈이 없는데 EOF에 새 행을 넣으면, 삽입 문자열의 맨 앞에 separator를 넣어 경계를 만든다. 기존 마지막 행의 내용 바이트는 바꾸지 않는다. undo는 추가한 경계까지 정확히 제거한다.
- BOM은 이동·삭제하는 행의 범위에 들지 않는다. 원문 Replace로 명시한 경우에만 바뀐다.

T076의 `After`는 `InsertRow`·`DuplicateRow`·`MoveRow`가 함께 쓴다. 뒤따르는 주석·빈 줄을 건너뛰지 않고 그 앞에 넣는다. 예를 들어 `X\r\n# comment\n\nY`에 LF 새 행 `N`을 넣으면 `X\r\nN\n# comment\n\nY`다. X가 끝 줄바꿈 없는 EOF이면 삽입 바이트는 `separator + 새 행 바이트`이고, InsertRow의 새 행 바이트는 다시 separator로 끝난다. 예를 들어 `X` 뒤 LF InsertRow는 `X\nN\n`이다. 기존 X의 바이트는 바꾸지 않으며 undo는 두 줄바꿈을 포함한 삽입 전체를 제거한다. 복제·이동의 기존 줄바꿈 보존과 EOF에서 끝 줄바꿈 없음 유지도 위 규칙 그대로다.

After는 행 ID가 없는 주석·빈 줄의 행/슬롯/TC 소속을 정하지 않으며, 슬롯의 마지막 행을 대신 찾거나 실행 순서를 추론하지 않는다. 호출자가 현재 문서에서 대상 RowId를 고른다. MoveRow를 자기 After로 지정하면 경계 검사 후 무변경이다. 삽입·복제는 새 ID, 이동은 기존 ID, 묶음·undo/redo는 기존 이력 계약을 따른다. 새 enum variant이므로 호출자의 exhaustive match에는 After 분기가 필요하다.

```rust
use hbs_doc::{Document, Edit, Editor, LineEnding, RowPosition, fixtures};

fn insert_after_example() -> Result<(), Box<dyn std::error::Error>> {
    let mut editor = Editor::new(Document::parse(fixtures::ROW_AFTER.bytes)?);
    if let Some(row) = editor.document().rows().first() {
        editor.apply(&[Edit::InsertRow {
            at: RowPosition::After(row.id),
            values: ["1", "1", "FakeNew", "", "300", "new"].map(str::to_owned),
            separator: LineEnding::CrLf,
        }])?;
    }
    Ok(())
}
```

### 6.3 이력·revision·무변경

이력은 변경 전후의 불변 Document를 Arc로 공유한다. 한도나 자동 가지치기를 두지 않는다. 따라서 유지된 Editor의 전체 편집을 되돌리면 최초 원문과 ID 대응으로 돌아간다. 메모리 비용은 유지한 문서 상태의 합에 비례한다. 각 실제 편집은 전체 원문을 새로 파싱하며 비용은 문서 크기에 비례한다. undo/redo는 기존 스냅샷을 교체하므로 재파싱하지 않는다. 모델 계층은 PF-3에 맞춰 큰 문서의 편집 준비를 배치해야 한다. 화면 한 프레임 성능을 보장하는 접점이 아니다.

변경되는 묶음·undo·redo마다 revision이 증가한다. undo가 예전 revision을 재사용하지 않는다. u64 revision/usize ID 발급 한도에 도달하면 명시적 오류이며 상태를 바꾸지 않는다. 새 편집이 성공해 상태를 바꿀 때만 redo를 버린다.

같은 디코딩 값의 폼 편집은 기존 인용까지 그대로 둔다. 같은 원문으로 치환, 빈 범위를 빈 문자열로 치환, 빈 묶음, 결과 바이트와 행 ID 대응이 모두 원래와 같은 묶음은 `changed=false`다. 이력·revision·redo·ID 발급 상태는 바뀌지 않는다. 비어 있는 undo/redo도 같다. 반면 동일한 바이트의 두 행을 이동해 ID의 위치가 바뀌면 `changed=true`이고 revision과 이력이 생긴다. `same_content`는 그때도 true다.

T070 표시 계약: `Revision`은 표준 `Display`로 소문자 `r` 다음에 앞자리 0 없는 10진 번호를 표시한다(최초 `r0`, 이후 `r1`, …). 타입 이름·괄호 등 Debug 구문은 포함하지 않는다. 화면은 예를 들어 `format!("기준 revision: {}", editor.revision())`을 쓸 수 있다.

- **같은 Editor 수명 안에서** 같은 revision은 항상 같은 표시, 서로 다른 revision은 서로 다른 표시다. 이전에 보관한 revision의 표시도 편집 후 변하지 않는다.
- 바이트가 같아지는 편집·undo·redo도 새 revision이면 표시가 달라진다. 무변경이나 거절은 revision과 표시 모두 그대로다. 표시는 내용 해시나 저장됨·검사 성공의 증거가 아니다.
- 다른 문서, 다른 Editor 수명(다시 열기·다시 파싱 포함), 다른 앱 실행 사이의 유일성이나 정체성 대응은 보장하지 않는다. 같은 표시가 다시 나올 수 있다. 문자열 비교·정렬로 낡음이나 순서를 판단하지 않고 기존 `Revision` 비교와 모델 계층의 문서·Editor 정체성 검사를 사용한다.
- 표시 전용이며 직렬화·영속 식별자 계약이 아니다. 문자열 파싱, 숫자나 문자열에서의 생성·복원 접점은 제공하지 않는다. 저장된 표시를 읽어 현재 문서의 revision으로 되살려서는 안 된다.

공개 표면만 쓰는 `tests/revision_display_contract.rs`가 `r0`~`r12`의 사람용 형식, 동등성에 따른 표시 구분, 동일 바이트로 돌아오는 편집·undo·redo, 보관한 값의 안정성, 무변경·거절을 고정한다. `Revision`의 compile-fail 문서 시험은 문자열 `parse`가 제공되지 않음을 확인한다. 상대 트랙은 같은 시험의 작은 가짜 주석 원문 `# fake\n`과 공개 `Editor` 편집 호출을 파일 IO 없이 재사용할 수 있다.

### 6.4 행 ID 정책

ID는 TC#/Sequence/명령/내용 해시와 무관하다. 읽기 쪽 `row(id)`는 이제 위치와 분리한 내부 색인을 사용하며 서명과 조회 계약은 그대로다. 원문 재파싱의 임시 ID는 공개하지 않고 아래 대응을 붙인 뒤 공개한다.

1. 치환 전후에 온전한 물리 행 범위가 대응하면 ID를 그대로 둔다. 다른 행의 길이·순서가 바뀌어도 영향이 없다. 헤더 수리로 미확정 행이 데이터 행이 되어도 동일한 물리 행의 ID를 유지한다.
2. 셀/Params를 고친 행은 ID를 유지한다. Move는 이동 대상의 ID를 목적지에 명시적으로 붙인다. Duplicate와 Insert의 새 행은 새 ID다. 완전히 삭제한 ID와 redo를 버리면서 사라진 새 행의 ID는 이후 발급에 재사용하지 않는다.
3. 원문 분할은 첫 조각이 데이터 후보로 남으면 그 조각이 기존 ID를 갖고, 새 조각은 새 ID다. 원문 병합은 첫 영향받은 행의 ID를 유지한다. 행 전체를 다른 내용으로 교체해도 첫 새 데이터 후보가 첫 영향받은 행의 ID를 갖는다. 나머지 새 행은 새 ID다. 앞부분만 삭제해 남은 행도 ID를 유지한다. 순수 삭제가 물리 행 전체를 없애면 그 ID를 다음 행에 넘기지 않는다.
4. 원문 편집 결과 해당 물리 내용이 주석/빈 행/헤더가 되어 데이터 후보에서 사라지면 그 ID는 현재 `rows()`에서 사라진다. undo로 돌아가면 원래 ID가 복원된다. 이후 다시 입력해서 새 데이터 후보가 되면 새 ID다. 원문 정책은 실행 행을 추정하는 규칙이 아니다.
5. undo/redo는 모든 ID 대응을 정확히 복원한다. 동일 텍스트 행끼리도 바뀌지 않는다. 이전 스냅샷은 계속 읽을 수 있으나 그 Span은 현재 문서 좌표가 아니다.

### 6.5 거절과 호출자 주의

오류는 `EditError` enum으로 나뉜다. `InvalidSpan`, `MissingRow`, `UnavailableColumn`, `UnsupportedColumn`, `UnavailableHeader`, `ParamIndex`, `UnresolvedParams`, `Notation`, `InvalidSeparator`, `UnresolvedRowBoundary`, `RowUnavailableAtDestination`, 발급 한도 오류가 있다. `Notation`/`UnresolvedParams`/`UnresolvedRowBoundary`는 `Uncertainty`로 사유를 준다. 위치 정보가 필요한 UI는 요청한 row/column/index/Span과 현재 원문을 함께 보여 줄 수 있다.

- 셀 경계·컬럼이 미확정이면 SetCell/Params 편집을 거절한다. 모르는 모양의 헤더는 InsertRow도 거절한다. 원문 Replace는 계속 가능하다.
- Params 전체의 문법/중복/대소문자 후보가 미확정이면 쌍 편집을 거절한다. 쌍 인덱스를 주었다는 이유로 불확실한 구분자나 키 동등성을 확정하지 않는다. 신규/변경 키가 중복·대소문자 후보 충돌을 만들 때도 원자적으로 거절한다(HC-150).
- 줄바꿈이 있는 셀 값은 `Notation(QuotedLineBreak)`, Params 값의 큰따옴표는 `Notation(ParamsQuoteSyntax)`다. 작은따옴표·키/값 주변 공백도 각각 SingleQuotedParams/SurroundingWhitespace로 거절한다. 키가 비었거나 `;`/`=`를 포함하면 InvalidParamPair다.
- SetCell로 Params 전체나 legacy Timeout을 편집하지 않는다. Params는 쌍 편집 또는 명시적인 원문 Replace를 쓴다. legacy 헤더의 시간 의미는 계속 미확정이다.
- Delete/Move/Duplicate의 원본 행과 Insert/Move/Duplicate의 목적지는 경계가 확정되어야 한다. 물리 행이 `LineKind::Unresolved`이거나 CSV 셀 경계를 읽을 수 없으면 `UnresolvedRowBoundary { row, reason }`으로 거절한다. Before와 After는 지정한 행, End는 EOF에 맞닿은 데이터 후보 행을 검사한다. 열린 인용의 시작 행과 이후 모든 줄(데이터/주석/빈 행처럼 보여도 포함), 끝 줄바꿈 없는 미종결 인용도 이 검사 대상이다. 오류의 row는 원본 또는 목적지 검사에서 미확정인 행 ID다. 자기 위치로의 Move도 이 검사 뒤에 무변경을 판단한다. 현재 문서에 없는 After 대상 ID는 `MissingRow`이며 임의 위치로 대신 넣지 않는다.
- 열린 인용 앞의 확정된 행들 사이에서는 행 조작을 계속 할 수 있다. 미확정 구역의 원문 Replace도 계속 가능하다. 거절된 묶음은 앞서 성공한 명령까지 취소하며 원문·ID 발급·revision·undo·redo를 바꾸지 않는다.
- Move/Duplicate 결과 대상이 주석/헤더가 되거나 확정된 행 경계를 잃어 행으로 연결할 수 없으면 `RowUnavailableAtDestination`으로 거절한다. 물리 오프셋이 맞는 미확정 후보를 성공한 이동/복제 결과로 취급하지 않는다. 원문 편집으로 한 임의 재배치는 Move의 ID 유지 보장이 아니다.
- 새로운 번호·명령의 유효성, 편집의 실행 영향, hilbench 검사 성공을 보장하지 않는다. 모든 CSV/Params 표기 근거는 HC-146/150의 **연동 미검증 가정**이다.

행 단위 비교와 외부 참조 찾기는 8·9절의 T012 제안이다. Editor는 저장 경로/IO, 화면의 선택, 여러 문서 조율을 소유하지 않는다. `apply_diff`는 기준 바이트 불일치만 거절하며 외부 작업의 revision/낡음 표시는 여전히 모델 계층의 책임이다.

## 7. 다른 작업이 쓸 fixture

위치: `crates/hbs_doc/fixtures/`. 공개 `hbs_doc::fixtures::ALL`에서 이름과 `&'static [u8]`를 바로 받을 수 있다. `include_bytes!`로 포함하므로 뷰·모델 테스트에서 파일 IO 없이 쓴다. fixture는 문서 02의 예시 또는 명백한 가짜 값이다. compile-time inclusion은 제품의 파일 IO 기능이 아니다.

| 파일 | 내용 |
|---|---|
| doc02-csv.csv | 문서 02 §1 L9~L11 그대로, LF |
| doc02-context.csv | 문서 02 §3 L51~L54 그대로, LF |
| nested-params.csv | 문서 02 §2 L36의 셀 그대로를 가짜 행에 배치 |
| order-alias.csv | 섞인 TC/슬롯 순서, 떨어진 같은 슬롯, 내용 동일 행, 대소문자 혼합 alias |
| malformed.csv | 부족/초과 열, 비정수 번호, 키/= 누락 Params, 미종결 인용 |
| input-states.csv | 빈 값·0·false·빈 셀·dash와 각 컬럼의 구분 |
| bom-crlf.csv | BOM, CRLF, 앞 공백 주석, 빈 행, 한글·BMP 밖 문자 |
| mixed-no-final.csv | BOM 없음, CRLF/LF/CR 혼합, 마지막 개행 없음 |
| row-after.csv | T075 B1 재현: BOM, CRLF 헤더·첫 행, LF 주석·빈 줄, 끝 줄바꿈 없는 마지막 행 |
| quoted-newline.csv | 인용 안 줄바꿈의 미확정과 뒤쪽 보수적 복구 |
| 한글 공백.csv | 한글·공백 파일명, 한글 Params, BMP 밖 문자, 끝 개행 없음 |
| unknown-params.csv | 작은따옴표·주변 공백·끝 세미콜론·중복 키·앞자리 0·음수 번호 |

```rust
use hbs_doc::{Document, fixtures};

fn documents() -> Result<Vec<Document>, hbs_doc::ParseError> {
    fixtures::ALL.iter().map(|fixture| Document::parse(fixture.bytes)).collect()
}
```

공개 접점만 쓰는 검증은 `tests/read_contract.rs`, 생성 입력 검증은 `tests/properties.rs`에 있다. 속성 테스트는 임의 UTF-8, CSV 형태, 임의 바이트, 인용 셀, 생성한 정상 구조의 다섯 그룹이며 고정 seed로 각 512회 수행한다. 바이트 중요 fixture의 BOM·줄바꿈 개수·끝 문자도 별도로 검사한다. private처럼 보이는 경로/포트/주소/credential 값에 대한 fixture 거부 검사도 있다.

측정: `cargo run --release --locked -p hbs_doc --example measure`. 가짜 데이터 1만 행을 메모리에서 만들어 읽기와 소유 버퍼 직렬화 복사를 각각 잰다. 파일 IO·계획 생성·화면 그리기는 포함하지 않는다. 소요 시간의 통과/실패 테스트는 두지 않는다.

편집 fixture는 같은 `fixtures::ALL`을 `Editor::new(Document::parse(bytes)?)`로 감싸 사용할 수 있다. `tests/edit_contract.rs`는 공개 편집 표면만 사용하는 수동 기대값 fixture(혼합 줄바꿈·BOM·EOF·반복 행·중첩 인용·깨진 행)를 제공한다. 열린 인용 구역의 원본/목적지 거절과 원문 수리, 첫 컬럼의 앞 공백과 `#` 인용, 한 행 전체와 다음 행 앞부분에 걸친 삭제의 ID도 고정한다.

T076 공용 삽입 fixture는 `fixtures::ROW_AFTER` (`row-after.csv`, `ALL`에도 포함)다. `tests/row_after_contract.rs`는 이 바이트의 BOM·CRLF/LF·끝 줄바꿈 없음을 정확한 문자열로 확인하고, After로 주석·빈 줄 앞에 삽입·복제·이동하는 기대 바이트와 ID·undo/redo를 고정한다. EOF 줄바꿈 유무와 지정 separator, Before/End와 공유하는 미확정 경계 거절도 시험한다. `tests/edit_properties.rs`는 각 512회 고정 seed로 임의 UTF-8 꼬리 앞 After 삽입의 접두·접미 바이트 보존과 undo를 검사하며, 기존 원문 조각 기반 행 조작 생성 시험에도 After를 더해 BOM·혼합 줄바꿈·EOF의 추가/복제/이동·ID·이력 복원을 확인한다.

`tests/edit_properties.rs`는 고정 seed로 각 512회, 임의 원문 치환의 지역성/ID, 폼 셀 지역성, Params의 다른 쌍 보존, 임의 원문·폼 편집 열의 모든 undo/redo 상태 복원을 검사한다. 행 조작 생성 시험은 최대 8행의 문서에서 BOM·주석·빈 행·혼합 줄바꿈·끝 개행 유무·인용·Unicode·원본과 목적지를 바꾸며 매 사례에 추가/삭제/복제/이동을 모두 적용한다. 독립적인 원문 조각 목록으로 기대 바이트와 ID 순서를 계산한다. Params 생성 시험은 최대 6쌍의 빈 값/빈 셀/dash·인용/비인용·중첩 구분자를 조합하여 추가/제거/키 변경/값 변경을 적용하고 다른 쌍의 바이트를 보존하는지 확인한다(쌍이 없을 때는 추가만 가능). 매 편집 뒤 독립 파싱과 구조·셀·Params·진단을 비교하며 새 행/Params 생성 시험도 undo/redo의 바이트와 ID 복원을 확인한다. 각 사례의 Editor와 이력은 다음 사례로 넘기지 않는다.

편집 측정: `cargo run --release --locked -p hbs_doc --example measure_edit`. 1만 행 중 가운데 데이터 행의 Description 한 셀을 바꾸고 undo한다. 워밍업 한 번 뒤 31회, 전체 원문 치환·파싱·구조와 ID 색인 갱신·이력 갱신을 포함한 apply 시간과 undo 시간을 나노초 단위로 출력한다. 파일 IO·계획·그리기는 포함하지 않는다. 최소/중앙/최대값과 실행 결과는 T006 보고서에 기록한다.

T012 공용 비교 fixture: `fixtures::DIFF_BASE`/`DIFF_TARGET` (`diff-base.csv`/`diff-target.csv`). 둘 다 `ALL`에도 들어 있다. 명백한 가짜 명령·값만 사용하며 LF와 끝 줄바꿈이 있다. 서로 떨어진 두 변경 중 첫째는 Params, 둘째는 TC/Sequence 변경이다. 기준본에는 떨어진 슬롯 1/1의 `FakeEcho`가 두 번 있어 조회 결과가 모호다. 뷰/모델은 파일 IO 없이 비교 선택·양쪽 슬롯 표시·모호 후보 표시에 사용할 수 있다. 그 계약과 바이트 성질은 `shared_proposal_fixture_has_two_independent_changes_and_ambiguous_lookup`가 고정한다.

T018 공용 이름 fixture: `fixtures::COMMAND_NAMES` (`command-names.csv`, `ALL`에도 포함). 명백한 가짜 이름, 인용된 둘레 공백, 빈 명령, `-`, 안쪽 공백이 있는 이름, 깨진 CSV 셀을 담는다. 모델은 `Row::command_name()`으로 읽힌 이름과 사유를 구분할 수 있다. `tests/command_name_contract.rs`가 행 찾기와의 판단 일치 및 원문 보존을 검증한다.

## 8. 행 비교와 선택 적용 (T012 제안)

### 8.1 공개 표면

| 표면 | 계약 |
|---|---|
| `Document::diff(&Document) -> DocumentDiff` | 호출 대상이 기준본, 인자가 대상본. 두 원문을 소유한 불변 제안이며 IO·정규화·명령 지식 없이 비교한다. |
| `DocumentDiff::base_source()/target_source()` | 비교 당시의 전체 원문. 기존 Document와 수명이 독립이다. |
| `changes() -> &[LineChange]` | 원문 순서의 변경 구간. 인덱스는 0부터이고 이 비교 결과 안에서만 유효하다. |
| `LineChange { kind, part, base, target }` | 추가/삭제/변경(`ChangeKind`)과 BOM/물리 행(`ChangePart`), 양쪽 범위. 행 이동이라는 별도 종류는 없다. |
| `DiffRange { physical_lines, span, lines }` | 물리 행 범위, 원문 바이트 범위, 각 물리 행의 소속. 추가의 기준 쪽/삭제의 대상 쪽은 빈 범위다. |
| `DiffLine { number, row, slot }` | 물리 행 번호, 해당 쪽 문서 내부의 RowId 또는 없음, `SlotKey { tc, sequence }` 또는 없음. 헤더·주석·빈 행·번호 미확정·미확정 구역은 슬롯 없음이다. |
| `base_text(index)/target_text(index) -> Option<&str>` | 그 구간의 정확한 원문(줄바꿈 포함). 인덱스 범위 밖이면 None이다. |
| `Editor::apply_diff(&DocumentDiff, &[usize]) -> Result<EditOutcome, DiffApplyError>` | 선택한 구간을 기존 원문 치환 엔진에 한꺼번에 전달하고 한 번 파싱·한 번 이력 공개한다. 폼 편집과 같은 undo/redo를 사용한다. |

`physical_lines`는 **1부터 시작하는 반개구간**이다. 예: `2..4`는 물리 행 2·3, `2..2`는 2행 앞의 삽입 지점이다. 마지막 행 다음 지점은 `(행 수+1)..(행 수+1)`이다. 끝 줄바꿈 뒤에 가상 빈 행은 없다. `Span`은 다른 읽기 표면과 같은 UTF-8 바이트 좌표다.

맨 앞 BOM은 물리 행과 독립된 한 변경이다(`part=Bom`, `physical_lines=1..1`, `lines=[]`). 해당 쪽 바이트 범위는 BOM이 있으면 `0..3`, 없으면 `0..0`이다. BOM만 다른 문서에서 첫 물리 행은 변경으로 나오지 않는다. BOM과 첫 행이 동시에 바뀌어도 각각 선택할 수 있다. 중간 BOM 문자는 일반 행 원문의 일부다.

### 8.2 행 대응과 선택 규칙

비교 단위는 줄바꿈까지 포함한 **물리 행의 정확한 원문**이다. LF/CRLF/CR, 공백, CSV 인용, 끝 줄바꿈 유무를 서로 다르게 본다. 파싱에 실패한 행·모르는 헤더·열린 인용 구역도 그대로 비교한다. 의미상 같은 값인지로 줄을 묶지 않는다(I1, 문서 02 §5 L82).

동일 행의 최장 공통 부분열(LCS)을 경계로 삼아 그 사이의 최대 변경 구간을 만든다. 같은 원문의 반복 행이 있어 대응이 여러 가지일 때는 다음의 결정적인 Studio 표시 정책을 따른다. 실행 행 대응에 관한 가정은 아니다(문서 02 §5 L84, HC-028).

1. 각 부분 문제에서 앞쪽의 같은 행을 먼저 모두 연결한다.
2. 남은 부분에서 뒤쪽의 같은 행을 모두 연결한다.
3. 가운데 기준 행이 하나면 대상에서 처음 일치하는 행과 연결한다.
4. 그 외에는 기준 구간을 `len/2`에서 나누는 Hirschberg LCS를 사용한다. 두 부분 LCS 길이의 합이 같은 대상 분할점 중 가장 작은 인덱스를 택하고, 왼쪽부터 재귀 처리한다.

따라서 `A,A → A`는 두 번째 A 삭제다. `A,B → B,A`는 처음 A 삭제와 끝 A 추가다. `A,B,B,Z → X,B,Z`는 앞의 A,B를 X로 바꾸고 뒤의 B,Z를 유지한다. 모두 줄바꿈이 같은 경우의 예다. 이름·TC/Sequence·RowId로 반복 행을 구분하거나 이동 행의 ID를 잇지 않는다.

- 맞닿은 추가·삭제·변경은 같은 행 경계가 없으므로 하나의 구간이다. 구간 안을 다시 나눠 선택하는 기능은 없다. 서로 다른 행 변경 구간은 겹치지 않으며 적어도 한 개의 동일 행으로 분리된다.
- 선택 목록의 순서는 결과에 영향을 주지 않는다. 중복 인덱스는 거절한다. BOM 구간과 첫 행 구간은 맞닿아도 별개이며 항상 BOM 다음 행 순서로 치환한다.
- 전체 선택은 대상본 바이트를 재현한다. 빈 선택은 기준본과 이력·revision·redo를 그대로 둔다. 부분 선택은 각 선택 구간만 대상 원문으로 치환하며 나머지 바이트는 기준본 그대로다.
- 하나의 구간이 여러 슬롯에 걸칠 수 있다. 양쪽 `lines`의 슬롯 목록을 그대로 제공한다. TC/Sequence 변경 전후 슬롯이 모두 보이며, 떨어진 행도 번호가 같으면 같은 `SlotKey`다(HC-149). 슬롯 단위 UI 묶음·수락은 호출자 책임이다.
- 부분 적용 후 문법이나 슬롯 구성이 달라질 수 있다. 선택하지 않은 바이트도 헤더/열린 인용의 영향으로 해석이 달라질 수 있으며, 전체 재파싱 결과와 진단을 보여 줘야 한다. 그 바이트를 자동 수리하지 않는다.

### 8.3 적용·ID·거절

적용은 구조에서 CSV를 재조립하지 않고 기존 원문 치환 엔진을 사용한다. 선택한 모든 치환을 **기준 좌표에서 동시에** 적용하여 중간 문서를 공개하지 않는다. 성공하면 undo 한 번으로 원문과 ID 대응 모두 돌아간다(AI-4, `overview.md` 7장 2번).

행 ID는 6.4절의 원문 Replace 정책이다. 선택하지 않은 온전한 물리 행이 적용 후에도 데이터 후보로 남으면 ID가 유지된다. 한 변경 구간의 첫 새 데이터 후보는 첫 영향받은 행의 ID를 이어 받고, 나머지 새 후보는 새 ID다. 완전 삭제 ID는 다른 행에 넘기지 않는다. 헤더·주석·빈 행으로 바뀌어 후보가 사라지면 현재 rows에서 그 ID도 사라진다. 대상본의 RowId를 복사하지 않는다. 여러 행의 변경을 한 구간으로 선택하는 것이 각 행에 별도 SetCell을 하는 것과 같은 ID 정책이라는 뜻은 아니다.

| `DiffApplyError` | 의미 |
|---|---|
| `BaseMismatch` | 현재 원문이 비교 기준본과 바이트 하나라도 다르다. 빈 선택도 이 검사를 먼저 거친다. 위치 보정이나 3-way merge를 하지 않는다. |
| `UnknownChange(index)` | 선택 인덱스가 이 비교 결과에 없다. |
| `DuplicateChange(index)` | 같은 구간을 두 번 선택했다. |
| `Edit(EditError)` | 기존 편집 엔진의 거절. 예: ID/revision 발급 한도. |

모든 거절은 문서·ID 발급·revision·undo·redo를 그대로 둔다. 기준 검사는 내용 동등성만 사용한다. 별도로 읽었지만 바이트가 같은 문서에도 적용할 수 있으며, 그 편집기의 기존 ID 정책을 따른다. 이것은 두 Document의 ID를 잇는 기능이 아니다. revision 연결과 현재/낡음 표시는 모델 계층이 계속 맡는다(I3). 일부 적용한 뒤 같은 제안의 나머지를 두 번째 호출로 적용하면 현재 원문이 달라 `BaseMismatch`가 된다. 적용 전에 선택을 모으거나 새 기준으로 다시 비교해야 한다.

```rust
use hbs_doc::{Document, Editor, fixtures};

fn review_example() -> Result<(), Box<dyn std::error::Error>> {
    let mut editor = Editor::new(Document::parse(fixtures::DIFF_BASE.bytes)?);
    let revision = editor.revision(); // 모델 계층은 이 값과 제안을 함께 보관
    let target = Document::parse(fixtures::DIFF_TARGET.bytes)?;
    let proposal = editor.document().diff(&target);
    assert_eq!(proposal.changes().len(), 2);
    assert_eq!(editor.revision(), revision);
    editor.apply_diff(&proposal, &[1])?;
    editor.undo()?; // 선택한 모든 구간을 한 번에 되돌림
    Ok(())
}
```

### 8.4 비용과 검증

비교 중 두 LCS 점수 벡터는 대상 행 수에 비례하고 재귀 전에 해제한다. 행 참조·일치 쌍·변경 메타데이터도 행 수의 합에 비례한다. 결과는 기준·대상 원문을 각각 한 번 소유한다. 총 보조 메모리는 `O(n+m+원문 바이트 수)`이며 `n*m` 행렬이나 전체 탐색 경로를 보관하지 않는다. 최악의 비교 시간은 `O(n*m)`회 행 비교다(행 텍스트 비교 비용 별도). 따라서 모델 계층은 PF-3에 따라 백그라운드에서 준비한다.

적용은 한 번의 원문 생성·파싱·ID 대응 계산이다. 기존 엔진의 ID 대응은 행 수와 선택 구간 수의 곱만큼 순회할 수 있지만 메모리는 그 곱만큼 할당하지 않는다. 유지한 undo/redo 상태의 메모리는 기존 6.3절과 같다.

`tests/diff_contract.rs`는 종류·범위·원문·슬롯·반복 대응·BOM·이력·거절을 고정한다. `tests/diff_properties.rs`는 고정 seed로 두 그룹 각 256회 수행한다. 임의 작은 UTF-8 두 문서의 전체·빈·부분 선택, 독립 파싱과 구조·셀·Params·진단 일치, 유지된 행 ID와 한 번의 undo/redo를 검사한다. 최대 12행의 반복 입력은 작은 독립 LCS 표로 동일 행이 최대한 유지되는지도 확인한다. 이 테스트용 작은 표는 제품 알고리즘에 사용하지 않는다. 사례 간 Editor나 이력을 쌓지 않는다.

측정: `cargo run --release --locked -p hbs_doc --example measure_diff`. 가짜 데이터 5천/1만 행(헤더 별도), 각각 떨어진 세 변경, 워밍업 1회 뒤 5회다. 입력 파싱/기준 복제는 시간에서 빼고 비교 생성과 전체 적용을 각각 잰다. 매 사례의 이력은 버린다. 측정 전용 allocator는 요청된 live heap의 추가 최고치와 비교 중 최대 단일 할당을 센다. OS 작업 집합이나 allocator 내부 오버헤드 측정은 아니다. 5천→1만 행의 증가와 소스의 벡터 수명 검토로 곱에 비례하는 메모리를 쓰지 않는지 확인한다. 큰 입력은 이 측정에만 쓰고 시간 통과 기준은 없다. 결과는 T012 보고서에 적는다.

## 9. 외부 참조로 행 찾기 (T012 확정, T018 변경 제안)

### 9.1 입력과 정상 결과

`Document::lookup(ExternalReference { tc: &str, sequence: &str, command: Option<&str> }) -> Result<RowLookup, LookupError>`를 사용한다. 문자열은 **상위 모듈이 해석한 값**이다. CSV 인용 문자나 JSON 형식을 받는 함수가 아니다. 예를 들어 CSV의 `"1"`은 상위 모듈이 인용을 풀고 `1`을 전달한다. 외부 줄 번호, 오류 위치 객체의 키, 결과 순서, Parameters, WindowTime, Description을 인자로 받지 않는다(HC-166/175, 문서 05 §6).

| `RowLookup` | 의미 |
|---|---|
| `Exact { slot, row }` | 해당 슬롯에 이름이 일치하는 데이터 후보가 정확히 하나다. |
| `Ambiguous { slot, candidates }` | 이름 일치 후보가 둘 이상이다. 모두 파일 순서로 반환하며 하나를 채택하지 않는다. |
| `SlotOnly { slot, rows }` | TC/Sequence 슬롯의 모든 행. command가 없거나, 주어진 이름의 일치 행이 없을 때다. |
| `NotFound` | TC/Sequence 슬롯 자체가 없다. |

`SlotOnly`와 `NotFound`의 경계는 T012 지시서의 매니저 결정이다. 진행 위치처럼 command가 없으면 정확/모호로 승격하지 않는다. 한 행짜리 슬롯도 SlotOnly다(문서 04 L80, 문서 03 L85). 같은 슬롯 행이 떨어져 있어도 모두 반환한다(HC-149). 반환 순서는 표시 편의를 위한 파일 순서이며 결과 CSV의 n번째와 입력 n번째를 연결하는 규칙이 아니다.

### 9.2 이름과 번호의 읽기 규칙

- 이름 비교는 HC-188의 ASCII 글자에만 대소문자 무시를 적용한다. 그 밖의 글자는 그대로 견주고 Unicode 정규화도 하지 않는다. `ÄFake`와 `ÄfAKE`는 같고 `äfake`는 다르다. 이 적용 범위는 T012 매니저 결정이며 **연동 미검증**이다. `ROW_LOOKUP_ASSUMPTIONS`는 HC-146/147/149/188/191 근거를 내보낸다.
- alias 목록은 알지 못한다. 문서가 `WaitTime`이고 참조가 `waittime`이면 이름이 일치하지만 `Wait`이면 일치하지 않는다. 문서가 `Wait`이고 참조가 `WaitTime`인 경우도 같다. 이름이 안 맞으면 슬롯까지다. 이 결과는 실행기에서 서로 다른 명령이라는 판정이 아니다(문서 02 §1 L29).
- CSV 해석 뒤의 명령 셀 값에 **둘레 공백**이 있으면 이름으로 비교하지 않고 `LookupUncertainty::Unresolved(Uncertainty::SurroundingWhitespace)`로 남긴다(HC-191, 연동 미검증). 후보로 넣지도, 다른 이름으로 단정해 누락시키지도 않는다. 참조로 온 이름에도 같은 규칙을 적용해 Command 컬럼의 `UnresolvedReference`로 돌려준다. 셀·참조를 trim하거나 고쳐 쓰지 않고, 공백을 지운 값으로 견주지 않는다.
- 둘레 공백은 번호와 이름이 공유하는 내부 판별 함수의 `value.trim() != value`로 감지한다. Rust `str::trim()`/`char::is_whitespace`의 Unicode `White_Space` 범위이며 ASCII 공백·탭·U+00A0·U+3000을 포함한다. trim 결과는 감지에만 쓰고 이름이나 번호로 채택하지 않는다. 이 범위가 hilbench의 공백 정의라는 뜻은 아니다. 이름 안쪽의 공백이나 보이지 않는 문자, alias·명령 지식 쪽의 공백 처리 규칙을 추가로 정하지 않는다.
- 지원 여부·의미는 추론하지 않는다. 둘레 공백이 없는 알려지지 않은 명령도 같은 철자이면 조회할 수 있다. 빈 command 또는 `-` 참조는 명령 미제공(None)으로 바꾸지 않고 `UnresolvedReference`다.
- 번호는 문서 셀과 **같은 내부 정수 읽기 함수**를 사용한다(HC-149). 양의 표준 ASCII 10진 표기, u64 이내만 읽힌다. `0`은 ZeroIdentity, 앞자리 0은 LeadingZeroIdentity, 부호는 SignedIdentity, 빈 값은 EmptyIdentity, `-`는 DashIdentity, 둘레 공백은 SurroundingWhitespace, 다른 글자는 NonDecimalInteger, 범위 초과는 IntegerOverflow다. 이런 참조는 `UnresolvedReference`이며 0·음수·빈 번호를 슬롯 없음으로 취급하지 않는다. u64는 Studio 표현 한도다.

`Row::command_name() -> Result<&str, LookupUncertainty>`는 행 하나에 대해 위 이름 판독을 공개한다. `Ok(name)`은 CSV 해석 뒤의 전체 값을 그대로 빌려 주며, `Err`는 둘레 공백(`Unresolved(SurroundingWhitespace)`), 빈 셀(`Empty`), `-`(`Unresolved(DashIdentity)`), 셀 해석의 미확정(`Unresolved(reason)`), 의미 컬럼을 읽을 수 없음(`Unavailable`)을 구분한다. `Document::lookup`이 이 메서드를 직접 사용하므로 동일 행의 이름 판독과 사유가 같다. 슬롯 관련성은 별도여서 번호가 다른 행은 찾기 결과에서 제외된다. 기존 `Cell::decoded()/input()`과 문서 진단은 그대로이며, 이름 판독이 명령 지식에 등록되었음이나 실행 가능함을 보장하지 않는다.

### 9.3 읽지 못한 행과 거절

`LookupError::UnresolvedReference { problems }`는 요청 번호나 명령 자체를 읽지 못한 경우다. 각 `LookupProblem`은 `column`과 `LookupUncertainty`(`Empty`, `DashAsEmpty`, `Unresolved(Uncertainty)`, `Unavailable`)를 준다. 원문 표시는 호출자가 가진 참조 문자열을 사용한다.

`LookupError::Incomplete { observed, unresolved }`는 관련 행에 불확실성이 남은 경우다. `observed`에는 읽을 수 있었던 부분의 정상 결과가 들어 있고, `unresolved`에는 누락 없이 `UnresolvedLookupRow { row, line, problems }`가 들어 있다. **observed의 Exact/NotFound 등을 완전한 답으로 표시하면 안 된다.** 소비자는 미확정 사유와 후보를 함께 보여 줘야 한다. 원문은 반환된 row로 현재 문서에서 조회한다. 이 오류는 조회 중 문서 진단이나 원문을 변경하지 않는다.

관련성 규칙은 다음과 같다.

1. TC 또는 Sequence 중 **읽힌 값 하나라도 요청과 다르면** 그 행을 제외할 수 있다. 다른 번호의 의미를 추측해서 제외하지 않는다.
2. 그 외 행에서 번호 하나라도 비었거나 `-`/0/앞자리 0/미확정이면 Incomplete에 포함한다. 읽힌 명령이 요청과 달라도 슬롯의 존재·범위를 확정할 수 없으므로 포함한다.
3. 두 번호가 일치하면 그 슬롯의 행 목록에 넣는다. command가 주어진 조회에서 명령 셀에 둘레 공백이 있거나, 비었거나 `-`이거나 읽을 수 없으면 Incomplete에 포함한다. 둘레 공백 행은 이름 일치 후보가 아니며, 그것만 있는 슬롯도 `Incomplete { observed: SlotOnly, ... }`다(HC-191). command가 없는 슬롯 조회는 그 행을 그대로 반환하며 명령 해석을 요구하지 않는다.
4. 미확정 구역, 깨진 행, 모르는 헤더 아래처럼 번호를 해석하지 못한 모든 데이터 후보를 포함한다. 열린 인용 뒤의 주석/빈 행처럼 보이는 줄도 포함한다. 확정된 헤더·주석·빈 행은 후보가 아니다(HC-022/146).
5. Params만 깨졌지만 TC/Sequence/Command를 읽는 데 문제가 없는 행은 정상 후보로 유지한다. Params나 결과 순서로 후보를 줄이지 않는다.

이 규칙은 오류 행을 조용히 누락시키거나 첫 후보를 택하는 일을 막는 Studio의 조회 정책이다. hilbench의 행 복구·검사·실행 방식에 관한 새 가정이 아니다.

```rust
use hbs_doc::{Document, ExternalReference, RowLookup, LookupError, fixtures};

fn lookup_example() -> Result<(), hbs_doc::ParseError> {
    let document = Document::parse(fixtures::DIFF_BASE.bytes)?;
    let result = document.lookup(ExternalReference {
        tc: "1", sequence: "1", command: Some("fakeecho"),
    });
    match result {
        Ok(RowLookup::Ambiguous { candidates, .. }) => assert_eq!(candidates.len(), 2),
        Err(LookupError::Incomplete { observed, unresolved }) => {
            let _display_together = (observed, unresolved);
        }
        _ => {}
    }
    Ok(())
}
```

`tests/lookup_contract.rs`는 문서 02 §1 L9~L11에서 `1,1,ExpectCanRx`의 정확 일치, HC-028 반복 모호성과 HC-149 비인접 행, 슬롯/없음 경계, ASCII/alias 정책, 양쪽 번호 읽기 일치, 미확정 행을 고정한다. 기대값은 문서 예시와 위 Studio 결정으로 계산한다.

`tests/command_name_contract.rs`는 HC-191의 인용·비인용 앞뒤 공백, 탭·Unicode 공백, 참조 거절, 이름 없는 슬롯 조회와 다른 슬롯 제외, 공개 행 판독과 찾기의 일치, 셀·진단·행 비교·적용 보존을 검증한다.

### 9.4 호출자가 가정하면 안 되는 것

- Exact가 실행된 바로 그 행이라는 증명은 아니다. 알려진 TC/Sequence/이름으로 현재 스냅샷에서 유일하다는 뜻뿐이다. 실제 결과와 입력의 순서·수 대응은 미정이다(HC-175).
- 결과/오류/진행 참조는 요청 또는 실행 당시 문서 복사본에서 조회해야 한다. 다른 revision의 결과를 현재 문서 것으로 보이면 안 된다(I3, 문서 05 §5).
- 다른 Document의 RowId와 대응하거나, diff의 기준·대상 ID가 같은 실행 행을 뜻한다고 가정하지 않는다. 외부 원본 행 ID는 제안 P4/HC-181이며 구현하지 않았다.
- 검사 오류 객체의 키·외부 줄 번호 기준(HC-166), Parameters와 Params의 관계, alias의 의미는 이 접점이 확정하지 않는다. 빈 값/없음/미확정을 기본값·PASS로 바꾸지 않는다.
- 둘레 공백으로 읽지 못했다는 것은 hilbench가 그 행을 같은 이름으로 본다거나 다른 이름으로 본다는 뜻이 아니다(HC-191). 어느 쪽으로도 단정하지 않으며, 호출자가 공백을 지운 이름으로 후보를 다시 골라서는 안 된다.

## 10. 생성 문서의 원천 줄 정체성 (T083 제안)

### 10.1 소유권과 공개 표면

`GeneratedDocument<K>`는 생성 CSV의 연속된 스냅샷과 ID 발급 상태를 소유한다. `K: Clone + Eq + Hash`는 호출자가 가진 **같은 원천 문서 수명 안의 안정 줄 키**다. 순서 비교나 문자열 변환은 요구하지 않는다. `hbs_script::LineId`도 이 조건을 만족하지만 `hbs_doc`은 해당 모듈·형식 문법을 의존하거나 해석하지 않는다. RowId의 값은 여전히 비공개이며 호출자가 값을 정하거나 문자열에서 복원하는 표면은 없다.

| 공개 표면 | 계약 |
|---|---|
| `GeneratedDocument::new(bytes: &[u8], sources: &[Option<K>]) -> Result<Self, GeneratedDocumentError>` | 독립된 생성 수명을 시작한다. UTF-8 바이트를 기존 Document와 같은 규칙으로 해석하고 처음 ID를 발급한다 |
| `regenerate(&mut self, bytes: &[u8], sources: &[Option<K>]) -> Result<(), GeneratedDocumentError>` | 전체 바이트·대응을 먼저 검증한 뒤 새 Document와 ID 대응을 함께 공개한다. 실패는 현재 문서·대응·발급 상태를 모두 그대로 둔다 |
| `document() -> &Document` | 현재 읽기 문서. 기존 계획·선택·행 조회 접점에 그대로 전달한다 |
| `snapshot() -> Arc<Document>` | 저렴한 불변 스냅샷. 이후 재생성이나 실패로 기존 스냅샷이 바뀌지 않는다 |

`sources[i]`는 **생성 CSV의 i+1번째 물리 줄**의 원천 키 또는 None이다. 데이터 행만 모은 목록이 아니며 헤더·주석·빈 줄·미확정 줄도 한 항목씩 필요하다. 끝 줄바꿈 뒤의 가상 빈 줄은 없고, BOM은 별도 줄이 아니다. 빈 바이트와 BOM뿐인 입력은 항목 0개다. CRLF는 하나의 줄바꿈이며 CR/LF/혼합/끝 줄바꿈 없음은 기존 해석 규칙을 따른다.

모델은 생성기의 `SourceMap.csv_to_source` 순서대로 각 `source_line`을 **그 생성 당시 원천 Document의 `line_id`**에 연결해 `Vec<Option<LineId>>`를 만든다. 생성 헤더는 None이고, raw·주석·빈 줄도 대응 키를 줄 수 있다. `GeneratedRow`만 순회하면 raw와 미확정 후보를 놓치므로 전체 물리 줄 대응표를 사용한다. source_line이 있는데 원천 줄 ID가 없으면 모델의 불일치로 처리해야 하며 None으로 조용히 바꾸지 않는다.

### 10.2 유지·새 발급·복원

ID 대응의 기준은 **이 GeneratedDocument 수명에서 해당 키가 데이터 후보로 처음 성공한 생성**이다. 키와 RowId의 짝은 그 뒤 바뀌지 않고 양쪽 모두 하나에 하나다. 실패한 시도는 짝이나 발급 상태를 바꾸지 않는다.

1. 데이터 후보(`Data` 또는 `Unresolved`)의 Some 키에 이미 ID를 발급했으면 그 실제 RowId를 유지하거나 복원한다. 내용·번호·명령·WindowTime·물리 줄 번호·순서·Data/Unresolved 분류가 바뀌어도 같다. 키 없는 후보는 매 성공 호출마다 새 ID다. 같은 바이트의 두 raw 공백 줄도 키 순서가 바뀌면 실제 ID 순서가 바뀐다.
2. 새 키의 후보에는 새 ID를 발급한다. 한 스냅샷의 RowId는 유일하며, 같은 키를 두 물리 줄에 붙이는 입력은 거절한다. 텍스트·번호·명령·파일 순서로 정체성을 추정하지 않는다.
3. 원천 키가 목록에서 사라지거나 None이 되거나 그 줄이 헤더·주석·빈 줄로 해석되어 후보에서 빠지면 이전 ID는 현재 문서에서 사라지지만 키와의 짝은 기억한다. 이후 같은 키가 다시 데이터 후보가 되면 최초 ID를 복원한다. 다른 키나 대응 없는 후보에 그 ID를 주지 않는다. 빈 문서를 거치거나 원천 undo·redo로 키가 돌아와도 같다. 키 없는 후보의 ID는 이후 발급에 재사용하지 않는다.
4. 헤더·주석·빈 줄 자체에는 Some 키가 있어도 RowId가 없고 새 ID를 만들거나 예약하지 않는다. 그 키에 과거 데이터 후보로서 발급한 ID가 있으면 그 짝은 보존한다. 반면 열린 인용 뒤의 주석·빈 줄처럼 보이는 줄은 기존 해석상 Unresolved 후보이므로 ID 대상이다. 깨진 raw·미지원 명령·미확정 후보를 수정하거나 지우지 않는다.
5. 공개 전에 `rows`, `LineKind`, `row(id)` 색인, TC·slot의 RowId 참조를 모두 함께 갱신한다. 바이트와 구조 해석·진단은 독립 `Document::parse`와 같고, RowId만 명시한 대응으로 바뀐다. `serialize() == bytes`다.

```rust
use hbs_doc::{GeneratedDocument, fixtures::generated};

fn generated_example() -> Result<(), hbs_doc::GeneratedDocumentError> {
    let mut document = GeneratedDocument::new(generated::BASE, generated::BASE_SOURCES)?;
    let before = document.snapshot();
    document.regenerate(generated::TARGET, generated::TARGET_SOURCES)?;
    // TARGET의 첫 raw는 BASE의 두 번째 raw에서 왔다.
    assert_eq!(document.document().rows()[0].id, before.rows()[2].id);
    assert_eq!(document.document().serialize(), generated::TARGET);
    Ok(())
}
```

### 10.3 거절과 보장하지 않는 것

검사 순서는 UTF-8 → 물리 줄 수 → 파일 순서의 중복 키 → ID 발급이다. 형식 진단은 Document 안에 그대로 남으며, 형식이 깨졌다는 이유로 생성 문서를 거절하지 않는다.

| `GeneratedDocumentError` | 의미 |
|---|---|
| `Parse(ParseError)` | 기존 UTF-8 오류와 정확한 위치·길이. 바이트를 보정하지 않는다 |
| `MappingLength { physical_lines, entries }` | 대응표 길이가 실제 물리 줄 수와 다르다. 부족·초과를 모두 거절한다 |
| `DuplicateSource { first_line, duplicate_line }` | 같은 Some 키가 반복된다. 두 위치는 생성 CSV의 1부터인 물리 줄이다. 비데이터 줄에 붙은 키도 검사한다 |
| `IdentityExhausted` | 새 ID가 필요한데 usize 발급 공간이 없다. 전체 상태는 그대로다. 새 ID가 필요 없는 재생성은 가능하다 |

- 키의 진위를 검증할 원천 문서는 이 모듈에 없다. 길이와 유일성이 맞더라도 잘못 연결한 대응표, 다른 원천 수명의 키, 낡은 생성 결과를 알아내지 못한다. 안정 키를 줄 번호·텍스트 해시로 대체하거나 다른 원천 줄에 재사용하면 안 된다. 모델이 원천 문서 정체성·revision·생성 대응의 일치를 확인한다.
- 보장은 한 GeneratedDocument 수명에 한정된다. 독립 생성 수명, 독립 파싱, 저장 후 재열기, 다른 Editor의 ID와 비교하거나 영속 식별자로 쓰지 않는다. §2의 일반 파싱·§8의 diff가 두 문서 ID를 연결하지 않는 계약은 그대로다. 이 절의 명시적 생성 세션에서만 후속 스냅샷과 ID 대응을 연결한다.
- undo/redo·revision·이력 복원 API는 제공하지 않는다. 원천 undo·redo로 삭제된 키가 돌아온 바이트·대응표를 **재생성**하면 10.2대로 그 키의 최초 ID가 돌아온다. 보관한 스냅샷은 그때의 ID로 계속 읽을 수 있으며 발급 상태를 되감지는 않는다. 원천 편집 이력과 화면 선택의 복원 정책은 모델 계층이 조율한다.
- `same_content`는 계속 바이트 비교뿐이다. 동일 raw 줄의 교환처럼 바이트가 같아도 ID가 달라질 수 있다. `regenerate`는 무변경 판정이나 revision을 돌려주지 않는다.
- 이 경로는 CSV 편집 작업이 아니다. 전체 생성 바이트를 다시 해석할 뿐이고, 기존 `Editor::MoveRow` 등의 미확정 경계 거절·지역성·undo 계약을 완화하지 않는다. 스냅샷 복사본을 Editor에 넣으면 별도의 편집 수명이며 그 결과를 생성 수명으로 합치는 API는 없다.
- 대응표는 원천의 물리 줄 출처만 뜻한다. 실행 행·계획·live 위치·실측의 동일성이나 hilbench 수용을 증명하지 않는다. 기존 HC-146 등은 그대로 **연동 미검증**이다. 새 hilbench 가정은 없다.

### 10.4 비용과 소비자용 시험

매 호출은 전체 바이트를 한 번 해석하고 물리 줄의 키와 후보 행을 순회한다. 기존 파싱·슬롯 색인 비용에 더해 해시 조회 평균·삽입 분할상환 기준으로 줄 수에 비례하는 대응 작업을 한다. 과거 키 표 전체를 복사하지 않고 이번에 처음 발급한 짝만 준비해 성공 시 추가한다. 보조 메모리는 현재·새 입력 크기와 줄 수, 그리고 **이 생성 수명에서 한 번이라도 데이터 후보로 ID를 받은 서로 다른 키 수**에 비례한다. 사라진 키의 짝도 수명이 끝날 때까지 남고 자동 절단하지 않는다. 과거 스냅샷은 호출자가 Arc를 보관한 만큼만 남는다. 큰 문서의 백그라운드 실행과 발급 수명 관리는 모델 책임이다.

공용 fixture는 `hbs_doc::fixtures::generated::{BASE, BASE_SOURCES, TARGET, TARGET_SOURCES}` (`src/fixtures.rs`)다. 명백한 가짜 명령·원천 키만 쓰며, 명시적 바이트 표기로 BOM·CRLF/LF/CR·끝 줄바꿈 없음·동일 raw 두 줄을 포함한다. 모델은 파일 IO나 hbs_script 의존 없이 그대로 호출해 접점을 확인할 수 있다.

`tests/generated_contract.rs`는 fixture의 정확한 바이트, 변경/유지/이동/신규/삭제, 동일·서로 다른 raw 이동, 열린 인용, 대응 없는 후보, 비데이터 줄, 같은 키의 재등장·분류 복귀 시 최초 ID 복원과 다른 키에 ID를 주지 않음, 잘못된 대응과 UTF-8의 원자적 거절, 실제 행·LineKind·슬롯 조회를 검증한다. 기존 Editor의 미확정 raw 이동 거절도 고정한다. `generated.rs` 내부 시험은 발급 한도에서 부분 상태가 공개되지 않음과 마지막 ID 뒤의 유지·복원/신규 거절을 확인한다.

`tests/generated_properties.rs`는 고정 seed `0x83_01`, 네 그룹 각 256회다. 작은 임의 UTF-8·CSV 조각과 부분 대응에서 바이트 무손실·ID 유일성·독립 재파싱과의 읽기 일치, 최대 8단계의 임의 대응에서 최초 키↔ID 짝 유지·다른 키/대응 없는 후보의 ID 미재사용·잘못된 표의 원자적 거절, 임의 바이트에서 정확한 UTF-8 오류를 검사한다. 유효 대응의 별도 그룹은 최대 16개 상태를 만든 뒤 역방향·정방향으로 다시 생성하며 최초 키↔ID 짝을 양방향으로 확인한다. 삭제·재등장·비후보 전환·None·이동을 포함한다. 사례마다 세션을 버리며 IO·프로세스·네트워크·sleep이나 큰 입력을 사용하지 않는다. 기존 해석·편집 시험의 기대값은 변경하지 않는다.

## 11. 형식 독립 CSV 읽기 (T092 추가 제안)

리뷰·병합 전에는 확정 접점이 아니다. `CsvText::parse(&[u8]) -> Result<CsvText, ParseError>`와
`CsvText::from_text(&str)`는 헤더·번호·Params·슬롯·dash 의미 없이 물리 줄과 셀만
읽는다. `as_bytes()`는 원문 전체, `bom()`은 맨 앞 BOM 범위, `lines()`는 파일 순서의
`&[CsvLine]`이다. 범위는 원본의 UTF-8 바이트 반개구간이며 번호는 1부터다.

`CsvLine`은 `number`, 줄바꿈 포함 `span`, 내용만의 `content`, `ending`, `kind`를
준다. `cells()`는 `CsvCell { span, decoded: Result<&str, Uncertainty> }` 순회이며,
`issues()`는 `CsvIssue { span, reason }` 순회다. 공개 셀에는 입력 컬럼 역할이나
Input·Reading·Params가 없다. `-`, 빈 문자열, 둘레 공백은 인용을 푼 글자 그대로다.

`CsvLineKind`는 Cells / Blank / CommentLike / Unresolved(reason)이다. CommentLike는
모양만 나타내며 해당 형식의 주석 수용 여부를 주장하지 않는다. 첫 셀이 무엇이든
헤더를 찾지 않는다. Unresolved 사유는 WhitespaceOnlyLine·QuotedLineBreak다.
셀/문제의 CSV 사유는 CsvQuotePlacement·UnclosedCsvQuote·QuotedLineBreak,
문제의 줄바꿈 사유는 LoneCarriageReturn·MixedLineEndings다. 입력 전용 사유를
새로 내지 않는다. BOM, 줄바꿈, 공백 줄, 열린 인용의 복구 정책은 3절과 같다.

CSV 토큰화·물리 줄 스캐너는 `Document`와 이 표면이 하나를 공유한다. Document의
헤더 정책·기존 진단 순서·구조 색인·편집·공개 서명은 그대로다. CsvText는 스캐너
결과만 보관하므로 입력 크기에 선형이며 번호 색인·Params 파싱을 만들지 않는다.
UTF-8 검사 실패는 기존 ParseError다. 이 API를 다른 형식에 쓰는 호출자는 그 형식의
인코딩 근거를 별도로 제시해야 한다. TC의 HC-186이 다른 형식까지 보증하지 않는다.

`tests/csv_text.rs`는 작은 수기 바이트의 인용·줄바꿈·열린 인용과 고정 seed 256회
속성 시험으로 전체 원문 분할·Document와의 물리 줄/셀 일치를 확인한다. 기존
Document 시험의 기대값은 바꾸지 않았다. 소비 fixture는
`crates/hbs_hilbench/fixtures/result-*.csv` 및 그 README에 있다.

## 12. 재사용하는 외부 참조 조회 색인 (T098 r2 추가 제안)

`Document::lookup_index() -> RowLookupIndex<'_>`는 같은 불변 문서에 대한 여러 참조를
조회할 때 한 번 만든다. 기존 `Document::lookup`의 공개 표면과 의미는 그대로다.
색인을 만들고 참조를 조회하는 일은 모델의 백그라운드 작업에서 한다.

`RowLookupIndex::lookup(ExternalReference) -> IndexedLookup`의 참조 읽기는 기존 조회와
같은 내부 함수다. 상위 모듈은 번호를 읽거나 공백을 다듬지 않고, 인용을 푼 문자열을
그대로 준다. ASCII 이름 비교, alias 미해석, 번호·명령의 모든 미확정 사유도 같다.

| 반환형 | 보장 |
|---|---|
| `IndexedRowLookup::Exact { slot, row }` | 기존 Exact와 같은 행 |
| `Ambiguous { slot, candidates: Arc<[RowId]> }` | 후보 전부, 파일 순서, 첫 후보 선택 없음 |
| `SlotOnly { slot, rows: Arc<[RowId]> }` | 기존 슬롯 행 전부, 파일 순서 |
| `NotFound` | 기존 조회와 같은 슬롯 부재 |
| `IndexedLookupError::UnresolvedReference { problems }` | 기존 참조 읽기 오류와 같은 컬럼·사유·순서 |
| `Incomplete { observed, unresolved: IndexedUnresolved }` | observed는 부분 관찰이다. 완전한 Exact/NotFound 등으로 올리면 안 된다 |

`IndexedUnresolved::iter()`는 모든 미확정 행을 파일 순서로 대여한다. `len()`과
`is_empty()`는 후보를 열거하지 않는다. 결과의 행 ID는 색인을 만든 Document에만
쓴다. 편집·재파싱한 다른 문서에 색인을 재사용하지 않는다. 색인은 문서를 빌리고,
반환된 DTO는 공유 목록을 소유하므로 DTO와 함께 해당 문서도 보관해야 한다.

`IndexedRowLookup::materialize()`와 `IndexedLookupError::materialize()`는 기존
`RowLookup`·`LookupError`로 명시적으로 복사한다. 결과의 의미·후보 순서는 기존
조회와 같다. 여러 참조의 연결을 준비할 때는 이 복사를 하지 않고 공유 DTO를 보관한다.

### 12.1 비용과 구현 경계

색인은 원본을 한 번 순회하여 완전한 슬롯·명령별 후보를 만든다. 번호가 미확정인
행은 읽힌 번호에 따라 TC만 알려짐 / Sequence만 알려짐 / 둘 다 모름으로 나눈다.
각 목록은 명령 참조 유무에 따른 두 가지 사유 목록을 갖는다. 완전한 슬롯에서
명령만 읽지 못한 행은 별도 목록이다. 참조당 관련된 네 목록만 공유하며, iter는
네 목록을 물리 줄 번호로 병합한다. 다른 TC/Sequence로 확실히 제외되는 행을
검사하거나 후보 정렬을 다시 하지 않는다.

표준 HashMap의 기대·상각 비용 기준으로, 색인 준비는 원본 바이트 크기에 선형이고
M개 참조의 조회는 참조 바이트 총량에 선형이다. N행 전체를 M번 순회하지 않는다.
원본 후보·미확정 목록은 공유되어 결과 보관량도 원본과 참조 수에 선형이다.
모든 결과의 후보를 실제 열거하거나 materialize하면 별도로 그 출력량에 비례한
시간·메모리가 든다. 예를 들어 M개 결과가 각각 N개 후보를 표시하면 출력량 자체가
N*M이다. 이 비용을 입력만의 선형이라고 주장하지 않는다. 해시 충돌의 최악 비용을
엄격한 선형으로 보장하는 자료구조는 아니다.

`crates/hbs_doc/tests/indexed_lookup.rs`의 고정 seed 속성 시험 두 개(각 256사례)는
정상·손상 구조와 임의 UTF-8 입력에서 materialize한 결과를 기존 조회와 대조한다.
부분 번호·명령 미확정의 병합 순서와 반복 모호 조회의 Arc 공유도 별도 시험한다.
기존 시험 파일은 변경하지 않았다. HC-146·147·149·188·191은 계속 연동 미검증이다.
