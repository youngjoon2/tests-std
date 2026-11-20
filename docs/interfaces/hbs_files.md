# 접점 16: TOML 트리, 입력 파일, 다이제스트 (`hbs_files`)

계약 16의 설명 문서 가운데 `hbs_files`의 몫이다. 트리를 DUT 프로필과 시뮬레이션 모델로 복호하는 몫은 [`hbs_bench.md`](hbs_bench.md)에 있다. 코드는 `crates/hbs_files/`에 있다.

- 크레이트: `hbs_files`. IO 계층이다. 순수 데이터 크레이트 가운데 `hbs_text`, `hbs_schema`에만 의존한다. 외부 크레이트는 `toml_edit` 0.22.27(기능 `parse`만, TOML 1.0)과 `sha2` 0.10.9다(꾸러미 S1-C 결정 OD-39).
- 하는 일: TOML 문서를 범위 있는 트리(`hbs_schema::Tree`)로 읽는다. 실행의 입력 파일을 정확한 바이트와 그 다이제스트로 읽는다. 상대 경로와 프로필 이름의 경로 규칙을 적용한다. 다이제스트를 계산한다: 제품에서 다이제스트를 계산하는 크레이트는 이것 하나다(`architecture/quality-rules.md` RS-8).
- 하지 않는 일: 트리의 스키마를 복호하지 않는다(순수 크레이트의 일). 파일을 쓰지 않는다. 편집기 문서의 읽기와 쓰기는 `hbs_workspace`의 일이다(설계 11, 계약 45).
- 상태: 구현되었다(구현 꾸러미 S1-7, ACC-1.9의 파일 부분). 2절의 표면은 모두 3~6절대로 동작한다. "이 단계에 없음"을 돌려주는 갈래는 없다. 11절의 `runs.txt` 항목은 S1-15의 시험이 닫았다.

## 1. 근거

| 이 문서의 내용 | 온 곳 |
|---|---|
| TOML 코덱(범위 포함), 다이제스트는 이 크레이트의 몫이다 | 설계 11장 |
| 다이제스트는 IO 계층이 계산해 순수 계층에 불투명한 값으로 넘긴다. 입력 다이제스트는 원문 바이트와 레지스트리 내용의 해시다. 실행은 저장된 파일로만 한다 | 설계 7장. `quality-rules.md` RS-8, HB-20 |
| 상대 경로는 그 경로가 적힌 파일의 폴더가 기준이고 구분자는 `/`다. TOML 파일도 같다 | 설계 6.3절 |
| DUT 프로필의 `name`은 파일 이름과 같아야 한다 | 설계 14장 |
| 한 표에 같은 키가 겹친 TOML은 원문과 함께 형식 오류다 | `quality-rules.md` FB-9 |
| 한글과 공백이 든 경로가 동작한다 | `quality-rules.md` WU-4 |
| 트리의 범위 규칙 여덟 | 계약 14, `hbs_schema.md` 10절 |
| 표면, 다이제스트의 글(계획 3.11절), 이름 규칙을 누가 보는가, 왜 겹친 키에 따로 된 오류가 없는가 | 꾸러미 S1-C 계획 3.11절, 계약 16 |
| TOML 1.0, `toml_edit`은 해석 전용이고 편집은 글의 범위 패치로 한다(OD-39), 트리로 읽고 순수 크레이트가 복호한다(OD-22) | 꾸러미 S1-C의 결정 |
| 수용 기준 ACC-1.9(파일 부분: 트리의 같음, 중복 키 거부, 다이제스트 파일) | 설계 12장. `spec/requirements.md` |

계획과 설계의 글자가 정하지 않아 이 문서가 정한 것은 13절에 모았다. 주도 세션이 확인했다: 구현 꾸러미 S1-7이 이대로 구현했고 그 시험이 통과한다(꾸러미 S1-C 결정 18절).

## 2. 공개 표면

파생 trait은 모두 `Clone, Debug, PartialEq, Eq`다. `Tree`, `Digest`, `TypeId`는 `hbs_schema`의 것이고 `ByteRange`는 `hbs_text`의 것이다.

