# 저작 형식 접점 제안 — hbs_script

- 상태: T072의 해석·생성 접점에 T081 r2가 가져오기·편집 모델을 더하는 제안이다. 추가 표면은 리뷰·병합 전에는 확정 접점이 아니다.
- 범위: `.hbtc` 무손실 해석·직렬화, CSV 생성, 물리 줄 대응표, 파일 이름 규칙, CSV 가져오기, 편집·undo·revision·줄 ID(F2). IO·저장·계획·검사(F3)는 구현하지 않는다.
- 근거: ADR 0014 결정 1~6, FMT-1~7, T072 매니저 결정 1~12. hilbench가 읽는 것은 CSV다(문서 02 L3, 문서 04 §3 L39·§4 L51).
- 일반 의존은 `hbs_doc` 하나다. 외부 일반 의존, 명령 지식, 파일·프로세스·네트워크·환경 변수 접근은 없다.

## 1. 원천과 공개 표면

`Document::parse(&[u8]) -> Result<Document, ParseError>`는 UTF-8만 받는다. 비 UTF-8은 `InvalidUtf8 { valid_up_to, error_len }`이며 유효 접두부의 바이트 길이와 잘못된 부분 길이(잘린 입력이면 없음)를 준다. 문서는 만들지 않는다. 이미 UTF-8이면 `Document::from_text(&str)`를 쓴다.

어떤 UTF-8 입력이든 `serialize(parse(bytes)) == bytes`다. 원문 String 하나를 소유하고 직렬화는 그 바이트를 복사한다. BOM·CRLF·LF·단독 CR·혼합·탭·깨진 줄·끝 줄바꿈 없음도 보존한다. 구조는 파생 읽기 자료이며 이를 CSV에서 역으로 재구성하지 않는다. 외부로 빌려 주는 구조는 불변이다. 복제한 DTO를 바꾸어도 문서와 생성 결과는 바뀌지 않는다.

| 표면 | 계약 |
|---|---|
| `source / as_bytes / serialize` | 원문 문자열·바이트 대여·바이트 복사 |
| `has_bom / lines / diagnostics` | 맨 앞 BOM 여부, 물리 줄 목록, 종류가 있는 오류 목록 |
| `Line { number, content, full, ending, kind }` | 1부터인 줄 번호, 원문 전체의 UTF-8 바이트 반개구간, 줄바꿈 종류, 구조. `content`는 줄바꿈을 제외하고 `full`은 포함한다. 첫 BOM은 두 범위에서 제외하며 이후 오프셋에는 포함한다 |
| `LineKind` | `Tc / Slot / Row / Comment / Blank / Raw / Invalid`. 슬롯은 소속 tc 줄, 행은 소속 tc·slot 줄을 가진다 |
| `Diagnostic` | `kind`, 1부터인 `line / column`, 절대 `byte_offset`, 줄 전체 `original`(BOM·줄바꿈 제외). 열은 Unicode scalar 수이며 바이트·UTF-16·화면 열이 아니다 |
| `generate() -> Result<GeneratedCsv, GenerateError>` | 진단이 하나라도 있으면 진단 전체만 반환한다. 부분 CSV는 없다 |
| `quote_value(&str) -> String` | DSL 전체 값 인용을 만드는 순수 함수. CR/LF를 넣으면 일반 셀에는 오류이며 raw에서만 사용한다 |
| `generated_csv_path(&Path) -> Result<PathBuf, PathError>` | `.hbtc`를 같은 폴더·stem의 `.csv`로 바꾸는 어휘 연산. 파일을 열거나 경로를 정규화·탐색하지 않는다 |
| `import_csv(&[u8]) -> Result<ImportedCsv, ImportError>` | CSV 바이트에서 형식 원천과 대응표를 만든다. 6절 |
| `line_id(number) / line_number(id) / line(id)` | 현재 스냅샷의 1부터인 줄 번호 ↔ `LineId`, ID로 `&Line` 조회. 범위 밖·없는 ID는 None. 9절 |
| `same_content(&Document)` | 원문 바이트 동등성. ID·revision과 별개. 9절 |

줄 번호는 이 문서 스냅샷의 위치이며 안정 행 ID가 아니다. 마지막 줄바꿈 뒤에는 가상 빈 줄이 없다. 빈 원천과 BOM만 있는 원천은 물리 줄 0개다. `generated_csv_path`는 Windows용 Studio 정책으로 확장자의 ASCII 대소문자를 무시한다. 다른 확장자·확장자 없음은 `NotAuthoringPath`다. 상수 `SOURCE_EXTENSION="hbtc"`, `GENERATED_EXTENSION="csv"`를 제공한다. 예: `routing.hbtc` → `routing.csv`(ADR 0014 결정 2).

## 2. 문법과 어휘

```text
# 문서 03 §1 L20, §3 L45
tc 1
  slot 1  window 300
    SendCanMsgOnce  network=A;id=0x123;data=01 02  | 송신 1
    SendCanMsgOnce  network=A;id=0x123;data=03 04  | 송신 2
    ExpectCanRx     network=B;id=0x123;data=01 02  | 수신
  slot 2  window 100
    Wait            waitTime=50                    | 직접 대기
```

### 2.1 계층과 경계

```text
tc <token>
  slot <token> [ window <token> ]
    <command-token> [ @<token> ] [ <params-field> ] [ | <description-field> ]
raw <quoted-physical-csv-line>
```

