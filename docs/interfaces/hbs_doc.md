# 문서 접점 제안 — hbs_doc

- 상태: 읽기 쪽은 T005 병합으로 확정. 편집 쪽은 T006 r2 제안이며 리뷰·병합 전에는 확정 접점이 아니다.
- 범위: UTF-8 원문의 무손실 읽기와 원문·폼 편집, 묶음 이력, revision. 일반 의존성 0개, IO·명령 지식·실행 의미 없음.
- 근거: 문서 02 §1 L9~L30, §2 L35~L46, §5 L82~L88; `interfaces.md` 4.1; HC-146~HC-150, HC-186~HC-187. r2 수정 전달에 인용된 main b1390ac의 가정 변경을 반영한다.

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
| 외부 참조를 정확/모호/슬롯까지/없음으로 대응 | **다음 작업.** `Document::row(RowId)`는 이미 가진 내부 ID의 조회일 뿐 외부 참조 찾기가 아니다. |
| 행 단위 비교 적용 시 대상 바이트 재현 | **다음 작업.** diff API 없음. |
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

## 6. 편집 접점 (T006 제안)

### 6.1 소유권과 호출

`Document`는 계속 불변 원문과 읽기용 구조다. 기존 읽기 메서드의 서명은 바꾸지 않았다. `Editor::new(Document)`가 문서 하나의 이력과 ID 발급을 소유한다. `document() -> &Document`는 현재 상태, `snapshot() -> Arc<Document>`는 저렴한 불변 스냅샷이다. 원문은 각 스냅샷의 String 하나이며 폼 뒤에 별도 가변 셀 모델을 두지 않는다. 파생 구조에서 CSV를 재조립하지 않는다.

| 표면 | 계약 |
|---|---|
| `apply(&[Edit]) -> Result<EditOutcome, EditError>` | 순서대로 적용한 묶음을 한 이력 단계로 공개. 중간 결과는 내부에만 있고 하나라도 거절되면 원문·ID·revision·undo·redo 모두 그대로다. |
| `revision() -> Revision` | 이 Editor에서 성공한 상태 전환의 단조 식별자. 전역 ID나 내용 해시가 아니다. |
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

- `RowPosition::Before(RowId)` 또는 `End`로 삽입 위치를 지정한다. End는 마지막 주석/빈 행 뒤 EOF다. 지정한 물리 위치가 확정된 행 경계인지는 별도로 검사한다(6.5절).
- 행 추가/복제/이동의 `separator`는 호출자가 반드시 LF 또는 CRLF를 지정한다. 파일에서 다수결로 추측하지 않는다. None/단독 CR 지정은 `InvalidSeparator`다.
- InsertRow는 지정한 separator로 끝나는 새 행을 삽입한다. 복제·이동은 원본의 기존 줄바꿈(LF/CRLF/CR)을 그대로 가져간다.
- 끝 줄바꿈 없는 원본 행을 중간으로 복제·이동하면 뒤에 separator를 추가한다. EOF로 옮기거나 복제하면 그 행의 끝 줄바꿈 없음은 유지한다.
- 기존 EOF 행에 줄바꿈이 없는데 EOF에 새 행을 넣으면, 삽입 문자열의 맨 앞에 separator를 넣어 경계를 만든다. 기존 마지막 행의 내용 바이트는 바꾸지 않는다. undo는 추가한 경계까지 정확히 제거한다.
- BOM은 이동·삭제하는 행의 범위에 들지 않는다. 원문 Replace로 명시한 경우에만 바뀐다.

### 6.3 이력·revision·무변경

이력은 변경 전후의 불변 Document를 Arc로 공유한다. 한도나 자동 가지치기를 두지 않는다. 따라서 유지된 Editor의 전체 편집을 되돌리면 최초 원문과 ID 대응으로 돌아간다. 메모리 비용은 유지한 문서 상태의 합에 비례한다. 각 실제 편집은 전체 원문을 새로 파싱하며 비용은 문서 크기에 비례한다. undo/redo는 기존 스냅샷을 교체하므로 재파싱하지 않는다. 모델 계층은 PF-3에 맞춰 큰 문서의 편집 준비를 배치해야 한다. 화면 한 프레임 성능을 보장하는 접점이 아니다.

변경되는 묶음·undo·redo마다 revision이 증가한다. undo가 예전 revision을 재사용하지 않는다. u64 revision/usize ID 발급 한도에 도달하면 명시적 오류이며 상태를 바꾸지 않는다. 새 편집이 성공해 상태를 바꿀 때만 redo를 버린다.