```rust
pub enum TomlError { InvalidUtf8 { valid_up_to: usize }, Syntax { range: Option<ByteRange>, detail: String } }
pub fn parse_toml(bytes: &[u8]) -> Result<Tree, TomlError>;

pub struct InputFile { pub path: PathBuf, pub bytes: Vec<u8>, pub digest: Digest }
pub enum InputError { Read { path: PathBuf, detail: String }, DigestMismatch { path: PathBuf, expected: Digest, actual: Digest },
    PathForm { text: String } }
pub fn read_input(path: &Path, expected: Option<&Digest>) -> Result<InputFile, InputError>;
pub fn resolve_sibling(base_file: &Path, relative: &str) -> Result<PathBuf, InputError>;
pub fn profile_name_of(path: &Path) -> Result<String, InputError>;

pub fn digest(bytes: &[u8]) -> Digest;
pub fn registry_digest(types: &[(TypeId, Digest)]) -> Digest;
pub fn run_input_digest(tests: &[Digest], dut: &Digest, sim: Option<&Digest>, registry: &Digest) -> Digest;
```

- 오류 열거에는 `Display`가 없고, 그래서 `std::error::Error` 구현도 없다. 사용자가 보는 글은 계약 21의 `hbs_cli.md`가 표로 가지고 CLI가 오류 값을 그 표에 대응시킨다(꾸러미 S1-C 결정 6절 5번과 같은 규칙).
- `parse_toml`은 `toml_edit`의 `ImDocument`로 읽는다. 기능은 `parse` 하나이고 넓히지 않는다(OD-39).

## 3. TOML을 트리로 (`parse_toml`)

### 3.1 입력과 오류

1. `bytes`가 UTF-8이 아니면 `InvalidUtf8 { valid_up_to }`다. `valid_up_to`는 `std::str::from_utf8`이 주는 값, 곧 올바른 가장 긴 앞부분의 길이다. 해석기를 부르지 않는다.
2. TOML 1.0으로 읽는다. 맨 앞의 BOM(`EF BB BF`)은 받고 뿌리 표의 범위에 든다. 모든 범위는 `bytes` 안의 위치이고 BOM도 센다. CRLF 줄바꿈은 받는다. 줄바꿈을 바꾸지 않는다.
3. 해석기가 거부한 문서는 `Syntax { range, detail }`이다: 문법 오류, 한 표에 두 번 쓴 키, 두 번 정의한 표, 값이자 표인 키, 범위 밖의 정수. `range`는 해석기가 그 잘못의 자리로 준 범위이고, 주지 않으면 `None`이다. `detail`은 해석기의 글 그대로다. 아무도 `detail`에서 뜻을 읽지 않는다.

### 3.2 값의 종류

| TOML | `TreeKind` |
|---|---|
| 글(기본, 리터럴, 여러 줄의 둘) | `Text`: TOML이 읽은 값(탈출을 푼 것, 여러 줄 글의 첫 줄바꿈을 뺀 것) |
| 정수(쓴 꼴이 무엇이든: `+1`, `1_000`, `0x10`, `0o7`, `0b1`) | `Integer` |
| 참거짓 | `Bool` |
| 부동소수(`inf`, `nan` 포함), 날짜와 시각 넷 | `Other { raw }`. `raw`는 쓴 토큰 그대로다. 수나 시각으로 바꾸지 않는다 |
| 배열 | `Array`. 원소는 쓴 순서다 |
| 인라인 표, 머리 표, 머리나 점 키의 부모, 표 배열의 원소 | `Table` |
| 표 배열 | 표 값들의 `Array` |

범위는 `hbs_schema.md` 10절의 규칙 1~8 그대로다. 표가 값일 때 `TreeValue::range`와 그 `TreeTable::range`는 같다. 한 표에 같은 키가 둘인 `Tree`는 나오지 않는다.

### 3.3 해석기가 주는 범위와 규칙이 다른 곳