- 들여쓰기는 ASCII 공백 정확히 0/2/4칸이다. tc는 0칸, slot은 2칸, 명령 행은 4칸이다. 키워드 `tc`, `slot`, `window`, `raw`는 소문자 그대로다. 키워드와 값 사이에는 한 칸 이상의 ASCII 공백이 필요하다. 행의 명령 이름에는 예약어가 없다. 4칸 위치의 `tc`, `slot`, `raw`, `Wait`도 모두 평범한 명령 글자다.
- 비어 있거나 ASCII 공백·탭만 있는 줄은 빈 줄이다. ASCII 공백 뒤 첫 글자가 `#`인 줄은 주석이며 공백 수는 자유다. 비어 있지 않은 줄의 들여쓰기에 탭을 쓰면 오류다. 값 내부의 탭은 보존한다. 다른 Unicode 공백을 들여쓰기나 구분자로 해석하지 않는다.
- 주석·빈 줄·최상위 raw는 현재 tc·slot을 바꾸지 않는다. 새 tc는 slot을 끝내며 새 slot은 같은 tc 안의 앞 slot을 끝낸다. 반복 번호·떨어진 동일 블록·내림차순 번호는 모두 허용하며 생성 행은 파일 순서다. 번호를 정수로 바꾸거나 재그룹화하지 않는다.
- 값은 모두 문자열이다. `01`, `-`, `0`, `false`, 빈 문자열, 앞뒤 공백은 서로 다르다. tc·slot의 빈 번호는 `""`로 적을 수 있으며 번호 유효성을 여기서 판정하지 않는다.
- 인라인 주석은 없다. Params/Description 안의 `#`는 값이다. 명령이 `#`로 시작하면 줄 전체가 주석이 되지 않도록 명령 전체를 인용한다.

### 2.2 값 인용

값의 첫 글자가 `"`이면 **그 값 전체의 인용**이다. 닫힌 인용 다음에는 문법상 구분자 또는 줄 끝만 올 수 있다. 큰따옴표는 CSV 인용과 별개다.

| 인용 안 표기 | 해석 값 |
|---|---|
| `\"` | 큰따옴표 |
| `\\` | 역슬래시 |
| `\t` | 탭 |
| `\r`, `\n` | CR, LF. raw 이외 셀에서는 오류 |
| 그 밖의 글자 | 그대로. `\u` 같은 다른 이스케이프는 오류 |

Unicode scalar는 한글·BMP 밖 문자·NUL 등을 포함해 직접 적을 수 있다. 정상 인용의 앞뒤 공백은 값이다. 큰따옴표 자체는 `\"`로 적는다. 같은 따옴표 두 번은 DSL 이스케이프가 아니다.

- **token**(번호·명령·창): 인용하지 않으면 다음 ASCII 공백 또는 `|`까지다. 내부의 역슬래시와 큰따옴표는 그대로이며, 첫 글자 `"`만 인용을 시작한다. 공백·`|`가 필요한 token은 전체 인용한다.
- **Params**: 명령과 선택적인 `@` 값 뒤에서 첫 `|`까지다. 양 끝의 ASCII 공백은 배치 구분자다. 안쪽의 공백·역슬래시·큰따옴표는 그대로다. `command="echo a; echo b"`는 그대로 그 글자를 CSV 셀로 낸다(문서 02 §2 L35~L46). Params를 쪼개거나 유효성을 검사하지 않는다.
- Params가 `@`로 시작하면 전체 인용한다. 그렇지 않으면 행 창으로 읽힌다. `@`와 그 값 사이는 붙여 쓴다. `@""`는 명시적인 빈 창이며 slot의 값을 덮는다.
- **Description**: 첫 `|` 다음 줄 끝까지다. 양 끝 ASCII 공백은 배치 구분자다. 내부의 추가 `|`, `@`, 쉼표는 그대로다. Params 안의 `|`나 어느 값의 앞뒤 공백을 보존하려면 전체 인용한다.
- Params/Description 생략은 빈 셀이고 `""`도 같은 셀 값이다. 원천 직렬화는 두 표기를 그대로 구별해 보존한다. 명령의 빈 값은 `EmptyCommand` 오류다.

```text
tc "01"
  slot "-" window "009"
    Fake @"" command="echo a; echo b" | " 한글|,\"설명\" "
    "#Fake" "@value|with-pipe" | 설명 안의 | 는 글자
```

인용하지 않은 양 끝 공백은 처음부터 문법의 배치 구분자이지 셀 값이 아니다. 값을 trim하여 보정하는 기능은 없다. `quote_value`로 적은 값은 둘레 공백을 포함해 그대로 읽힌다.

### 2.3 완전성의 경계와 raw

일반 행의 여섯 셀은 CR/LF가 없는 모든 Unicode 문자열을 표현한다. 다만 Command는 빈 문자열일 수 없다. 빈 Command, 셀 내부 CR/LF, 깨진 CSV 행은 raw로 나른다. 여러 줄 셀은 `hbs_doc`이 확정 해석하지 않으므로 일반 행에서 생성하지 않는다(HC-146, 문서 접점 3절). raw의 셀 값·명령·시간 의미는 주장하지 않고 **바이트 보존만 보장**한다.

```text
raw "broken,too,few\r\n"
raw "1,1,Fake,\"first\n"
raw "second\",,\n"
raw "broken,last"
```

raw는 0칸 위치에서 큰따옴표로 감싼 **CSV 물리 줄 하나**다. 해제한 payload는 비어 있지 않아야 하며 줄바꿈은 끝의 LF·CRLF·단독 CR 한 개만 허용한다. 끝 줄바꿈 없음도 허용한다. 여러 물리 줄 레코드는 위처럼 여러 raw에 나눠 담는다. 빈 CSV 줄은 `raw "\n"`으로도 보존할 수 있다. raw를 담은 DSL 줄의 끝 줄바꿈과 payload의 줄바꿈은 서로 독립이다. 다른 인코딩의 바이트는 UTF-8 원천에 넣을 수 없다.

payload의 끝 줄바꿈이 없으면 뒤에 CSV를 내는 줄(명령·주석·빈 줄·raw)이 없어야 한다. 있으면 `RawWithoutTerminator`다. raw가 단독 CR로 끝나고 다음 출력이 LF로 시작하면 두 줄이 CRLF 하나로 합쳐지므로 `RawSplitCrLf`다. 원래 CRLF를 하나의 raw에 담아야 한다. 생성기가 줄바꿈을 덧붙이거나 삭제하지 않는다. 뒤의 tc·slot만은 출력을 내지 않으므로 허용한다.

### 2.4 오류와 회복

종류는 `DiagnosticKind`다. 들여쓰기, tc 없는 slot, slot 없는 행, 모르는 머리말, 없는 번호·창 값, 빈 명령, 인용·이스케이프, 뒤따른 글자, 셀 줄바꿈, raw 형식·경계를 구별한다. 줄마다 최초로 확인한 문법 오류 하나를 기록하고 `Invalid`로 남긴 뒤 **다음 물리 줄**에서 해석을 계속한다. raw의 출력 경계 진단은 별도로 더한다. 생성은 이 모든 진단을 반환한다. 오류가 있는 줄의 나머지 문법을 정상 구조로 추측하지 않는다.