같은 디코딩 값의 폼 편집은 기존 인용까지 그대로 둔다. 같은 원문으로 치환, 빈 범위를 빈 문자열로 치환, 빈 묶음, 결과 바이트와 행 ID 대응이 모두 원래와 같은 묶음은 `changed=false`다. 이력·revision·redo·ID 발급 상태는 바뀌지 않는다. 비어 있는 undo/redo도 같다. 반면 동일한 바이트의 두 행을 이동해 ID의 위치가 바뀌면 `changed=true`이고 revision과 이력이 생긴다. `same_content`는 그때도 true다.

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
- Delete/Move/Duplicate의 원본 행과 Insert/Move/Duplicate의 목적지는 경계가 확정되어야 한다. 물리 행이 `LineKind::Unresolved`이거나 CSV 셀 경계를 읽을 수 없으면 `UnresolvedRowBoundary { row, reason }`으로 거절한다. Before는 지정한 행, End는 EOF에 맞닿은 데이터 후보 행을 검사한다. 열린 인용의 시작 행과 이후 모든 줄(데이터/주석/빈 행처럼 보여도 포함), 끝 줄바꿈 없는 미종결 인용도 이 검사 대상이다. 오류의 row는 원본 또는 목적지 검사에서 미확정인 행 ID다. 자기 위치로의 Move도 이 검사 뒤에 무변경을 판단한다.
- 열린 인용 앞의 확정된 행들 사이에서는 행 조작을 계속 할 수 있다. 미확정 구역의 원문 Replace도 계속 가능하다. 거절된 묶음은 앞서 성공한 명령까지 취소하며 원문·ID 발급·revision·undo·redo를 바꾸지 않는다.
- Move/Duplicate 결과 대상이 주석/헤더가 되거나 확정된 행 경계를 잃어 행으로 연결할 수 없으면 `RowUnavailableAtDestination`으로 거절한다. 물리 오프셋이 맞는 미확정 후보를 성공한 이동/복제 결과로 취급하지 않는다. 원문 편집으로 한 임의 재배치는 Move의 ID 유지 보장이 아니다.
- 새로운 번호·명령의 유효성, 편집의 실행 영향, hilbench 검사 성공을 보장하지 않는다. 모든 CSV/Params 표기 근거는 HC-146/150의 **연동 미검증 가정**이다.

행 단위 비교와 외부 참조 찾기는 다음 작업이다. Editor는 저장 경로/IO, 선택, 여러 문서 조율, stale 결과 적용 정책을 소유하지 않는다.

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

`tests/edit_properties.rs`는 고정 seed로 각 512회, 임의 원문 치환의 지역성/ID, 폼 셀 지역성, Params의 다른 쌍 보존, 임의 원문·폼 편집 열의 모든 undo/redo 상태 복원을 검사한다. 행 조작 생성 시험은 최대 8행의 문서에서 BOM·주석·빈 행·혼합 줄바꿈·끝 개행 유무·인용·Unicode·원본과 목적지를 바꾸며 매 사례에 추가/삭제/복제/이동을 모두 적용한다. 독립적인 원문 조각 목록으로 기대 바이트와 ID 순서를 계산한다. Params 생성 시험은 최대 6쌍의 빈 값/빈 셀/dash·인용/비인용·중첩 구분자를 조합하여 추가/제거/키 변경/값 변경을 적용하고 다른 쌍의 바이트를 보존하는지 확인한다(쌍이 없을 때는 추가만 가능). 매 편집 뒤 독립 파싱과 구조·셀·Params·진단을 비교하며 새 행/Params 생성 시험도 undo/redo의 바이트와 ID 복원을 확인한다. 각 사례의 Editor와 이력은 다음 사례로 넘기지 않는다.

편집 측정: `cargo run --release --locked -p hbs_doc --example measure_edit`. 1만 행 중 가운데 데이터 행의 Description 한 셀을 바꾸고 undo한다. 워밍업 한 번 뒤 31회, 전체 원문 치환·파싱·구조와 ID 색인 갱신·이력 갱신을 포함한 apply 시간과 undo 시간을 나노초 단위로 출력한다. 파일 IO·계획·그리기는 포함하지 않는다. 최소/중앙/최대값과 실행 결과는 T006 보고서에 기록한다.