`toml_edit`(기능 `parse`)의 `ImDocument`가 주는 것: 키 조각마다의 범위, 값 토큰의 범위, 인라인 표와 배열의 범위, 머리 표와 표 배열 원소의 시작, 원문. 규칙이 계약이고 해석기의 자료는 재료다. 아래 다섯 곳은 해석기의 자료가 규칙과 다르므로 원문과 다른 범위에서 맞춰 구한다. 꾸러미 S1-C의 버리는 탐침 둘(뼈대 보완 행, 행 d)이 관찰한 것이다.

| # | 구성 | 해석기의 자료 | 규칙 |
|---|---|---|---|
| 1 | 머리 표 `[a.b]` | 표의 범위가 `[`부터 그 표의 마지막 항목 끝까지다 | 규칙 4: `[`부터 `]`까지. 머리 안의 공백과 따옴표 키를 지나 닫는 `]`를 원문에서 찾는다 |
| 2 | 머리나 점 키(인라인 표 안의 점 키 포함)에서 부모로만 있는 표 | 표에 범위가 없다. 키 조각의 범위는 있다 | 규칙 5: 그 키 조각이 처음 나온 곳의 범위 |
| 3 | 표 배열 `[[r]]` | 배열의 범위가 첫 `[[`부터 마지막 원소의 끝까지다 | 규칙 6: 첫 머리의 `[[`부터 `]]`까지. 원소는 자기 머리 |
| 4 | 뿌리 표 | 범위가 0부터 뿌리의 마지막 항목 끝까지다 | 규칙 7: 문서 전체(`0..bytes.len()`) |
| 5 | 부모로만 있던 표가 나중에 자기 머리를 얻는 경우(`[a.x]`, `[b]`, `[a.y]`, `[a]`) | 뿌리의 항목 순서가 `b`, `a`이고 `a`의 키 범위가 `[a]` 안의 것(`17..18`)이다 | 규칙 8과 `hbs_schema.md` 10절의 겹쳐 읽기: 순서 `a`, `b`, 키 범위는 처음 쓰인 `[a.x]` 안의 것(`1..2`), 표의 범위는 `[a]`의 머리(`16..19`) |

- 5번은 앞 머리(`[a.x]`)의 글에서 키 조각을 다시 찾아야 한다. 해석기의 기능을 넓혀 얻을 수 있는 것이 아니다(`display`는 출력의 기능이다). 기능은 `parse` 하나로 둔다.
- 같은 탐침에서 계약 16의 DUT 파일 넷은 위의 다섯 곳을 맞춰 구한 트리가 `hbs_bench::fixtures`의 트리 fixture와 같았다. BOM이 든 글에서 키의 범위는 BOM을 셌다(`\u{feff}name = "x"`의 `name`은 `3..7`).

### 3.4 겹친 키

같은 표에 같은 키가 두 번 쓰인 문서는 `Syntax`로 거부한다. 겹친 값 가운데 하나를 골라 트리를 만들지 않는다(FB-9).

- 따로 된 오류 갈래가 없는 이유: 해석기는 겹친 키를 글과 범위로만 알리고 타입 있는 종류로 알리지 않는다. 갈래를 두려면 해석기의 글을 읽어야 한다. 그래서 거부는 하나이고 해석기의 범위를 그대로 넘긴다(계획 계약 16).
- 관찰한 값: `a = 1␊b = 2␊a = 3␊`에서 `range`는 `Some(12..13)`(두 번째 `a`)이고 글은 ``duplicate key `a` in document root``다. 글은 계약이 아니다. S1-7이 범위를 손으로 적은 기대값으로 고정했다(`tests/refusals/`).

## 4. 입력 파일 (`read_input`)

`read_input(path, expected)`는 `path`의 파일을 끝까지 바이트로 읽는다.

- 바이트는 그대로다: 글자로 풀지 않고, BOM과 줄바꿈을 바꾸지 않는다.
- 결과는 `InputFile { path: 준 경로 그대로, bytes, digest: digest(&bytes) }`다.
- 읽지 못하면 `Read { path, detail }`이고 `detail`은 시스템의 글 그대로다(계약이 아니다).
- `expected`가 `Some(e)`이고 다이제스트가 `e`와 다르면 `DigestMismatch { path, expected: e, actual }`이다. 바이트를 돌려주지 않는다(HB-20: 다이제스트가 다르면 오류다).
- 한글과 공백이 든 경로에서 동작한다(WU-4).
- 경로를 바꾸지 않는다(정규화, 대소문자, 심볼릭 링크 풀이 없음). 크기 한도는 이 계약이 정하지 않는다.