잘못된 tc/최상위 머리말은 tc와 slot 맥락을 끝내고, 잘못된 slot 머리말은 slot 맥락을 끝낸다. 잘못된 들여쓰기는 둘 다 끝낸다. 실패한 머리말 아래 행이 직전 블록에 잘못 붙지 않게 한다. 깨진 행 자체는 부모를 바꾸지 않는다. 명령·Params·번호의 hilbench 유효성은 이 문법 오류와 별개이며 생성 성공이 hilbench 검사 성공은 아니다.

## 3. CSV 생성

T072 결정 6과 ADR 0014 결정 3을 그대로 적용한다.

1. 첫 줄은 `TC#,Sequence,Command,Params,WindowTime,Description`과 LF다(문서 02 §1 L9). 이름은 공개 `COLUMNS`의 `hbs_doc::Column::name()`으로 가져온다.
2. 생성하는 줄은 UTF-8, BOM 없음, LF다. 원천의 BOM·줄바꿈 종류를 생성 꼴로 옮기지 않는다. raw만 payload를 그대로 낸다.
3. tc·slot 머리말은 줄을 내지 않는다. 행·주석·빈 줄·raw는 파일 순서로 각각 물리 줄 하나를 낸다. 주석은 들여쓰기를 제외한 `#`부터의 텍스트와 LF, 빈 줄은 LF다. 따라서 원천 첫 주석도 **CSV 헤더 다음**에 온다. 헤더 앞에는 아무 표시도 넣지 않는다.
4. 행의 WindowTime은 명시한 `@` 값 → 없으면 해당 slot의 `window` 값 → 둘 다 없으면 빈 문자열이다. 명시적인 빈 값도 우선한다. 빈 값을 `0`으로 바꾸지 않는다. 빈 셀의 실행기 해석은 문서 02 §1 L20의 몫이다.
5. 나머지 다섯 셀은 해제한 글자 그대로다. 명령 이름·alias·Params 키를 검사하지 않는다. `Wait`도 같은 규칙으로 slot 창을 물려받는다. Wait 경고는 F3에서 명령 지식으로 판단한다(ADR 0014 결정 6).
6. 쉼표나 큰따옴표가 있는 셀은 CSV 큰따옴표로 감싸고 내부 큰따옴표를 두 번 적는다. 첫 셀(TC#)은 앞 공백을 제외하고 `#`로 시작해도 인용한다. 이 공백 판별은 `hbs_doc` 주석 판별과 같은 `str::trim_start`이며 값을 바꾸지 않는다. 이로써 값이 주석으로 사라지지 않는다. 나머지는 인용하지 않는다. 빈 셀은 구분자 사이가 비어 있다.
7. 원문 줄의 CSV 오류는 수정하지 않는다. raw 뒤의 열린 CSV 인용 때문에 이후 행의 `hbs_doc` 해석도 미확정일 수 있다. 대응표는 물리 줄의 출처만 알려 준다.

`hbs_doc`이 구조 행을 읽어 여섯 셀의 `decoded()`가 원래 값과 같은지는 계약·속성 시험으로 확인한다. TC/Sequence 의미가 미확정이거나 Params 오류가 있어도 셀 글자는 그대로다. 생성은 결정적이고, 형식 오류가 하나라도 있으면 CSV 바이트를 반환하지 않는다.

**연동 미검증:** `INTEGRATION_ASSUMPTIONS=["HC-146"]`, `INTEGRATION_STATUS="연동 미검증"`이며 생성 결과에도 가정 목록이 붙는다. 이 인용·LF 생성 꼴을 hilbench가 같은 셀로 읽는지는 실제 연동으로 확인하지 않았다. 문서 02 §2 L36은 중첩 CSV 인용 예시를 주지만 CSV 어휘 전부를 정하지 않는다. 기존 HC-146의 생성 측 적용 범위로 관리할 것을 제안한다. 주석은 항상 canonical 헤더 뒤여서 헤더 앞 주석 가정은 추가하지 않는다. raw의 단독 CR·혼합·여러 줄 인용도 HC-146의 미확정 범위다.

## 4. 대응표와 창의 출처

`GeneratedCsv { bytes, map, rows, integration_assumptions }`는 생성 당시의 결과다. 숫자는 모두 1부터인 **물리 줄**이다.

- `SourceMap.csv_to_source[i]`: CSV i+1줄의 `CsvLine { number, source_line, kind, bytes }`. kind는 `Header / Row / Comment / Blank / Raw`. 헤더만 source_line이 없고 원천 줄을 만들어 붙이지 않는다. bytes는 생성 CSV 전체의 바이트 반개구간이며 줄바꿈을 포함한다.
- `SourceMap.source_to_csv[i]`: 원천 i+1줄의 CSV 줄 번호 또는 없음. tc·slot은 없음이다. 원천 BOM은 줄을 만들지 않는다.
- `GeneratedRow`: 구조 행마다 CSV 줄·원천 줄·부모 tc 줄·부모 slot 줄·`WindowOrigin`을 준다. `Row { line } / Slot { line } / Empty`이며 슬롯 창이 명시적인 빈 값일 때도 Slot이다. raw에는 임의의 WindowTime 출처를 붙이지 않는다.

예시에서 원천 1줄 주석은 CSV 2줄, 원천 4~6줄은 CSV 3~5줄, 원천 8줄은 CSV 6줄이다. 앞 세 행의 창 출처는 원천 3줄 slot이며 마지막은 7줄 slot이다. 첫 행에 `@100`을 쓰면 그 행의 출처는 `Row`로 바뀐다. 슬롯 창 편집의 영향은 `rows`에서 해당 `WindowOrigin::Slot`을 찾으면 된다.

외부 오류가 물리 줄을 주는지와 0/1 시작 여부는 이 표가 확정하지 않는다(HC-166). 모델 계층이 외부 계약의 위치를 정리한 뒤 생성 당시 표에 연결해야 한다. 결과의 tc/seq/name 모호함을 줄 순서로 해결하거나 현재 다른 원천의 줄에 대응시키지 않는다.

## 5. 생성 CSV의 외부 변경 감지 규칙 ([F3 모델 구현: hbs_project §15](hbs_project.md#15-저작-형식-문서-t082-제안))

CSV 안에 해시나 표시 주석을 넣지 않는다. 저장되어 있는 `.hbtc`의 바이트를 읽어 이 생성기로 만든 예상 CSV와 디스크 `.csv`의 **전체 바이트**를 비교한다. 같으면 그 저장 원천의 산출물과 일치한다. 다르면 조용히 덮지 않고 예상·실제 차이를 보인다. 인용이나 줄바꿈만 바꿔도 외부 변경이다. 해시 충돌이나 주석 위치 가정 없이 순수 생성기를 재사용할 수 있어 이 방법을 고른다(ADR 0014 결정 5).

비교 기준은 편집 중 원천이 아니라 **직전 저장 원천**이다. 다음 저장은 먼저 기존 디스크 CSV를 그 기준과 비교한 뒤, 현재 편집본에서 생성한 새 바이트를 저장한다. 외부에서 원천 자체를 바꿨거나 기준 파일/CSV가 없거나 읽을 수 없거나 기준 원천에 오류가 있으면 `일치`로 처리하지 않는다. 원인과 실제 상태를 드러내며 덮어쓰지 않는다. 첫 생성, CSV 가져오기, 외부 충돌 해결은 모델의 별도 명시적 저장 절차다. 이 모듈은 그 IO나 확인 화면을 구현하지 않는다.

## 6. CSV 가져오기 (T081 r2 구현 제안)

입력 CSV의 원천 바이트와 `hbs_doc` 읽기 결과로 판단한다. 행을 정렬하거나 번호를 보정하거나 명령 이름으로 분류하지 않는다. 읽을 수 있는 셀 값·데이터 행 순서는 생성 뒤 같아야 한다. raw는 행 바이트를 그대로 남긴다. 처음 생성 CSV로 바꾸는 저장은 바이트 차이를 보이고 확인받는다(FMT-5).

| 대상 | 가져오기 규칙 | 근거 |
|---|---|---|
| canonical 헤더 | 여섯 이름·순서가 정확한 경우만 가져온다. 결과 헤더는 3절의 고정 꼴 | 문서 02 §1 L9, HC-147 |
| `#` 주석·빈 행 | 형식의 주석·빈 줄로 데이터 행 사이의 같은 위치에 둔다. 헤더 앞 주석·빈 줄은 원천의 처음에 두며 생성 CSV에서는 canonical 헤더 바로 뒤로 온다. 그 상대 순서와 데이터와의 전후 관계는 보존한다 | 문서 02 §1 L27, 결정 6·9 |
| 깨진 행·해석할 수 없는 영역 | 물리 줄마다 raw로 같은 위치에 둔다. 줄바꿈 포함 바이트 그대로. 열린 인용 뒤의 미확정 영역도 임의로 회복하지 않는다 | 문서 02 §5 L88, 문서 접점 3절 |
| 읽을 수 없는 TC/Sequence(`x`, `-`, 빈 값 등) | DSL 자체는 문자열을 적을 수 있지만 가져오기는 `hbs_doc`이 번호를 읽지 못한 행을 raw로 둔다. 숫자로 고치지 않는다 | ADR 0014 결정 4, 문서 01 §4 L50 |
| 모르는·미지원 명령 | 셀을 읽을 수 있으면 그대로 구조 행으로 옮긴다. 명령 지식을 요구하지 않는다 | 문서 02 §5 L88 |
| CR/LF가 든 셀·빈 Command | 일반 행의 표현 범위 밖이므로 raw. 여러 물리 줄이면 각 줄을 raw로 담는다 | 2.3절, HC-146 |
| 한 슬롯에서 서로 다른 WindowTime | 행마다 `@` 값. 빈 값도 `@""`로 명시한다. 슬롯 창은 그 슬롯의 모든 구조 행이 정확히 같은 글자일 때만 사용할 수 있다. 불명 raw가 섞이면 공통 창을 추정하지 않는다 | ADR 0014 결정 4, T072 결정 9 |
| 떨어진 같은 슬롯·섞인 순서 | 새 블록을 반복하며 데이터 행을 원래 순서로 둔다. 같은 번호를 전역으로 모으지 않는다 | 문서 03 §1 L8~L9, 문서 02 §3 L60 |
| legacy `Timeout`·컬럼이 다른 헤더 | 가져오지 않고 기존 CSV로 남긴다. 시간 의미·헤더를 보정하지 않는다 | 문서 02 §1 L28, T072 결정 9 |
| BOM·줄바꿈·인용 방식 | 구조 행에는 옮기지 않고 생성 꼴로 바꾼다. raw는 예외로 그대로 보존한다. CSV 파일 맨 앞 BOM은 raw payload로 옮기지 않는다 | 문서 02 §1 L27, HC-146 |

F2의 검증은 생성 CSV를 `hbs_doc`으로 다시 읽어 원본의 확정 셀 여섯 칸과 데이터 행 순서를 비교하고, raw 영역의 바이트·주석/빈 행의 상대 위치도 확인한다. 바이트가 달라도 hilbench가 같은 의미로 실행한다고 확정하지 않는다(HC-146). 알려진 셀 사이에서 새 의미를 만들어내지 않는다는 범위의 보장이다.

### 6.1 호출과 거절

`import_csv(&[u8]) -> Result<ImportedCsv, ImportError>`는 `hbs_doc::Document::parse`로 읽는다. 입력을 수정하지 않으며 실패하면 부분 결과가 없다.

| `ImportError` | 원인 |
|---|---|
| `Csv(hbs_doc::ParseError)` | 비 UTF-8. hbs_doc의 오류와 유효 접두부 길이를 그대로 담는다 |
| `MissingHeader` | `header()`가 None이다. 전혀 다른 첫 컬럼 이름도 hbs_doc이 헤더로 확정하지 않으면 여기에 속한다 |
| `Header(HeaderStatus)` | Canonical이 아닌 LegacyTimeout 또는 Unresolved. 이름·순서·컬럼 수를 고치지 않는다 |
| `Boundary { previous_csv_line, next_csv_line, reason }` | 생성될 이웃 줄의 경계가 합쳐진다. 두 위치는 **원래 CSV의 1부터인 물리 줄 번호**다. 헤더 앞 줄도 센다. reason은 `CarriageReturnLineFeed` 또는 `MissingTerminator` |

경계 거절은 T081 r2 결정 1·2다. 예를 들어 정규 헤더 뒤 `broken\r\r`는 raw `broken\r`와 빈 줄 `\r`이다. raw는 그대로 내고 빈 줄은 LF로 생성하므로 `broken\r\n` 한 물리 줄로 합쳐진다. 이 경우 `Boundary { previous_csv_line: 2, next_csv_line: 3, reason: CarriageReturnLineFeed }`다. Blank를 raw로 바꾸거나 payload를 고치는 예외는 없다.

경계 검사는 헤더를 뺀 실제 출력 순서에서 모든 이웃 쌍을 본다. 앞 출력이 줄바꿈 없이 끝나면 MissingTerminator, 홑 CR로 끝나고 다음 출력이 LF로 시작하면 CarriageReturnLineFeed다. 앞 raw와 뒤 빈 줄 사이에 원래 헤더가 있었던 경우도 포함한다. raw CR 뒤에 내용 글자가 오거나, 열린 CSV 인용 안의 빈 물리 줄이 raw CR로 유지되는 경우는 합쳐지지 않으므로 거절하지 않는다. 이 판단은 Studio의 물리 줄 규칙이며 hilbench의 행 해석을 판정하지 않는다.

### 6.2 결과와 분류

`ImportedCsv { original, source, csv_to_source, raw }`를 돌려준다.

- `original: Vec<u8>`는 입력 전체의 정확한 복사다. `source: String`은 BOM 없이 LF로 끝나는 형식 원천이다. 같은 입력은 같은 결과다. 데이터가 없고 헤더뿐이면 원천은 빈 문자열이다.
- `csv_to_source[i]`는 원래 CSV i+1줄이 간 형식의 1부터인 줄 번호다. 소비한 헤더만 None이다. tc·slot 머리말은 필요한 자리에 새로 만들며 원래 CSV 줄이 있는 것처럼 매핑하지 않는다.
- `raw: Vec<ImportedRaw>`는 파일 순서이며 각 항목은 `csv_line / source_line / reasons`다. raw payload는 hbs_doc `Line.span`의 바이트 그대로다. 줄바꿈을 포함하고 파일 맨 앞 BOM은 제외한다.
- 성공 원천에는 형식 진단이 없고 `generate()`가 성공한다. 다시 생성한 CSV의 **물리 줄 수**, 확정 셀 값과 데이터 행 순서, raw 바이트와 주석·빈 줄의 상대 위치를 보존한다. 헤더는 생성 CSV 첫 줄로 이동한다.

`import.rs::classify`의 구조 행 판정은 다음을 모두 요구한다(T081 결정 3).

1. hbs_doc의 `LineKind::Data`다.
2. `ColumnCount` 진단이 없고, 여섯 컬럼의 `Row::cell`이 모두 있으며 모든 `decoded()`가 글자를 준다. 어휘가 불확실한 물리 셀도 먼저 검사한다.
3. 해제한 셀 값에 CR/LF가 없고 Command가 빈 문자열이 아니다.
4. tc·sequence의 `Reading.input`이 모두 `Input::Value`다. `0 / 01 / +1 /  1 / x / 빈 값 / - / u64 범위 초과` 등을 숫자로 고치지 않는다.

Params·WindowTime·Description의 의미 읽기 진단은 raw의 이유가 아니다. `-`, `false`, 잘못된 Params, 미지원 명령도 확정된 셀 글자 그대로 옮긴다. Command의 `-`도 빈 Command로 바꾸지 않는다. 인용은 2.2절에서 필요한 경우에만 `quote_value`로 하며 공백이나 역슬래시를 trim·정규화하지 않는다.

| `RawReason` | 근거 |
|---|---|
| `UnresolvedLine(Uncertainty)` | hbs_doc 줄 분류. WhitespaceOnlyLine, QuotedLineBreak 등 |
| `ColumnCount { expected, actual }` | 해당 물리 줄의 ColumnCount 진단 |
| `Cell { index, reason }` | `Cell::decoded()`가 준 불확실성. index는 0부터인 물리 셀 위치이며 의미 컬럼을 확정하지 못한 경우에도 쓴다. CsvQuotePlacement·UnclosedCsvQuote 등이 포함된다 |
| `UnavailableColumn(Column)` | 여섯 의미 컬럼 중 읽기 접점이 주지 않는 컬럼 |
| `Identity { column, input }` | tc·sequence의 실제 `Input<u64>`를 그대로 담는다 |
| `CellLineBreak(Column)` | 해제한 셀 값의 CR/LF. 현재 여러 줄 CSV는 앞 단계의 UnresolvedLine로 분류된다 |
| `EmptyCommand` | 확정적으로 해제한 Command가 빈 문자열이다 |

reasons는 분류를 막은 단계의 사유들이며 문서의 모든 진단을 복사한 목록은 아니다. 미확정 줄 → 열 수/어휘 → 컬럼/표현 범위 → 빈 Command/번호 순서로 판정한다. 읽을 수 없는 값을 빈 값으로 바꾸어 EmptyCommand를 붙이지 않는다.

### 6.3 블록과 창

구조 행을 원래 파일 순서로 본다. 직전 구조 행과 TC 글자가 다르면 tc를, TC 또는 Sequence 글자가 다르면 slot을 새로 만든다. 주석·빈 줄·raw는 현재 블록을 끝내지 않는다. 블록 시작 전의 raw는 어느 블록에도 붙이지 않으며, 블록 뒤의 raw는 다음 구조 행이 다른 블록을 시작하기 전까지 그 블록에 속하는 것으로 공통 창 사용을 막는다. 같은 번호를 전역으로 모으지 않는다.

블록의 모든 구조 행의 WindowTime 글자가 정확히 같고 raw가 하나도 없으면 slot에 `window <값>`을 한 번 쓴다. 모두 빈 값일 때도 **`window ""`**를 쓴다. 그 외에는 각 행에 `@<값>`을 쓰고 빈 값은 `@""`다. 공통 창 판정에 명령 지식·숫자 변환·최댓값 계산을 쓰지 않는다. 원천의 표현을 고른 것일 뿐 관측 창을 계산한 것이 아니다.

주석은 hbs_doc이 Comment로 분류한 원문에서 `#` 앞의 공백만 제거한다. 실제 빈 물리 줄만 Blank로 옮기고, 공백만 있는 줄은 raw다. 헤더 앞 주석·빈 줄은 원천의 처음에 남아 생성 CSV에서 헤더 바로 뒤로 간다(문서 02 §1 L27, T081 결정 4).

첫 생성 CSV로의 바이트 차이 표시·저장 확인은 F3/F4다. 이 함수는 original과 source만 제공하며 파일을 바꾸지 않는다. 가져오기가 CSV 전체 바이트, 원래 인용 방식, BOM, 구조 행의 줄바꿈을 보존한다고 가정하면 안 된다. 바이트 보존은 raw payload의 계약이다. hilbench에서 같은 실행 의미라는 보장도 없다(HC-146).

## 7. 슬롯 창의 참고 표 — 실행 의미의 구현이 아님

아래는 각 행이 같은 W를 갖도록 **글자를 생성한 뒤**, 그 CSV를 문서 03으로 읽을 때 참고할 표다. 행별 `@`가 없다는 조건이며 W의 형식·범위 유효성까지 주장하지 않는다. 명령 분류는 HC-154, 유효 Action 시간은 HC-151, Wait 혼합은 HC-153이어서 연동 미검증이다. 이 모듈은 어느 행인지 분류하거나 아래 값을 계산하지 않는다.

| 슬롯 구성 | 참고 결과 | 문서 근거와 가정 |
|---|---|---|
| Action 있음(W>0) | 유효 Action 시간이 행 WindowTime과 같다면 공유 창 W | 문서 03 §1 L14·L19. HC-151·HC-154, 연동 미검증 |
| Expect만(W>0) | 가장 긴 Expect 창이 W | 문서 03 §1 L15. 분류 HC-154, 연동 미검증 |
| W=0, Action+Expect | 최소 5ms | 문서 03 §1 L16. cycle 판정 HC-151·HC-152·분류 HC-154, 연동 미검증 |
| W=0, Action만 | 추가 공유 대기 없음 | 문서 03 §1 L17. HC-151·HC-152·HC-154, 연동 미검증 |
| Wait 행 | waitTime이 있으면 W는 별도 cycle. 없으면 W가 직접 대기값이 됨 | 문서 03 §3 L43~L44·L45. 분류 HC-154, 연동 미검증. F3의 경고 대상 |
| Wait가 다른 행과 섞임 | 미정 | 문서 03 §3 L42~L45가 혼합 계산을 정하지 않음. HC-153·HC-154, 연동 미검증 |

호출자는 형식에 CSV 밖의 의미가 있다거나, slot에 적은 창이 곧 관측 창이라거나, 생성 CSV를 편집해도 된다고 가정하면 안 된다. 화면의 계획과 Studio 검사는 생성 CSV에서 `hbs_plan`이 계산한다(F3). `Wait*`라는 이름으로 종류·시간을 추론하지 않는다(문서 03 §3 L51).

## 8. 후속 작업용 fixture와 시험

`crates/hbs_script/src/fixtures.rs`를 `hbs_script::fixtures`로 공개한다. `SLOT_WINDOW`는 위 예시, `ROW_WINDOWS`는 @100/@300/@1000과 Wait window 100, `RAW`는 손상 행과 끝 줄바꿈 없음, `ERRORS`는 요구된 오류 여섯 종류, `LOSSLESS`는 명시적인 BOM·혼합 줄바꿈·탭·한글·BMP 밖 문자다. fixture 값은 문서 예시 또는 명백한 가짜 값이다.

`tests/contract.rs`는 손으로 쓴 CSV 바이트, hbs_doc 셀, 경계·위치·양방향 표·창 출처·반복·실패를 검증한다. `tests/properties.rs`는 고정 seed, 각 256회로 임의 UTF-8 round-trip과 결정성, 임의 여섯 셀의 완전성(일반 행 또는 raw), 단일 줄 셀의 hbs_doc 재해석, 임의 raw 바이트와 대응표를 검증한다. 큰 입력·IO·sleep·실제 연동은 쓰지 않는다. 생성·해석 메모리는 입력과 출력 크기에 비례하며 부모 문자열을 행마다 복제하지 않는다.

T081은 공개 fixture `EDIT_HISTORY`(BOM·혼합 줄바꿈·끝 줄바꿈 없음·인용), `IMPORT_CSV`(서로 다른 창·주석·raw)를 더한다. `tests/import_contract.rs`는 문서 02 §1·§3의 손으로 계산한 원천과 거절·raw·창·순서를, `tests/edit_contract.rs`는 9절의 이력·ID·국소성·부모 변경을 검증한다. `tests/import_prerequisites.rs`는 r1의 B1 입력을 실제 가져오기의 경계 거절에 연결하고, 번호 없는 slot 뒤 부모 회복을 직접 단정한다. 후자는 요청된 P3 변이에서 실패한다.

`tests/import_edit_properties.rs`는 고정 seed `0x81_02`, 각 256회다. 작은 혼합 CSV 및 임의 UTF-8 꼬리의 성공 시 물리 줄 수·각 셀·raw 바이트·주석/빈 줄 위치·결정성을 검사하며, 거절 시 두 CSV 위치와 경계 원인을 검사한다. 임의 UTF-8 원천의 문자 경계 치환은 prefix/suffix 국소성·재파싱·ID 유일성·전체 undo/redo를 검사한다. 임의 디코딩 값의 칸 쓰기·창 쓰기는 재해석 값과 이웃 바이트를 검사한다. 입력은 각 문자열 36문자 미만, 혼합 CSV 조각 20개 미만, 원문 편집 9개 미만으로 제한한다.

## 9. 편집 모델 (T081 r2 제안)

### 9.1 소유권·묶음·revision

`Editor::new(Document)`가 현재 원문과 이력·ID 발급을 소유한다. `document() -> &Document`, `snapshot() -> Arc<Document>`는 불변이다. 폼 뒤에 가변 셀 모델을 만들지 않으며 모든 편집은 원문의 UTF-8 바이트 치환이다. 편집 후 전체 원천을 다시 해석해 진단과 부모 연결을 계산한다. 오류가 있는 문서도 보존하고, 진단이 있으면 CSV 생성은 기존 규칙대로 실패한다.

| 표면 | 계약 |
|---|---|
| `apply(&[Edit]) -> Result<EditOutcome, EditError>` | 순서대로 적용한 묶음 하나가 이력 한 단계다. 모든 좌표·ID는 바로 앞 명령이 끝난 상태를 가리킨다 |
| `undo / redo` | 바이트·줄 ID 대응·파생 구조를 함께 복원하고 새 revision을 발급한다 |
| `revision() -> Revision` | 같은 Editor 수명에서 상태 전환마다 증가한다. undo가 옛 값을 재사용하지 않는다 |
| `can_undo / can_redo` | 이력 단계 유무 |
| `EditOutcome { changed, revision, reparented }` | 실제 변경 여부, 호출 후 revision, 건드리지 않은 줄의 부모 변경 ID 목록 |
| `Document::same_content(&Document)` | 저장 스냅샷 등과 원문 바이트만 비교한다. ID·revision은 비교하지 않는다 |

중간 명령 하나라도 거절되면 원문·ID 발급 상태·revision·undo·redo가 전부 그대로다. 같은 디코딩 값 쓰기, 같은 원문 치환, 빈 묶음, **최종 바이트와 ID 대응이 모두 원래와 같은 묶음**은 changed=false이며 redo·발급 상태도 그대로다. 같은 글자의 두 줄을 이동해 ID 순서만 바뀌면 changed=true이고 same_content는 true다. 성공한 변경만 redo를 버린다. 비어 있는 undo/redo도 무변경이다.

`Revision`은 불투명한 u64 기반 값으로 비교할 수 있고 `Display`는 `r0`, `r1`, …이다. 표시는 화면용이며 파싱·복원 API가 없다. 다른 문서·Editor 수명·앱 실행 사이의 정체성이나 저장/검사 상태를 뜻하지 않는다. 문자열 정렬로 낡음을 판단하지 말고 모델의 문서 정체성과 revision을 함께 사용한다. ID·revision 발급 한도 초과도 명시적 오류이며 상태를 바꾸지 않는다.

### 9.2 줄 ID

tc·slot·행·raw·Invalid뿐 아니라 **주석·빈 줄까지 모든 물리 줄**에 `LineId`가 있다. 동등성·Hash만 있고 순서 비교는 없다. 파일 순서는 `lines()`로 읽는다. 번호·명령·텍스트 해시로 ID를 만들지 않고 CSV나 형식 원천에 넣지 않는다. `line_id(1)`은 첫 물리 줄이며, BOM만 있는 문서와 빈 문서는 ID가 없다. `line_number(id)`와 `line(id)`는 현재 스냅샷의 위치/줄을 찾는다.

- 다른 줄을 편집해 위치가 바뀌어도 ID가 유지된다. 자기 칸·창·원문 내용을 바꾸거나 종류가 바뀌어도 같은 줄의 ID를 유지한다.
- MoveLine은 기존 ID, InsertLine·DuplicateLine은 새 ID다. 같은 텍스트의 두 줄도 구분된다. 삭제한 ID와 undo 뒤 redo를 버려 사라진 ID는 다시 발급하지 않는다.
- 원문 Replace의 온전한 물리 줄은 바이트 위치 변환으로 대응한다. 영향받은 줄은 첫 새 조각에 첫 영향받은 줄 ID를 붙이며, 추가 조각은 새 ID다. 병합도 첫 영향받은 줄의 ID다. 순수 삭제로 완전히 사라진 줄의 ID는 다음 줄에 넘기지 않고, 일부 남은 다음 줄은 자기 ID를 유지한다.
- undo·redo는 대응을 정확히 복원한다. 종류가 주석/빈 줄로 바뀌어도 ID가 있는 정책이므로 hbs_doc의 데이터 후보 소멸 규칙과는 이 점이 다르다.
- 독립적으로 다시 파싱한 문서의 ID를 이전 문서의 ID와 연결하면 안 된다. 다른 Editor 수명에도 적용하지 않는다. `GeneratedRow.source_line`은 생성 당시 문서의 `line_id`로 연결한다.

### 9.3 편집 종류·값·지역성

| `Edit` | 동작 |
|---|---|
| `Replace { range, text }` | 임의 UTF-8 바이트 반개구간 치환. 깨진 문서도 가능하다. 범위 역전·초과·문자 중간은 거절한다 |
| `SetField { line, field, value }` | Field::Number는 tc/slot 번호, Command·Params·Description은 행의 해당 값이다. Params는 전체 문자열이다 |
| `SetWindow { line, value }` | slot의 window 또는 행의 @. None은 제거, Some("")는 명시적인 빈 값이며 서로 다르다 |
| `InsertLine { at, value, separator }` | NewLine::Tc/Slot/Row/Comment/Blank/Raw. tc·comment·raw는 0칸, slot은 2칸, 행은 4칸이다. 번호는 입력 글자 그대로다 |
| `DeleteLine { line }` | 내용과 그 줄의 뒤 줄바꿈을 지운다. 앞 줄의 줄바꿈은 지우지 않는다 |
| `DuplicateLine / MoveLine { line, at, separator }` | 해당 물리 줄 바이트와 기존 줄바꿈을 복제/이동한다. Invalid·주석·빈 줄도 가능하다 |

위치는 `LinePosition::Before(id) / After(id) / End`다. After는 해당 물리 줄 끝 바로 뒤이며 뒤 주석·빈 줄을 건너뛰지 않는다. End는 EOF다. Move를 자기 Before·After, 또는 이미 EOF인 자기 End로 지정하면 유효 separator와 ID 검사 뒤 무변경이다.

칸 쓰기는 **해제한 값**을 받는다. 같은 값이면 기존 인용과 공백까지 그대로 둔다. 바뀐 값만 2.2절대로 인용하며 나머지 원문은 유지한다. token의 공백·`|`, 첫 `"`, Params의 첫 `@`, Command의 첫 `#`·탭 등 문법에 영향을 주는 경우를 인용한다. 빈 Params/Description도 값이 실제 바뀔 때는 `""`로 쓸 수 있다. 일반 값의 CR/LF와 빈 Command는 거절한다. 의미·번호·Params 문법·지원 명령·시간 유효성은 검사하지 않는다.

SetWindow의 제거는 해당 `window 값` 또는 `@값` 어휘만 지우고 주변 배치 공백을 정규화하지 않는다. 필드가 생략됐으면 필요한 구분자를 삽입 범위에 함께 넣는다. 모든 작업은 건드린 범위 밖의 바이트를 바꾸지 않는다. 슬롯 창 변경의 실행 영향·Wait 경고는 이 모듈에서 계산하지 않는다.

### 9.4 줄바꿈·거절

InsertLine·DuplicateLine·MoveLine의 separator는 호출자가 LF 또는 CRLF를 반드시 지정한다. LineEnding::None/Cr은 InvalidSeparator이며 파일에서 다수결로 고르지 않는다. InsertLine의 새 줄은 지정 separator로 끝난다. Duplicate/Move는 기존 LF/CRLF/Cr을 그대로 가져간다.

끝 줄바꿈 없는 줄을 중간으로 옮기거나 복제하면 뒤에 separator를 덧붙이고, EOF에서는 끝 줄바꿈 없음을 유지한다. 기존 EOF 줄에 줄바꿈이 없는 상태에서 뒤에 줄을 넣으면 삽입 바이트 앞에 separator를 넣어 경계를 만든다. 기존 줄의 내용은 그대로이고 undo는 이 경계도 지운다. BOM은 줄 범위에 포함하지 않으며 **명시적 Replace로만 바꾼다**.

구조 편집 때문에 CR과 빈 LF 줄이 합쳐져 물리 줄 수가 달라지거나, 중간 BOM 글자가 파일 BOM으로 재분류될 수 있으면 BoundaryCollision으로 원자적으로 거절한다. 임의 줄 내용을 바꾸거나 구분자를 더 지어내지 않는다. 명시적 원문 Replace는 계속 가능하다. 이는 구조 편집의 줄 경계 보장이고 hilbench 가정이 아니다.

`EditError`는 InvalidRange, MissingLine, UnavailableField, UnavailableWindow, InvalidLine, CellLineBreak, EmptyCommand, InvalidComment, InvalidRaw(DiagnosticKind), InvalidSeparator, BoundaryCollision, IdentityExhausted, RevisionExhausted를 구분한다. 형식 오류 줄에서 구조 칸을 추측하지 않는다. Comment 입력은 `#`로 시작하는 한 줄, Raw 입력은 2.3절의 비어 있지 않은 CSV 물리 줄 한 개여야 한다. raw를 새로 놓은 자리 때문에 **문서 전체의 생성 진단**이 생길 수는 있으며 이를 숨기거나 고치지 않는다.

### 9.5 부모 변경 보고

`EditOutcome.reparented`는 묶음 전후 모두 존재하며 직접 건드리지 않은 줄 중 **부모 tc/slot의 LineId가 바뀐 줄**이다. 결과 문서의 파일 순서다. 줄 번호만 밀렸거나 부모의 번호 글자만 바뀐 것은 부모 ID 변경이 아니다. 옮기거나 값을 쓴 줄 자체는 이 목록에서 제외한다. 그 사이 원문이 바뀐 줄도 제외한다. 자동으로 덧붙인 EOF 경계는 내용 변경으로 보지 않는다.

행들 사이에 slot을 넣으면 뒤 행들의 ID가 나온다. slot을 지워 뒤 행이 Invalid가 되면 부모를 잃은 사실도 나온다. 부모가 없던 같은 원문 줄이 다시 유효한 행/slot이 되어 부모를 얻는 경우도 포함한다. undo/redo는 같은 이력 단계에서 직접 건드린 ID 집합을 사용해 역방향/정방향 변경을 보고한다.

이 목록은 편집을 막거나 원천을 자동으로 수리하는 기능이 아니다. F3가 미리보기에서 보이거나 거절할 자료다. 부모 변경 목록만으로 생성 CSV의 변경이나 실행 영향을 모두 알 수 있다고 가정하면 안 된다.

### 9.6 비용과 재현

가져오기는 입력과 줄 분류·블록을 순회한다. 블록의 부모/창 글자는 CSV 읽기 결과에서 빌리며 행마다 부모 문자열을 복제하지 않는다. 형식 출력과 원래 입력 복사까지 메모리는 입력·출력 크기에 비례한다.

한 편집은 원문 치환·전체 해석·ID 연결·부모 비교를 한다. 해시 색인의 평균 조회 비용을 기준으로 문서 크기에 비례한다. k개 편집 묶음은 최대 k번의 재해석이며 중간 상태는 버린다. 이력은 Arc<Document> 스냅샷으로 공유하고 자동 절단하지 않으므로 메모리는 유지한 상태 크기의 합에 비례한다. undo/redo는 재파싱하지 않지만 reparented 계산 때문에 문서를 순회한다. PF-3에 따라 F3에서 백그라운드로 호출하며 이 모듈은 실행기를 두지 않는다.

측정 명령: `cargo run -j 2 --release --locked --offline -p hbs_script --example measure_import_edit`. Windows/MSVC Rust 1.98.1 release, 워밍업 1회 뒤 7회다. 10,000개 CSV 데이터 행(220,051바이트), 10,000줄 형식 문서(199,985바이트: 머리말 2줄+행 9,998줄)를 메모리에서 만든다. 입력 준비·Editor 생성·요청 준비는 측정에서 뺀다. 칸 쓰기 후 줄 넣기, 그 삽입의 undo를 차례로 잰다. 가져오기 결과 해제는 가져오기 시간에서 뺀다. 시간 통과 기준은 없다.

| 작업 | 최소 ms | 중앙값 ms | 최대 ms |
|---|---:|---:|---:|
| CSV 가져오기 | 18.183 | 19.100 | 24.465 |
| 칸 쓰기 | 3.468 | 4.482 | 5.871 |
| 줄 넣기 | 3.820 | 4.171 | 4.801 |
| 삽입 undo | 0.331 | 0.410 | 0.498 |

이는 한 실행 환경의 관찰값이며 화면 프레임 성능, 모든 문서의 시간 상한, hilbench 실행 성능을 보장하지 않는다.