## 5. 경로 규칙

**`resolve_sibling(base_file, relative)`**: 파일 `base_file`에 쓴 상대 경로 `relative`가 가리키는 경로다(설계 6.3절). DUT 프로필의 `sim`을 푸는 데 쓴다.

- 기준은 `base_file`의 부모 폴더다. 부모가 없으면(파일 이름뿐이면) 빈 경로이고 결과도 상대 경로다.
- `relative`를 `/`로 나눈 조각을 차례로 붙인다. `.`과 `..`은 조각 그대로 붙인다. 풀거나 줄이지 않는다.
- 다음 글은 `PathForm { text: relative 그대로 }`다: 빈 글, `\`가 든 글, `/`로 시작하는 글, `:`가 든 글(드라이브와 대체 데이터 흐름. 붙이면 기준 폴더를 떠난다), 빈 조각이 있는 글(`a//b`, `/`로 끝나는 글).
- 그 밖의 글자는 보지 않는다. 있는지도 보지 않는다. 그런 경로는 `read_input`이 `Read`로 알린다.

**`profile_name_of(path)`**: DUT 프로필을 `path`로 읽을 때 그 프로필이 가져야 하는 이름이다(설계 14).

- `path`의 마지막 조각(파일 이름)이 `.dut.toml`로 끝나고 그 앞이 비어 있지 않으면 그 앞의 글이다. 끝맺음은 정확히 같아야 한다(대소문자 포함).
- 파일 이름이 없거나, 유니코드가 아니거나, 끝맺음이 다르거나, 그 앞이 비었으면 `PathForm { text }`이고 `text`는 `path`의 글이다(유니코드가 아닌 부분은 U+FFFD로 보인다).
- 결과가 이름(`hbs_schema.md` 5절)인지는 보지 않는다. 프로필의 `name`과 다르면 복호기가 `name-mismatch`를 낸다(`hbs_bench.md` 4절).

## 6. 다이제스트

모든 다이제스트는 SHA-256이고 글 표현은 `sha256:` 다음에 소문자 16진수 64자다(`hbs_schema.md` 8.2절). 경로는 어느 다이제스트에도 들지 않는다.

| 함수 | 해시하는 바이트 |
|---|---|
| `digest(bytes)` | `bytes` 그대로 |
| `registry_digest(types)` | 항목마다 한 줄 `type <타입 id> <파일 다이제스트>`와 LF. 줄을 바이트 순서로 정렬해 이어 붙인 UTF-8 글. `<타입 id>`는 `<이름>@<major>`(`hbs_schema.md` 5절), `<파일 다이제스트>`는 `Digest::as_str()`이다 |
| `run_input_digest(tests, dut, sim, registry)` | 줄 `test <다이제스트>`(테스트 파일마다, 준 순서 = 명령줄 순서), `dut <다이제스트>`, `sim <다이제스트>`(모델이 있을 때만), `registry <레지스트리 다이제스트>`. 줄마다 LF, 이 순서 |

- `registry_digest`는 준 순서에 기대지 않는다. 같은 항목을 두 번 주면 두 줄이다(레지스트리가 겹친 타입을 거부한다, 계약 17). 빈 목록은 빈 바이트의 다이제스트다.
- 바이트 순서는 타입 id의 순서와 다르다: `type supply@10 …`이 `type supply@9 …`보다 앞이다.
- `run_input_digest`에 모델이 없으면 `sim` 줄이 없다. 빈 줄이나 빈 값을 넣지 않는다.
- 계약 18의 `manifest_sha256`은 레지스트리 다이제스트의 16진수 부분(`Digest::hex()`)이다.
- `digest`는 실패하지 않는다. 안에서 만든 글이 다이제스트의 꼴이 아니면 그것은 깨진 내부 불변식이고 `unreachable!`로 멈춘다(ER-5). 그런 글은 만들어지지 않는다.

## 7. 보장

1. `parse_toml`은 실패를 `Err`로 돌려주고 panic하지 않는다. 같은 바이트는 같은 트리를 준다.
2. 트리는 파일의 키 순서를 지키고 모든 키와 값에 범위가 있다(`hbs_schema.md` 10절). 부동소수와 날짜는 쓴 글 그대로이고 수로 쓰이지 않는다.
3. 겹친 키가 든 문서는 거부된다. 값 하나를 골라 읽지 않는다.
4. `read_input`은 정확한 바이트와 그 다이제스트를 돌려주고, 기대한 다이제스트가 다르면 실패한다.
5. 다이제스트는 6절의 바이트에서만 나온다. 같은 입력은 같은 다이제스트다.
6. 어떤 함수도 환경 변수나 설정을 읽지 않고, 파일을 쓰지 않는다.

## 8. 호출자가 가정하면 안 되는 것

- 다이제스트가 경로를 덮는다. 경로가 다른 같은 바이트는 같은 다이제스트다.
- `Digest` 값이 있으면 누가 바이트와 대조했다(`read_input`에 `expected`를 준 경우만 대조한다).
- 입력 파일의 바이트가 UTF-8이다. `read_input`은 글자를 보지 않는다.
- `Syntax::detail`과 `Read::detail`의 글이 판마다 같다. 거기서 뜻을 읽어도 된다.
- `resolve_sibling`의 결과가 있거나 프로젝트 안에 있다(`..`은 풀지 않는다).
- `profile_name_of`의 결과가 이름이다.
- `parse_toml`이 스키마를 본다. 트리는 TOML이 맞다는 것만 말한다.

## 9. 이 단계에 없는 것

| 없는 것 | 어디서 오나 |
|---|---|
| 폼 편집을 위한 범위 패치(편집 국소성), 오류의 원문 발췌 | 계약 23(`hbs_files` 전체, 설계 12 2단계) |
| 팩 발견, 매니페스트와 기술 파일, `hbstudio.toml` | 계약 23, 24 |
| 이미지 구간 판독기 | 뒤의 계약(설계 11) |
| 편집기 문서의 읽기와 쓰기 | 계약 45(`hbs_workspace`) |
| 겹친 키의 타입 있는 오류 갈래 | 오지 않는다(3.4절) |

## 10. fixture

이 크레이트에는 fixture 모듈이 없다(기능 `fixtures`가 없다). 시험은 다른 크레이트의 fixture를 dev 의존으로 쓴다: `hbs_schema::fixtures`(`TreeBuilder`, `digest`, `type_id`), `hbs_bench::fixtures`(DUT 파일 넷의 글, 트리, 다이제스트, `duts.txt`), `hbs_script::fixtures`(테스트 파일 여덟의 글과 다이제스트, `tests.txt`), `hbs_catalog::fixtures`(타입 파일), `hbs_record::fixtures`(레지스트리와 실행 입력 다이제스트. dev 의존에 있지만 지금 그것을 쓰는 시험은 없다, 11절), `hbs_testkit::scratch_dir`(파일을 둘 폴더).

시험은 통합 시험 대상 하나(`crates/hbs_files/tests/hbs_files.rs`)의 모듈이다.

- `trees/`: TOML 파일 다섯이 주인이 손으로 선언한 트리로 읽힌다. 같은 파일을 CRLF로 바꾼 것과 BOM을 붙인 것(바이트 리터럴)도 본다.
- `rules/`: `hbs_schema.md` 10절의 바이트 예 여섯, `[a]`가 없는 변형, 3.3절의 다섯 곳.
- `values/`: 3.2절의 값 종류. `refusals/`: `InvalidUtf8`과 `Syntax`(겹친 키는 손으로 적은 범위로).
- `robustness/`: 7절 1~3번. 다섯 파일과 범위 예의 모든 자르기, 바이트 지우기, 여러 바이트 바꾸기에서 panic이 없고, 두 번 같은 답이고, 낸 트리가 범위 규칙을 지킨다. `proptest`가 이 크레이트의 dev 의존에 없어서 속성 시험 대신 열거 시험이다.
- `input_files/`: `read_input`(4절). `hbs_testkit::scratch_dir` 아래 한글과 공백이 든 경로.
- `path_rules/`: 5절의 갈래마다 사례.
- `digests/`: 6절의 세 함수. 기대값은 손으로 쓴 글을 임시 파일에 써서 두 도구로 계산했다(12절).
- `fixture_files/`: DUT 파일 넷, 테스트 파일 여덟, 타입 파일의 `digest`가 `duts.txt`, `tests.txt`, `types.txt`의 값과 주인의 다이제스트 fixture와 같다.
- `surface/`: 파생 trait과 공개 필드.

## 11. 구현 꾸러미가 닫은 것

구현 꾸러미 S1-7이 ACC-1.9의 파일 부분을 닫았다. 항목마다의 시험은 10절에 있다.

- 트리의 같음: `parse_toml(파일 바이트) == 트리 fixture`를 TOML 파일 다섯에 대해(`hbs_bench::fixtures`의 넷, `hbs_catalog.md`가 적은 타입 파일의 트리).
- `hbs_schema.md` 10절의 바이트 예 여섯이 그대로 나온다. 3.3절 5번의 경우가 거기에 든다.
- 바이트 리터럴 사례: CRLF로 바꾼 DUT 파일(키와 값은 같고 범위는 줄마다 밀린다), BOM이 붙은 파일(범위가 3씩 밀리고 뿌리는 BOM을 포함한다), 겹친 키(`Syntax`, 손으로 적은 범위), UTF-8이 아닌 바이트(`InvalidUtf8`과 `valid_up_to`), 부동소수와 날짜(`Other`의 `raw`).
- `read_input`: 한글과 공백이 든 경로의 파일에서 정확한 바이트와 다이제스트, `DigestMismatch`, 없는 파일의 `Read`.
- `resolve_sibling`과 `profile_name_of`: 5절의 갈래마다 사례.
- 다이제스트 파일: `tests.txt`, `types.txt`, `duts.txt`의 값이 맞는다.
- `runs.txt`: 레지스트리 다이제스트와 실행 입력 다이제스트가 `registry_digest`와 `run_input_digest`의 결과와 같다는 것은 구현 꾸러미 S1-15가 닫았다(꾸러미 S1-C 결정 16절, S1-7의 요청 1). S1-7의 base에는 `runs.txt`와 그 fixture가 없었다(계약 19는 그 뒤에 병합되었다). `hbs_cli`의 시나리오 시험(`scenarios::real`의 다이제스트 검사. 재생 상대 시나리오를 포함해 아홉)이 `run`이 이 두 함수로 계산해 머리에 쓴 값을 `runs.txt`(`hbs_record::fixtures::TEXT_DIGESTS_RUNS`)의 값과 견주고, 그 값이 가리키는 해시한 글(`fixtures/s1/runs/digest_texts/`)이 머리의 입력으로 지은 글과 같다는 것을 본다(`hbs_cli.md` 16절). 이 크레이트의 시험 가운데 `runs.txt`를 읽는 것은 없다. 세 함수 자체는 `tests/digests/`의 손으로 계산한 기대값이 본다.
- `fixtures/`, 다른 크레이트의 `src/fixtures/`, 이 문서는 계약의 것이다. 틀려 보이는 기준은 고치지 않고 보고한다.

## 12. 만든 방법

- 다이제스트 시험의 기대값: 아래 글을 `printf`로 임시 파일에 써서 Git Bash의 `sha256sum`과 `Get-FileHash -Algorithm SHA256`으로 계산했고 두 값이 같았다. `<64 x>`는 글자 `x` 64개다.

  | 시험 | 해시한 글(줄마다 LF) | sha256 |
  |---|---|---|
  | 빈 바이트 | (없음) | `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855` |
  | `abc` | `abc`(LF 없음) | `ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad` |
  | 레지스트리, 타입 하나 | `type supply@1 sha256:<64 a>` | `a850efb0982d1ef8831c5c25294dab4658846016f379bf543dd817758e1c7490` |
  | 레지스트리, 타입 셋 | `type acme.load@1 sha256:<64 b>`, `type supply@10 sha256:<64 c>`, `type supply@9 sha256:<64 d>` | `7d95332fc692f91816d2a8e493cea447b7b92dffef6d3f975742aaa5073c8c24` |
  | 실행 입력, 모델 있음 | `test sha256:<64 a>`, `test sha256:<64 b>`, `dut sha256:<64 c>`, `sim sha256:<64 d>`, `registry sha256:<64 e>` | `6767e96b6acbe52bd6771e1a9525536c8cd93d99c6d4ba4eb46e615d05cba870` |
  | 실행 입력, 모델 없음 | 위에서 `sim` 줄을 뺀 것 | `8b4d655674f53b247052da3b6c226ecb1d27df3243b76937c4cdc2c306630a4e` |
  | 실행 입력, 테스트 순서를 바꿈 | 위의 첫 글에서 두 `test` 줄을 바꾼 것 | `040f41694db8a50b6ed394d9dd0cb09d6743daad605d6f1bad269d010c277f6b` |
  | 실행 입력, 테스트 없음 | `dut sha256:<64 c>`, `registry sha256:<64 e>` | `3acd743f5732c349937459da53140bae7e2bd6e86268bdf327bf3397759dfa2a` |

- 3.3절의 관찰은 저장소에 넣지 않은 탐침(`toml_edit` 0.22.27, 기능 `parse`만)의 출력이다. 탐침은 이 크레이트의 코드가 아니다.

## 13. 계획의 글자보다 더 정한 것

| # | 정한 것 | 계획과 설계가 말한 것 |
|---|---|---|
| 1 | 계약 16의 설명 문서를 둘로 나눴다: `hbs_bench.md`와 이 문서 | 계획 7.2절은 S1-7이 "`hbs_bench.md`(파일 부분)"을 읽는다고 적었다 |
| 2 | `InvalidUtf8`을 해석 전에 보고 `valid_up_to`는 `std`의 값이다 | 계획: `InvalidUtf8 { valid_up_to }` |
| 3 | `Syntax`의 `range`는 해석기가 준 범위, 없으면 `None`. `detail`은 해석기의 글 그대로 | 계획: "해석기의 범위를 그대로 넘긴다" |
| 4 | 3.2절의 값 종류 표(특수 부동소수, 날짜 넷, 정수의 모든 꼴) | 계획 3.2절: "부동소수와 날짜는 쓴 그대로" |
| 5 | BOM은 받고 범위가 BOM을 센다. CRLF는 받는다 | 계약 14 규칙 7: "BOM이 있으면 뿌리에 든다". 계획 5장 규칙 5: CRLF와 BOM 입력의 시험 |
| 6 | 3.3절의 다섯 곳. 5번(나중에 자기 머리를 얻는 부모의 순서와 키 범위)은 행 d의 탐침이 새로 찾은 것이다 | 뼈대 보완 행은 네 곳(규칙 4~7)을 적었다 |
| 7 | `read_input`의 경로는 준 그대로, `Read::detail`은 시스템의 글, 크기 한도는 정하지 않음 | 계획: `Read { path, detail }` |
| 8 | `resolve_sibling`이 거부하는 글(5절)과 `.`, `..`을 그대로 붙인다는 것, 부모가 없을 때 | 설계 6.3절: "상대 경로는 그 파일의 폴더가 기준, 구분자는 `/`" |
| 9 | `profile_name_of`의 끝맺음은 대소문자까지 같아야 하고 앞이 비면 안 된다. `PathForm`의 글은 경로의 글(유니코드가 아닌 부분은 U+FFFD) | 계획: "마지막 경로 조각에서 `.dut.toml`을 뺀 것" |
| 10 | `registry_digest`에 같은 항목을 두 번 주면 두 줄, 빈 목록은 빈 바이트의 다이제스트 | 계획 3.11절은 적재한 타입 파일마다 한 줄이라고만 적었다 |
| 11 | 오류 열거에 `Display`가 없다 | 결정 6절 5번은 순수 크레이트를 말한다. 사용자 글은 `hbs_cli.md`라는 같은 규칙을 이 IO 크레이트에도 적용했다 |
