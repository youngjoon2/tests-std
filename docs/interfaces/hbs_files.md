# 접점 16, 23, 26: TOML 트리, 입력 파일, 다이제스트, 프로필 사슬, 팩 자리, 범위 패치, 이미지 구간, 레지스트리 적재 (`hbs_files`)

계약 16, 23, 26의 설명 문서 가운데 `hbs_files`의 몫이다. 트리를 DUT 프로필, 시뮬레이션 모델, 벤치, 프로젝트 파일, 매니페스트로 복호하는 몫은 [`hbs_bench.md`](hbs_bench.md)에 있다. 코드는 `crates/hbs_files/`에 있다. 레지스트리 적재(`load_registry`), 레지스트리 내용 다이제스트, 실행 입력 다이제스트의 2단계 줄은 계약 26의 몫이고 29절에 있다.

- 크레이트: `hbs_files`. IO 계층이다. 순수 데이터 크레이트 가운데 `hbs_text`, `hbs_schema`, `hbs_catalog`, `hbs_bench`에 의존한다(`hbs_catalog`과 `hbs_bench`는 계약 23과 26의 적재를 위해 S2-C1 행 c가 매니페스트에 더했다. 계약 26의 적재기 `load_registry`가 둘을 쓴다). `.hbt`를 해석하지 않으므로 `hbs_script`에는 일반 의존이 없다(계획 4절 계약 23). 외부 크레이트는 `toml_edit` 0.22.27(기능 `parse`만, TOML 1.0)과 `sha2` 0.10.9다(꾸러미 S1-C 결정 OD-39). 계약 변경 S2-C4가 Windows 대상에 `windows` =0.62.2(기능 `Win32_System_Com`, `Win32_UI_Shell`: known-folder 호출 하나)를 더했다(30절).
- 하는 일: TOML 문서를 범위 있는 트리(`hbs_schema::Tree`)로 읽는다. 실행의 입력 파일을 정확한 바이트와 그 다이제스트로 읽는다. 상대 경로와 프로필 이름의 경로 규칙을 적용한다. 다이제스트를 계산한다: 제품에서 다이제스트를 계산하는 크레이트는 이것 하나다(`architecture/quality-rules.md` RS-8). 계약 23: 오류에 붙는 원문 발췌, 프로필 사슬, 프로젝트 뿌리, 팩 발견, 팩 다이제스트, 범위 패치, 이미지 구간, import 하나의 읽기, 파일 이름의 종류, 앱 자리(30절).
- 하지 않는 일: 트리의 스키마를 복호하지 않는다(순수 크레이트의 일). `.hbt`를 해석하지 않는다(import의 닫힘은 `hbs_plan::close_imports`). 편집기 문서의 상태·판·사건은 `hbs_workspace`의 일이다(계약 45). S3-CX b부터 파일 하나의 비교·임시 쓰기·교체는 이 크레이트의 `save_file`(36절)이 맡는다.
- 상태: 계약 16의 표면은 구현되었다(구현 꾸러미 S1-7, ACC-1.9의 파일 부분). 2절의 표면은 모두 3~6절대로 동작한다. 11절의 `runs.txt` 항목은 S1-15의 시험이 닫았다. 계약 23의 표면은 구현되었다: 골격이던 함수(14.1절의 표)는 구현 꾸러미 S2-N8이 채웠고(27절) 이 크레이트에 `NotInThisStage`가 없다. 계약 26의 표면(29절)도 모두 진짜 본문이다(`load_registry`는 S2-N8). 계약 변경 S2-C4의 앱 자리(`app_places`, 30절)는 진짜 본문이다. S2-N8이 계약의 글이 고르지 않은 자리에서 고른 읽기는 31절이다. 계약 변경 S3-CS(행 CS-a, CS-b)가 이미지 형식의 규칙(22절), 사용자 팩 자리와 링크(19절, 29.1절, 30절), 제품 팩 확인(33절)을 진짜 본문으로 더했다. 골격은 없다.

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
| 계약 23의 표면과 규칙: 발췌, 프로필 사슬, 프로젝트 뿌리, 팩 발견, 팩 다이제스트, 범위 패치, 이미지 구간 | 꾸러미 S2-C 계획 4절 계약 23, 부록 B(`part-data.md`) D-2.3. 계획과 부록이 다르면 계획을 따른다 |
| `read_import`(경로 규칙과 읽기), `kind_of`(파일 이름의 종류) | 계획 4절 계약 23 "Added to `hbs_files`", 2절의 15. G 차선의 요청 N-3 |
| 사용자 팩 자리는 2단계에 읽지 않는다. 제품 자리의 `pack.toml` 없는 폴더는 문제다 | 계획 OD-62 (a), 4절 계약 23 "Changed against annex B D-2". 설계 4 "위치" |
| 위치 셋, 충돌, 나열된 파일만 읽는다 | 설계 4 "위치", "신뢰와 안전" |
| 오류에 발췌가 붙는다. 모든 TOML 스키마에서 범위 패치의 편집 국소성. 이미지 구간 판독 | ACC-2.3. 설계 12장 2단계 |
| 결정: OD-14(이미지 항목), OD-15(사슬의 깊이 8), OD-17(패치 연산, 이미지 판독의 세부), OD-62(사용자 자리) | 꾸러미 S2-C 결정 1절(권고대로) |
| 계약 26: 레지스트리 적재(조각), 레지스트리 내용 다이제스트, 실행 입력 다이제스트의 줄과 그 손 계산 견본 | 꾸러미 S2-C 계획 4절 계약 26, 3.2절, 3.5절, 7.1절 행 f. 부록 B D-2.3, D-4.4. 결정 OD-4 (b), OD-46 (a), OD-48 (b), OD-62 (a), OD-69 (a). `hbs_catalog.md` 23절 |
| 계약 변경 S2-C4: 조각이 파일의 바이트를 싣고 적재 문제마다 발췌가 있다(16.1절, 29.1절). 앱 자리(30절). 범위 패치의 규칙 (a)~(d)(21절) | 꾸러미 S2-C 결정 25절의 F1(길 (a)), 27절. 꾸러미 S2-CG 결정 21절의 1~3(G 계획 OD-43 (a)). 부록 B D-2.3("findings stay attached to their file with its bytes"), ACC-2.3. `quality-rules.md` ST-6 |

계획과 설계의 글자가 정하지 않아 이 문서가 정한 것은 13절(계약 16)과 28절(계약 23)에 모았다. 계약의 글이 고르지 않은 자리에서 구현 꾸러미 S2-N8이 고른 읽기는 31절이다. 13절은 주도 세션이 확인했다: 구현 꾸러미 S1-7이 이대로 구현했고 그 시험이 통과한다(꾸러미 S1-C 결정 18절). 28절은 계약 23의 병합 때 확인한다.

## 2. 공개 표면

파생 trait은 모두 `Clone, Debug, PartialEq, Eq`다. `Tree`, `Digest`, `TypeId`는 `hbs_schema`의 것이고 `ByteRange`는 `hbs_text`의 것이다.

```rust
pub enum TomlError { InvalidUtf8 { valid_up_to: usize },
    Syntax { range: Option<ByteRange>, detail: String, excerpt: Option<Box<Excerpt>> } }   // excerpt: 계약 23(16절)
pub fn parse_toml(bytes: &[u8]) -> Result<Tree, TomlError>;

pub struct InputFile { pub path: PathBuf, pub bytes: Vec<u8>, pub digest: Digest }
pub enum InputError { Read { path: PathBuf, detail: String }, DigestMismatch { path: PathBuf, expected: Digest, actual: Digest },
    PathForm { text: String },
    Limit { path: PathBuf, exceeded: InputLimitExceeded } }   // 꾸러미 FU-LIM: 한도 있는 읽기의 넘은 한도(35절, 끝의 「꾸러미 FU-LIM」)
pub fn read_input(path: &Path, expected: Option<&Digest>) -> Result<InputFile, InputError>;
pub fn resolve_sibling(base_file: &Path, relative: &str) -> Result<PathBuf, InputError>;
pub fn profile_name_of(path: &Path) -> Result<String, InputError>;

pub fn digest(bytes: &[u8]) -> Digest;
pub fn registry_digest(types: &[(TypeId, Digest)]) -> Digest;
```

- 이 절은 계약 16의 표면이다. 계약 16의 `run_input_digest(tests, dut, sim, registry)`(1단계의 실행 입력 다이제스트)는 꾸러미 S2-RF-N 행 r2가 없앴다: `hbs_cli`가 모든 실행을 2단계 적재로 읽은 뒤(S2-N16b) 제품의 소비자가 없었고, 그 글은 1단계의 입력에서 `run_inputs_digest`(29.3절)의 글과 바이트로 같다(단계 전체 검토의 e2e-9, AGENTS 10). 계약 23이 더한 표면은 14절에 있다. `TomlError::Syntax`의 `excerpt`는 계약 23이 더한 멤버다(14.2절).
- `InputError::Limit`은 꾸러미 FU-LIM이 더한 갈래다. 한도 있는 읽기(`read_input_limited`, 사슬의 `read_profile_chain`)가 넘은 한도를 값으로 준다. `read_input`은 한도를 두지 않으므로 이 갈래를 주지 않는다.
- 오류 열거에는 `Display`가 없고, 그래서 `std::error::Error` 구현도 없다. 사용자가 보는 글은 계약 21의 `hbs_cli.md`가 표로 가지고 CLI가 오류 값을 그 표에 대응시킨다(꾸러미 S1-C 결정 6절 5번과 같은 규칙).
- `parse_toml`은 `toml_edit`의 `ImDocument`로 읽는다. 기능은 `parse` 하나이고 넓히지 않는다(OD-39).

## 3. TOML을 트리로 (`parse_toml`)

### 3.1 입력과 오류

1. `bytes`가 UTF-8이 아니면 `InvalidUtf8 { valid_up_to }`다. `valid_up_to`는 `std::str::from_utf8`이 주는 값, 곧 올바른 가장 긴 앞부분의 길이다. 해석기를 부르지 않는다.
2. TOML 1.0으로 읽는다. 맨 앞의 BOM(`EF BB BF`)은 받고 뿌리 표의 범위에 든다. 모든 범위는 `bytes` 안의 위치이고 BOM도 센다. CRLF 줄바꿈은 받는다. 줄바꿈을 바꾸지 않는다.
3. 해석기가 거부한 문서는 `Syntax { range, detail, excerpt }`이다: 문법 오류, 한 표에 두 번 쓴 키, 두 번 정의한 표, 값이자 표인 키, 범위 밖의 정수. `range`는 해석기가 그 잘못의 자리로 준 범위이고, 주지 않으면 `None`이다. `detail`은 해석기의 글 그대로다. 아무도 `detail`에서 뜻을 읽지 않는다. `excerpt`는 `range`의 시작에서의 발췌(16절)이고, `range`가 없거나 그 시작이 글의 자리가 아니면 `None`이다. 부르는 쪽의 오류 열거가 커지지 않도록 상자에 담는다.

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
| 1단계의 실행 입력 다이제스트(`run_inputs_digest`에 프로필 파일 하나, `import`·`procedure`·`listed_dut` 없음. S2-RF-N 앞에는 함수 `run_input_digest`) | 줄 `test <다이제스트>`(테스트 파일마다, 준 순서 = 명령줄 순서), `dut <다이제스트>`, `sim <다이제스트>`(모델이 있을 때만), `registry <레지스트리 다이제스트>`. 줄마다 LF, 이 순서 |

- `registry_digest`는 준 순서에 기대지 않는다. 같은 항목을 두 번 주면 두 줄이다(레지스트리가 겹친 타입을 거부한다, 계약 17). 빈 목록은 빈 바이트의 다이제스트다.
- 바이트 순서는 타입 id의 순서와 다르다: `type supply@10 …`이 `type supply@9 …`보다 앞이다.
- 실행 입력 다이제스트에 모델이 없으면 `sim` 줄이 없다. 빈 줄이나 빈 값을 넣지 않는다.
- 계약 18의 `manifest_sha256`은 레지스트리 다이제스트의 16진수 부분(`Digest::hex()`)이다.
- 계약 26이 더한 둘: 레지스트리 내용 다이제스트(`registry_content_digest`, 29.2절)와 실행 입력 다이제스트의 2단계 줄(`run_inputs_digest`, 29.3절). 위 표의 1단계 글은 `run_inputs_digest`의 1단계 입력의 글이다. 그것만 짓던 1단계의 함수 `run_input_digest`는 꾸러미 S2-RF-N이 없앴다(2절).
- `digest`는 실패하지 않는다. 안에서 만든 글이 다이제스트의 꼴이 아니면 그것은 깨진 내부 불변식이고 `unreachable!`로 멈춘다(ER-5). 그런 글은 만들어지지 않는다.

## 7. 보장

1. `parse_toml`은 실패를 `Err`로 돌려주고 panic하지 않는다. 같은 바이트는 같은 트리를 준다.
2. 트리는 파일의 키 순서를 지키고 모든 키와 값에 범위가 있다(`hbs_schema.md` 10절). 부동소수와 날짜는 쓴 글 그대로이고 수로 쓰이지 않는다.
3. 겹친 키가 든 문서는 거부된다. 값 하나를 골라 읽지 않는다.
4. `read_input`은 정확한 바이트와 그 다이제스트를 돌려주고, 기대한 다이제스트가 다르면 실패한다.
5. 다이제스트는 6절의 바이트에서만 나온다. 같은 입력은 같은 다이제스트다.
6. 어떤 함수도 환경 변수나 설정을 읽지 않는다. S3-CX b의 `save_file`만 요청한 대상 옆 임시 파일을 쓰고 대상을 교체한다(36절). 읽기·해석·경로·다이제스트 함수는 파일을 쓰지 않는다.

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
| 폼 편집을 위한 범위 패치(편집 국소성) | 계약 23(21절). 본문은 S2-N8이 채웠다 |
| 오류의 원문 발췌 | 계약 23(16절). `excerpt`는 진짜 본문이고 `parse_toml`의 `Syntax`에 붙는다. 발췌를 싣는 갈래와 싣지 않는 갈래는 16.1절의 표이고, 사슬, import, 이미지의 갈래의 발췌는 S2-N8이 그 함수의 본문과 함께 채웠다 |
| 팩 발견, 팩 다이제스트, 프로필 사슬, 프로젝트 뿌리 | 계약 23(17~20절). 매니페스트와 프로젝트 파일의 모델은 `hbs_bench.md` 23, 24절 |
| 레지스트리 적재(`load_registry`) | 계약 26이 표면을 더했다(29절). 본문은 S2-N8이 채웠다 |
| 이미지 구간 판독기 | 계약 23(22절). 본문은 S2-N8이 채웠다 |
| 사용자 팩 자리 | 3단계(`hbs_machine_store`, `hbs pack enable`과 함께, 계획 OD-62 (a)) |
| 기술 파일의 내용 | 계약 35. 여기서는 나열된 파일의 바이트와 다이제스트다 |
| 편집기 문서의 읽기와 쓰기 | 계약 45(`hbs_workspace`) |
| 겹친 키의 타입 있는 오류 갈래 | 오지 않는다(3.4절) |

## 10. fixture

계약 16의 행에는 이 크레이트의 fixture 모듈이 없었다. 계약 23의 fixture는 26절이다(기능 `fixtures`는 S2-C1 행 c가 더했다). 계약 16의 시험은 다른 크레이트의 fixture를 dev 의존으로 쓴다: `hbs_schema::fixtures`(`TreeBuilder`, `digest`, `type_id`), `hbs_bench::fixtures`(DUT 파일 넷의 글, 트리, 다이제스트, `duts.txt`), `hbs_script::fixtures`(테스트 파일 여덟의 글과 다이제스트, `tests.txt`), `hbs_catalog::fixtures`(타입 파일), `hbs_record::fixtures`(레지스트리와 실행 입력 다이제스트. dev 의존에 있지만 지금 그것을 쓰는 시험은 없다, 11절), `hbs_testkit::scratch_dir`(파일을 둘 폴더).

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
- `runs.txt`: 레지스트리 다이제스트와 실행 입력 다이제스트가 `registry_digest`와 `run_input_digest`의 결과와 같다는 것은 구현 꾸러미 S1-15가 닫았다(꾸러미 S1-C 결정 16절, S1-7의 요청 1). S1-7의 base에는 `runs.txt`와 그 fixture가 없었다(계약 19는 그 뒤에 병합되었다). `hbs_cli`의 시나리오 시험(`scenarios::real`의 다이제스트 검사. 재생 상대 시나리오를 포함해 아홉)이 `run`이 이 두 함수로 계산해 머리에 쓴 값을 `runs.txt`(`hbs_record::fixtures::TEXT_DIGESTS_RUNS`)의 값과 견주고, 그 값이 가리키는 해시한 글(`fixtures/s1/runs/digest_texts/`)이 머리의 입력으로 지은 글과 같다는 것을 본다(`hbs_cli.md` 16절). 이 크레이트의 시험 가운데 `runs.txt`를 읽는 것은 없다. 세 함수 자체는(S2-RF-N 뒤로 1단계의 실행 입력 다이제스트는 `run_inputs_digest`의 1단계 입력으로) `tests/digests/`의 손으로 계산한 기대값이 본다.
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

## 14. 계약 23: 넓힌 표면

계약 23(꾸러미 S2-C 계획 4절, 부록 B D-2.3)이 더한 표면이다. 파생 trait은 2절과 같다. `ImageFormat`, `FileKind`는 `Copy`도 있다. `AddressRange`는 `hbs_schema`의 것이고 `Patch`는 `hbs_text`의 것이다(범위와 바꿀 글. 문서 서비스가 기존 편집 길로 적용한다). `PackPlace`는 계약 26의 `hbs_catalog::PackPlace`다(`hbs_catalog.md` 23.3절).

```rust
// ---- 발췌 ----
pub const EXCERPT_WIDTH: usize = 160;
pub struct Excerpt { pub line: usize, pub column: usize, pub text: String, pub cut_head: bool, pub cut_tail: bool }
pub fn excerpt(bytes: &[u8], at: ByteRange) -> Option<Excerpt>;                                   // 진짜. 16절
pub fn excerpt_at(bytes: &[u8], offset: usize) -> Option<Excerpt>;                               // 같은 본문, 바이트 자리만 받는다. S3-N3

// ---- 프로필 사슬 ----
pub const PROFILE_CHAIN_MAX: usize = 8;
pub struct ProfileChain { pub files: Vec<InputFile> }                                             // 잎이 먼저
pub enum ChainError { Input(InputError), Toml { path: PathBuf, error: TomlError },
    NotText { path: PathBuf, valid_up_to: usize, excerpt: Option<Box<Excerpt>> },
    Cycle { names: Vec<String>, path: PathBuf, range: ByteRange, excerpt: Option<Box<Excerpt>> },
    TooDeep { limit: usize, path: PathBuf, range: ByteRange, excerpt: Option<Box<Excerpt>> },
    ExtendsForm { path: PathBuf, range: ByteRange, excerpt: Option<Box<Excerpt>> },
    LengthMismatch { expected: usize, read: usize } }
pub fn read_profile_chain(leaf: &Path, expected: &[Digest]) -> Result<ProfileChain, ChainError>;   // 17절

// ---- 프로젝트 뿌리와 팩 자리 ----
pub const PROJECT_FILE: &str = "hbstudio.toml";
pub enum FindProjectError { NotAbsolute, ParentSegment, Read { path: PathBuf, detail: String } }
pub fn find_project(start: &Path) -> Result<Option<PathBuf>, FindProjectError>;                 // 진짜. 18절
pub fn project_pack_place(project: &Path) -> PathBuf;                                            // 진짜. 18절
pub const PLACE_PACKS_MAX: usize = 256;
pub const MANIFEST_BYTES_MAX: u64 = 1 << 20;
pub struct PackPlaces { pub product: Option<PathBuf>, pub user: Option<PathBuf>, pub project: Option<PathBuf> }   // user: S3-CS CS-b
pub struct FoundPack { pub folder: PathBuf, pub manifest: InputFile }
pub enum DiscoveryProblem { Unreadable { place: PackPlace, path: PathBuf, detail: String },
    ManifestMissing { place: PackPlace, folder: PathBuf }, TooMany { place: PackPlace, limit: usize },
    TooLarge { place: PackPlace, path: PathBuf, limit: u64 },
    Linked { place: PackPlace, path: PathBuf },                                                    // Linked: S3-CS CS-b
    NotPinned { place: PackPlace, path: PathBuf }, NotPinnedTooMany { place: PackPlace, limit: usize } }   // S3-CS 수정 회차
pub struct Discovery { pub product: Vec<FoundPack>, pub user: Vec<FoundPack>, pub project: Vec<FoundPack>,
    pub user_unknown: Vec<(TypeName, PathBuf)>,                                                    // S3-CS 수정 회차
    pub problems: Vec<DiscoveryProblem> }                                                          // user: S3-CS CS-b
pub fn discover_packs(places: &PackPlaces, pinned: &[TypeName]) -> Discovery;                     // 19절. pinned: S3-CS 수정 회차
pub fn pack_digest(files: &[(String, Digest)]) -> Digest;                                         // 진짜. 20절

// ---- 범위 패치 ----
pub enum TomlScalar { Text(String), Integer(i128), Bool(bool) }
pub enum PatchError { NoSuchPath, NotAScalar, KeyExists, NotATable, StaleTree }
pub fn patch_set_value(source: &[u8], tree: &Tree, path: &[&str], value: &TomlScalar) -> Result<Patch, PatchError>;   // 21절
pub fn patch_insert_key(source: &[u8], tree: &Tree, table: &[&str], key: &str, value: &TomlScalar) -> Result<Patch, PatchError>;   // 21절
pub fn patch_remove_key(source: &[u8], tree: &Tree, path: &[&str]) -> Result<Patch, PatchError>;   // 21절
pub fn patch_append_table(source: &[u8], tree: &Tree, header: &[&str], entries: &[(String, TomlScalar)]) -> Result<Patch, PatchError>;   // 21절

// ---- 이미지 구간 ----
pub const IMAGE_BYTES_MAX: u64 = 64 << 20;
pub enum ImageFormat { Elf, IntelHex, Binary }
pub struct ImageSegments { pub format: ImageFormat, pub segments: Vec<AddressRange> }
pub enum ImageError { Empty, Malformed { format: ImageFormat, at: u64, detail: String, excerpt: Option<Box<Excerpt>> },
    BaseMissing, TooLarge { limit: u64 },
    FormatUnknown, FormatMismatch { declared: ImageFormat, found: Option<ImageFormat> } }           // 뒤의 둘: S3-CS CS-a
pub fn image_segments(bytes: &[u8], declared: Option<hbs_bench::ImageFormat>, base: Option<u64>)
    -> Result<ImageSegments, ImageError>;                                                          // 22절. declared: S3-CS CS-a

// ---- import 하나, 파일 종류 ----
pub enum ImportRead { File { path: PathBuf, file: InputFile }, Missing, CaseMismatch { on_disk: String },
    NotText { path: PathBuf, valid_up_to: usize, excerpt: Option<Box<Excerpt>> },
    PathForm { text: String }, Unreadable { path: PathBuf, detail: String } }
pub fn read_import(importing_file: &Path, written: &str) -> ImportRead;                           // 23절
#[non_exhaustive] pub enum FileKind { Test, TestCsv, DutProfile, SimModel, Bench, Project, PackManifest, CsvMap, TypeFile, DriverDescriptor, Other }
pub fn kind_of(path: &Path) -> FileKind;                                                          // 진짜. 24절

// ---- 앱 자리 (계약 변경 S2-C4) ----
pub const APP_FOLDER: &str = "hbstudio";  pub const PRODUCT_PACKS: &str = "packs";  pub const USER_PACKS: &str = "packs";
pub enum KnownFolder { RoamingAppData, LocalAppData }                                             // + Copy, Hash
pub struct AppFolders { pub roaming: PathBuf, pub local: PathBuf, pub user_packs: PathBuf }       // user_packs, USER_PACKS: S3-CS CS-b
pub enum AppFolderError { Call { folder: KnownFolder, code: i32, detail: String }, NoCall { folder: KnownFolder } }
pub struct AppPlaces { pub folders: Result<AppFolders, AppFolderError>, pub product_packs: PathBuf }
pub fn app_places(executable: &Path) -> AppPlaces;                                                // 진짜. 30절

// ---- 제품 팩 확인 (계약 변경 S3-CS 행 CS-b) ----
pub struct ExpectedPack { pub id: &'static str, pub version: &'static str, pub digest: &'static str }   // + Copy
pub const PRODUCT_PACK_TABLE: &[ExpectedPack];
pub fn product_state(id: &TypeName, version: &str, digest: Option<&Digest>) -> hbs_catalog::PackState;   // 진짜. 33절
// 꾸러미 CALC-N2가 더함(33.1절): 빌드가 짓는 프로그램을 나열하는 제품 팩
pub struct ExpectedProgramPack { pub id: &'static str, pub version: &'static str, pub programs: &'static [&'static str], pub declarations: &'static str }   // + Copy
pub const PRODUCT_PROGRAM_PACKS: &[ExpectedProgramPack];
pub fn product_digest(id: &TypeName, files: &[(String, Digest)]) -> Option<Digest>;
```

### 14.1 골격 표 (S2-N8이 채웠다)

계약 23의 병합 때 아래 함수는 단계 골격이었다(계획 C-1): 각자의 오류 열거의 `NotInThisStage`를 답했다. 구현 꾸러미 S2-N8이 모두 채웠고 그 갈래들을 없앴다(27절). 이제 모든 함수가 진짜 본문이고 시험이 있다(26.2절, 27절).

| 함수 | 골격의 답이던 것 | 채운 꾸러미 |
|---|---|---|
| `read_profile_chain` | `Err(ChainError::NotInThisStage)` | S2-N8 |
| `discover_packs` | `Discovery { product: [], project: [], problems: [DiscoveryProblem::NotInThisStage] }` | S2-N8 |
| `patch_set_value`, `patch_insert_key`, `patch_remove_key`, `patch_append_table` | `Err(PatchError::NotInThisStage)` | S2-N8 |
| `image_segments` | `Err(ImageError::NotInThisStage)` | S2-N8 |
| `read_import` | `ImportRead::NotInThisStage` | S2-N8 |

처음부터 진짜 본문이던 것: `excerpt`(16절, `parse_toml`의 `Syntax`가 쓴다), `find_project`와 `project_pack_place`(18절), `pack_digest`(20절), `kind_of`(24절), `app_places`(30절, 계약 변경 S2-C4). 계약 16의 함수는 3~6절 그대로다.

### 14.2 모양 바뀜 (W-3)

- `TomlError::Syntax`에 멤버 `excerpt: Option<Box<Excerpt>>`를 더했다. `parse_toml`이 채운다(3.1절 3번). 계약 16의 다른 멤버와 값은 그대로다. 이 멤버를 빠짐없이 짚던 하류의 패턴(`hbs_cli`의 `load.rs`와 `tests/load`, `hbs_simhost`의 `start.rs`)은 `..`을 더했다. 동작은 같다: 둘 다 자기 규칙으로 원문의 줄을 보인다(`hbs_cli.md` 8.2절).
- `InputError`는 바꾸지 않았다: `hbs_cli`가 빠짐없이 `match`한다. 그래서 골격이던 함수는 자기 오류 열거의 `NotInThisStage`를 썼고(S2-N8이 없앴다), 진짜 본문인 `find_project`는 자기 오류 열거 `FindProjectError`를 쓴다(18절. `InputError`에 "절대 경로가 아님"의 갈래를 더하면 같은 `match`가 깨진다).
- (계약 변경 S3-CS 행 CS-b) `PackPlaces`에 `user`, `Discovery`에 `user`, `AppFolders`에 `user_packs`, `DiscoveryProblem`에 `Linked`를 더했다. 넷 다 `#[non_exhaustive]`가 아니다. 이 크레이트 밖의 리터럴은 같은 꾸러미가 맞췄다: `hbs_cli`의 `src/loader.rs`(적재기, 사용자 자리를 준다), `hbs_workspace`의 `src/registry.rs`(앱의 적재기, 사용자 자리를 주지 않는다: `user: None`)와 `src/folders.rs`의 시험 모듈. `DiscoveryProblem`을 이 크레이트 밖에서 가르는 곳은 없다(적재기가 `PlaceProblem`으로 옮긴다).
- (계약 변경 S3-CS 수정 회차, 꾸러미 S3-C 결정 20절) `discover_packs`가 둘째 인자 `pinned`(프로젝트가 `[pack]`으로 고정한 id)를 받고, `DiscoveryProblem`에 `NotPinned`, `NotPinnedTooMany`, `Discovery`에 `user_unknown`을 더했다. `discover_packs`를 부르는 곳은 이 크레이트의 적재기와 시험뿐이다. `hbs_catalog`의 바뀜(`PartProblem::Linked`, `PlaceProblem::{NotPinnedTooMany, PinFitUnknown}`)은 `hbs_catalog.md` 23.14절이다.

## 15. 예제 프로젝트의 이미지 파일

`fixtures/s2/example/build/ecu_a/app.elf`, `build/ecu_b/app.elf`. 바이트를 명시해 손으로 썼다(부록 B D-2.4). 100바이트씩이고 NUL 바이트가 있으므로 gate는 이진 파일로 본다. 두 파일은 96번 바이트 하나만 다르다(`41`과 `42`, `ECU_A`와 `ECU_B`).

| 자리 | 바이트(16진수, 작은 끝) | 뜻 |
|---|---|---|
| 0..16 | `7F 45 4C 46 01 01 01 00 00 00 00 00 00 00 00 00` | ELF, 32비트, 작은 끝, 판 1, OS ABI 0 |
| 16..52 | `02 00`, `28 00`, `01 00 00 00`, `00 00 00 08`, `34 00 00 00`, `00 00 00 00`, `00 00 00 00`, `34 00`, `20 00`, `01 00`, `00 00`, `00 00`, `00 00` | 실행 파일, ARM, 판 1, 진입 `0x08000000`, 프로그램 머리 자리 52, 구역 머리 없음, 플래그 0, 머리 52바이트, 프로그램 머리 32바이트, 하나, 구역 머리 크기와 수와 이름표 0 |
| 52..84 | `01 00 00 00`, `54 00 00 00`, `00 00 00 08`, `00 00 00 08`, `10 00 00 00`, `10 00 00 00`, `05 00 00 00`, `04 00 00 00` | 적재(PT_LOAD), 파일 자리 84, 가상 주소와 물리 주소 `0x08000000`, 파일 크기와 메모리 크기 16, 읽기와 실행, 정렬 4 |
| 84..100 | `00 80 00 20 41 00 00 08 45 43 55 5F 41 00 00 00`(`ecu_b`는 96번이 `42`) | 적재되는 16바이트 |

`image_segments`가 낼 구간(`hbs_files::fixtures::segments_elf_ecu()`): `ImageSegments { format: Elf, segments: [0x08000000 ..= 0x0800000F] }`. 두 프로필의 `flash_regions`(`0x08000000 .. 0x080FFFFF`) 안이다. 이 판독 규칙은 형식에서 끌어냈고 이 PC의 도구 사슬로 확인하지 않았다(계획 L-11). 다이제스트는 `hbs_bench.md` 27.1절의 표다.

## 16. 발췌 (`excerpt`)

`excerpt(bytes, at)`은 `at.start`의 줄과 칸, 그 줄의 글이다(ACC-2.3: "오류에 발췌가 붙는다"). 진짜 본문이다.

`excerpt_at(bytes, offset)`은 같은 본문에 바이트 자리 하나를 준다. `excerpt`는 `at.start`로 이 함수를 부른다. S3-N3의 작은 계약 변경이다: `hbs_machine_store`가 JSON 오류의 발췌를 지을 때 `hbs_text` 의존을 새로 요구하지 않는다. 아래 위치·바이트·자르기 규칙이 그대로 적용된다. 손 기준 `tests/excerpts::an_offset_only_caller_gets_the_same_hand_counted_source_places`는 CRLF 뒤의 한글, 그 스칼라 안의 바이트, 잘못된 UTF-8 바이트와 파일 끝을 확인한다.

- 줄과 칸은 `hbs_text.md` 4.6절의 위치 규칙 그대로다(`hbs_cli.md` 7.3절의 `<줄>:<칸>`이 쓰는 규칙): 줄은 LF나 CRLF로 끝나고 홀로 있는 CR은 내용이다. 줄은 1부터 센다. 칸은 줄의 시작부터 그 바이트까지의 단위 수에 1을 더한 것이다. 맨 앞의 BOM은 세지 않는다(BOM의 앞과 뒤는 둘 다 1칸이고 BOM 안은 자리가 아니다). CRLF의 LF는 CR보다 한 칸 뒤다. 파일 끝이 줄바꿈이면 끝의 자리는 그 뒤의 빈 줄 1칸이다. UTF-8인 글에서는 모든 바이트에서 `TextDocument::position`과 같은 답이다(시험이 모든 자리를 견준다).
- 단위는 유니코드 스칼라 하나, 또는 UTF-8이 아닌 바이트 하나다. UTF-8이 아닌 바이트는 글에 `\xNN`(대문자 16진수 둘)으로 쓴다. `hbs_cli.md` 8.2절이 바이트를 보이는 꼴과 같다.
- `text`는 줄 끝을 뺀 줄의 내용이다. 단위가 `EXCERPT_WIDTH`(160, `hbs_cli.md` 8.2절의 발췌 줄과 같은 폭)를 넘으면 160 단위를 잘라 보인다: 그 바이트의 칸이 가운데에 오도록 하되 줄 안에 머문다. `cut_head`와 `cut_tail`이 어느 쪽을 잘랐는지 말한다. `column`은 자르기 전 줄의 칸이다.
- `None`: `at.start`가 바이트 끝보다 뒤이거나, UTF-8 열의 가운데이거나, BOM의 가운데다. 그 자리를 이름 짓는 칸이 없다.
- 끝 범위(`at.end`)는 보지 않는다.

### 16.1 발췌를 싣는 오류와 싣지 않는 오류

이 크레이트의 오류 가운데 텍스트 파일의 내용에 대한 것은 그 파일과 자리를 이름 짓고 그 자리의 발췌를 싣는다(부록 B D-2.3: "Every `hbs_files` error about the content of a text file carries the excerpt", ACC-2.3). 발췌는 그 파일의 바이트에서 그 자리의 `excerpt`이고, 그 자리가 글의 자리가 아니면(16절의 `None`) `None`이다. 발췌 멤버는 모두 `Option<Box<Excerpt>>`다(28절의 1).

| 싣는 갈래 | 파일 | 자리 |
|---|---|---|
| `TomlError::Syntax` | `parse_toml`에 준 바이트 | `range`의 시작(3.1절 3번) |
| `ChainError::Toml` | `path`. `error`는 언제나 `Syntax`이고 발췌는 그 안에 있다 | `Syntax`의 `range`의 시작 |
| `ChainError::NotText` | `path` | 바이트 `valid_up_to` |
| `ChainError::ExtendsForm` | `path` | 그 `extends` 값(`range`)의 시작 |
| `ChainError::Cycle` | `path`: 사슬에 이미 있는 이름을 `extends`로 쓴 파일 | 그 `extends` 값(`range`)의 시작 |
| `ChainError::TooDeep` | `path`: 사슬의 `PROFILE_CHAIN_MAX`번째 파일 | 파일 하나를 더 이름 짓는 그 `extends` 값(`range`)의 시작 |
| `ImportRead::NotText` | `path` | 바이트 `valid_up_to` |
| `ImageError::Malformed` | 이미지의 바이트. `format`이 `IntelHex`일 때만 싣는다(글이다). ELF는 글이 아니어서 `None`이고 자리는 `at`이 말한다 | 바이트 `at` |

| 싣지 않는 갈래 | 이유 |
|---|---|
| `TomlError::InvalidUtf8 { valid_up_to }` | 계약 16의 모양이다: `hbs_cli`가 이 값을 짓고 `hbs_cli`와 `hbs_simhost`가 멤버를 빠짐없이 짚으므로, 멤버를 더하면 1단계의 하류가 바뀐다(W-1). `parse_toml`은 바이트를 받으므로 부른 쪽이 그 바이트와 자리(`valid_up_to`)를 가진다(`hbs_cli.md` 8.2절이 그 자리와 바이트를 보인다). 이 크레이트가 읽은 파일이면 그 함수의 갈래(`ChainError::NotText`, `ImportRead::NotText`)가 발췌를 싣는다 |
| `InputError::Read`, `ChainError::Input`, `ImportRead::Unreadable`, `DiscoveryProblem::Unreadable`, `FindProjectError::Read` | 읽기의 실패다. 읽은 내용이 없다 |
| `InputError::DigestMismatch` | 바이트 전체의 다이제스트다. 글의 자리가 없다 |
| `InputError::PathForm`, `ImportRead::PathForm` | 부른 쪽이 준 글이다. 그 글이 적힌 파일과 범위는 부른 쪽이 안다(프로필의 `sim` 값은 `hbs_cli.md` 8.2절의 모델 경로 행, import 줄은 `hbs_plan`) |
| `ChainError::LengthMismatch` | 부른 쪽이 준 다이제스트의 수다 |
| `ImportRead::Missing`, `CaseMismatch` | 파일이 없거나 디스크의 이름이 다르다. 내용을 읽지 않았다 |
| `DiscoveryProblem::ManifestMissing`, `TooMany`, `TooLarge` | 없는 파일, 폴더의 수, 바이트의 수다. 발견은 매니페스트의 내용을 보지 않는다(19절). 내용의 지적(폴더 이름과 다른 `id` 포함)은 적재기가 부르는 `decode_manifest`의 진단이다(29.1절) |
| `ImageError::Empty`, `BaseMissing`, `TooLarge`, `FormatUnknown`, `FormatMismatch` | 바이트가 없음, 부른 쪽의 인자, 바이트의 수, 파일 전체의 형식이다(S3-CS CS-a의 둘도 바이트 하나를 가리키지 않는다) |
| `PatchError`의 갈래 | 파일의 오류가 아니라 부른 쪽의 요청(경로, 표, 키, 트리)에 대한 답이다. 바이트와 트리는 부른 쪽의 것이다 |
| `FindProjectError::NotAbsolute`, `ParentSegment` | 부른 쪽이 준 경로의 꼴이다 |
| `AppFolderError`의 갈래 | 파일의 내용이 아니라 known-folder 호출의 실패다(30절) |
| `PartProblem::Missing`, `Unreadable` | 읽기의 실패다. 읽은 내용이 없다 |
| `PlaceProblem`의 갈래 | 발견의 문제를 옮긴 것이다(29.1절의 2): 읽기의 실패, 없는 파일, 폴더의 수, 바이트의 수 |

**적재의 문제**(계약 변경 S2-C4, 꾸러미 S2-C 결정 25절의 F1 길 (a)). `load_registry`가 낸 조각의 문제와 `Registry::build`가 낸 문제(`PartProblem`)는 `hbs_catalog`의 값이다. `hbs_catalog`은 이 크레이트 아래 층의 순수 크레이트라 `Excerpt`를 이름 짓지 못한다. 그래서 파일의 내용에 대한 문제는 발췌 대신 그 파일의 바이트를 싣고, 부르는 쪽이 발췌를 `excerpt(그 바이트, 자리)`로 짓는다(부록 B D-2.3: "findings stay attached to their file with its bytes, so a view can show the excerpt"). 바이트는 문제와 함께 `RegistryProblem::Pack`에 들어가므로 레지스트리만 가진 쪽도 발췌를 짓는다. 발췌의 규칙은 16절 그대로다: `NotToml`의 발췌는 같은 바이트를 `parse_toml`이 읽을 때 `Syntax`가 싣는 발췌와 같다.

| 갈래(`hbs_catalog::PartProblem`) | 바이트 | 자리 |
|---|---|---|
| `Manifest { diagnostics, text }` | `text`: 그 팩의 `pack.toml`, 읽은 그대로 | 진단마다 그 범위의 시작 |
| `NotToml { file, range, detail, text }` | `text`: `file`(매니페스트나 타입 파일), 읽은 그대로. UTF-8이다 | `range`의 시작. `range`가 `None`이면(해석기가 자리를 주지 않았다) 발췌가 없다 |
| `NotText { file, valid_up_to, bytes }` | `bytes`: `file`(매니페스트, 타입 파일, 명령 파일), 읽은 그대로 | 바이트 `valid_up_to` |
| `Findings { file, diagnostics, text }` | `text`: `file`(타입 파일이나 명령 파일). `build`가 조각의 `TypeFilePart::text`나 `GroupFilePart::text`를 싣는다 | 진단마다 그 범위의 시작 |

- 내용의 문제가 없는 매니페스트의 바이트는 조각에 없다: 그 바이트의 범위를 이름 짓는 문제가 없다. 타입 파일의 바이트는 문제가 없어도 조각(`TypeFilePart::text`)에 있다: 그 파일의 복호는 `build`가 하고, 그 지적의 바이트를 거기서 싣는다(`hbs_catalog.md` 23.4절의 6).
- `build`의 다른 문제(`TwinNoneOutsideProduct`, `GroupNotDefinedOnce`, …)는 파일의 내용의 범위를 싣지 않는다. 앞의 것은 타입 하나, 뒤의 것은 줄 번호다(`hbs_catalog.md` 23.4절).

## 17. 프로필 사슬 (`read_profile_chain`)

`read_profile_chain(leaf, expected)`은 잎 파일을 읽고, `extends`를 읽을 만큼만 해석하고, 그 파일 옆의 `<이름>.dut.toml`을 읽고, `extends`가 없는 파일까지 되풀이한다(OD-15 (a)). 사슬을 프로필 하나로 푸는 것은 `hbs_bench::resolve_profile`(`hbs_bench.md` 17절)이다.

- `extends`: 뿌리의 글이고 이름이다. 그 밖(글이 아닌 값, 이름이 아닌 글)은 `ExtendsForm { path, range, excerpt }`이고 `range`는 그 값의 범위다. 파일의 바이트가 UTF-8이 아니면 `NotText { path, valid_up_to, excerpt }`(`valid_up_to`는 `parse_toml`의 `InvalidUtf8`의 값), UTF-8이지만 TOML이 아니면 `Toml { path, error }`이고 `error`는 `Syntax`다.
- 같은 이름이 또 나오면 `Cycle { names, path, range, excerpt }`다. `names`는 사슬의 이름이 차례대로, 되풀이된 이름이 마지막이다(`ecu_a`가 `ecu_a`를 물려받으면 `[ecu_a, ecu_a]`). `path`는 그 이름을 `extends`로 쓴 파일, `range`는 그 값의 범위다.
- 한도: 사슬이 `PROFILE_CHAIN_MAX`(8)개의 파일을 가졌고 마지막 파일의 `extends`가 하나를 더 이름 지으면 `TooDeep { limit: 8, path, range, excerpt }`이고 `path`는 그 마지막 파일, `range`는 그 `extends` 값의 범위다. 그 이름이 사슬에 이미 있으면 `TooDeep`이 아니라 `Cycle`이다: 되풀이를 먼저 본다.
- 발췌는 16.1절의 표다. 부른 쪽은 조상 파일의 바이트를 갖지 않으므로 오류가 발췌를 싣는다.
- 읽기는 `read_input`의 규칙이다. 없는 파일, 읽지 못하는 파일은 `Input(Read)`다.
- `expected`가 비어 있지 않으면 파일마다의 다이제스트(잎이 먼저, HB-20)다. 다르면 `Input(DigestMismatch)`, 수가 사슬의 파일 수와 다르면 `LengthMismatch`다.
- 사슬의 모든 파일이 실행의 입력이다: 실행 입력 다이제스트에는 파일마다 `dut` 줄 하나(잎이 먼저, 줄의 글은 계약 26), 기록의 `inputs`에는 파일마다 종류 `dut`의 항목 하나, 시뮬레이터에는 파일마다 `--input dut` 하나다(OD-47 (a), 계약 50).

## 18. 프로젝트 뿌리와 팩 자리 (`find_project`, `project_pack_place`)

- `find_project(start)`: `start`의 폴더부터 뿌리 쪽으로 가며 `hbstudio.toml`이라는 이름의 파일이 든 첫 폴더다. `Ok(None)`은 값이다: 프로젝트가 없으므로 프로젝트 팩 자리도 고정도 없다. 진짜 본문이다.
  - `start`는 `..` 조각이 없는 절대 경로다. 부르는 쪽이 그렇게 만들어 넘긴다(계약 50의 적재기). 아니면 아무것도 보지 않고 거절한다: 같은 파일의 프로젝트가 현재 폴더나 경로를 쓴 꼴에 따라 달라지지 않게 하려는 것이다.
    - 절대 경로가 아니면(`Path::is_absolute`가 거짓) `Err(NotAbsolute)`다: 현재 폴더에 기대는 경로(`tests\boot.hbt`, 빈 경로), 현재 드라이브의 뿌리에 기대는 경로(`\x\t.hbt`), 드라이브의 현재 폴더에 기대는 경로(`C:x.hbt`). `hbs_workspace`의 `NotAbsolute`("절대 경로가 아님")와 같은 뜻이다. 이것을 먼저 본다(`..\t.hbt`도 `NotAbsolute`다).
    - 조각 가운데 `..`가 있으면 `Err(ParentSegment)`다: 글의 위 폴더가 디스크의 위 폴더가 아닐 수 있다. `<s>\p\x\..\..\q\t.hbt`를 글대로 걸으면 `q`의 위가 아닌 `<s>\p`를 지난다.
  - 그 밖에는 경로를 준 그대로 걷는다: 정규화하지 않고, 대소문자를 바꾸지 않고, 링크를 풀지 않는다. 걸음 수는 경로의 조각 수가 한정한다.
  - 그 이름의 항목이 파일이 아니면(폴더) 프로젝트 파일이 아니고 위로 계속 간다. 파일이 있는지 보는 동안 "없음" 말고 다른 실패가 나면 `Err(Read { path: 본 경로, detail })`이다. `detail`은 시스템의 글 그대로다(계약이 아니다).
  - 환경 변수와 설정을 읽지 않는다. 그 파일이 복호되는지는 말하지 않는다.
- `project_pack_place(project)`: `<project>\.hbstudio\packs`. 경로를 짓기만 하고 찾아보지 않는다. 두 적재기(`hbs_cli`, `hbs_workspace`)가 한 철자를 쓰게 하려는 것이다. 진짜 본문이다. 폴더 이름 둘은 `hbs_schema::next_step::PROJECT_PACKS`에서 읽는다(꾸러미 PKG-HINT-G): 팩 거부의 다음 할 일과 팩 관리자가 이 자리를 같은 철자로 적는다.
- 시험의 제품 자리는 `hbs_files::fixtures::product_place()`이고(계획 W-5), 예제 프로젝트의 폴더는 `hbs_files::fixtures::example_project()`다(26절). 폴더 fixture 셋은 `..` 조각이 없는 절대 경로다.

## 19. 팩 발견 (S2-N8 뒤의 `discover_packs`. 사용자 자리와 링크는 계약 변경 S3-CS 행 CS-b)

자리는 부르는 쪽이 준다: 제품 `<설치>\packs\`, 사용자 `<로컬 앱 데이터>\hbstudio\packs\`(30절의 `AppFolders::user_packs`), 프로젝트 `<프로젝트>\.hbstudio\packs\`(설계 4). `None`은 "그런 자리를 주지 않았다"이고 아무것도 찾지 않으며 폴더를 짐작하지 않는다. 2단계에는 사용자 자리를 읽지 않았고(계획 OD-62 (a)) `PackPlaces`에 그 멤버가 없었다. 3단계에는 `user`를 받으면 읽는다(N 계획 OD-12 (a), ADR 0032 H). 주지 않은 사용자 자리는 `load_registry`가 읽지 않았다고 말한다(29.1절의 1).

- 모양: 제품 자리와 프로젝트 자리는 `<자리>\<팩 id>\pack.toml`, 사용자 자리는 `<자리>\<팩 id>\<판>\pack.toml`(두 층, 설계 4장 "위치"). 팩 폴더마다 매니페스트를 정확한 바이트로 읽는다(`FoundPack`, `folder`는 사용자 자리에서 `<자리>\<팩 id>\<판>`). 목록은 자리마다 폴더 이름의 바이트 순서다(사용자 자리는 id 폴더, 그다음 판 폴더). 판 폴더의 이름은 판으로 읽지 않는다: 판은 매니페스트가 말한다(AGENTS 2의 1).
- **사용자 자리의 고정한 id**(계약 변경 S3-CS 수정 회차, 검토 F3·F4). `discover_packs(places, pinned)`의 `pinned`는 프로젝트가 `[pack]`으로 고정한 id다(프로젝트 파일이 없으면 없다). 사용자 자리에서는 고정한 id마다 그 폴더 `<자리>\<id>`를 id로 바로 찾는다(자리를 나열해 찾지 않는다): 그래서 고정하지 않은 항목이 몇 개든 고정한 팩을 가리지 않는다. 찾은 폴더는 디스크의 이름이 그 id와 바이트로 같을 때만 그 id의 폴더다: 대소문자를 가리지 않는 시스템은 `Beta`를 `beta`로도 찾으므로, 그 폴더(링크가 아니다)의 시스템 경로(`fs::canonicalize`)의 마지막 이름을 id와 바이트로 견준다(이름은 대소문자를 가린다, ADR 0032 H). 다르면 그 id의 폴더가 없고, 그 폴더는 아래의 고정하지 않은 항목이다. 고정한 id의 판 폴더가 팩이다. 차례는 id의 바이트 차례, 그 안에서 판 폴더의 바이트 차례다.
- **고정하지 않은 항목.** 사용자 자리의 그 밖의 항목(이름이 고정한 id가 아닌 폴더, 링크, 읽지 못한 항목)과 그런 폴더의 항목은 들여다보지 않는다: 판 폴더마다 `NotPinned { place: User, path: <자리>\<id>\<판> }`, 링크는 `Linked`, 읽지 못한 것은 `Unreadable`이고, 모두 경로 차례다. 매니페스트를 읽지 않으므로 `pack.toml`이 없는 판 폴더도 `NotPinned`다. 그 문제들은 고정한 쪽의 문제 다음이다.
- **판을 알 수 없는 폴더**(계약 변경 S3-CS 수정 회차, 검토 C4, 꾸러미 S3-C 결정 20절). 고정한 id의 폴더 가운데 판을 읽지 못한 것은 그 문제와 함께 `Discovery::user_unknown`에 `(id, 경로)`로 든다: `pack.toml`이 없거나 파일이 아니거나 링크이거나 한도보다 크거나 읽지 못한 판 폴더, 링크이거나 종류를 읽지 못한 항목, 링크이거나 나열하지 못한 id 폴더 자체. 자리 자체가 링크이거나 고정한 쪽이 `TooMany`이면 고정한 id마다 `(id, <자리>\<id>)`다. 그 고정이 그 폴더에 맞는지는 모르는 값이다(AGENTS 2의 2): 적재기가 `PlaceProblem::PinFitUnknown`으로 옮기고(29.1절의 5) 그 고정은 아무것도 고르지 않는다(`hbs_catalog.md` 23.4절 2).
- 차례: 제품 자리, 사용자 자리, 프로젝트 자리. 자리 안의 문제는 경로 차례다(시스템이 나열하는 차례에 기대지 않는다). 사용자 자리 안에서는 고정한 쪽의 문제가 먼저, 고정하지 않은 쪽이 다음이다. 문제마다 그것을 만난 자리(`place`: `PackPlace::Product`, `User`, `Project`)를 싣는다. 적재기는 경로를 보지 않고 문제를 그 자리로 옮긴다(29.1절). 같은 경로나 겹친 경로를 두 자리로 주어도 문제는 그것을 만난 자리의 것이다.
- 제품 자리의 폴더에 `pack.toml`이 없으면 `ManifestMissing { place: Product, folder }`다: 설치된 제품의 std 매니페스트가 없으면 그렇다고 말해야 한다(AGENTS 2의 2번과 6번). 사용자 자리에서 고정한 id의 판 폴더도 같다(`ManifestMissing { place: User, folder: <판 폴더> }`, 판을 알 수 없는 폴더이기도 하다): 그 자리는 설치하는 자리다. 프로젝트 자리에서 그런 폴더는 팩이 아니고 문제도 아니다. 폴더도 링크도 아닌 항목(파일)은 보지 않는다. 사용자 자리의 id 폴더 안의 `pack.toml`은 팩이 아니다(`<id>\<판>`이 아니다).
- **링크**(꾸러미 S2-C 결정 55절의 2, 계약 변경 S3-CS 수정 회차의 검토 F2). 자리의 폴더 자체, 자리 안의 항목, 사용자 자리의 id 폴더(고정한 id의 그 이름으로 찾은 폴더 자체도)와 그 안의 항목, 팩 폴더의 `pack.toml`이 링크(junction이나 심볼릭 링크. 폴더를 가리키든 파일을 가리키든, 따라가지 않고 묻는 `DirEntry::file_type`과 `fs::symlink_metadata`의 `is_symlink`)이면 따라가지 않고 `Linked { place, path }` 하나다: 따라가면 자리 밖을 읽는다(25.1절의 2). 2단계에는 말없이 넘겼다. 자리의 폴더가 링크이면 그 자리에서는 아무것도 읽지 않는다. 링크를 폴더로 보지 않으므로 그 안은 읽지 않는다. 팩 폴더 안에서 나열된 파일의 경로에 놓인 링크는 적재기가 본다(29.1절의 3, `PartProblem::Linked`). 준 자리의 경로에서 자리의 폴더보다 위(조상)는 부르는 쪽이 준 그대로이고 시스템이 푸는 대로 읽는다: 그 위의 링크는 이 크레이트가 묻지 않는다.
- **없는 사용자 자리.** 사용자 자리 폴더가 없으면(목록이 `NotFound`) 팩이 없는 자리이고 문제가 아니다: 사용자 팩을 하나도 놓지 않은 PC의 답이다(1·2단계 기준이 그 답이다). 제품 자리와 프로젝트 자리는 그대로다(없는 제품 자리는 `Unreadable`이다. 프로젝트 자리는 부르는 쪽이 있을 때만 준다).
- 읽지 못하거나 해석하지 못하는 매니페스트는 문제가 있는 팩이지 없는 팩이 아니다. 발견은 매니페스트의 내용을 보지 않는다: TOML로 읽지 않고, `id`를 폴더 이름과 견주지 않는다. 폴더 이름은 `id`와 같아야 한다는 규칙(설계 4)의 주인은 매니페스트의 복호다: 적재기가 `hbs_bench::decode_manifest(트리, Some(폴더 이름))`으로 부르고, 다르면 `id` 값의 범위에 `name-mismatch`다(`hbs_bench.md` 24절, 29.1절). 한 규칙을 두 곳이 보면 한 잘못이 두 번 보인다.
- 한도(계약 변경 S3-CS 수정 회차, 검토 F3·F4): 자리마다 세는 항목(폴더, 링크, 읽지 못한 항목. 파일은 세지 않는다) `PLACE_PACKS_MAX`(256)개. 사용자 자리는 고정한 id의 판 폴더(와 그 id 폴더 안의 링크, 읽지 못한 항목)를 모든 고정한 id에 걸쳐 함께 세고, 그와 따로 고정하지 않은 항목(그 폴더와 그 안의 항목을 함께)을 센다. 한도를 넘는 첫 항목에서 나열을 멈춘다(일의 양도 한도로 묶인다). 넘으면 제품·프로젝트 자리와 사용자 자리의 고정한 쪽은 `TooMany { place, limit }` 하나이고 그 자리의 팩도 그 자리의 다른 문제도 없다(사용자 자리는 고정한 id마다 판을 알 수 없다). 고정하지 않은 쪽은 `NotPinnedTooMany { place: User, limit }` 하나이고 그 항목을 하나씩 들지 않는다: 고정한 팩은 그대로다. 매니페스트마다 `MANIFEST_BYTES_MAX`(1 MiB), 넘으면 `TooLarge { place, path, limit }`. 말없이 자르지 않는다.
- 자리나 폴더를 나열하지 못하거나 매니페스트를 읽지 못하면 `Unreadable { place, path, detail }`이다. 주지 않은 자리는 문제가 아니다.
- 발견의 문제는 어느 것도 파일의 내용에 대한 것이 아니어서 발췌가 없다(16.1절).
- 두 자리에 같은 id가 있을 때: 팩 다이제스트(20절)가 다르면 충돌이고 어느 쪽도 고르지 않는다. 같으면 팩 하나이고 두 자리를 다 든다. 다이제스트는 나열된 파일을 다 읽어야 나오므로 이 판단은 `load_registry`의 것이다(계약 26의 `PackConflict`). 발견은 두 자리의 목록을 따로 준다.
- 프로세스를 띄우지 않고, 아무것도 쓰지 않고, 준 자리 아래만 읽는다(자리의 폴더부터 링크를 따라가지 않는다). 고정한 id의 폴더 이름을 보려고 그 폴더의 시스템 경로를 묻는다.

## 20. 팩 다이제스트 (`pack_digest`)

팩 다이제스트는 나열된 파일의 줄 `file <경로> <파일 다이제스트>`와 LF를 바이트 순서로 정렬해 이은 UTF-8 글의 SHA-256이다(계획 3.5절). 진짜 본문이다.

- `<경로>`는 매니페스트의 `files`에 쓴 그대로다(`/`, 빈칸과 한글 포함). 부르는 쪽은 매니페스트의 경로 규칙을 지난 나열된 경로만 준다(줄바꿈이 없다, `hbs_bench.md` 24절).
- 준 차례에 기대지 않는다. 같은 항목을 두 번 주면 두 줄이다. 빈 목록은 빈 바이트의 다이제스트다.
- 다이제스트는 나열된 파일을 덮고, 나열되지 않은 파일(인터프리터 패키지, 벤더 라이브러리)은 덮지 않는다(설계 4).
- 레지스트리 내용 다이제스트(`pack <id> <version> <팩 다이제스트>`, `pin ...`)와 실행 입력 다이제스트의 줄은 계약 26의 것이다.

시험의 기대값(손으로 쓴 글을 임시 파일에 써서 Git Bash의 `sha256sum`과 `Get-FileHash -Algorithm SHA256`으로 계산했고 같았다. `<64 x>`는 글자 `x` 64개, 줄마다 LF):

| 해시한 글 | sha256 |
|---|---|
| `file pack.toml sha256:<64 a>` | `d9e01cdb47368f1e61f1ad43694468a3786233d6ca4a14fe926ad065f3d4fc0b` |
| `file pack.toml sha256:<64 a>`, `file types/x.type.toml sha256:<64 b>` | `026b3c541a6d734dee744f656ca6ae4f42c8894e1e5a6829a2dbf92dab18173b` |
| `file a b.txt sha256:<64 a>`, `file 한글/파일.txt sha256:<64 b>` | `6adcc22ff8539d8cdc08f1e9115f7b4a8cf259cf278fc3dde27eade3bb73b96d` |
| 팩 `acme.relay8`: `file pack.toml sha256:e851b10f…ee31d`, `file relay8.driver.toml sha256:80751903…ff09f`(`example.txt`의 값) | `fb83c270307ec430c5da10dc8524d5acae4818cc004d8c4bf8d6e6c522563e05` |

## 21. 범위 패치 (S2-N8 뒤의 `patch_*`, OD-17)

편집은 문서의 바이트 범위 하나를 바꾸는 패치 하나다. 해석기는 읽기만 한다(O4). 함수마다 `source` 안의 범위 하나를 가진 패치 하나를 돌려준다. 패치를 적용하면 범위 밖의 바이트는 하나도 바뀌지 않는다.

| 연산 | 범위와 바꿀 글 |
|---|---|
| `patch_set_value(path, value)` | 그 키의 값 토큰(따옴표 포함)만. 줄의 다른 것은 아니다 |
| `patch_insert_key(table, key, value)` | 그 표의 몸의 마지막 줄 끝의 빈 범위. 바꿀 글은 그 파일의 줄바꿈 하나(LF 또는 CRLF, 그 줄의 것)와 `key = value` |
| `patch_remove_key(path)` | 그 항목의 줄 전체(여러 줄이면 모두)와 줄바꿈 하나 |
| `patch_append_table(header, entries)` | 파일 끝의 빈 범위. 바꿀 글은 `[<머리>]`와 항목들이고 줄바꿈은 파일의 것이다 |

- 값은 TOML이 요구하는 탈출을 한 기본 글, 십진 정수, `true`나 `false`로 쓴다.
- `source`에 속하지 않는 트리(바이트 밖의 범위, 키의 범위에 그 키가 아닌 바이트)는 `StaleTree`다.
- 점 키나 인라인 표 안에서 정의한 키는 토큰이 있는 곳에서 같은 규칙으로 고친다. 다른 꼴을 다시 써야 하는 연산(인라인 표 안에 넣기)은 `NotAScalar`나 `NotATable`이고 부르는 쪽은 "여기서는 고칠 수 없음"을 보인다: 제품은 편집을 하려고 파일을 다시 꾸미지 않는다.
- 없는 경로는 `NoSuchPath`, 이미 있는 키를 넣으면 `KeyExists`다.
- **줄 끝과 뿌리 표의 규칙**(계약 변경 S2-C4, 꾸러미 S2-CG 결정 21절의 2. 본문은 S2-N8). 문서의 줄바꿈은 줄바꿈이 있는 첫 줄의 것(LF 또는 CRLF)이고, 줄바꿈이 있는 줄이 없으면 LF다.
  - (a) 빈 문서(파일이 없거나 바이트가 없다)에 넣기(`patch_insert_key`)는 `<key> = <value>`와 LF다.
  - (b) 줄바꿈이 없는 마지막 줄 뒤에 넣기는 문서의 줄바꿈을 먼저 쓰고, 새 줄에는 줄바꿈을 붙이지 않는다: 파일은 "끝 줄바꿈 없음"을 지킨다.
  - (c) 줄바꿈이 없는 마지막 줄을 지우기(`patch_remove_key`)는 그 줄과 그 앞의 줄바꿈 하나를 지운다. 그 앞 줄이 빈 줄이면 결과는 줄바꿈으로 끝난다(31절의 17, 꾸러미 S2-C 결정 32절의 4). 하나뿐인 줄을 지우면 빈 문서가 남는다.
  - (d) 뿌리 표의 몸의 마지막 줄은 그 마지막 키/값 줄(같은 줄의 주석 포함)이다. 새 뿌리 키는 바로 그 뒤에 들고, 그 뒤의 주석, 빈 줄, 첫 표 머리는 아래에 남는다. 뿌리의 키/값 줄이 없으면 새 키는 첫 표 머리 바로 앞에 들고(새 줄 뒤에 문서의 줄바꿈), 표 머리도 없으면 문서의 끝에 든다((a), (b)).
- 국소성 속성(ACC-2.3): 계약 23의 모든 스키마(프로필, 벤치, 매니페스트, 프로젝트, 시뮬레이션 모델, 타입 파일)와 닿는 모든 스칼라 경로에서, 패치를 적용한 결과의 `parse_toml`은 대상 말고는 옛 트리와 같고, 패치 뒤의 범위는 모두 길이의 차이만큼 옮겨지며, BOM과 패치 밖의 모든 줄바꿈은 바이트가 같다.

## 22. 이미지 구간 (S2-N8 뒤의 `image_segments`, OD-17. 형식의 규칙은 계약 변경 S3-CS 행 CS-a)

ELF와 Intel HEX는 내용으로 알아본다. 파일 이름은 보지 않는다(설계 7: "읽지 못하는 형식은 거부한다"). 원시 이진은 프로필의 `[image]` 항목이 이진을 선언하고(`format = "binary"`, `hbs_bench.md` 31.5절의 `Image::format`) `base`를 줄 때만 읽는다(설계 7장 "가드와 한계", N 계획 OD-34 (a), 관문 I8). 부르는 쪽은 그 항목의 `format`과 `base`를 그대로 준다(`hbs_cli` 적재의 A9, `hbs_cli.md` 20.4절).

- 빈 바이트는 `Empty`다: 범위로 이름 지을 바이트가 없다. `IMAGE_BYTES_MAX`(64 MiB)를 넘으면 `TooLarge`. 둘 다 형식보다 먼저다.
- **내용의 형식.** `7F 45 4C 46`으로 시작하면 ELF, 첫 공백 아닌 바이트가 `:`이면 Intel HEX, 둘 다 아니면 "알아본 형식 없음"이다.
- **선언과 내용.** 선언이 없으면(`None`) ELF와 Intel HEX는 그 형식으로 읽고, 알아본 형식이 없으면 `FormatUnknown`이다(`base`가 있어도. 설계 7장의 이유 `format_unknown`): 깨진 ELF(마법 수가 없는 것)를 원시 이진으로 읽는 길이 없다. 선언이 `elf`나 `ihex`면 내용이 그 형식일 때만 그 형식으로 읽는다. 선언이 `binary`면 알아본 형식이 없을 때만 원시 이진으로 읽는다(`base`가 없으면 `BaseMissing`). 그 밖은 모두 `FormatMismatch { declared, found }`이고 `found`는 내용의 형식(알아본 것이 없으면 `None`)이다. 어느 거부에도 구간은 없다.
- 선언한 형식의 값은 이 크레이트의 `ImageFormat`으로 옮겨 싣는다(`hbs_bench::ImageFormat`의 `Elf`, `IntelHex`, `Binary`가 이 크레이트의 같은 이름이다). bench의 타입은 프로필에 선언한 형식, 이 크레이트의 타입은 관찰한 형식과 파일 오류의 값이다. 닫힌 세 형식은 `hbs_bench.md` 31.5절과 같은 목록이며 경계 `image_segments`에서 일대일로 옮긴다. 목록을 넓히면 양쪽을 함께 넓힌다. 두 타입을 합치지 않아 선언/관찰의 구별과 기존 공개 호출을 유지한다(S3-CB F1).
- `7F 45 4C 46`으로 시작하면 ELF다: 32비트와 64비트, 두 바이트 순서. 형식이 `load`이고 파일 크기가 0보다 큰 프로그램 머리마다 구간 하나: 처음은 물리 주소, 끝은 `처음 + 파일 크기 - 1`이다. 머리가 짧거나 표가 파일 밖이거나 끝이 `u64`를 넘으면 `Malformed`.
- 첫 공백 아닌 바이트가 `:`인 글은 Intel HEX다: 레코드 형식 00, 01, 02, 04를 읽고 03과 05는 읽고 버린다. 체크섬은 모두 본다. 이어진 데이터는 구간 하나로 합친다. 끝 레코드가 없으면 `Malformed`.
- 이진으로 읽는 파일(위의 규칙대로 선언된 것)은 `base`가 필요하다(없으면 `BaseMissing`): 구간 하나 `base ..= base + 길이 - 1`. 끝이 `u64`를 넘으면 `Malformed`. ELF와 HEX에 준 `base`는 쓰지 않는다.
- 구간은 주소 순으로 정렬한다. 겹치는 구간은 `Malformed`다. `Malformed`의 `at`은 잘못이 있는 바이트의 자리다. `excerpt`는 Intel HEX(글)이면 바이트 `at`의 발췌이고, ELF는 글이 아니어서 `None`이다(16.1절).
- 구간은 `hbs_schema::AddressRange`(양 끝 포함)다. 계획은 그것을 `flash_regions`와 견준다(계약 25). 판독이 이미지가 대상에 맞는다는 것을 증명하지 않는다.

## 23. import 하나 (S2-N8 뒤의 `read_import`)

`read_import(importing_file, written)`은 테스트 파일의 `import` 하나다(설계 6.3, 6.8). 경로 규칙과 읽기만 한다. `.hbt`를 해석하지 않는다. import된 파일의 import를 따라가고, 파일 수를 제한하고, 순환을 알리는 것은 `hbs_plan::close_imports`(계약 25)이고, 적재기가 이 함수로 읽개를 만든다(작업공간은 열린 문서의 버퍼를 대신 준다).

| 경우 | 답 |
|---|---|
| `written`이 `resolve_sibling`의 꼴이 아니다(`\`, 앞의 `/`, `:`, 빈 조각) | `PathForm { text: written }` |
| 그 경로에 파일이 없다 | `Missing` |
| 파일이 있지만 디스크의 이름과 대소문자가 다르다 | `CaseMismatch { on_disk }`. 대소문자는 경로의 조각마다 디스크의 이름과 견준다 |
| 바이트가 UTF-8이 아니다 | `NotText { path, valid_up_to, excerpt }`. `valid_up_to`는 UTF-8인 가장 긴 앞부분의 길이(3.1절 1번과 같다), `excerpt`는 그 바이트의 발췌다(16.1절) |
| 있지만 읽지 못한다 | `Unreadable { path, detail }` |
| 그 밖 | `File { path, file }`. `file`은 `read_input`의 결과다 |

## 24. 파일 종류 (`kind_of`)

마지막 경로 조각(파일 이름)으로만 정한다. 디스크를 보지 않는다. 진짜 본문이다.

| 파일 이름 | `FileKind` |
|---|---|
| `hbstudio.toml` | `Project` |
| `pack.toml` | `PackManifest` |
| `*.hbt` | `Test` |
| `*.csv` | `TestCsv` |
| `csv-map.toml` | `CsvMap` |
| `*.dut.toml` | `DutProfile` |
| `*.sim.toml` | `SimModel` |
| `*.bench.toml` | `Bench` |
| `*.type.toml` | `TypeFile` |
| 그 밖, 파일 이름이 없는 경로, 유니코드가 아닌 이름 | `Other` |

- 이름과 끝맺음은 대소문자까지 정확히 같아야 한다. `*`는 비지 않은 이름이다(`.hbt`만인 이름은 `Other`). 종류를 짐작하지 않는다.

## 25. 보장과 가정하면 안 되는 것 (계약 23)

### 25.1 보장

1. 7절의 보장이 그대로다. 어떤 함수도 환경 변수, 설정, 레지스트리 키를 읽지 않는다. 쓰기는 S3-CX b의 `save_file`(36절)뿐이고 다른 함수는 아무것도 쓰지 않는다. 앱 자리(30절)는 Windows의 known-folder 호출 하나를 부르고, 그 호출이 OS 안에서 무엇을 읽는지는 OS의 일이다.
2. 발견과 적재는 준 자리와 나열된 파일만 읽는다. 문제는 결과 안의 값이고 건너뛴 팩이 아니다.
3. `excerpt`의 줄과 칸은 `hbs_text`의 위치 규칙과 같다. 자리가 아닌 바이트에 칸을 지어내지 않는다.
4. `find_project`는 준 경로만 걷는다. 절대 경로가 아니거나 `..` 조각이 있는 경로는 아무것도 보지 않고 거절한다(`NotAbsolute`, `ParentSegment`): 답이 현재 폴더나 경로를 쓴 꼴에 기대지 않는다. `Ok(None)`은 "프로젝트 없음"이라는 값이다.
5. 패치 밖의 바이트는 바뀌지 않는다. 제품은 편집을 하려고 파일을 다시 꾸미지 않는다.
6. 이미지 형식을 짐작하지 않는다.
7. 텍스트 파일의 내용에 대한 오류는 그 파일과 자리와 발췌를 싣는다. 싣지 않는 갈래와 그 이유는 16.1절의 표다.
8. 발견의 문제는 저마다 그것을 만난 자리를 싣는다.
9. 앱 자리는 폴더를 만들지 않고, 호출이 실패하면 다른 폴더를 세우지 않는다: 실패가 답이다(30절).

### 25.2 호출자가 가정하면 안 되는 것

- 찾은 팩이 허용되었거나 믿을 만하다. 매니페스트가 복호된다.
- 팩 다이제스트가 나열되지 않은 파일을 덮는다.
- 패치가 문서를 스키마에 맞게 둔다(부르는 쪽이 다시 복호한다).
- `image_segments`가 이미지가 대상에 맞는다는 것을 증명한다(계획이 `flash_regions`와 견준다).
- `find_project`가 폴더를 돌려주면 그 프로젝트 파일이 복호된다.
- `find_project`가 상대 경로나 `..`가 든 경로를 받아 준다. 부르는 쪽은 `..` 조각이 없는 절대 경로를 넘긴다(계약 50의 적재기가 경로를 절대 경로로 만든다). 돌려준 폴더는 준 경로의 앞부분이고 정규화하지 않은 글이다.
- 발견이 매니페스트의 `id`와 폴더 이름을 견준다(견주는 것은 적재기의 매니페스트 복호다, 19절).
- `kind_of`의 답이 그 파일의 내용에 대해 무엇을 말한다.
- 사용자 팩 자리가 비어 있다(읽지 않았다는 것과 비었다는 것은 다르다, 19절).

## 26. fixture와 시험 (계약 23)

### 26.1 `hbs_files::fixtures`

기능 `fixtures` 뒤에 있다. 손으로 만든 값만 돌려준다.

| 이름 | 돌려주는 것 |
|---|---|
| `product_place()` | 시험의 제품 자리: 이 저장소의 `packs`(계획 W-5. 전환 꾸러미 S2-CX 전까지는 옮겨 둔 자리 `fixtures/s2/packs`였다, 계획 L-8). 이 크레이트의 매니페스트 폴더에서 부모를 두 번 올라 짓는다: `..` 조각이 없는 절대 경로다(아래 둘도 같다) |
| `example_project()` | 예제 프로젝트의 폴더: 이 저장소의 `fixtures/s2/example`. 쓰는 시험은 먼저 임시 폴더에 옮긴다 |
| `demo_project()` | 데모 프로젝트의 폴더(계약 30): 이 저장소의 `fixtures/s2/demo`. 그 프로젝트 자리에 팩 `demo`가 있다([`demo-pack.md`](demo-pack.md)). 쓰는 시험은 먼저 임시 폴더에 옮긴다 |
| `ELF_ECU_A`, `ELF_ECU_B` | 두 이미지의 바이트(`include_bytes!`, 15절) |
| `digest_elf_ecu_a()`, `digest_elf_ecu_b()` | 두 이미지의 다이제스트(`example.txt`의 값) |
| `segments_elf_ecu()` | 두 이미지에서 `image_segments`가 낼 구간(15절) |

### 26.2 계약 행의 시험

- `tests/example_files`: 예제의 파일 여덟의 `digest`가 `fixtures/s2/digests/example.txt`의 값과 주인의 다이제스트 fixture와 같다. TOML 파일 여섯은 LF이고 BOM이 없고 `parse_toml`이 읽는다. 두 이미지가 15절의 바이트이고(손으로 읽는다. 판독기를 부르지 않는다), 구간 fixture가 그 바이트의 적재 구간이다.
- `tests/excerpts`: 16절의 규칙마다 손으로 센 사례, 그리고 UTF-8 글의 모든 바이트에서 `TextDocument::position`과의 견줌. `parse_toml`의 `Syntax`가 발췌를 가진다.
- `tests/project_root`: 한글과 빈칸이 든 임시 폴더에서 가장 가까운 프로젝트, 폴더인 `hbstudio.toml`, 프로젝트 파일이 위에 없는 절대 경로의 `None`, 절대 경로가 아닌 꼴 일곱의 `NotAbsolute`(`..`가 든 상대 경로 포함), 글대로 걸으면 다른 프로젝트를 지나는 경로의 `ParentSegment`, 예제 프로젝트, `project_pack_place`.
- `tests/pack_digests`: 20절의 표. `tests/file_kinds`: 24절의 표.
- `tests/skeleton`: 계약 행에서는 14.1절의 골격 답이었다. S2-N8 뒤에는 골격이던 함수들이 같은 입력에 주는 동작이다(27절).
- `tests/surface`: 새 타입의 파생 trait, 공개 필드, 한도 상수. 16.1절에서 발췌를 싣는 갈래와 발견의 문제를 멤버를 모두 적어 짓고 푼다(멤버가 빠지면 컴파일되지 않는다). 발견의 문제마다 자리가 있다.
- 계약 변경 S2-C4: `tests/places`(30절: 이 PC의 두 폴더의 꼴(절대 경로, 이름 `hbstudio`, 있는 known folder 아래, 둘이 다름), 부르기가 폴더를 만들지 않음, 실행 파일 옆의 `packs`(한글과 빈칸이 든 경로 포함), 표면). 호출이 실패할 때의 답은 크레이트 안의 시험(`src/places.rs`의 `#[cfg(test)]`)이 본다: 호출을 바꿔 끼운 답(로밍이 실패하면 로컬을 묻지 않고 그 실패가 답이다, 로컬의 실패, 제품 자리는 남는다), 그리고 Windows가 모르는 폴더 id로 부른 진짜 호출이 `Call { folder, code, detail }`(실패 코드, 시스템의 글)이다. `tests/registry_load`의 발췌 시험(16.1절의 적재의 문제마다 그 바이트에서 지은 발췌, `NotToml`의 발췌가 `parse_toml`의 것과 같음, 내용이 없는 문제에는 발췌가 없음).
- 계약 30(행 g): `tests/demo_files`(데모 프로젝트의 파일 여덟과 `demo.txt`의 블록, 팩과 레지스트리 내용 다이제스트, `demo_project()`의 바이트와 프로젝트 자리, [`demo-pack.md`](demo-pack.md) 8절), `tests/fixture_files`의 `scenarios.txt`(계약 29의 시나리오 글, `hbs_record.md` 16절). 해시한 글이 있는 다이제스트 파일(`registry.txt`, `demo.txt`)은 시험의 `support`가 한 함수로 읽는다.
- 계약 변경 S3-CS(행 CS-b): `tests/discovery`(사용자 자리의 두 층과 차례, 판 폴더의 매니페스트 없음, 없는 사용자 자리는 문제가 아님, 사용자 자리의 한도), `src/discover.rs`의 단위 시험(항목의 종류: 링크는 폴더로 보지 않는다), `tests/user_place`(고정이 판을 고름, 고정하지 않은 팩의 문제, 내용 다이제스트가 그 팩에 기대지 않음, 프로젝트 없이는 모두 문제, 두 자리의 같은 바이트와 다른 바이트, 둘이 맞는 고정, id 폴더가 기대 id), `tests/product_check`(33절), `tests/places`(`user_packs`의 꼴), `tests/registry_load`·`tests/load_cases`(std의 `Product`, `not_read`는 사용자 자리를 주지 않을 때만).
- 계약 변경 S3-CS 수정 회차: `tests/discovery`(고정한 id의 판 폴더만 팩, 고정하지 않은 판 폴더는 `NotPinned`이고 읽지 않음, 고정한 쪽만 세는 한도와 `TooMany`의 판을 알 수 없는 id, 고정하지 않은 항목이 한도만큼과 하나 더(`NotPinnedTooMany`)여도 고정한 팩이 그대로, 다른 철자의 폴더, 판을 알 수 없는 판 폴더), `src/discover.rs`의 단위 시험(링크와 읽지 못한 항목도 한도에 세고 한도 다음 하나에서 멈춤, 경로 차례, 링크는 그 자리의 `Linked`), `src/load.rs`의 단위 시험(링크와 고정하지 않은 폴더의 자리 안 이름, 자리 자체는 빈 글, 나열된 경로의 조각마다 링크를 묻는다), `tests/user_place`(고정하지 않은 팩이 한도보다 많아도 레지스트리와 내용 다이제스트가 같음, 판을 읽지 못한 판 폴더가 있으면 고정이 아무것도 고르지 않음, `states`가 고정한 사용자 팩에 닿음), `tests/product_check`(`states`가 제품 자리의 확인을 대신하지 않음), `tests/load_cases`(제품 자리의 `states`).

## 27. 구현 꾸러미가 닫은 것 (S2-N8)

ACC-2.3과 부록 B D-2.5의 둘째 항목(계획 7.2절). S2-N8이 닫았다. 시험의 자리: 국소성 속성은 `tests/locality`(스키마 여섯의 낱말로 생성한 문서와 저장소의 자료 파일 열여덟, 그 CRLF 꼴), 패치의 바이트 사례와 규칙 (a)~(d)와 거절은 `tests/patches`, 이미지는 `tests/images`, 사슬은 `tests/chains`, 발견은 `tests/discovery`, import는 `tests/imports`, 자료 파일의 복호는 `tests/data_files`, 적재는 `tests/registry_load`(저장소)와 `tests/load_cases`(29.1절의 갈래), 골격이던 함수의 동작은 `tests/skeleton`이다. 계약의 글이 고르지 않은 자리에서 고른 읽기는 31절이다.

- 국소성 속성(21절)을 계약 23의 모든 스키마에서 생성한 문서의 속성 시험으로(`proptest`).
- 세 이미지 형식의 바이트 사례와 거부(22절). 예제의 두 ELF에서 `segments_elf_ecu()`.
- 16.1절의 표에서 발췌를 싣는 갈래마다 손으로 센 자리와 발췌: 사슬의 `Toml`, `NotText`, `ExtendsForm`, `Cycle`, `TooDeep`, import의 `NotText`, Intel HEX의 `Malformed`(ELF의 `Malformed`는 `None`).
- 세 자리 가운데 두 자리(제품, 프로젝트)의 발견을 한글과 빈칸이 든 임시 폴더에서: 제품 자리의 매니페스트 없는 폴더, 한도, 문제마다의 자리(같은 경로를 두 자리로 준 경우 포함). 폴더 이름과 다른 `id`는 발견의 문제가 아니다(19절): 적재의 사례다(29.5절).
- `read_import`의 사례: 없음, 대소문자 어긋남, 글이 아님(`valid_up_to`와 발췌), 한글과 빈칸이 든 경로, 경로 꼴.
- `read_profile_chain`: `ecu_b`에서 `ecu_a`까지, 순환, 깊이(여덟째 파일의 `extends`), 깊이 한도에서의 순환(`Cycle`이 먼저), 없는 파일, UTF-8이 아닌 파일, `ExtendsForm`, 기대 다이제스트.
- 예제 파일마다 `decode(parse_toml(바이트)) == fixture`(`hbs_bench.md` 27.2절).
- 14.1절의 모든 `NotInThisStage`를 없앤다. `tests/skeleton`을 동작의 시험으로 바꾼다.

레지스트리 적재(`load_registry`가 제품 자리 `packs/`(S2-CX 전까지 `fixtures/s2/packs/`), 예제 프로젝트, 데모 프로젝트에서)는 계약 26의 몫이고 같은 꾸러미(S2-N8)가 닫았다(29.5절). 다이제스트 줄과 `digests/registry.txt`의 견줌은 행 f의 시험이 한다.

- 발견의 사례는 두 자리(제품, 프로젝트)다. 부록 B D-2.5의 "자리 셋, 충돌, 폴더 이름 어긋남, 사용자 판 둘" 가운데 사용자 자리는 2단계에 읽지 않고(19절, OD-62 (a)), 충돌과 폴더 이름은 발견이 아니라 적재와 `build`의 사례다(19절, 28절의 6): `tests/load_cases`가 두 자리의 같은 id(한 팩과 충돌)와 폴더 이름과 다른 `id`(`name-mismatch`)를 본다.

## 28. 계획의 글자보다 더 정한 것 (계약 23)

| # | 정한 것 | 계획과 설계가 말한 것 |
|---|---|---|
| 1 | `TomlError::Syntax::excerpt`는 `Option<Box<Excerpt>>`다. 16.1절의 다른 발췌 멤버도 모두 그렇다 | 부록 B: `excerpt: Option<Excerpt>`. 상자가 없으면 `hbs_cli::CliError`, `hbs_simhost`의 `StartError`, `ChainError`가 clippy `result_large_err`(128바이트)를 넘는다. 하류 열거를 바꾸지 않으려고 이 한 멤버를 상자에 담았다. 다른 발췌 멤버는 한 규칙을 따른다(꾸러미 S2-C2 수정 회차) |
| 2 | `excerpt`는 `Option<Excerpt>`를 돌려주고 줄과 칸은 `usize`다 | 부록 B: `-> Excerpt`, `u32`. 자리가 아닌 바이트에 칸을 지어내지 않는다. `hbs_text::Position`이 `usize`다 |
| 3 | `excerpt`의 폭은 160 단위이고 자르기는 칸을 가운데에 둔다 | 부록 B: "코드 상수만큼, 문자 경계에서, 자른 것의 표지". 폭은 `hbs_cli.md` 8.2절의 발췌 줄과 같게 했다 |
| 4 | `find_project`와 `project_pack_place`는 진짜 본문이다 | 부록 B는 `find_project`를 골격으로 적었다. `InputError`에는 골격 갈래가 없고 그것을 더하면 `hbs_cli`의 빠짐없는 `match`가 깨진다. `project_pack_place`는 두 적재기가 한 철자를 쓰도록 더했다 |
| 5 | `PackPlaces`에 사용자 자리가 없다. `Discovery`는 자리마다 목록이고 `FoundPack`에 자리 열거가 없다. 발견의 문제는 저마다 `place: hbs_catalog::PackPlace`를 싣는다 | 부록 B: `user`, `FoundPack { place: PackPlace }`. OD-62 (a)로 사용자 자리는 읽지 않는다. 행 d1에는 계약 26의 `PackPlace`가 없어서 둘째 열거를 두지 않으려고 목록으로 나눴다. 행 f가 `PackPlace`를 더한 뒤 문제의 자리는 그것으로 싣는다: 한 목록에 든 두 자리의 문제를 적재기가 경로로 짐작하지 않게 한다(꾸러미 S2-C2 검토의 계약 문제 5, 수정 회차) |
| 6 | 두 자리의 같은 id(충돌과 한 팩)는 `load_registry`가 팩 다이제스트로 판단한다. `DiscoveryProblem`에 `Conflict`와 `FolderName`이 없고 `ManifestMissing`, `TooLarge`가 있다. 폴더 이름과 `id`의 견줌은 적재기가 부르는 `decode_manifest`의 `name-mismatch`다 | 부록 B는 `Conflict`와 `FolderName`을 발견에 두었다. 판단에 쓰는 팩 다이제스트는 나열된 파일을 다 읽어야 나온다. `decode_manifest`(`hbs_bench.md` 24절)가 같은 규칙을 `id` 값의 범위로 지적하므로, 발견도 보면 한 잘못이 두 번 보이고 발견의 것은 발췌를 실을 바이트 자리가 없다(수정 회차, 검토 F1). 계획: 제품 자리의 매니페스트 없는 폴더는 문제다 |
| 7 | `discover_packs`는 `Discovery`를 돌려주고 실패하지 않는다 | 부록 B: `Result<Discovery, InputError>`. "문제는 결과 안의 값" |
| 8 | `ChainError::ExtendsForm`은 값의 범위와 발췌를 가진다. `LengthMismatch`를 더했다. `Cycle`과 `TooDeep`은 그 `extends` 값의 파일, 범위, 발췌를 가지고, UTF-8이 아닌 사슬 파일은 `NotText { path, valid_up_to, excerpt }`다. 되풀이를 깊이보다 먼저 본다 | 부록 B: `ExtendsForm { path, text }`, `Cycle { names }`, `TooDeep { limit }`. 글이 아닌 값에는 글이 없다. 기대 다이제스트의 수가 사슬과 다를 때의 답이 없었다. D-2.3: 텍스트 파일 내용의 오류마다 발췌(수정 회차, 검토 F1). 부른 쪽은 조상 파일의 바이트를 갖지 않으므로 `Toml { error: InvalidUtf8 }`에서는 자리를 보일 수 없다 |
| 9 | 사슬의 한도는 파일 8개다 | OD-15 (a): "depth 8" |
| 10 | `ImportRead`에 `PathForm`과 `Unreadable`을 더했다 | 계획: `File`, `Missing`, `CaseMismatch`, `NotText`, `NotInThisStage`. 꼴이 틀린 경로와 읽지 못하는 파일을 `Missing`으로 보이면 거짓이다 |
| 11 | `ImageError`에 `Unrecognized` 대신 `Empty`를 두었다. 구간은 `AddressRange`다 | 부록 B의 규칙에서는 알아보지 못하는 내용이 없다(그 밖은 이진 파일이다). 빈 파일은 `first ..= last`로 이름 지을 수 없다. 계획 2절의 20: 구간 타입은 하나 |
| 12 | 한도: 자리마다 팩 256, 매니페스트 1 MiB, 이미지 64 MiB | 부록 B: "코드 상수". 값은 이 계약이 정했다 |
| 13 | `kind_of`는 대소문자까지 정확히 견주고 비지 않은 이름을 요구한다 | 계획: 표만. `profile_name_of`(5절)와 같은 규칙이다 |
| 14 | 예제 프로젝트 폴더의 fixture `example_project()`를 더했다 | 계획 8절의 N-6: 두 차선이 한 프로젝트 폴더를 쓴다. `product_place()`처럼 경로를 글로 적지 않게 한다 |
| 15 | 16.1절의 표: 발췌를 싣는 갈래와 싣지 않는 갈래, 그 이유. `ImportRead::NotText`와 `ImageError::Malformed`(Intel HEX)도 발췌를 싣는다 | 부록 B D-2.3: "Every `hbs_files` error about the content of a text file carries the excerpt". 부록은 갈래마다 정하지 않았다(수정 회차, 검토 F1) |
| 16 | `find_project`는 절대 경로가 아닌 경로(`NotAbsolute`)와 `..` 조각이 있는 경로(`ParentSegment`)를 거절하고, 자기 오류 열거 `FindProjectError`를 돌려준다. 폴더 fixture 셋은 `..` 없이 짓는다 | 부록 B: `Result<Option<PathBuf>, InputError>`, "the walk is bounded by the path's own length". 글자대로면 같은 파일의 프로젝트가 현재 폴더와 경로를 쓴 꼴에 따라 달랐다(검토의 계약 문제 1, 결정 24절의 F33: 상대 경로는 원인이 보이는 오류로 거절하고 계약 50의 호출자가 절대 경로를 넘긴다). `..`의 거절은 같은 까닭으로 이 회차가 더했다. `InputError`에 갈래를 더하면 `hbs_cli`의 빠짐없는 `match`가 깨진다 |
| 17 | (계약 변경 S2-C4) 앱 자리는 함수 하나 `app_places(executable) -> AppPlaces`다. 폴더 둘은 `Result` 하나로 함께 있거나 함께 없고(로밍을 먼저 묻고, 실패하면 로컬을 묻지 않는다), 제품 팩 자리는 그와 따로 언제나 지어진다. 실패는 `AppFolderError::Call { folder, code, detail }`(물은 폴더, 호출의 `HRESULT`, 시스템의 글)이고, Windows가 아닌 시스템에서는 `NoCall { folder }`다. 사용자 팩 자리는 주지 않는다 | G 계획 OD-43 (a), B-3 (c): 실행 파일 경로에서 로밍과 로컬의 `hbstudio\` 폴더(known-folder 호출)와 제품·사용자 팩 자리. 결정 S2-CG 21절의 1은 사용자 팩 자리를 빼고 셋을 적었다(2단계는 사용자 자리를 읽지 않는다, 19절). G 계획의 스케치(`AppPlaces { folders: Result<AppFolders, FolderError>, packs }`, `FolderError::Unavailable { os_code }`)를 그대로 넘겨받을 수 있는 꼴로 했다. `quality-rules.md` WU-8(다른 OS를 막지 않는다): Windows가 아닌 대상은 컴파일되고 그 답이 `NoCall`이다 |
| 18 | (계약 변경 S2-C4) 제품 팩 자리는 `executable.with_file_name("packs")`이다: 실행 파일의 폴더의 `packs`. 경로를 짓기만 하고 찾아보지 않는다 | 설계 4: `<설치>\packs\`. `hbs_cli`의 `Install::beside`가 같은 규칙으로 std 팩을 찾는다(그 자리를 이 함수로 바꾸는 것은 `hbs_cli`의 꾸러미다) |

## 29. 계약 26: 레지스트리 적재와 다이제스트의 줄 (S2-C2 행 f)

계약 26(꾸러미 S2-C 계획 4절 계약 26, 3.2절, 3.5절, 부록 B D-2.3, D-4.4)의 `hbs_files` 몫이다. 레지스트리의 모양과 `build`는 `hbs_catalog.md` 23절이다. 결정 OD-4 (b), OD-46 (a), OD-48 (b), OD-62 (a), OD-69 (a).

```rust
pub fn load_registry(places: &PackPlaces, project: Option<&hbs_bench::Project>,
    states: &[(TypeName, hbs_catalog::PackState)]) -> hbs_catalog::RegistryParts;                // 진짜. 29.1절
pub fn registry_content_digest(packs: &[(TypeName, String, Digest)], pins: &[(TypeName, u32)]) -> Digest;   // 진짜. 29.2절
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RunInputs<'a> { pub tests: &'a [Digest], pub dut: &'a [Digest], pub sim: Option<&'a Digest>,
    pub imports: &'a [Digest], pub procedure: Option<&'a [Digest]>, pub listed: &'a [Digest], pub registry: &'a Digest }
// FX-GEN2: `procedure`는 절차 파일마다의 다이제스트(판단 D-22). `None`과 빈 목록은 줄이 없다. 꼴을 `Option`으로 둔 것은
// 절차 파일이 없는 호출자가 그 앞처럼 `None`을 쓰게 하려는 것이다
pub fn run_inputs_digest(inputs: &RunInputs<'_>) -> Digest;                                      // 진짜. 29.3절
```

- 골격 표: 계약 26의 병합 때 `load_registry`의 답은 `RegistryParts { packs: [], type_pins: [], unmatched_pins: [], not_read: [], problems: [PlaceProblem::NotInThisStage] }`였다. S2-N8이 본문을 채우고 그 갈래를 없앴다. 두 다이제스트 함수는 처음부터 진짜 본문이다. 모두 시험이 있다(29.5절).
- 1단계의 `run_input_digest`(6절)는 `run_inputs_digest`의 1단계 꼴이었다(프로필 파일 하나, 새 입력 없음, 같은 바이트). 1단계의 적재 길(`hbs_cli`)이 그것을 썼고, 그 길을 2단계 적재로 바꾼 꾸러미(S2-N16b, 계획 2절의 12)는 `hbs_cli`에서 그 부름을 없앴지만 함수는 이 크레이트의 범위라 남았다. 제품의 소비자가 없는 함수라 꾸러미 S2-RF-N 행 r2가 없앴다(단계 전체 검토의 e2e-9). 그것을 보던 이 크레이트의 시험(`tests/digests/`의 1단계 사례 다섯, `tests/registry_digests/`의 1단계 입력)은 같은 손 계산 값으로 `run_inputs_digest`의 1단계 입력을 본다: 1단계 입력의 글이 그대로라는 것(29.3절)이 그 함수가 지키던 것의 전부다.
- 매니페스트의 모델(`hbs_bench`)을 레지스트리의 조각(`hbs_catalog`)으로 옮기는 것은 이 크레이트다. 두 크레이트는 한 층이고 서로 모른다(OD-48 (b)).

### 29.1 레지스트리 적재 (S2-N8 뒤의 `load_registry`)

`load_registry(places, project, states)`는 IO다: 발견, 나열된 파일 읽기, 다이제스트, 타입 파일의 TOML 해석, 매니페스트의 사상. 고르기, 단위 표, 복호는 하지 않는다(`Registry::build`). 실패하지 않는다: 문제는 조각 안의 값이다.

1. **자리.** `places`의 제품 자리, 사용자 자리, 프로젝트 자리를 `discover_packs(places, 고정한 id)`로 찾는다(19절). 고정한 id는 `project`의 `[pack]` 고정의 id이고 프로젝트 파일이 없으면 없다. `places.user`가 `None`이면 `not_read`가 `[User]` 하나이고(그 자리를 읽지 않았다), `Some`이면 비었다(그 자리가 없어도: 없는 사용자 자리는 팩이 없는 자리다, 19절). 2단계에는 언제나 `[User]`였다(OD-62 (a)). 계약 변경 S3-CS 뒤로 명령줄은 사용자 자리를 주고(`hbs_cli.md` 4절), S3-GW2 전의 앱은 주지 않는다(꾸러미 S3-C 결정 6절의 3).
2. **발견의 문제.** `DiscoveryProblem`마다 `PlaceProblem` 하나, 발견의 차례다. `place`는 그 문제가 실은 자리 그대로다: 경로를 보고 자리를 짐작하지 않는다(19절). 경로는 글이고, 유니코드가 아닌 부분은 U+FFFD다(13절의 9와 같은 규칙).

   | `DiscoveryProblem` | `PlaceProblem` |
   |---|---|
   | `Unreadable { place, path, detail }` | `Unreadable { place, path: 그 경로의 글, detail }` |
   | `ManifestMissing { place, folder }` | `ManifestMissing { place, folder: 폴더 이름 }` |
   | `TooMany { place, limit }` | `TooMany { place, limit }` |
   | `TooLarge { place, path, limit }` | `TooLarge { place, folder: 그 매니페스트의 폴더 이름, limit }` |
   | `Linked { place, path }` | `Linked { place, folder: 그 경로의 자리 안 이름 }`(계약 변경 S3-CS. 자리의 폴더 자체는 빈 글) |
   | `NotPinned { place, path }` | `NotPinned { place, folder: "<id>\<판>" }`(계약 변경 S3-CS 수정 회차) |
   | `NotPinnedTooMany { place, limit }` | `NotPinnedTooMany { place, limit }`(계약 변경 S3-CS 수정 회차) |

   발견의 문제 다음에 적재기가 `PinFitUnknown`을 더한다(5의 "판을 알 수 없는 고정").

   폴더 이름과 다른 매니페스트의 `id`는 발견의 문제가 아니다: 3의 매니페스트 복호가 `id` 값의 범위에 `name-mismatch`로 지적하고, 그 팩의 `Manifest { diagnostics }`다(19절). **자리 안 이름**은 경로에서 자리의 폴더 아래 조각을 `\`로 이은 글이다: `<id>`, `<id>\pack.toml`, 사용자 자리는 `<id>\<판>`과 `<id>\<판>\pack.toml`도. 자리의 폴더 자체는 빈 글이다(조각의 `folder`도 이 규칙이다).

   **사용자 자리의 고정**(계약 변경 S3-CS, N 계획 OD-12 (a), ADR 0032 H. 수정 회차에 발견으로 옮겼다). 사용자 자리에서는 발견이 고정한 id의 판 폴더만 찾고(19절: 이름이 그 id와 바이트로 같은 폴더), 그것이 3의 조각이 된다. 그 밖의 항목(프로젝트 파일이 없을 때는 모두)은 발견의 `NotPinned`(판 폴더 `<id>\<판>`마다), `Linked`, `Unreadable`이고 위 표대로 옮겨지며, 들여다보지 않으므로 그 매니페스트도 나열된 파일도 읽지 않는다. 그런 항목이 한도보다 많으면 `NotPinnedTooMany` 하나다. 그 문제들은 발견의 차례로 든다(사용자 자리의 고정한 쪽의 문제 다음, 프로젝트 자리의 문제 앞). 그래서 레지스트리와 그 내용 다이제스트는 이 PC의 고정하지 않은 사용자 팩에 기대지 않는다: 몇 개가 있든 같다. 고정이 여러 판 가운데 고르는 것은 `Registry::build`다(`hbs_catalog.md` 23.4절 2, 23.14절).

3. **팩마다**(제품 자리, 그다음 사용자 자리의 고정한 팩, 그다음 프로젝트 자리, 자리 안에서는 폴더 이름의 바이트 차례) `PackPart` 하나. `folder`는 폴더 이름이다(사용자 자리는 `<id>\<판>`). 매니페스트의 기대 id는 그 폴더 이름이다(사용자 자리는 id 폴더의 이름).
   - 매니페스트를 `parse_toml`로 읽는다. 바이트가 UTF-8이 아니면(`TomlError::InvalidUtf8 { valid_up_to }`) `NotText { file: "pack.toml", valid_up_to, bytes }`, UTF-8이지만 TOML이 아니면(`Syntax { range, detail, .. }`) `NotToml { file: "pack.toml", range, detail, text }`이고, 둘 다 `manifest`는 `None`이다. `hbs_bench::decode_manifest(tree, Some(폴더 이름))`의 진단이 있으면 `Manifest { diagnostics, text }`이고 `manifest`는 `None`이다. `bytes`와 `text`는 그 매니페스트의 읽은 바이트다(16.1절의 적재의 문제, 계약 변경 S2-C4).
   - `ManifestPart`: `id`, `version`(`major.minor.patch`의 십진수), `license`, `has_code`(드라이버 가운데 `run`이 있거나 코드 `[[command]]`가 있으면 참), `drivers`(기술 파일 드라이버마다 `DriverSummary`, 매니페스트 차례).
   - 나열된 파일(`files`)을 모두 `read_input`으로 읽는다. 없으면 `Missing { file }`, 못 읽으면 `Unreadable { file, detail }`. 모두 읽히면 `digest`는 `pack_digest`(20절)이고, 하나라도 못 읽으면 `None`이다.
   - **나열된 파일의 경로의 링크**(계약 변경 S3-CS 수정 회차, 검토 F2). 읽기 앞에 팩 폴더 아래의 조각마다(첫 폴더부터 파일까지) 링크인지 묻는다(따라가지 않고 묻는다). 링크가 있으면 그 파일은 읽지 않고 `Linked { file }`이다: 따라가면 자리 밖을 읽는다(25.1절의 2). 그 팩은 다이제스트가 없다. 물을 수 없는 조각(없음, 읽지 못함)에서는 더 묻지 않고 읽기가 그 까닭(`Missing`, `Unreadable`)을 준다. `pack.toml`은 발견이 읽은 바이트이고 그 링크는 발견이 본다(19절).
   - 복호된 매니페스트의 `[[type]]`과 그룹 `[[command]]`의 파일은 모두 나열된 파일이다: 나열되지 않은 경로는 매니페스트의 복호가 `file-not-listed`로 거부하므로(`hbs_bench.md` 24절), 그런 팩은 위의 `Manifest { diagnostics }`이고 매니페스트가 `None`이다. 그래서 그 파일들은 위에서 읽은 바이트를 쓰고 다시 읽지 않는다. 읽지 못한 파일(위의 `Missing`, `Unreadable`)의 항목은 조각에 없고, 문제는 위의 하나다.
   - `[[type]]` 파일마다 그 바이트를 `parse_toml`로 읽어 `TypeFilePart { file, digest, tree, text }`(`text`는 읽은 바이트), UTF-8이 아니면 `NotText { file, valid_up_to, bytes }`, TOML이 아니면 `NotToml { file, range, detail, text }`.
   - 그룹 `[[command]]`마다: 바이트가 UTF-8이 아니면 `NotText { file, valid_up_to, bytes }`(`valid_up_to`는 UTF-8인 가장 긴 앞부분의 길이). 아니면 `GroupFilePart { id, file, digest, text }`이고 `id`는 매니페스트의 `<팩>.<그룹>@<major>`다(그 꼴은 매니페스트의 복호가 본다, `hbs_bench.md` 24절). `.hbt`는 해석하지 않는다.
   - 매니페스트가 없는(`None`) 팩은 위의 파일을 읽지 않는다.
4. **상태.** 제품 자리의 팩은 제품 팩 확인의 답(`product_state(id, 판, product_digest(id, 나열한 파일))`: `Product`나 `ProductUnverified`, 33절. 견주는 지문은 팩 다이제스트이고, 빌드가 짓는 프로그램을 나열하는 제품 팩은 그 선언의 지문이다, 33.1절)이고 `states`는 쓰지 않는다: 허용 기록이 확인을 대신하지 않는다(계약 변경 S3-CS 수정 회차, 꾸러미 S3-C 결정 20절, 검토 F1, fail-closed. 제품 팩은 허용이 필요 없다). 사용자 자리와 프로젝트 자리의 팩은 `states`에서 그 팩의 id(매니페스트의 `id`)에 준 상태, 없으면 `NotEnabled`다. 매니페스트가 없으면 제품 자리는 `ProductUnverified`, 다른 자리는 `NotEnabled`다. `Enabled`를 짐작하지 않는다(`hbs_catalog.md` 23.3절). 확인은 이 적재기 안의 함수 하나이고 명령줄과 앱이 이 적재기로 부른다(T-7).
5. **고정.** `project`가 있으면 `[pack]`의 고정 가운데 그 팩의 id의 것을 `VersionReq::matches`로 매니페스트의 판에 댄다: 맞으면 `Fits`, 아니면 `Unfit { wanted }`. 고정이 없으면 `NotPinned`. `wanted`는 요구의 철자다(`=x.y.z`, `^x`, `^x.y`, `^x.y.z`: 요구마다 철자가 하나라서 쓴 글과 같다, `hbs_bench.md` 23절). 매니페스트가 있는 어느 팩의 id도 아닌 고정은 `unmatched_pins`에 `(id, wanted)`로, 파일 차례다. `type_pins`는 `[type]`의 고정, 파일 차례다. `project`가 `None`이면 셋 다 비었다.
   **판을 알 수 없는 고정**(계약 변경 S3-CS 수정 회차, 검토 C4, 꾸러미 S3-C 결정 20절). 고정한 id마다 사용자 자리에서 판을 읽지 못한 폴더가 있으면 `problems`에 `PlaceProblem::PinFitUnknown { place: User, id, folders }` 하나가 든다(발견의 문제 다음, id 차례, `folders`는 자리 안 이름의 차례). 판을 읽지 못한 폴더는 발견의 `user_unknown`(19절)과, 매니페스트를 읽지 못하거나 복호하지 못한(`manifest`가 `None`인) 그 id의 사용자 조각이다. 그 고정이 그 폴더에 맞는지는 모르는 값이므로 그 고정은 그 id의 어느 조각도 고르지 않는다(`hbs_catalog.md` 23.4절 2): 깨진 판을 후보에서 말없이 빼면, 어느 판이 쓰일지 사용자가 보지 못한 채 정해진다.
6. 프로세스를 띄우지 않고, 아무것도 쓰지 않고, 준 자리와 나열된 파일 밖을 읽지 않는다. 한도는 발견(19절)과 `read_input`의 것이다.

### 29.2 레지스트리 내용 다이제스트 (`registry_content_digest`, 진짜)

고른 팩마다 줄 `pack <id> <version> <팩 다이제스트>`, `[type]` 고정마다 줄 `pin <타입 이름> <major>`, 줄마다 LF, 모든 줄을 바이트 차례로 정렬해 이은 UTF-8 글의 SHA-256이다(계획 3.5절, 부록 B D-4.4).

- 준 차례에 기대지 않는다. 같은 항목을 두 번 주면 두 줄이다. 빈 목록 둘은 빈 바이트의 다이제스트다. `major`는 십진수이고 바이트로 정렬한다(`pin x 10`이 `pin x 9`보다 앞).
- 부르는 쪽(스냅샷의 공급자)은 `Registry::packs()`에서 `selected`인 팩의 `(id, version, digest)`와 `Registry::pins()`를 준다. 결과가 `RegistrySnapshot::content`이고 실행 입력 다이제스트의 `registry` 줄이다.
- 팩 다이제스트가 매니페스트와 나열된 모든 파일을 덮으므로 타입, 단위, 명령 파일이 이것으로 덮인다. 쌍둥이가 견주는 타입 집합 다이제스트(6절의 `registry_digest`, 계약 18의 `manifest_sha256`)는 그대로이고 이것과 다르다.

| 해시한 글(줄마다 LF) | sha256 |
|---|---|
| `pack a 1.0.0 sha256:<64 a>`, `pack b 2.0.0 sha256:<64 b>`, `pin x 1` | `d8358115f0f69ebc339ed6da3fa946301b1803e5276adcdcda27cd0f16dbb8b4` |
| `pack b 2.0.0 sha256:<64 b>`, `pin x 10`, `pin x 9` | `e9811be2ebaa39429e7c109fafdcbde4a2ea2de042a450c45183d11f6e08bd2e` |
| (없음) | `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855` |

### 29.3 실행 입력 다이제스트의 줄 (`run_inputs_digest`, 진짜)

S3-CX d부터 CLI A12와 앱의 실행 입력 분석은 읽은 파일을 `collect_run_inputs`에 주어 계약 50의 차례로 모은다(39절). 실제 import를 포함하는 판 2 손 기준과 외부 SHA-256 계산 방법은 39절에 있다.

줄은 이 차례다. 줄마다 `<낱말> <다이제스트>`와 LF이고, 목록은 준 차례다.

| 줄 | 몇 번 | 무엇 |
|---|---|---|
| `test` | 테스트 파일마다 | 명령줄 차례 |
| `dut` | 실행 프로필의 사슬 파일마다(하나 이상) | 잎이 먼저(17절, OD-47 (a)) |
| `sim` | 모델이 있을 때 한 번 | |
| `import` | import한 명령 파일마다 | |
| `procedure` | 실행 프로필의 절차 파일마다: `procedures`를 쓴 층마다(가까운 층부터) 그 절차 파일, 각각 뒤에 그 import의 닫힘의 파일들(판단 D-22, FX-GEN2. 그 앞에는 가장 가까운 층의 것 하나였다) | 그 차례 |
| `listed_dut` | `duts` 줄이 나열한 프로필과 그 사슬의 파일마다 | 프로필마다 잎이 먼저(OD-69 (a)) |
| `registry` | 한 번 | 레지스트리 내용 다이제스트(29.2절) |

- 낱말은 기록 머리의 입력 종류(`hbs_record.md` 4.3절의 `test dut sim import procedure listed_dut`)와 같다. 경로는 들지 않는다.
- 1단계의 입력(사슬 파일 하나, `import`, `procedure`, `listed_dut` 없음)은 1단계의 글과 바이트가 같다(6절의 1단계 글, 12절의 표).
- 어느 파일이 어느 목록에 몇 번, 어떤 차례로 드는지(같은 파일이 두 목록에 들 때를 포함해)는 실행의 머리가 입력을 적는 규칙이고 계약 50(`hbs_cli.md`)이 정한다. 이 절은 글만 정한다.
- 이미지 파일(설계 7장: 해시는 기록 머리에 남는다)과 벤치 파일은 이 줄에 없다. 계획 3.5절의 줄 목록에 없다(꾸러미 S2-C2 보고의 요청).

`registry.txt`의 `run sample`(`<64 x>`는 글자 `x` 64개): `test` `<64 a>`, `test` `<64 b>`, `dut` `<64 c>`, `dut` `<64 d>`, `sim` `<64 e>`, `import` `<64 f>`, `procedure` `<64 1>`, `listed_dut` `<64 2>`, `listed_dut` `<64 3>`, `registry` `<64 4>` → `a91d180c98c566ff1964d149606c5f69ed7acb19c762d8c02b5069308458d0fc`.

### 29.4 `fixtures/s2/digests/registry.txt`

손으로 해시한 다이제스트와 해시한 글이다(`fixtures/README.md`의 2단계 표: "해시한 글과 함께 적는다"). LF, BOM 없음, 끝 줄바꿈 하나, ASCII.

- 첫 줄 `hbs-digests 1`. 그다음 블록이 이어진다. 블록은 줄 `sha256:<16진수 64자>`, U+0020 둘, 이름표로 시작하고, 그 뒤에 U+0020 둘로 시작하는 줄들이 해시한 글이다: 줄마다 앞의 두 칸을 빼고 LF를 붙여 이은 바이트의 SHA-256이 블록의 값이다. 다른 다이제스트 파일과 달리 둘째 칸은 경로가 아니라 이름표다(해시한 것이 파일이 아니다).
- 블록 다섯:

| 이름표 | 해시한 글 | 값 |
|---|---|---|
| `pack std 0.3.0` | std 팩의 나열된 파일 일곱의 `file` 줄(`std.txt`의 다이제스트), 정렬 | `6f939e5a06bfba8cd2b2597e22902e12956425634f41dd7569624faa3c83624a` |
| `pack acme.relay8 0.1.0` | 예제 프로젝트 팩의 두 `file` 줄(`example.txt`의 다이제스트). 20절의 표와 같은 값 | `fb83c270307ec430c5da10dc8524d5acae4818cc004d8c4bf8d6e6c522563e05` |
| `registry std` | `pack std 0.3.0 <위의 값>`: 프로젝트 파일 없이 std 팩만 고른 레지스트리 | `3ae433b51efabb30cb6c602f2eeead83ba81ba83721e5ab1fba316b59e0d5779` |
| `registry example` | 두 `pack` 줄과 예제의 `hbstudio.toml`의 `[type]` 고정 다섯(`pin can 1` … `pin supply 1`) | `e4e0192f7e8175625f42a9ecdaac7780a71bc9af95810ec669d98513918961d3` |
| `run sample` | 29.3절의 견본 | `a91d180c98c566ff1964d149606c5f69ed7acb19c762d8c02b5069308458d0fc` |

- 만든 방법: 해시한 글을 `printf`로 임시 파일에 써서 Git Bash의 `sha256sum`과 `Get-FileHash -Algorithm SHA256`으로 따로 계산했고 같았다. 29.2절의 표도 같다. 견본의 1단계 꼴(`test` 둘, `dut` 하나, `sim`, `registry`)이 12절의 `6767e96b…a870`과 같은 것도 그렇게 확인했다.
- 계약 변경 S3-CS(행 CS-c)가 std 개정 0.3.0으로 `pack std` 블록(이름표, `file` 줄 셋, 값), `registry std`, `registry example`을 제자리에서 다시 냈다. 해시한 글을 꾸러미 worktree의 `target\` 아래 파일에 써서 `sha256sum`으로 세고, 같은 글을 PowerShell이 따로 지은 바이트로 `Get-FileHash -Algorithm SHA256`이 세어 같았다. `pack acme.relay8 0.1.0`과 `run sample`은 그대로다. 위 표의 값이 다시 낸 값이다. 제품 팩 확인의 기대 표(33절)의 다이제스트가 `pack std 0.3.0`의 값이다.
- Rust 값: `hbs_catalog::fixtures::{TEXT_DIGESTS_REGISTRY, digest_std_pack, digest_std_registry, digest_example_registry}`(`hbs_catalog.md` 23.10절).

### 29.5 시험 (행 f)과 구현 꾸러미가 닫은 것 (S2-N8)

- 행 f의 시험: `tests/registry_digests`(29.2절과 29.3절의 표, 1단계 꼴의 같음, `registry.txt`의 블록마다 값이 그 글의 다이제스트이고 그 블록의 함수가 같은 값을 준다), `tests/registry_load`(시그니처, 그리고 `hbs_record::MAX_SCOPE_DEPTH >= hbs_catalog::MAX_CALL_DEPTH`를 컴파일 때 본다. 골격 답의 시험은 S2-N8이 적재의 시험으로 바꿨다).
- S2-N8이 닫았다. 저장소의 세 자리는 `tests/registry_load`, 29.1절의 갈래마다의 사례는 `tests/load_cases`다: `load_registry`가 `product_place()`와 예제 프로젝트(`example_project()`)에서 std 팩과 `acme.relay8`의 조각을 낸다: 자리, 폴더, `ManifestPart`(`acme.relay8`은 드라이버 요약 하나, 코드 없음), 상태(`Product`(계약 변경 S3-CS 뒤, 33절), `NotEnabled`), 다이제스트(`registry.txt`의 두 `pack` 값), 고정(`acme.relay8`은 `Fits`), `type_pins` 다섯, `not_read` `[User]`(사용자 자리를 주지 않았다). 그 조각을 `Registry::build`에 넣은 레지스트리의 고른 팩과 고정으로 계산한 내용 다이제스트가 `digest_example_registry()`다. 프로젝트 없이 제품 자리만이면 `digest_std_registry()`다. 데모 프로젝트(계약 30)도 같은 방법으로: `demo_project()`에서 `demo`의 조각과 `digest_demo_registry()`(`demo.txt`의 `registry demo`, [`demo-pack.md`](demo-pack.md) 4절, 9절). 29.1절의 갈래마다 사례(한글과 빈칸이 든 임시 폴더: 없는 나열 파일, 나열되지 않은 타입 파일(매니페스트의 `file-not-listed`로 `Manifest { diagnostics }`, 매니페스트 `None`, 그 파일은 읽지 않는다), 폴더 이름과 다른 `id`(`name-mismatch`로 `Manifest { diagnostics }`), TOML이 아닌 타입 파일, UTF-8이 아닌 매니페스트·타입 파일·명령 파일(문제마다 그 파일의 바이트를 싣는다, 16.1절), 복호되지 않는 매니페스트, 코드가 있는 매니페스트, `states`의 상태, 맞지 않는 고정, 팩이 없는 고정, 두 자리의 발견 문제가 저마다의 자리로 옮겨짐).
- 이 절의 골격 답 `PlaceProblem::NotInThisStage`를 없앤다(S2-N8이 없앴다).
- 계약 변경 S2-C4의 시험: 적재의 문제마다 그 바이트에서 지은 발췌(`tests/registry_load`, 16.1절). `build`가 타입 파일과 명령 파일의 지적에 그 파일의 글을 싣는 것은 `hbs_catalog`의 `tests/build`다.

### 29.6 계획의 글자보다 더 정한 것 (계약 26)

| # | 정한 것 | 계획과 부록이 말한 것 |
|---|---|---|
| 1 | `load_registry`의 `states`는 `(TypeName, PackState)`다. 사용자 자리는 `PackPlaces`에 없고 `not_read`가 말한다 | 부록 B D-2.3: `states: &[(String, PackState)]`. 계획 OD-62 (a) |
| 2 | 발견의 문제를 `hbs_catalog::PlaceProblem`으로 옮긴다. 경로는 글이다 | 계획: 문제는 레지스트리의 내용이다(G 계획 N-4). 순수 크레이트는 `std::path`를 쓰지 않는다 |
| 3 | 팩 고정의 견줌은 적재기가 한다(`PinFit`, `unmatched_pins`). `wanted`는 요구의 철자다 | 계획: `build`가 고정을 고른다. `hbs_catalog`은 `VersionReq`를 모른다(OD-48 (b)) |
| 4 | 그룹 명령 파일은 글로 넘기고 `build`가 해석한다 | 부록 B: `GroupPart { group: hbs_script::Group }`. 계획 계약 23: `hbs_files`는 `.hbt`를 해석하지 않는다 |
| 5 | 실행 입력 다이제스트는 새 함수 `run_inputs_digest`와 입력 묶음 `RunInputs`다. 1단계의 `run_input_digest`는 그 특수한 꼴로 남는다(S2-N16b 뒤로 제품의 소비자가 없어 꾸러미 S2-RF-N이 없앴다, 29절의 머리) | 계획 3.5절: 줄은 계약 26이 `hbs_files.md`에 적는다. 1단계 함수의 시그니처를 바꾸면 1단계의 시험이 바뀐다(W-1) |
| 6 | 줄의 낱말 `import`, `procedure`, `listed_dut`와 그 차례(29.3절) | 계획 3.5절과 OD-69는 줄의 종류만 적었다. 낱말은 기록 머리의 입력 종류(행 d3)와 같게 했다 |
| 7 | `registry.txt`는 해시한 글을 블록 안에 둔다(29.4절) | 계획 1.2절: 그 파일 하나에 다이제스트와 해시한 글. 1단계의 `runs.txt`는 글을 따로 된 파일에 두었다. 행 f의 범위에는 그 파일 하나뿐이다 |
| 8 | 발견의 문제는 자리를 싣고(19절), 적재기는 그 자리로 옮긴다. 폴더 이름과 `id`의 어긋남은 매니페스트 복호의 `name-mismatch`이고 발견의 문제가 아니다 | 부록 B D-2.3: `FolderName`은 발견의 문제. 검토의 계약 문제 5와 F1(수정 회차): 경로로 자리를 짐작하지 않고, 한 규칙은 주인이 하나다 |
| 9 | 적재기는 `[[type]]`과 그룹 `[[command]]`의 파일이 나열되었는지 따로 보지 않는다: 복호된 매니페스트에서는 모두 나열된 파일이다 | 부록 B D-2.3: "a declared file that is not listed ... are `LoadProblem`s". `decode_manifest`가 `file-not-listed`로 먼저 거부하므로 그 지적은 `Manifest { diagnostics }`다(검토 F24, 수정 회차) |
| 10 | 29.7절의 보장과 가정하면 안 되는 것 | 부록 B D-2.3, D-4의 "Guarantees", "Callers must not assume"(검토 F28, 수정 회차) |
| 11 | (계약 변경 S2-C4) 파일의 내용에 대한 적재의 문제는 그 파일의 바이트를 싣는다: `Manifest`, `NotToml`, `Findings`는 `text: String`(UTF-8로 읽혔다), `NotText`는 `valid_up_to`와 `bytes: Vec<u8>`. 타입 파일 조각은 `text`를 싣는다. 내용의 문제가 없는 매니페스트의 바이트는 싣지 않는다. 발췌는 부르는 쪽이 `excerpt`로 짓는다 | 꾸러미 S2-C 결정 25절의 F1(길 (a): 조각이 바이트를 싣는다). 부록 B D-2.3. `hbs_catalog`은 `Excerpt`를 이름 짓지 못한다. 바이트를 조각에만 두면 `build` 뒤의 `RegistryProblem::Pack`에는 없어서 레지스트리만 가진 쪽(뷰, 명령줄)이 발췌를 지을 수 없다. 문제가 없는 매니페스트의 바이트는 쓰는 곳이 없다(AGENTS 10: 쓰지 않는 것을 남기지 않는다) |
| 12 | (계약 변경 S2-C4) UTF-8이 아닌 매니페스트와 타입 파일은 `NotText`다(명령 파일과 같다). `NotToml`은 UTF-8이지만 TOML이 아닌 파일이다 | 29.1절은 "TOML이 아니면 `NotToml`"이라고만 적었다. `parse_toml`의 `InvalidUtf8`에는 `range`도 `detail`도 없고, 그 바이트는 `text: String`에 담기지 않는다. 사슬의 `NotText`와 `Toml`(17절)과 같은 나눔이다 |

### 29.7 보장과 가정하면 안 되는 것 (계약 26)

25절(계약 23)의 보장이 그대로다. 그 위에 `load_registry`와 두 다이제스트 함수의 몫이다.

**보장**

1. `load_registry`는 실패하지 않고 panic하지 않는다. 찾은 팩 폴더마다 조각이 하나 있고, 문제는 조각과 `problems`의 값이다: 건너뛴 팩이 없다.
2. 읽는 것은 준 자리(셋까지) 아래와 복호된 매니페스트가 나열한 파일뿐이다. 사용자 자리에서는 고정한 id의 판 폴더만 들여다보고, 고정하지 않은 항목은 이름과 종류만 본다(매니페스트도 읽지 않는다). 사용자 자리를 주지 않으면 그 자리는 읽지 않고 `not_read`가 그렇게 말한다. 링크를 따라가지 않는다(계약 변경 S3-CS 수정 회차, 검토 F2): 자리의 폴더 자체, 자리와 id 폴더 안의 항목, 고정한 id로 찾은 폴더, `pack.toml`, 나열된 파일의 경로의 조각마다 링크인지 묻고, 링크는 문제이고 그 너머를 읽지 않는다. 자리의 폴더보다 위의 경로는 부르는 쪽이 준 그대로 시스템이 푼다. 아무것도 쓰지 않고, 프로세스를 띄우지 않고, 환경 변수와 설정을 읽지 않는다.
3. 조각은 고르지 않는다: 같은 id, 코드, 고정, 단위, 복호의 판단은 `Registry::build`(`hbs_catalog.md` 23.4절)다. 조각의 상태는 제품 자리에서 제품 팩 확인의 답이고(`states`와 상관없이, 33절), 다른 자리에서 `states`가 준 것이거나 자리의 기본(`NotEnabled`, 매니페스트가 없는 제품 자리의 팩은 `ProductUnverified`)이며 `Enabled`를 짐작하지 않는다.
4. 조각의 `digest`가 `Some`이면 나열된 모든 파일의 읽은 바이트로 계산한 팩 다이제스트다. 하나라도 못 읽었으면 `None`이고 지어낸 다이제스트가 없다.
5. 발견의 문제는 그것을 만난 자리로 옮겨진다(29.1절 2).
6. `registry_content_digest`와 `run_inputs_digest`는 29.2절과 29.3절의 글에서만 나온다. 같은 입력은 같은 다이제스트이고, 경로는 들지 않는다. `registry_content_digest`는 준 차례에 기대지 않는다. `run_inputs_digest`는 1단계의 입력에서 1단계의 글(6절, 12절의 표)과 같다(그 글만 짓던 `run_input_digest`는 꾸러미 S2-RF-N이 없앴다).
7. 파일의 내용에 대한 적재의 문제는 그 파일의 읽은 바이트를 싣는다(계약 변경 S2-C4, 16.1절). 타입 파일 조각의 `text`는 그 트리를 읽은 바이트다.
8. 자리 하나의 답과 그것을 짓는 일의 양은 `PLACE_PACKS_MAX`로 묶이고, 답은 시스템이 나열하는 차례에 기대지 않는다(계약 변경 S3-CS 수정 회차, 19절). 고정하지 않은 사용자 항목이 몇 개든 레지스트리와 내용 다이제스트는 같다.
9. 고정한 id의 사용자 폴더 가운데 판을 읽지 못한 것이 있으면 그 id의 `PinFitUnknown`이 있고, 그 폴더는 말없이 후보에서 빠지지 않는다(29.1절의 5).

**호출자가 가정하면 안 되는 것**

- 조각의 팩이 고른 팩이거나 허용된 팩이다. 고르기는 `build`가, 허용은 3단계의 신뢰 기록이 정한다. 매니페스트가 복호된 조각의 타입 파일이 복호된다.
- 링크의 검사가 읽기와 같은 순간이다. 조각마다 읽기 바로 앞에 묻는다(원자적이지 않다). 자리의 경로 위쪽(조상)이 링크가 아니다.
- `states`가 제품 자리의 팩의 상태를 바꾼다. 바꾸지 않는다(4).
- 조각의 `types`와 `groups`가 매니페스트가 선언한 파일 전부다. 읽지 못한 파일, TOML이 아닌 타입 파일, UTF-8이 아닌 매니페스트·타입 파일·명령 파일은 항목이 아니라 문제로 있다.
- 적재의 문제가 발췌(`Excerpt`)를 싣는다. 싣는 것은 그 파일의 바이트이고, 발췌는 부르는 쪽이 `excerpt`로 짓는다(16.1절의 적재의 문제).
- 레지스트리 내용 다이제스트가 고르지 않은 팩을 덮는다. 덮는 것은 부르는 쪽이 준 팩(고른 팩)의 `pack` 줄과 `[type]` 고정의 `pin` 줄뿐이다(29.2절). 고르지 않은 팩(충돌, 맞지 않는 고정, 코드가 있는 팩, 매니페스트가 없는 팩, 나열된 파일을 다 읽지 못한 팩. `hbs_catalog.md` 23.4절), 맞지 않는 `[pack]` 고정(`unmatched_pins`), 팩의 상태와 자리, 레지스트리의 문제는 그 글에 없다.
- 레지스트리 내용 다이제스트가 나열되지 않은 파일(인터프리터 패키지, 벤더 라이브러리)을 덮는다. 팩 다이제스트가 덮지 않는다(20절).
- 레지스트리 내용 다이제스트가 쌍둥이의 타입 집합 다이제스트(6절의 `registry_digest`, 계약 18의 `manifest_sha256`)와 같다.
- 실행 입력 다이제스트가 그 실행을 다시 만드는 데 필요한 입력을 모두 덮는다. 이미지 파일(해시는 기록 머리에 남는다, 설계 7장), 벤치 파일, 드라이버와 시뮬레이터의 판, 이 PC의 상태(신뢰 기록, 사용자 자리)는 그 줄에 없다(29.3절).
- 같은 실행 입력 다이제스트는 같은 경로의 파일이다. 경로는 들지 않는다.
- 어느 파일이 어느 줄에 몇 번 드는지를 `run_inputs_digest`가 정한다. 그것은 실행의 머리를 쓰는 규칙이고 계약 50이 정한다(29.3절).

## 30. 앱 자리 (`app_places`, 계약 변경 S2-C4)

S3-CX d는 별도 `engine_path(executable)`와 `run_folder_place(opened_folder, project)`를 더했다(38절). 경로를 짓기만 하며 AppPlaces의 모양과 known-folder 호출은 그대로다. 엔진 경로는 folders의 실패와 독립이다.

앱의 자리를 주는 함수 하나다(G 계획 OD-43 (a), 꾸러미 S2-CG 결정 21절의 1). `hbs.exe`와 `hbstudio.exe`가 같은 함수로 같은 자리를 얻는다: 규칙이 두 곳에 있으면 두 실행 파일의 입력 다이제스트는 두 사본이 같을 때만 같다(HB-20). 진짜 본문이다. 표면은 14절의 "앱 자리"다.

- `app_places(executable)`: `executable`은 실행 중인 실행 파일의 경로다(부르는 쪽이 `std::env::current_exe`로 얻는다). 답은 `AppPlaces { folders, product_packs }`다.
- `folders`: 로밍 폴더(`FOLDERID_RoamingAppData`)와 로컬 폴더(`FOLDERID_LocalAppData`)를 Windows의 known-folder 호출(`SHGetKnownFolderPath`, 플래그 없음, 지금 사용자)로 얻고, 저마다 아래에 `hbstudio`(`APP_FOLDER`)를 붙인 `AppFolders { roaming, local, user_packs }`다. 로밍 폴더에는 설정 파일, 로컬 폴더에는 UI 상태 파일과 AI 작업공간과 사용자 팩 자리가 놓인다(`quality-rules.md` ST-6). 로밍을 먼저 묻는다.
- `user_packs`(계약 변경 S3-CS 행 CS-b): 로컬 폴더의 `packs`(`USER_PACKS`), 곧 `<로컬 앱 데이터>\hbstudio\packs`다(설계 4 "위치", 19절, ADR 0032 H). 경로를 짓기만 하고 찾아보지 않는다. 로컬 폴더를 얻지 못하면 `folders`가 `Err`이므로 사용자 팩 자리도 없다: 그 자리를 짐작하거나 다른 폴더를 세우지 않는다. 그때 `hbs.exe`는 읽기 전에 멈춘다(`hbs_cli.md` 8.5절).
- 얻지 못하면 `Err(AppFolderError::Call { folder, code, detail })`다: 물은 폴더(`KnownFolder`), 호출의 결과 코드(`HRESULT`, 음수), 그 코드에 대한 시스템의 글(계약이 아니다). 로밍이 실패하면 로컬은 묻지 않는다. 다른 폴더를 세우지 않고(fallback 없음), 환경 변수(`APPDATA`, `LOCALAPPDATA` 같은 것)를 읽지 않는다. Windows가 아닌 시스템에는 그 호출이 없어 `NoCall { folder }`다(`quality-rules.md` WU-8: 다른 OS를 막지 않는다).
- 폴더를 만들지 않는다. 플래그가 없는 호출은 known folder가 없으면 실패하고(그것이 답이다), `hbstudio` 폴더는 있는지 보지 않는다. 그 폴더를 만드는 것은 쓰는 쪽이다: 설정 쓰기와 UI 상태 저장이 임시 파일 앞에 `hbstudio` 한 단계만 만든다(꾸러미 S2-CG 결정 21절의 3).
- `product_packs`: 실행 파일의 폴더의 `packs`(`PRODUCT_PACKS`), 곧 `executable.with_file_name("packs")`다(설계 4 "위치"의 `<설치>\packs\`, 19절). 경로를 짓기만 하고 찾아보지 않는다. `folders`가 실패해도 지어진다. 시험의 제품 자리는 계속 `fixtures::product_place()`다(18절, 계획 W-5).
- 2단계에는 사용자 팩 자리를 주지 않았다(19절, OD-62 (a)). 3단계에 위의 `user_packs`를 더했다. 그 자리를 읽는 것은 명령줄이다(`hbs_cli.md` 4절). 앱(`hbs_workspace`)은 S3-GW2 전에는 그 값을 넘겨받지만 적재기에 주지 않는다(꾸러미 S3-C 결정 6절의 3).
- 프로세스를 띄우지 않고, 아무것도 쓰지 않고, known-folder 호출 말고는 아무것도 읽지 않는다. 장비나 네트워크에 닿지 않는다.
- 이 함수가 주는 경로는 이 PC의 사용자 경로다. 기록, fixture, 시험의 단언에 그 값을 넣지 않는다(AGENTS 4). 시험은 꼴만 본다(26.2절의 `tests/places`).
- 쓰는 쪽: `hbs_cli`(`main`이 `user_packs`를 `Install::with_user_packs`로 적재에 준다, 계약 변경 S3-CS), `hbs_workspace`의 앱 자리(G 차선 S2-G3b가 이것을 넘겨준다). `hbs_cli`의 `Install::beside`(`hbs_cli.md` 4절)는 같은 규칙(`PRODUCT_PACKS`)으로 제품 자리를 짓는다.

**보장.** 같은 PC, 같은 사용자, 같은 실행 파일 경로는 같은 답이다. 폴더는 절대 경로이고 마지막 조각이 `hbstudio`다(호출이 준 known folder 아래). `user_packs`는 언제나 `local`의 `packs`다. 실패는 원인이 보이는 값이고 다른 폴더가 아니다.

**호출자가 가정하면 안 되는 것.** `hbstudio` 폴더가 있다. 제품 자리가 있다. 사용자 팩 자리가 있거나 팩을 담는다. 로밍 폴더와 로컬 폴더가 다른 디스크나 다른 PC에서도 같다. `detail`의 글. 이 함수가 요청마다 싸다(시작할 때 한 번 부르고 값을 가진다).

## 31. 구현 꾸러미 S2-N8이 정한 읽기

계약의 글이 고르지 않은 자리에서 S2-N8이 구현하며 고른 읽기다(꾸러미 S2-C 결정 17절). 주도 세션이 확인한다.

| # | 읽기 | 계약이 말한 것 |
|---|---|---|
| 1 | 사슬의 이름: 잎의 이름은 그 파일 이름이 주는 이름(`profile_name_of`)이고, 조상의 이름은 앞 파일의 `extends` 글이다. 잎의 파일 이름이 프로필 이름을 주지 않으면 아무것도 읽지 않고 `Input(PathForm { text })`다. 뿌리의 `extends`만 사슬의 것이다(표 아래의 `extends`는 복호기의 일) | 17절: 같은 이름이 또 나오면 `Cycle`, `names`는 사슬의 이름이 차례대로. 잎의 이름이 어디서 오는지는 적지 않았다 |
| 2 | `LengthMismatch`는 사슬을 끝까지 읽은 뒤에 본다: 기대 다이제스트가 모자라면 남은 파일은 대조하지 않고 읽는다. 다른 사슬 오류(읽기, 다이제스트, 순환, 깊이, 꼴)가 먼저이고, `read`는 읽은 파일 수다 | 17절: 수가 사슬의 파일 수와 다르면 `LengthMismatch` |
| 3 | 발견은 자리의 항목 가운데 폴더만 본다. 심볼릭 링크와 junction은 폴더가 아니다: 따라가면 준 자리 밖을 읽는다(25.1절의 2). 파일이 아닌(폴더나 링크인) `pack.toml`은 없는 매니페스트다(제품 자리에서 `ManifestMissing`). 계약 변경 S3-CS가 링크를 `Linked` 문제로 바꿨다(그 수정 회차에 링크인 `pack.toml`도 `Linked`다, 19절) | 19절: 폴더가 아닌 항목은 보지 않는다. 링크는 적지 않았다 |
| 4 | 폴더가 `PLACE_PACKS_MAX`보다 많은 자리는 `TooMany` 하나이고 그 자리의 팩은 하나도 주지 않는다: 어느 256개를 고를지가 짐작이다. 257번째 폴더에서 나열을 멈춘다. 계약 변경 S3-CS 수정 회차부터 링크와 읽지 못한 항목도 세고, 사용자 자리는 고정한 쪽과 고정하지 않은 쪽을 따로 센다(19절) | 19절: 넘으면 `TooMany`이고 말없이 자르지 않는다 |
| 5 | 매니페스트는 한도보다 1바이트 더까지만 읽고 그 길이로 `TooLarge`를 본다 | 19절: 매니페스트마다 1 MiB |
| 6 | 주어진 자리를 나열하지 못하면, 폴더가 없어서여도 `Unreadable`이다(`detail`은 시스템의 글). 그래서 `.hbstudio\packs`가 없는 프로젝트에 프로젝트 자리를 주면 문제 하나다 | 19절: 자리를 나열하지 못하면 `Unreadable`, 주지 않은 자리는 문제가 아니다 |
| 7 | 적재는 나열된 `pack.toml`에 발견이 읽은 바이트를 쓰고 다시 읽지 않는다: 한 팩의 복호한 매니페스트와 다이제스트가 같은 바이트다. 나열된 파일이 "없음"이면(시스템의 `NotFound`) `Missing`, 그 밖의 읽기 실패는 `Unreadable`이다. 나열된 파일에는 크기 한도가 없다(`hbs_catalog::PartProblem::Unreadable`의 문서 주석에서 "적재기의 한도" 문장을 지웠다) | 29.1절의 3: 나열된 파일을 모두 `read_input`으로 읽는다. 29.1절의 6: 한도는 발견과 `read_input`의 것 |
| 8 | 매니페스트가 없는 팩(읽히지 않거나 복호되지 않은 팩)에는 `states`도 `[pack]` 고정도 대지 않는다: 견줄 id가 없다. 그 고정은 `unmatched_pins`에 든다 | 29.1절의 4, 5 |
| 9 | 그룹 `[[command]]`의 id는 매니페스트에 쓴 글을 `TypeId`로 읽어 `CommandId { name, major: Some(major) }`로 짓는다. 복호된 매니페스트에서는 언제나 그 꼴이다(`hbs_bench.md` 30절의 19). 아니면 깨진 내부 불변식이다 | 29.1절의 3: `id`는 매니페스트의 `<팩>.<그룹>@<major>` |
| 10 | 패치의 트리는 `parse_toml(source)`와 같아야 한다. 다르면(소스가 TOML이 아닐 때 포함) `StaleTree`다 | 21절: `source`에 속하지 않는 트리(바이트 밖의 범위, 키의 범위에 그 키가 아닌 바이트) |
| 11 | 넣기와 지우기를 받는 표는 뿌리와 자기 머리가 있는 표(`[a]`, 부모로 먼저 이름이 나온 표 포함)다. 인라인 표, 점 키가 만든 표, 머리에 부모로만 이름이 있는 표, 스칼라와 배열은 `NotATable`이다. `patch_remove_key`는 `<키> = <값>` 한 쌍만 지운다: 머리 표, 점 키가 만든 표, 부모로만 있는 표, 표 배열은 `NotAScalar`, 인라인 표나 점 키 안의 쌍은 `NotATable`이다. 점 키의 줄을 지우면 같은 부모를 먼저 쓴 줄이 바뀌어 부모의 키 범위가 옮겨 가므로, 국소성(21절)을 지킬 수 없다 | 21절: 다른 꼴을 다시 써야 하는 연산은 `NotAScalar`나 `NotATable` |
| 12 | `patch_set_value`는 글, 정수, 참거짓 말고 부동소수와 날짜의 토큰도 바꾼다(한 스칼라 토큰이다). 배열과 표는 `NotAScalar`다. 빈 경로, 스칼라나 배열을 지나는 경로는 `NoSuchPath`다: 표 배열의 원소와 배열 안의 값은 키 경로로 닿지 않는다 | 21절: 그 키의 값 토큰. 경로는 키의 열이다 |
| 13 | 표 몸의 마지막 줄은 그 표의 몸(머리 끝부터 다음 표 머리 앞까지)에 쓴 마지막 키/값 쌍이 끝나는 줄이다: 여러 줄 값은 값이 끝나는 줄, 점 키의 쌍도 센다, 같은 줄의 주석을 포함한다. 쌍이 없는 머리 표는 머리 줄(같은 줄의 주석 포함) 뒤다. 규칙 (d)를 머리 표에도 같게 읽었다 | 21절: 그 표의 몸의 마지막 줄 끝. (d)는 뿌리 표만 적었다 |
| 14 | 넣기의 줄바꿈은 그 뒤에 넣는 줄의 줄바꿈이고, 그 줄에 줄바꿈이 없으면 문서의 줄바꿈이다. 뿌리의 쌍이 없어 첫 표 머리 앞에 넣을 때는 그 머리 줄의 시작에 `<키> = <값>`과 문서의 줄바꿈이다 | 21절의 표("그 줄의 것")와 (b), (d) |
| 15 | `patch_append_table`의 파일 끝: 문서가 줄바꿈으로 끝나면 머리와 항목마다 뒤에 문서의 줄바꿈, 줄바꿈 없이 끝나면 문서의 줄바꿈을 먼저 쓰고 마지막 줄에는 붙이지 않는다, 빈 문서(BOM만 있는 문서 포함)는 줄마다 뒤에 LF다((a), (b)와 같다). 앞에 빈 줄을 두지 않는다. 빈 머리는 `NotATable`, 이미 있는 표(부모로만 있는 표 포함: 머리를 주면 그 표의 범위가 바뀐다)는 `KeyExists`, 위의 표가 머리 표나 부모로만 있는 표가 아니면 `NotATable`, 항목의 키가 겹치면 `KeyExists`다 | 21절: 파일 끝의 빈 범위, `[<머리>]`와 항목들, 줄바꿈은 파일의 것 |
| 16 | 키는 `[A-Za-z0-9_-]`만이면 맨 키, 아니면 기본 글이다. 기본 글은 `"`, `\`, 짧은 탈출이 있는 다섯(`\b \t \n \f \r`), 그 밖의 제어 문자(`\uXXXX`)를 탈출한다. 정수는 `i128`의 십진수 그대로 쓴다 | 21절: TOML이 요구하는 탈출을 한 기본 글, 십진 정수 |
| 17 | 규칙 (c)는 지운 줄 앞의 줄바꿈 하나만 지운다. 그 앞 줄이 빈 줄이면 결과는 줄바꿈으로 끝난다 | 21절 (c): 그 앞의 줄바꿈도 지운다 |
| 18 | ELF: 프로그램 머리 수가 구역 머리에 있는 파일(`PN_XNUM`, 0xFFFF)은 읽지 않고 `Malformed`다. 프로그램 머리 항목 크기가 머리보다 작은 것, 적재 구간의 데이터가 파일 밖인 것도 `Malformed`다. `at`: 짧은 머리는 파일의 끝, 그 밖은 잘못된 필드의 첫 바이트(`e_phoff`, `e_phentsize`, `e_phnum`, `p_offset`, `p_filesz`), 겹침은 파일에서 나중인 프로그램 머리의 시작 | 22절: 머리가 짧거나 표가 파일 밖이거나 끝이 `u64`를 넘으면 `Malformed`, `at`은 잘못이 있는 바이트 |
| 19 | Intel HEX: 레코드 앞뒤와 사이, 끝 레코드 뒤에는 ASCII 공백(빈칸, 탭, CR, LF, FF)만 온다. 16진수는 대소문자 둘 다다. 레코드의 길이가 바이트 수가 말하는 것과 다르면, 01에 데이터가 있으면, 02와 04가 2바이트가 아니면, 03과 05가 4바이트가 아니면 `Malformed`다. 02의 주소는 `세그먼트 × 16 + 오프셋`, 04는 `상위 × 65536 + 오프셋`이고 64 KiB 경계에서 감싸지 않는다. `at`: 체크섬은 그 첫 자리, 형식은 그 첫 자리, 바이트 수의 잘못은 바이트 수, 끝 레코드 없음은 파일의 끝, 겹침은 파일에서 나중인 레코드의 `:` | 22절: 레코드 00, 01, 02, 04를 읽고 03, 05는 버린다, 체크섬, 이어진 데이터는 하나로, 끝 레코드가 없으면 `Malformed` |
| 20 | 이진 파일의 끝이 `u64`를 넘으면 `Malformed { format: Binary }`이고 `at`은 마지막 주소를 넘는 첫 바이트다. 발췌는 없다(글이 아니다) | 22절: 구간 하나 `base ..= base + 길이 - 1` |
| 21 | import의 대소문자: 쓴 조각마다 그 폴더를 나열해 이름이 정확히 같은 항목을 찾고, 없으면 대소문자만 다른(유니코드 소문자가 같은) 항목을 찾는다(여럿이면 바이트 차례로 첫째). 그것도 없거나 폴더가 없으면 `Missing`이다. 파일 시스템과 상관없이 같은 답이다. `on_disk`는 쓴 경로를 디스크의 철자로 고친 글이다(`/`로 잇고, `.`과 `..`은 쓴 그대로). 폴더를 나열하지 못하면 그 폴더의 `Unreadable`이다. 폴더 없이 파일 이름만인 `importing_file`은 현재 폴더를 나열한다 | 23절: 대소문자는 경로의 조각마다 디스크의 이름과 견준다. `on_disk`의 꼴은 적지 않았다 |

## 32. 이름 지은 프로필의 파일 (`profile_beside`, S2-N16a)

`duts` 줄이 나열한 프로필(목록의 프로필)을 어느 파일에서 찾는지는 계획 OD-69 (a)가 정했다: 실행 프로필의 폴더의 `<이름>.dut.toml`이고 그 `extends` 사슬을 읽는다. 명령줄(`hbs_cli.md` 20.4절의 A8)과 작업공간(S2-G11)이 한 규칙을 쓰도록 그 규칙은 이 함수 하나다(꾸러미 S2-CG 결정 27절의 6). 구현 꾸러미 S2-N16a가 더했다. 진짜 본문이다.

```rust
pub fn profile_beside(profile: &Path, name: &Name) -> PathBuf;                                    // 진짜
```

- 답은 `profile`의 마지막 조각을 `<name>.dut.toml`로 바꾼 경로다(`Path::with_file_name`): `profile`의 폴더의 그 파일이다. 폴더 없는 파일 이름이면 답도 폴더가 없다(`resolve_sibling`과 같다). 경로를 짓기만 하고 있는지 보지 않는다. 없는 파일은 그것을 읽는 쪽(`read_profile_chain`)이 `Input(Read)`로 알린다.
- `name`은 `hbs_schema::Name`이라 경로 구분자나 `.`이 없다. 그래서 답은 언제나 `profile`의 폴더 안의 파일이고, 답의 `profile_name_of`는 `name`이다.
- `extends`가 이름 짓는 조상도 같은 규칙이다(17절: "그 파일 옆의 `<이름>.dut.toml`"). `read_profile_chain`이 이 함수로 다음 파일을 짓는다. 한 규칙을 두 곳에 쓰지 않는다.
- 목록의 프로필의 기준은 실행 프로필의 **잎** 파일이다(조상이 다른 폴더에 있을 수 없다: 조상도 이 규칙으로 잎의 폴더에 있다).
- 시험: `tests/path_rules`의 `a_named_profile_is_the_file_of_that_name_beside_the_naming_profile`(한글과 빈칸이 든 절대 경로, `/`로 쓴 상대 경로, 폴더 없는 파일 이름. 답의 `profile_name_of`). `extends`가 이 규칙으로 읽는 파일은 `tests/chains`의 `ecu_b` 사슬이 본다. 잡는 변이: 다른 끝맺음이나 대소문자, 옛 파일 이름 뒤에 붙임, 다른 폴더(위 폴더, 또는 폴더를 뺌), 폴더 없는 이름에 폴더를 지어 붙임.

## 33. 제품 팩 확인 (`product_state`, 계약 변경 S3-CS 행 CS-b)

3단계 안전 관문의 I4다(N 계획 OD-36 (a), 부록 1 1.7절 CS-b의 2, 설계 4장 "신뢰와 안전"). 2단계에는 제품 자리의 팩을 확인하는 길이 없어 std가 언제나 `ProductUnverified`였다(`hbs_catalog.md` 23.3절). 이 절이 그 길이다. 표면은 14절의 "제품 팩 확인"이다. 진짜 본문이다.

- **기대 표.** 이 판의 제품이 싣는 `std 0.7.1` 한 줄이다. 팩 지문은 `sha256:4d08d5426d064f5d497cb3749b68f7192f614f799fcc9224b451243c317939e9`다. 파일별 원문과 팩 지문은 `fixtures/s7/csv/std.digests`에 있다. 동결 입력 `std 0.3.0`은 `fixtures/s4/frozen-product/packs`에 보존한다. 그 판과 지문은 현재 제품의 확인을 받지 않는다.
- **0.6.0(FX-D26, 판단 D-26).** `supply.type.toml`이 두 그룹에 보호 선언을 달고 `pack.toml`의 판이 올랐다(`hbs_catalog.md` 17.5절). 바뀐 지문 셋(`supply.type.toml` `f22c9f8f…52b08`, `pack.toml` `75fd5e2a…19315`, 팩 `25be8f88…5e8b9`)은 Git Bash `sha256sum`과 `Get-FileHash -Algorithm SHA256`으로 손 계산했다(팩 지문은 20절의 정렬한 `file` 줄). 같은 방법으로 0.5.0의 `1fd7237f…ddfbc`를 먼저 재현했다. 0.5.0을 싣는 설치는 그 판에서 `ProductUnverified`였다(그 판의 빌드가 필요하다). 데모 0.2.0과 std 0.6.0과 고정 `demo.fan`의 레지스트리 내용 다이제스트(29.2절)는 `f70005a39299c0bafd2686ffee176a5aa9eb91c204f6bd2135068617fe72a26c`였다(0.5.0과는 `68cab0fd…a16a7`이었고 같은 방법으로 재현했다).
- **0.7.0(FX-STD7, 판정 99의 GEN-V-12).** `supply.type.toml`의 쌍둥이가 전류 제한을 적고(두 읽기의 `when`과 `case`, 트립 규칙의 조건) `pack.toml`의 판이 올랐다(`hbs_catalog.md` 17.6절). 바뀐 지문 셋(`supply.type.toml` 4385바이트 179줄 `6cd9b849d8b34877902b516c74f2687b621d0622a2d48587c25efb5ebd2ebc14`, `pack.toml` 550바이트 32줄 `22f5390b197bbca943c7f4fca6a257e65237f56e32505ace620c8e24d08d9b5e`, 팩 `0fce9303…5f8e7`)은 Git Bash `sha256sum`과, 따로 지은 바이트를 `Get-FileHash -Algorithm SHA256`으로 손 계산했다(팩 지문은 20절의 정렬한 `file` 줄). 같은 두 방법으로 0.6.0의 팩 지문 `25be8f88…5e8b9`와 레지스트리 내용 다이제스트 `f70005a3…2a26c`를 먼저 재현했다. 0.6.0을 싣는 설치는 이 판에서 `ProductUnverified`다(`tests/product_check`가 그 판과 지문을 본다). 데모 0.2.0과 std 0.7.0과 고정 `demo.fan`의 레지스트리 내용 다이제스트는 `d3c1344d83854a29f81da93d5bbe64982b2e1154bdea9a23f0e6e23248c98c31`다. 손으로 적은 곳: `hbs_cli`의 `tests/bench_run/interactive.rs`, `interactive/safety.rs`, `hbs_workspace`의 `tests/trust`.
- **0.7.1(꾸러미 LIC, [ADR 0048](../adr/0048-license-mit-or-apache-2.0.md)).** `pack.toml`의 `license`가 자리표시 `LicenseRef-hbstudio` 대신 `MIT OR Apache-2.0`이고 판이 올랐다(패치 자리, `hbs_catalog.md` 17.7절). 다른 파일 일곱의 바이트는 0.7.0 그대로다. 바뀐 지문 둘(`pack.toml` 548바이트 32줄 `d7204c95cce8f458bf8ff559426578e15a229e3717ca0d7f92c7c86ac419b56b`, 팩 `4d08d542…939e9`)은 Git Bash `sha256sum`과, PowerShell이 따로 지은 바이트를 `Get-FileHash`와 .NET `SHA256`으로 손 계산했다(팩 지문은 20절의 정렬한 `file` 줄). 같은 두 방법으로 0.7.0의 팩 지문 `0fce9303…5f8e7`와 레지스트리 내용 다이제스트 `d3c1344d…98c31`를 먼저 재현했다. 0.7.0을 싣는 설치는 이 판에서 `ProductUnverified`다(`tests/product_check`가 그 판과 지문, 0.6.0의 판과 지문을 본다). 데모 0.2.0과 std 0.7.1과 고정 `demo.fan`의 레지스트리 내용 다이제스트는 `48a34e57f5c18dd25587ab8afc59caca03ca5a55f564094af93eab53a972939e`다. 손으로 적은 곳은 0.7.0과 같다. 적재기가 읽은 매니페스트의 판과 `license`(`ManifestPart`)도 `tests/product_check`가 본다.
- **함수 하나.** `product_state(id, version, digest)`는 표의 한 줄이 그 id, 판(`major.minor.patch`), 팩 다이제스트를 바이트로 모두 가질 때만 `Product`이고, 그 밖은 `ProductUnverified`다. `digest`가 `None`(나열된 파일 가운데 읽지 못한 것이 있다)이면 `ProductUnverified`다. 자리의 경로, 폴더와 파일의 이름, 서명은 보지 않는다.
- **부르는 곳.** `load_registry`가 제품 자리의 팩마다 부르고, 그 답이 그 팩의 상태다(29.1절의 4). `states`는 제품 자리의 팩에 쓰지 않는다: 허용 기록이 확인을 대신하지 않는다(계약 변경 S3-CS 수정 회차, 꾸러미 S3-C 결정 20절, 검토 F1, fail-closed. 제품 팩은 허용이 필요 없다). 명령줄(`hbs_cli`의 적재)과 앱(`hbs_workspace`의 레지스트리 공급)이 그 적재기로 레지스트리를 지으므로 같은 std에 같은 상태다(HB-20, views R-8, T-7). 둘째 구현은 없다. 사용자 자리와 프로젝트 자리의 팩에는 부르지 않는다: 그 팩은 제품이 아니다.
- **상태가 뜻하는 것.** `Product`는 허용이 필요 없는 상태다(`hbs_catalog.md` 23.3절). `ProductUnverified`를 프로세스 시작(그 팩의 드라이버)과 무장에서 받지 않는 것은 엔진과 호스트의 몫이다(S3-N2, S3-N4l. N 계획 OD-36 (a)): 시뮬레이션 실행은 2단계처럼 받는다(팩 프로세스가 없다).

**시험**(`tests/product_check`). 손 파일 여덟의 지문, 현재 제품 판·팩 지문, 이전 제품 판의 거부를 검사한다. 함수: 표의 값이면 `Product`, 판(`0.3.1`, `0.2.0`), id(`std2`), 다이제스트가 다르거나 다이제스트가 없으면 `ProductUnverified`. 적재기: 저장소의 제품 자리의 std가 `Product`, 한글과 빈칸이 든 스크래치 자리에 둔 사본도 `Product`이고, 나열된 파일 하나에 한 바이트를 더하거나, 매니페스트의 판을 바꾸거나, 다른 id로 두면 `ProductUnverified`다. 수정 회차: 한 바이트를 바꾼 사본은 `states`가 `std`를 `Product`, `Enabled`, `Changed`, `Development`로 이름 지어도 `ProductUnverified`이고, 바꾸지 않은 사본은 `states`가 `NotEnabled`로 이름 지어도 `Product`다(`no_state_given_stands_in_for_the_check_of_a_product_pack`).

**보장.** 표에 없는 팩, 표와 한 바이트라도 다른 팩은 `Product`가 되지 않고, `states`가 무엇을 말하든 그렇다(`Enabled`도 되지 않는다). 같은 바이트는 어느 PC의 어느 제품 자리에서도 같은 답이다.

**호출자가 가정하면 안 되는 것.** `Product`인 팩이 장비에 안전하다(검증 수준은 따로다, 정직성 규칙 8). 표가 이 판 밖의 std를 안다. 제품 자리 밖의 같은 바이트가 `Product`다(사용자 자리와 프로젝트 자리에는 부르지 않는다).

### 33.1 프로그램을 싣는 제품 팩 (꾸러미 CALC-N2, ADR 0059 3)

제품 팩 `calc`는 빌드가 짓는 프로그램(`bin/hbs-cmd-calc.exe`)을 나열한다. 그 바이트는 빌드마다 달라 위의 표처럼 팩 전체의 지문으로 적을 수 없다. 그래서 표를 하나 더 두고 확인의 입력을 바꿨다. 위의 표와 std의 답은 그대로다.

```rust
pub struct ExpectedProgramPack {                 // Clone, Copy, Debug, PartialEq, Eq
    pub id: &'static str,
    pub version: &'static str,
    pub programs: &'static [&'static str],       // 나열한 파일 가운데 빌드가 짓는 것
    pub declarations: &'static str,              // 그 밖의 나열한 파일의 팩 지문(20절의 식)
}
pub const PRODUCT_PROGRAM_PACKS: &[ExpectedProgramPack];   // calc 1.0.0 한 줄
pub fn product_digest(id: &TypeName, files: &[(String, Digest)]) -> Option<Digest>;
pub fn product_state(id: &TypeName, version: &str, digest: Option<&Digest>) -> PackState;  // 꼴 그대로
```

- **`product_digest`.** 확인이 견줄 지문이다: `PRODUCT_PROGRAM_PACKS`의 id면 그 프로그램을 뺀 나열한 파일의 팩 지문이고 프로그램 하나라도 파일 목록에 없으면 `None`, 그 밖의 id면 모든 나열한 파일의 팩 지문(= 팩 지문)이다. `files`는 나열한 경로와 그 파일 지문이다.
- **`product_state`.** 인자 `digest`는 그 팩의 `product_digest`다. `PRODUCT_PACK_TABLE`의 한 줄이 그 id, 판, 지문을 가지거나 `PRODUCT_PROGRAM_PACKS`의 한 줄이 그 id, 판, 선언 지문을 가질 때만 `Product`다. std의 `product_digest`는 팩 지문이므로 std의 답과 앞 판의 부름(`hbs_driver_std`의 `load.rs`, 표 `PRODUCT_PACK_TABLE`만 돈다)은 그대로다.
- **부르는 곳.** `load_registry`(29.1절의 4: 나열한 파일을 모두 읽었을 때 그 목록으로 `product_digest`를 짓고 `product_state`에 준다. 레지스트리의 팩 지문 `PackPart::digest`는 여전히 모든 파일의 팩 지문이다), `hbs_cli`의 팩 관리자 검사(`packs/management.rs`, `executable_pack::Files::members`의 지문), `hbs_cli`의 제품 자리 팩 시험(`packs/command_test.rs`의 `pinned_for_test`).
- **calc의 줄.** id `calc`, 판 `1.0.0`, 프로그램 `bin/hbs-cmd-calc.exe`, 선언 지문 `sha256:8677d0e1586b55377e9a25aab3c4761ca66532a277a80a36712c31175d0ba986`(`pack.toml` `48dbf989…4d3760`, `vectors/calc.vectors.toml` `7ad7ee7d…ed2d68`의 정렬한 `file` 줄. Git Bash `sha256sum`과 `Get-FileHash`로 따로 셌다). 손 기준은 `fixtures/s11/calc/calc.digests`다.
- **보지 않는 것.** 프로그램의 바이트. 프로그램이 나열한 파일로 읽혔는지(있는지)만 본다. 이유와 한계는 `hbs_catalog.md`의 「제품 자리의 확인」이다.
- **시험**(`tests/product_check`). 표의 calc와 손 지문, 저장소의 `packs/calc/`가 `fixtures/s11/calc/`의 바이트임, 저장소의 제품 자리에서 calc는 프로그램이 없어 `ProductUnverified`이고 그 파일의 `Missing` 문제가 남음, 스크래치 자리의 사본은 프로그램의 바이트가 달라도 `Product`(팩 지문은 다르다)이고 프로그램이 없거나 선언 한 바이트가 다르거나 판이 다르면 `ProductUnverified`, `product_digest`와 `product_state`의 표(다른 id·판, std의 id, 프로그램을 넣은 팩 지문, 없음).

## 34. 계약 변경 S3-CS 행 CS-b가 정한 읽기

주도 세션의 확인을 기다린다.

| # | 정한 것 | 계획과 설계가 말한 것 |
|---|---|---|
| 1 | 사용자 자리를 주지 않으면(`PackPlaces::user`가 `None`) 적재기는 `not_read: [User]`를 준다. 앱(S3-GW2 전)은 주지 않고 명령줄은 언제나 준다. 그래서 `RegistryProblem::PlaceNotRead { User }`는 갈래로 남고 앱의 길이며, 1·2단계 기준(명령줄)에서 없어진다 | 부록 1 1.7절 CS-b의 3: "`PlaceNotRead { User }`가 없어짐". 꾸러미 S3-C 결정 6절의 3: 앱이 그 사실을 보이는 길(지금의 `PlaceNotRead { User }`)은 앱의 길로 남긴다 |
| 2 | 사용자 자리 폴더가 없으면 팩이 없는 자리이고 문제가 아니다. 그 자리를 알 수 없으면(known-folder 호출의 실패) `hbs.exe`는 읽기 전에 종료 2로 멈춘다(`hbs_cli.md` 8.5절): 고정한 사용자 팩 없이 도는 실행은 프로젝트가 말한 실행이 아니다 | 지시서 추측 금지의 4: 작성자가 정해 문서에 적는다. Step 0 2.6절: `NotRead { User }`를 남기면 기록에 든다(남기지 않았다) |
| 3 | 고정은 사용자 자리의 id 폴더 이름(매니페스트를 읽기 전)으로 본다. 고정하지 않은 팩은 매니페스트를 복호하지 않고 나열된 파일을 읽지 않는다 | ADR 0032 H: "고정한 팩만 고려한다". 고려하지 않는 팩을 읽으면 그 팩의 지적이 문제 줄로 보인다 |
| 4 | 사용자 자리에서 고정한 id의 판 폴더에 매니페스트가 없으면 `ManifestMissing`이다(제품 자리처럼. 수정 회차부터 그 판은 판을 알 수 없는 폴더이기도 하다, 11) | 설계 4장: 사용자 자리는 설치하는 자리다. 프로젝트 자리의 폴더는 팩이 아니어도 된다 |
| 5 | 링크는 폴더를 가리키든 파일을 가리키든 `Linked` 하나다. 명령줄의 글은 링크의 종류를 말하지 않는다(`쓸 수 없음(링크는 따라가지 않음)`, 수정 회차의 검토 F7): 따라가지 않으므로 무엇을 가리키는지 읽지 않는다 | 꾸러미 S2-C 결정 55절의 2: "링크한 팩 폴더". 파일을 가리키는 링크도 따라가면 자리 밖을 읽는다 |
| 6 | 판 폴더의 이름은 판으로 읽지 않는다. 고정이 맞는 사용자 판이 둘이면(같은 판의 두 폴더도) 고르지 않는다 | AGENTS 2의 1. FB-8 |
| 7 | (수정 회차에 바꿨다) 제품 자리의 팩은 제품 팩 확인의 답만 상태로 가진다: `states`는 적용되지 않는다(제품 팩은 허용이 필요 없고, 허용 기록으로 확인을 대신하지 않는다, fail-closed). 처음의 읽기("`states`가 이름 지으면 그 상태")는 한 바이트를 바꾼 std가 `states`의 한 줄로 `Product`나 `Enabled`가 되게 했다(검토 F1) | 꾸러미 S3-C 결정 20절(F1·C1). 관문 I4 |
| 8 | 사용자 자리의 고정한 id의 폴더는 자리를 나열해 찾지 않고 id로 바로 찾는다. 그 이름은 시스템의 경로(`fs::canonicalize`)의 마지막 이름을 id와 바이트로 견준다 | 검토 F3: 나열을 한도에서 멈추면 시스템의 나열 차례 뒤의 고정한 폴더가 빠진다. 이름은 대소문자를 가린다(`hbs_schema`의 이름), 대소문자를 가리지 않는 시스템은 다른 철자도 찾는다 |
| 9 | 한도는 세는 항목(폴더, 링크, 읽지 못한 항목)으로 세고 넘는 첫 항목에서 나열을 멈춘다. 사용자 자리는 고정한 쪽(넘으면 `TooMany`)과 고정하지 않은 쪽(넘으면 새 갈래 `NotPinnedTooMany`, 고정한 팩은 그대로)을 따로 센다. 넘은 쪽의 다른 문제는 들지 않는다 | 검토 F3·F4, 꾸러미 S3-C 결정 20절: "고정한 팩의 판 폴더만 세고, 일의 양과 문제 줄 수를 묶는다". `TooMany`의 뜻("그 자리의 팩은 없다")을 고정하지 않은 쪽에 쓰면 고정한 팩이 쓰이는데도 쓰이지 않는다고 말한다 |
| 10 | 고정하지 않은 id의 판 폴더는 들여다보지 않고 `NotPinned`다(`pack.toml`이 없어도) | ADR 0032 H: 고정한 팩만 고려한다. 고려하지 않는 폴더에서 `ManifestMissing`을 말하려면 그 폴더를 읽어야 한다 |
| 11 | 판을 알 수 없는 고정(`PlaceProblem::PinFitUnknown`)은 매니페스트가 복호되지 않은 판 말고도 발견이 판을 읽지 못한 고정한 폴더(매니페스트 없음, 링크, 너무 큼, 읽지 못함, 링크이거나 나열하지 못한 id 폴더, 링크인 자리와 `TooMany`의 모든 고정한 id)에 선다. 그 고정은 어느 자리의 그 id도 고르지 않는다. 그것은 `RegistryParts`의 새 필드가 아니라 장소 문제다: 범위 밖의 `hbs_plan` 시험이 `RegistryParts`와 `PackPart`의 리터럴을 짓는다 | 꾸러미 S3-C 결정 20절의 C4: 깨진 판을 후보에서 말없이 빼지 않는다. 판을 읽지 못한 까닭이 무엇이든 그 판이 고정에 맞는지는 모르는 값이다(AGENTS 2의 2) |
| 12 | 링크는 자리의 폴더 자체, `pack.toml`, 나열된 파일의 경로에서도 따라가지 않는다(29.7절 보장 2를 좁히지 않고 코드를 넓혔다). 자리의 폴더보다 위는 부르는 쪽의 경로다 | 검토 F2. 꾸러미 S3-C 결정 20절: 따라가는 링크가 말없이 남지 않는다 |

**링크 시험의 수단.** 꾸러미 S3-C 결정 6절의 3은 링크한 팩 폴더의 시험을 junction으로, 시험 코드가 worktree의 `target\` 아래에 Win32로 만들라고 했다. 이 크레이트의 시험에는 그 Win32 호출이 없다: junction을 짓는 `DeviceIoControl`(`FSCTL_SET_REPARSE_POINT`)은 `windows`의 기능 `Win32_System_IO`(와 `Win32_Storage_FileSystem`)에 있고 이 크레이트의 매니페스트는 `Win32_System_Com`, `Win32_UI_Shell`만 켠다(매니페스트는 이 꾸러미의 범위 밖이다). FFI 선언은 정책이 막는다(`layers.json`의 `ffi`). 툴체인 1.98.1의 `std::os::windows::fs::junction_point`는 안정판이 아니다(`E0658`, 꾸러미 worktree에서 확인). 그래서 실제 링크를 만든 시험은 없고, 항목의 종류(링크, 폴더, 그 밖)를 가르는 규칙, 링크도 세는 한도, 나열 속 링크의 `Linked`는 `src/discover.rs`의 단위 시험이, 링크의 자리 안 이름과 나열된 경로의 조각마다의 물음은 `src/load.rs`의 단위 시험이 손으로 지은 값으로 본다(수정 회차). 자리의 폴더 자체와 `pack.toml`이 링크일 때의 갈래는 실제 링크가 있어야 지나므로 시험이 없다. 실제 junction 시험은 그 수단(이 크레이트의 dev 매니페스트에 기능, 또는 `hbs_testkit`의 junction 함수)이 생기는 꾸러미가 더한다(꾸러미 S3-CS 보고의 요청). 말없이 통과하는 시험은 없다: 링크를 만들지 못하고 넘기는 시험을 두지 않았다.

## 35. 입력 한도 표 (S3-CX a)

S2-R arch-4, N 계획 OD-4, ER-6, RS-5·RS-9·ST-3의 공통 읽기다. `InputClass`는 파일 이름에서 추정한 종류가 아니라 호출자가 아는 용도다. `INPUT_LIMITS`가 표 하나이고 `InputClass::limits()`가 그 행을 준다. `FileKind`와 기존 타입의 모양은 바꾸지 않았다.

| InputClass | 바이트 상한 | 줄 내용 바이트 상한 | 이유 |
|---|---:|---:|---|
| Test | 2097152 | 65536 | 편집기와 같은 테스트 |
| Import | 2097152 | 65536 | 같은 `.hbt` 문법과 편집 한도 |
| Procedure | 2097152 | 65536 | 같은 `.hbt` 문법과 편집 한도 |
| DutLayer | 2097152 | 65536 | 층마다 편집 가능한 선언 문서 |
| SimModel | 2097152 | 65536 | 편집 가능한 모델 선언 |
| Bench | 2097152 | 65536 | 편집 가능한 배선 선언 |
| Project | 2097152 | 65536 | 편집 가능한 고정 선언 |
| Manifest | 1048576 | 1048576 | 기존 MANIFEST_BYTES_MAX; 긴 한 줄 파일 목록도 기존 발견 한도까지 받음 |
| TypeFile | 2097152 | 65536 | 편집 가능한 타입 선언 |
| CommandFile | 2097152 | 65536 | 팩이 선언한 `.hbt` 명령 파일 |
| Image | 67108864 | 해당 없음(None) | 기존 IMAGE_BYTES_MAX; 이진 바이트 |
| MachineStore | 2097152 | 65536 | 한 파일 메모리와 한 기록 줄을 제한; 파일 형식에 기대지 않음 |
| DriverDescriptor | 2097152 | 65536 | 편집하는 기술 파일, 디코더에 앞선 바이트 예산 |
| ConformanceVector | 2097152 | 65536 | 텍스트 적합성 벡터 파일, 바이트 표도 같은 한도 |
| DriverTemplate | 2097152 | 65536 | 제품 템플릿 파일 한 개, 기술 파일과 같은 편집 한도 |

`TEXT_INPUT_BYTES_MAX`와 `TEXT_INPUT_LINE_MAX`는 2097152, 65536이다. 매니페스트와 이미지는 기존 상수를 인용한다. 나열되었지만 용도가 선언되지 않은 팩 파일은 내용이 불투명하다(실행 파일도 있을 수 있다). `PACK_PAYLOAD_LIMITS = InputLimits { bytes: 67108864, line: None }`로 읽는다. 이는 문서 종류가 아니라 불투명 페이로드의 읽기 예산이다. 이미지와 같은 64 MiB로 한 파일의 메모리를 묶고 확장자에서 텍스트 여부를 추정하지 않는다. 기술 파일·벡터·템플릿은 선언된 용도의 위 세 행으로 읽는다(S3-C3a d). 템플릿 파일 한도와 템플릿 내부 개수 한도는 별개이며 내부 상수는 bench 32.3절에 있다.

```rust
pub struct InputLimits { pub bytes: u64, pub line: Option<usize> }
pub enum InputLimitExceeded {
    Bytes { size: u64, limit: u64 },
    Line { line: usize, size: usize, limit: usize },
}
pub fn check_input_limits(bytes: &[u8], limits: InputLimits) -> Result<(), InputLimitExceeded>;
pub fn read_input_limited(path: &Path, expected: Option<&Digest>, limits: InputLimits)
    -> Result<InputFile, InputError>;
```

읽기는 파일을 열고 메타데이터 크기를 먼저 본다. 한도보다 크면 본문을 할당·읽기 전에 거절한다. 아니면 최대 한도+1바이트를 읽고 실제 읽은 길이도 검사한다. 늘어난 파일의 관찰 길이는 그 한도 있는 읽기의 길이다. 초과 바이트를 잘라 성공으로 돌려주지 않는다. 크기가 맞으면 UTF-8 여부를 확인하고, 올바른 UTF-8에만 줄 한도를 적용한다. UTF-8이 아니면 바이트를 그대로 돌려 기존 해석기가 같은 위치·발췌 오류를 낸다. 크기도 넘고 UTF-8도 아닌 입력은 크기 오류이며, 크기는 맞지만 UTF-8이 아니면 줄 오류로 대신하지 않는다.

줄 끝은 LF 또는 CRLF다. 홀로 있는 CR은 내용의 한 바이트다. 줄바꿈과 첫 줄의 UTF-8 BOM만 빼고 내용의 바이트를 센다. 두 번째 줄의 BOM은 내용이다. 같은 길이는 허용하고 처음 넘은 줄의 번호(1부터)·길이·한도를 낸다. 성공하면 경로·원본 바이트·BOM·줄바꿈·다이제스트가 그대로이고 `expected`를 기존과 같이 견준다.

한도 초과는 `InputError::Read { path, detail }`의 글에 싣는다. 기존 빠짐없는 match를 깨지 않고 같은 읽기 실패 길로 전달하기 위해서다. 글은 아래 두 꼴의 짝이고 시스템 오류와 달리 고정이다. 언어를 받지 않는 읽기와 `Display`는 제품 기본 언어인 영어를 쓰고, `_in` 읽기(`read_input_limited_in`, `read_profile_chain_in`, `read_import_in`, `load_registry_with_drivers_in`, `read_pack_files_in`)는 받은 언어를 쓴다(FR-ALL-18, 판정 96). 언어를 고른 호스트는 `_in` 읽기를 쓰거나 `read_limited_exact`의 값을 `message_in(lang)`으로 보인다. 바로잡음: 그 글을 실은 `InputError::Read`의 `message_in`은 `detail`을 `운영체제 원문` / `OS message`라 이름 짓는다(4절의 `detail`, 시스템의 글로 본다. 영어 표지 `OS message`는 화면 쪽 시험이 글자 그대로 견주어 꾸러미 UXR-L1 뒤에도 그대로다). 그래서 `_in` 읽기의 한도 글도 그 이름 아래 보인다. 한도를 운영체제의 글과 갈라 보이는 쪽은 `InputError`가 아니라 값(`InputLimitExceeded`)을 지닌다: 작업공간의 프로젝트 파일(`hbs_workspace`의 `ProjectFileProblem::Limit`, 꾸러미 FU-LANG)과 테스트 파일 바꾸기(`scenario_file::FileError::Limit`)다. 작업공간이 언어를 받지 않는 읽기로 읽는 DUT 프로필의 사슬과 절차 파일은 그대로다(`hbs_workspace.md`의 「꾸러미 FU-LANG: 프로젝트 파일의 입력 한도」). 뒤에 바뀜(꾸러미 FU-LIM, main `2461e1b`): `read_input_limited`와 사슬의 `read_profile_chain`은 넘은 한도를 `InputError::Read`의 글에 싣지 않고 값 `InputError::Limit { path, exceeded }`로 준다. 글은 보일 때 그 언어로 짓고(`InputError::message_in`의 `{경로} · {한도의 글}`), `운영체제 원문`이라는 이름은 운영체제의 I/O 오류(`Read`)에만 남는다. `read_input_limited_in`은 없어졌다. `read_profile_chain_in`은 언어가 답을 바꾸지 않는 `read_profile_chain`으로 남았다(조립이 부른다. 뒤에 바뀜, 꾸러미 FU3-UI: 없어졌다. 끝의 「꾸러미 FU-LIM」). 아래 두 꼴의 짝은 그대로이고 `InputLimitExceeded::message_in`의 글이다. import(`read_import_in`)와 나열 파일(`read_pack_files_in`, `load_registry_with_drivers_in`)은 글을 싣는 답이라 지금처럼 받은 언어로 싣는다. 끝의 「꾸러미 FU-LIM: 한도 있는 읽기가 넘은 한도를 값으로」.

- `Unavailable (input limit): size <size> bytes, limit <limit> bytes` / `쓸 수 없음(입력 한도): 크기 <size>바이트, 한도 <limit>바이트`
- `Unavailable (input limit): line <line> is <size> bytes, limit <limit> bytes` / `쓸 수 없음(입력 한도): <line>행 길이 <size>바이트, 한도 <limit>바이트`

채택: CLI A1 Test, A2 Project, A4/A8의 `read_profile_chain`은 층마다 DutLayer, A5 SimModel, A6 Procedure, A7 `read_import`는 Import, A9 Image, fmt Test다. 팩 발견은 Manifest, 적재기는 선언된 타입/그룹에 TypeFile/CommandFile을 쓴다. `read_import`의 초과는 Unreadable, 사슬은 ChainError::Input, 나열 파일은 PartProblem::Unreadable이다(뒤에 바뀜, 꾸러미 FU-LIM, main `2461e1b`: 사슬과 `read_input_limited`의 초과는 `InputError::Limit`이다. 사슬은 `ChainError::Input(InputError::Limit { .. })`). 발견의 기존 TooLarge는 유지한다: 그 값이 가진 크기 정보는 `limit`보다 크다는 하한이고 정확한 크기를 지어내지 않는다. CLI도 그 기존 관계를 보인다.

기존 `read_input`의 표면과 동작은 그대로다. 아직 표를 채택하지 않은 소비자(시뮬레이터의 입력 저장소 읽기 등)까지 이 행에서 바꾸지 않는다. 작업공간의 문서 읽기는 GW2에서 공통 표를 채택한다. 다만 작업공간도 쓰는 `read_import`, `read_profile_chain`, `load_registry`의 디스크 읽기에는 이 한도가 이미 적용된다. 메모리에서 받은 바이트를 확인할 때는 `check_input_limits`를 쓸 수 있다.

보장: 한도 안의 입력은 바이트를 바꾸지 않는다. 한도 초과는 이름 있는 실패이고 부분 입력을 발행하지 않는다. 새 설정·환경 변수·프로세스·장비 IO는 없다. 읽기와 메타데이터 조회는 원자적 스냅샷이 아니며, 임의의 동시 쓰기를 막는다고 가정하지 않는다. 한도 안이라는 것이 UTF-8·TOML·스키마·검사를 통과했다는 뜻도 아니다.

시험: `tests/input_limits`의 손 표 열둘, 바이트 같은 값/한 바이트 초과, UTF-8 순서, BOM·세 줄바꿈·한글 바이트·첫 초과 줄, import/조상 층, 다이제스트·원본 보존. CLI `tests/check/limits`는 네 명령, 직접 입력 다섯, import/목록 프로필, 선언된 타입/명령과 불투명 팩 파일을 실제 적재기로 본다. `loader_cases`는 64 MiB 이미지의 같은 값/한 바이트 초과가 Present/Unreadable인 것을 본다.

## 36. 파일 저장 하나 (S3-CX b)

S2-R arch-5·arch-6, ER-7·WU-10과 계약 50의 fmt 저장을 합친다. 몸은 `save_file` 하나다. CLI의 별도 save 모듈은 삭제했고, G의 문서/설정/UI 상태 저장은 GW2가 이 표면으로 옮긴다. `prepare_save`는 IO 없이 한 번 쓸 이름을 배정한다.

```rust
pub fn prepare_save(target: &Path) -> Result<SaveTarget, SaveFailure>;
pub fn save_file(target: SaveTarget, bytes: &[u8], baseline: SaveBaseline<'_>)
    -> Result<(), SaveFailure>;
pub struct SaveTarget { /* 비공개: target, temporary. Clone 아님 */ }
impl SaveTarget { pub fn path(&self) -> &Path; pub fn temporary(&self) -> &Path; }
pub enum MissingFile { Create, Refuse }
pub enum SaveBaseline<'a> {
    Unchanged { bytes: &'a [u8], missing: MissingFile },
    Absent,
    Seen(&'a SaveVersion),
    Replace,
}
pub enum SaveStep { Compare, WriteTemporary, Replace }
pub struct SaveIoFailure { pub kind: std::io::ErrorKind, pub os_code: Option<i32>, pub detail: String }
pub struct SaveLeftover { pub path: PathBuf, pub failure: SaveIoFailure }
pub enum SaveFailure {
    ChangedOnDisk { disk: SaveVersion },
    Step { step: SaveStep, failure: SaveIoFailure, leftover: Option<SaveLeftover> },
}
// 끝의 「고른 파일」(BB2-FIX-FN, FU3-FIX-A): 고른 파일의 저장은 비교하는 기준만 받는다
pub enum SelectedBaseline<'a> {
    Unchanged { bytes: &'a [u8], missing: MissingFile },
    Absent,
    Seen(&'a SaveVersion),
}
impl<'a> From<SelectedBaseline<'a>> for SaveBaseline<'a>;
pub fn save_selected(selected: &HeldPath, bytes: &[u8], baseline: SelectedBaseline<'_>)
    -> Result<(), SaveFailure>;
#[cfg(windows)] pub fn delete_on_close(file: &File) -> std::io::Result<()>;
```

`SaveTarget`은 이동해서 한 번만 소비한다. 실패해도 같은 이름을 다시 쓸 수 없다. 배정은 프로세스 전체의 AtomicU64 하나이며 스레드/호출자/폴더와 상관없이 1부터 증가한다. 이름은 대상 옆 `.hbs-save-<프로세스 번호>-<n>.tmp`다. 배정한 뒤 쓰지 않았어도 번호는 돌아오지 않는다. u64 번호를 모두 썼으면 WriteTemporary의 오류 `temporary file numbers are used up`이고 0으로 돌리지 않는다. 파일이 이미 있는 이름이면 배타 생성이 실패하며, 그 파일을 지우거나 다른 이름으로 재시도하지 않는다.

| 부르는 쪽/사례 | baseline | 없을 때 | 있을 때 |
|---|---|---|---|
| fmt | Unchanged { 읽은 바이트, Refuse } | ChangedOnDisk(missing), 다시 만들지 않음 | 바이트가 같을 때만 저장 |
| 편집기 IfUnchanged | Unchanged { 마지막 읽거나 쓴 바이트, Create } | 새로 저장 | 바이트가 같을 때만 저장 |
| 새 문서 첫 저장·새 파일 가져오기·내보내기 | Absent | 새로 게시. 비교 뒤 게시 전에 생긴 대상은 Step(Replace, AlreadyExists) | ChangedOnDisk(그 판) |
| 편집기 덮어쓰기 | Seen(사용자가 본 판) | 본 판도 missing일 때만 저장 | 전체 판이 같을 때만 저장 |
| PC 저장, 설정·UI 상태의 명시적인 전체 쓰기 | Replace | 새로 저장 | 비교 없이 의도한 전체 바이트 교체 |

Replace는 자동 선택/실패 대체가 아니다. 호출자가 전체 교체를 의도하거나 자기 잠금으로 읽기·수정을 보호하는 경우에 명시한다. PC 저장의 잠금·파일 형식·폴더 생성 규칙은 계약 51이다. `save_file`은 폴더를 만들지 않고 저장 길/부모 폴더를 고르지 않는다.

비교는 한 번 연 파일을 64 KiB씩 읽고, Unchanged는 바이트를 직접 견준다(길이까지 같아야 한다). Absent는 파일이 있으면 거부한다. Seen은 전체 판을 견준다. 비교 실패에는 그때 읽은 전체 판을 실으며 파일이 없으면 missing이다. 읽기 실패는 Compare의 Io이고 임시 파일을 만들지 않는다. Replace는 비교를 생략한다. 판단 D-18(판정 96)부터 Unchanged와 Seen은 비교 전에 대상의 이름을 붙잡고(아래 "FR 수정 FX-CLI") 교체할 때까지 놓지 않는다.

`SaveVersion`은 Clone/Eq/Hash인 불투명한 판이다. `of(bytes)`, `missing()`, `is_missing()`을 제공한다. 판의 알고리즘은 기존 작업공간 DiskVersion과 같다: 빈 바이트의 digest로 시작해 앞 digest의 글과 64 KiB 조각을 이은 바이트를 차례로 digest한다. 마지막 조각만 짧을 수 있다. 읽기 조각의 경계에 기대지 않고 전체 파일을 메모리에 올리지 않는다. 파일 없음과 빈 파일은 다르다. 실행 입력 digest와 이 판은 다른 값이다. GW2에서 G의 판 구현도 이 표면을 채택한다.

비교 뒤에는 임시 파일을 create_new로 만들고 모든 바이트를 쓰고 sync_all한다. 존재하는 대상의 교체는 임시 파일을 닫고 rename한다. Windows의 Absent 기준은 임시 파일의 열린 핸들로 덮어쓰기 없는 이름 바꾸기를 한다. 비교할 때 있던 대상은 ChangedOnDisk로, 비교 뒤 게시 전에 생긴 대상은 Step(Replace, AlreadyExists)로 알린다. 두 경우 모두 기존 바이트를 보존한다. 부분 바이트를 대상에 쓰지 않는다. 실패하면 자신이 만든 임시 파일을 지우며, 지우기도 실패하면 primary step/failure와 남은 경로·둘째 failure를 함께 돌려준다. 만든 적 없는 파일은 지우지 않는다. 새 파일의 권한·속성으로 교체하며 원래 속성을 옮기지 않는다(기존 계약 그대로).

보장과 한계: 쓰는 것은 요청한 바이트 그대로이고 BOM·줄바꿈을 바꾸지 않는다. 실패는 대상의 옛 바이트를 남긴다(동시에 다른 작성자가 바꾼 바이트까지 되돌리는 보장이 아니다). 저장 도중 프로세스가 끝나도 옛 바이트나 새 바이트가 이름 하나에 남는다(아래 "FR 수정 FX-CLI"의 "프로세스가 끝나도", BB-FN). 판단 D-18부터 Unchanged와 Seen의 기존 대상은 비교와 교체 사이에 다른 작성자가 쓰거나, 이름을 바꾸거나, 지우지 못한다(아래 "FR 수정 FX-CLI"). 호출은 동기 IO이며 UI 호출자는 배경 실행기로 보낸다. 부모 폴더·쓰기 권한·교체 권한이 있다고 가정하지 않는다. 새 설정·환경 변수·네트워크·장비 호출은 없다.

시험은 실제 Windows 공유 모드로 비교 불가/교체 불가, 읽기 전용 속성, 같은 바이트·바뀜·없어짐·다른 판, 선점된 임시 파일, 스레드별 이름을 검사한다. 실패한 교체의 cleanup도 실패하도록 완성된 임시 파일을 공유 모드로 잡아, 두 원인과 남은 바이트 및 다음 저장의 다른 이름을 본다. 이 경우는 저장의 공통 마지막 걸음 `replace`를 직접 부른다. 임시 쓰기 도중의 장치 오류는 실제 디스크로 강제하지 않았다. CLI는 같은 다섯 대상 상태를 공통 함수와 대조하고 기존 fmt 시나리오를 유지한다. 번호 1의 충돌 시험은 다른 fmt 시험의 프로세스 번호 흐름과 섞이지 않게 한도 있는 감독기 안의 독립 작업자에서 돈다.

## 37. 공통 import 매핑과 프로필 사슬 복호 (S3-CX c)

근거: S3-CX 수용 6·7, 계약 50 A4·A7, `hbs_workspace.md` 27.40절의 3. 이름은 읽은 결과를 계획의 source로 옮기는 `import_source`, 읽은 사슬을 복호하는 `decode_profile_chain`으로 정한다. 둘 다 IO 없이 받은 바이트만 쓰며 환경 변수·설정·자리를 읽지 않는다. 기존 ImportRead·ChainError·ProfileChain의 모양은 그대로다.

`import_source(&ImportRead) -> hbs_plan::ImportSource`는 다음 한 표를 구현한다. 빌리는 입력이므로 CLI는 같은 InputFile을 기록 입력/진단용으로 보관할 수 있다. File의 바이트와 digest를 복사하며 다시 해시하거나 정규화하지 않는다. 경로 글은 기존 CLI/G의 to_string_lossy 규칙이다. 정상 호출은 Unicode 경로를 이미 검사했으며, 임의로 만든 비 Unicode 경로가 무손실이라고 가정하지 않는다.

| ImportRead | ImportSource |
|---|---|
| File { path, file } | File { path: path의 글 그대로, bytes: file.bytes, digest: file.digest } |
| Missing | Missing |
| CaseMismatch { on_disk } | CaseMismatch { on_disk } |
| NotText { .. } | NotText |
| PathForm { text } | PathForm { text } |
| Unreadable { detail, .. } | Unreadable { detail } |

NotText의 위치·발췌와 Unreadable의 OS 경로를 ImportSource가 갖는다고 가정하지 않는다. 이 매핑은 기존 답과 같고, import 선언의 원문·위치는 계획 닫힘이 가진다. CLI A7의 닫힘/inputs/실행 digest 순서는 바뀌지 않는다.

`decode_profile_chain(&ProfileChain, &UnitTable) -> Result<DecodedProfileChain, ProfileDecodeError>`:

- DecodedProfileChain은 `profile: Option<DutProfile>`, `layers: Vec<ProfileLayerFindings>`를 지닌다. 각 층은 `path: PathBuf`, `name: String`, `diagnostics: Vec<Diagnostic>`, `procedures: Option<Spanned<String>>`(그 층이 쓴 `procedures` 값과 그 파일 안의 범위, 쓰지 않았거나 층이 복호되지 않았으면 `None`. 판단 D-22: 사슬의 절차는 층마다 읽어 그룹 이름 단위로 합친다, 꾸러미 FX-GEN이 더함)이고 입력의 잎 먼저 차례 그대로다. 진단 없는 파일도 남겨 호출자가 입력 파일과 일대일로 대응할 수 있다.
- 각 파일 이름의 profile_name_of를 expected_name으로 decode_dut_layer에 준다. 한 층이 값을 주지 않아도 뒤 층을 모두 복호한다. 모든 층이 값을 주었을 때만 resolve_profile을 부르고 그 진단을 잎 진단 뒤에 붙인다. 경고뿐이면 profile을 유지하고, 오류가 있으면 None이다. 해석 못한 값을 기본값으로 바꾸거나 깨진 층을 뺀 사슬을 풀이하지 않는다.
- ProfileDecodeError는 `EmptyChain` 또는 `File(ChainError)`다. read_profile_chain의 성공 결과는 비어 있지 않고 이름/UTF-8/TOML이 이미 유효하지만, 호출자가 직접 만든 잘못된 사슬도 panic 없이 거부한다. 파일 오류는 원래 경로·UTF-8 위치·발췌/TOML 이유를 보존한다. 이 오류는 층 스키마의 진단과 다르며 층 복호 결과를 뜻하지 않는다.
- 이 함수는 extends의 파일을 찾아 읽지 않는다. 끊긴 연결은 resolve_profile의 extends-needs-chain 진단이다. 바이트, 경로, digest를 고치거나 다시 계산하지 않는다. 읽개 한도/사슬 한도/사이클 검사는 read_profile_chain의 몫이며 이 함수가 IO로 검증한다고 가정하지 않는다.

| 손 사례 | 답 |
|---|---|
| 가운데 층 깨짐 / 잎 깨짐 / 두 층 깨짐 | 모든 파일별 층 진단, profile 없음, 풀이하지 않음 |
| 모든 층은 복호되나 풀이 오류 | 풀이 진단은 잎, profile 없음 |
| 경고뿐 | 경고는 잎, profile 있음 |
| 이름 불일치 | 해당 층의 name-mismatch, profile 없음 |
| 임의의 빈 사슬·잘못된 UTF-8/TOML | EmptyChain 또는 경로와 원인을 든 File 오류 |

CLI는 옛 import match와 층 복호/풀이 본문을 제거하고 두 함수를 쓴다. 깨진 실행 프로필의 마지막 Decode 줄은 잎부터 처음 error가 있는 파일과 그 파일의 error 수를 쓴다. 기존 처음 오류 파일을 가리키는 의미를 보존하면서, 앞의 진단 목록은 빠짐없이 쓸 수 있기 때문이다. A8의 목록 프로필도 같은 함수를 쓰고 기존 NotLoaded/진단 차례를 유지한다. G의 beside.rs·derived.rs는 이 행에서 바꾸지 않으며 GW2에서 채택한다.

시험: shared_decode의 여섯 import 갈래와 손 사슬 사례, 임의 입력 오류, 실제 hbs check의 가운데/조상 오류 두 줄·종료 2·출력/기록 없음. 기존 CLI의 진단·기록 머리·실행 다이제스트 시험과 G 시험도 핵심 gate에서 확인한다. 1·2단계 기준 바이트는 바꾸지 않는다.

## 38. 엔진과 기록 폴더의 자리 (S3-CX d)

근거: 계약 50 4절의 설치 배치, N OD-51·OD-53, G D-7·D-8·OD-21 (a), S3-C 판정 8절의 7. 자리 규칙을 한 곳에 두되 기존 AppPlaces 리터럴을 깨지 않도록 별도 함수 두 개다. 모두 경로를 짓기만 한다. IO·known-folder 호출·환경 변수·설정 읽기·폴더 생성·링크 해석·프로세스 시작은 없다.

- `engine_path(executable: &Path) -> PathBuf`: 실행 파일의 이름을 `hbs.exe`로 바꾼 형제 경로. 호출자가 current_exe로 얻은 전체 실행 파일 경로를 준다. 예: `C:\EXAMPLE\설치 폴더\hbstudio.exe` → `C:\EXAMPLE\설치 폴더\hbs.exe`. 파일이 없거나 앱 폴더를 얻지 못해도 같은 경로다. 엔진의 존재/실행 가능성과 `쓸 수 없음(이유)`는 실행을 요청하는 쪽이 확인한다.
- `run_folder_place(opened_folder: &Path, project: Option<&Path>) -> PathBuf`: project가 Some이면 그 폴더를 P로, 프로젝트가 없음을 뜻하는 None이면 연 폴더를 P로 골라 `<P>\.hbstudio\runs`를 준다. 선택도 이 함수 안에 있다. 입력 둘은 절대 폴더 경로이며 project는 프로젝트 파일의 경로가 아니다. find_project는 파일의 경로를 받으므로 연 폴더부터 찾는 호출자는 `find_project(opened_folder.join(PROJECT_FILE))`의 성공 결과를 준다. 이때 PROJECT_FILE은 탐색을 시작할 부모를 정하는 이름일 뿐 파일을 만들지 않는다. 이미 분석이 같은 연 폴더의 프로젝트를 찾았다면 그 성공 결과를 재사용한다. 발견 오류를 None으로 바꿔서는 안 된다.

| 호출 | 지은 자리 |
|---|---|
| 연 폴더 O, 찾은 프로젝트 P | `P\.hbstudio\runs` |
| 연 폴더 O, 프로젝트 없음 | `O\.hbstudio\runs` |
| 설치 실행 파일 E | `E`와 같은 폴더의 `hbs.exe` |

이 함수들은 입력 경로의 절대성·존재·권한을 확인하지 않는다. 폴더가 생겼거나 파일이 실행 가능하다고 가정하지 않는다. 실제 실행 폴더는 엔진의 기록 저장소가 만들며(계약 34 3절), `.gitignore` 쓰기는 4단계다. G의 채택과 엔진이 없을 때의 표시/조립은 GW2·G5b다. 시험은 예시 경로와 target 아래 없는 한글/공백 경로로 정확한 꼴·선택·생성 없음을 확인한다.

## 39. 읽은 파일에서 실행 입력 짓기 (S3-CX d)

근거: N OD-83, 계약 50 A12·20.8절, 이 문서 29.3절. `collect_run_inputs`라는 이름은 읽은 파일의 digest를 모으며 다시 읽거나 해시하지 않는 동작을 뜻한다.

```rust
pub struct RunTestFiles<'a> { pub test: &'a InputFile, pub imports: &'a [InputFile] }
pub struct RunInputFiles<'a> {                                 // FX-CLI5: 형식 매개변수를 지움
    pub tests: &'a [RunTestFiles<'a>],
    pub dut: &'a [InputFile],
    pub sim: Option<&'a InputFile>,
    pub procedure: &'a [InputFile],                             // 모든 절차 파일(판단 D-22)
    pub listed: &'a [&'a [InputFile]],
    pub registry: &'a Digest,
}
pub fn collect_run_inputs(files: RunInputFiles<'_>) -> RunInputDigests;
impl RunInputDigests { pub fn as_inputs(&self) -> RunInputs<'_>; }
```

RunTestFiles/RunInputFiles는 빌리는 입력이고 Clone/Copy/Debug다. RunInputDigests는 모은 digest만 소유하는 Clone/Debug/Eq 값이며 내부 목록을 감춘다. 기존 RunInputs는 바꾸지 않았고 as_inputs가 그것을 빌려 준다. CLI와 앱은 파일 바이트를 복사하지 않고 참조 목록만 지을 수 있다.

1. tests는 받은 테스트 차례, dut는 실행 프로필의 잎 먼저 차례다.
2. imports는 tests 차례로 각 테스트의 닫힘 파일을 이어 붙인다. 각 목록은 뿌리 파일을 제외하고 닫힘의 차례다.
3. sim은 있으면 그 파일의 digest, 없으면 None이다. procedure는 실행 프로필의 절차 파일 모두(판단 D-22)의 파일마다의 digest를 그 차례로 모은다. 명령줄과 작업공간(꾸러미 FX-GEN-W2부터, `assemble`이 놓은 차례, `hbs_workspace.md` 27.40.2의 3)이 같은 목록을 준다. 절차 파일이 없는 입력은 빈 목록이다. FX-GEN2가 공개 표면을 넓히기만 하려고 두었던 형식 매개변수와 파일 하나의 꼴(`Option<&InputFile>`, 그 트레잇 `ProcedureFiles`)은 FX-CLI5가 지웠다(FX-GEN-W2 요청 2의 판정): `hbs_cli`의 시험(`tests/run_digests`)과 이 크레이트의 시험(`tests/run_inputs`)이 `procedure: None` 대신 빈 목록을 준다. FX-CLI5가 그 목록의 타입 이름으로 남긴 별칭 `ProcedureFiles`와 `lib.rs`의 다시 내보내기는 FX-CLEAN이 지웠다(판정 96의 FX-CLI5 요청 3): 쓰는 곳이 없고 필드의 타입이 `&'a [InputFile]`이다. 시험: `tests/run_inputs`의 `the_procedure_files_have_no_name_of_their_own`. listed는 A8의 프로필 차례로 각 사슬의 잎 먼저 목록을 이어 붙인다.
4. registry는 제공한 레지스트리 내용 digest다. 타입 집합 digest로 바꾸지 않는다. 순서를 정렬하거나 같은 경로/바이트/digest를 중복 제거하지 않는다. 같은 파일이 서로 다른 목록 또는 두 테스트의 닫힘에 있으면 모두 남는다.
5. 제공된 InputFile.digest를 쓴다. 바이트와 digest가 맞는지는 적재기의 계약이며 이 함수가 다시 읽거나 재해시한다고 가정하지 않는다. 입력 유효성/프로필/계획/실행 대상의 검사는 별도 단계다. 한도가 넘는 목록을 여기서 자르지 않는다. 빈 목록은 그대로이며 성공한 계획을 뜻하지 않는다.

판정 60에 따른 `fixtures/s3/digests/run-import.txt`의 첫 줄은 `hbs-digests 2`다. 파일은 BOM 없는 UTF-8, LF 줄 끝, 마지막 LF 하나이며 `run shared_import` 블록 하나를 담는다. 테스트 파일 `shared.hbt`와 같은 폴더의 `commands.hbt`에는 아래 바이트를 마지막 LF까지 쓴다. 판 1의 큰따옴표 표기를 고쳐 .hbt 문법이 실제 import로 읽는 작은따옴표를 썼다.

```hbt
import 'commands.hbt'
test Shared
  wait 1 ms
```

```hbt
group pause
  wait 1 ms
```

프로필과 모델은 `fixtures/s2/example/duts/ecu_a.dut.toml`과 같은 폴더의 `ecu_a.sim.toml`이다. 레지스트리 줄에는 S3-CS 이후의 `registry example` 다이제스트를 쓴다. 손 기준은 Node.js의 `crypto.createHash('sha256')`와 PowerShell의 .NET `SHA256.ComputeHash`로 독립 계산했다. 두 도구에서 위 테스트의 SHA-256은 `9623dfcc8fabc015ad4b35d0cbcadd2de9c8b467c41ecd1feeaea02572a3c6ff`, import 파일의 SHA-256은 `610e36bd05a7b921eee1210064ea99a73850137ddc24777baee2bb85ffc7dd7e`다. 기준에 적힌 test, dut, sim, import, registry 다섯 줄에서 각각 들여쓰기 두 칸을 빼고 LF를 붙여 이은 바이트의 SHA-256은 `405d9eb8bbdbbf8c0e5f7e3c553ba44d0131901118c4835c42c281f23043ccc1`이다.

파일 크레이트의 시험은 판 2, 블록 이름, 다섯 줄의 종류·차례, LF와 블록의 SHA-256을 확인한다. CLI는 테스트 원문을 분석해 옆 파일을 읽고 import 닫힘에서 얻은 파일들을 수집기에 준다. 앱의 GW2 시험도 같은 두 파일을 실제 분석으로 읽어 실행 입력의 다이제스트를 같은 손 기준에 대조한다. CLI의 기존 열일곱 실행 입력은 `fixtures/s2/digests/runs.txt`의 바이트와 대조한다. 순서·중복·없음은 수집기의 별도 손 사례가 확인한다.

## 40. 기술 파일의 종류와 적재 경계 (계약 35, S3-C3a d)

FileKind::DriverDescriptor는 S3-N5d에서 kind_of의 .driver.toml 분류에 연결됐다. 비어 있지 않은 이름과 정확한 대소문자·접미사를 요구하며 단순 .toml은 계속 Other다. 갈래는 non_exhaustive인 FileKind의 일부이며 범용 확장자 추론으로 다른 입력을 읽지 않는다.

35절 InputClass의 마지막 세 행 DriverDescriptor/ConformanceVector/DriverTemplate은 각 파일 바이트/물리 줄 예산이다. template의 개수·자리 수는 bench의 별도 상수로, 같은 한도의 다른 읽기가 아니다. 바이트 한도는 읽기 전에 이 크레이트가, 구조의 개수 한도는 복호기가 검사한다. 모든 열다섯 행의 경계 시험이 손 표에 대고 돈다.

팩 적재기는 나열된 descriptor의 정확한 바이트/digest를 읽고 parse_toml → bench::descriptor::decode_descriptor → plan::validate_descriptor를 잇는다(S3-N9d 구현). 같은 팩에서 여러 driver가 한 파일을 가리켜도 한 번 읽고 한 번 TOML 해석한 값을 공유한다. catalog의 선택·단위·타입 검사가 먼저며 선택된 팩의 기술 파일을 그 단위 표와 구현 타입 전부에 댄다. descriptor에는 InputClass::DriverDescriptor 한도를 적용한다. 설정/target/신원/열기 효과를 파일 둘에서 합쳐 우선시키지 않고 중복 선언을 key-conflict로 보고한다. 빈 표를 명시한 것도 선언이며 manifest의 키 범위와 descriptor의 키 범위(그 키가 없으면 파일 전체)를 각각 보존한다. 파일 오류나 타입 오류는 그 파일의 범위/발췌와 함께 레지스트리에 남는다.

S3-N9d 작은 계약 보완(판정 24.5): `load_registry_with_drivers(&PackPlaces, Option<&Project>, &[(TypeName, PackState)]) -> LoadedRegistry`를 추가했다. LoadedRegistry는 `parts: RegistryParts`, `drivers: Vec<LoadedDescriptor>`다. 기존 load_registry는 이 한 구현의 parts를 돌려준다. RegistryParts.vendor는 성공한 선택 팩의 선언이며 Registry::build가 같은 bind_vendor를 통과시켜 보관한다. 같은 바이트의 팩이 두 자리에 있으면 제공자를 중복 등록하지 않는다.

LoadedDescriptor는 `pack`, `driver: DriverDecl`, `file: Arc<TypeFilePart>`(파일 이름·digest·원본 text·Tree를 같은 파일의 제공자들이 공유), `descriptor`, `validation: DescriptorValidation`을 가진다. `schema(&self) -> DriverSchema`는 매니페스트의 허용 transports와 기술 파일의 settings/target을 빌려준다. 신원과 열기 효과는 descriptor의 명시한 값 그대로다. 기존 catalog::DriverSummary 네 멤버의 모양은 바꾸지 않는다. 이 목록에는 선택되고 검사를 통과한 드라이버만 있으며 실패한 드라이버는 parts의 manifest 요약에서도 제외한다. 호출자는 해당 드라이버를 찾지 못하면 스키마를 얻지 못한 것으로 처리한다. 빈 스키마를 대신 세우지 않는다. 선택되지 않은 팩은 실행 제공자가 아니고 그 이유는 기존 registry 문제에 남는다.

손 vendor.driver.toml은 이 표면의 기준이다. 시험은 기존 relay8과 세 binding .diag, 네 manifest 중복 키의 양쪽 파일 위치, 복호 실패의 드라이버 제외, 실제 settings/target의 Written/Filled/Refused/UnknownKey, 적재한 벤더의 계획·폼 출처를 확인한다. 이 결과는 장비 연결이나 무장 허가가 아니다.

벡터/제품 템플릿 적재는 N6c/N6의 계약을 따른다. N5d는 파일 발견/실장비 연결을 더하지 않는다. tests/descriptors는 손 말뭉치의 판·쌍·정확 바이트 해시, TOML 오류와 구조 복호 진단을 대조한다. 실제 TOML 파서로 읽은 기존 relay8도 독립 bench 손 모델과 통째로 같아야 한다. 추가 손 파일 complete.driver.toml과 경계 입력은 모든 구조 선언, 프레이밍 제약, 정확한 시간, 선언 개수 한도와 독립 오류를 검사한다.

### 40.1 드라이버의 나열된 바이트 읽기 (N5c)

`read_pack_files(&FoundPack, &PackManifest) -> Result<Vec<(String, InputFile)>, Vec<PartProblem>>`는 이미 복호한 매니페스트의 files만 기존 용도별 한도와 링크 경계로 읽는다. 받은 manifest 바이트를 재사용하며 하나라도 실패하면 전체 문제가 반환된다. 타입·기술 파일 의미를 검사하는 또 다른 적재기가 아니다. driver_std가 정확한 팩 digest를 계산하고 필요한 선언을 읽는 데 사용한다. 제품 팩 출처는 실행 파일 옆의 기존 PRODUCT_PACK_TABLE뿐이다.

### N6의 명시한 팩 시험 입력

load_pack_test(product, found, id)는 설치된 제품 자리와 이미 읽은 FoundPack 하나를 함께 검사하고 LoadedRegistry를 돌려준다. id는 그 매니페스트에서 복호한 값이다. 템플릿 폴더 이름을 팩 id로 추측하지 않으며 사용자·프로젝트 자리를 자동 검색하지 않는다. 타입·기술 파일 검사는 기존 레지스트리와 기술 파일 검사 한 경로를 쓰고, 이 함수는 실행 허가나 실장비 주소를 만들지 않는다.

## 5단계 계약 40 · 실행 드라이버 선언과 파일 수명

`LoadedRegistry::programs`는 읽은 매니페스트의 `DriverDecl`을 자리와 폴더별로 보존한다. 호출자는 선택한 팩의 실제 위치와 다이제스트를 연결한다. 실행 시점에는 목록 파일의 고정 핸들과 신뢰 기록을 다시 검사한다. 인터프리터를 쓰면 사용자가 그 팩에 지정한 절대 경로도 고정한다. 벤더 DLL은 절대 경로와 신뢰한 매니페스트의 고정 SHA-256이 모두 일치할 때만 연다.

[손 탐침 대화록](../../fixtures/s5/debugger/native-probe.transcript) · [실행 선언](../../fixtures/s5/debugger/native-rsp/pack.toml)

### 5단계 사용자 폴더 설치

Windows 팩 게시와 실행 기록 격리는 열린 파일 또는 폴더의 핸들을 받는 `rename_handle_no_replace`를 함께 사용한다. 호출자가 목적지의 부모 경로를 고정하며, 기존 목적지가 있으면 실패한다.

폴더를 고르면 매니페스트와 나열된 파일을 읽는 동안 그 경로를 고정한다. 매니페스트 포함 4096개, 나열된 바이트의 합계 256 MiB, 각 용도의 기존 파일 상한을 적용한다. 절대 경로, 상위·빈 성분, Windows 별칭이나 같은 대소문자 무시 경로, 재분석 지점, 비정규 파일 및 압축 입력은 거부한다. 뒤에 바뀜(꾸러미 PKX, ADR 0060): `.zip` 파일은 폴더로 읽지 않고(`Files::for_install`은 `a zip archive is not a pack folder · an archive installs with its expected digest`로 거부한다) 아래 「팩 zip 설치」의 길로 준비 폴더에 풀린 뒤 이 검사를 그대로 지난다. 사용자 팩 자리의 새 id/판 폴더에 완성된 바이트만 게시하며 기존 판과 충돌하면 기존 내용은 그대로 둔다. 설치와 실행 허용은 각각 명시한 요청으로만 한다.

사용자 자리에서는 한 id의 여러 판을 각각 게시할 수 있다. 게시 대상 id와 판이 이미 차 있으면 저장된 바이트를 보존하고 설치를 거부한다.

뒤에 바뀜(꾸러미 REV-HINT, 리뷰 R-11): `Files::install_to(&self, user: &Path) -> Result<PathBuf, InstallRefusal>`다(앞에는 `Result<PathBuf, String>`). `pub enum InstallRefusal { Installed { folder: PathBuf }, Other(String) }`는 `executable_pack`이 낸다(꾸러미 UXR-L1 뒤 `Other(LocalizedText)`, 끝의 「UXR-L1」). `Installed`는 그 판의 자리(`<user>\<id>\<판>`, `folder`)에 무엇이 이미 있다는 거부이고, 그 글(`Display`)은 앞과 같은 `conflicts with an installed version of the pack`이다. 부르는 쪽(`hbs_cli`의 `pack.manage`)은 그 폴더를 다음 할 일에 적는다(`hbs_cli.md`의 「꾸러미 REV-HINT」). 그 밖의 거부는 `Other`이고 글은 앞과 같다. 거부 조건은 바뀌지 않았다. 시험: `tests/install`(앞의 시험 그대로), `hbs_cli`의 `refusals_a_person_can_fix_name_the_next_step`.

## 테스트 문서의 CSV 형식

팩의 files에 선언되어 해시에 들어간 csv-map.toml을 일반 팩 입력으로 읽는다. [CSV 형식 계약](scenario-csv.md).

입력 오류 InputError, TomlError, ChainError, InputLimitExceeded의 message_in(Language)은 파일, 위치와 원문을 보존한다. read_limited_exact(path, limits)는 읽기 실패와 InputLimitExceeded를 구별할 수 있는 io::Result<InputFile>을 준다.

## FR 수정 FX-CLI (판정 96, 판단 D-18)

**동시 저장(FR-ALL-02).** `Unchanged`와 `Seen`은 비교 전에 대상의 이름을 핸들 하나로 붙잡는다: 읽기와 DELETE 권한, 공유는 읽기만, 링크는 따라가지 않고 링크 자체를 붙잡는다. 그 핸들이 열린 동안 다른 작성자는 대상을 쓰거나, 다른 파일로 이름을 바꿔 덮거나, 지우지 못하고 시스템의 공유 위반을 받는다. 비교는 지금처럼 따로 연 읽기 핸들로 한다. 교체는 붙잡은 이름을 옆의 `.hbs-save-<pid>-<n>.old`로 옮기고, 내려 쓴 임시 파일을 덮어쓰기 없이 대상 이름으로 게시한 뒤에야 옆 이름의 파일에 지움 표지를 단다(BB-FN부터. 앞에는 게시 전에 표지를 달았다, 아래 "프로세스가 끝나도"). 핸들을 닫으면 옛 바이트가 지워진다. 게시 전에 실패하면 붙잡은 파일을 제 이름으로 되돌린다(되돌리지 못하면 남은 경로가 `leftover`다). 이름이 비어 있던 잠깐 사이에 다른 작성자가 대상을 만들었으면 그 파일이 남고 답은 그 판의 `ChangedOnDisk`다. 그때 옛 바이트는 표지를 달고 핸들을 닫아 지운다(앞과 같다). 표지가 거부되면 옛 바이트는 옆 이름에 남고, 답은 게시의 `AlreadyExists`인 `Step(Replace)`이며 `leftover`가 옆 이름과 표지의 오류다. 읽기 전용 파일은 지움 표지가 거부되어 교체하지 않는다: 게시한 새 파일(다른 누구도 열 수 없는 핸들이다)에 지움 표지를 달고 닫아 대상 이름에서 거두고, 붙잡은 파일을 제 이름으로 되돌린 뒤 `Step(Replace)`다(되돌리지 못하면 `leftover`가 옆 이름이다). 새 파일을 거두지도 못하면 대상에는 새 바이트가, 옆 이름에는 옛 바이트가 남고 `leftover`가 옆 이름이다.

- 대상을 붙잡을 수 없으면 할 수 없는 걸음이 답이다: 읽을 수는 있으나 다른 핸들이 지움을 공유하지 않으면 `Step(Replace)`, 읽을 수도 없으면(공유하지 않는 열린 핸들) 그 읽기의 오류로 `Step(Compare)`다. 지금까지의 걸음 구분과 같고, 어느 쪽도 임시 파일을 만들지 않는다.
- 비교할 때 없던 대상(`Unchanged { Create }`, 본 판이 missing인 `Seen`)은 덮어쓰기 없이 게시한다. 그 사이 생긴 대상은 남고 답은 그 판의 `ChangedOnDisk`다(이전에는 그 위에 이름을 바꿔 덮었다). `Absent`는 지금처럼 `Step(Replace)`다.
- `rename_handle_no_replace`의 오류는 시스템의 Win32 코드다(이미 있는 대상은 `AlreadyExists`).
- 비Windows에는 이름을 붙잡는 호출이 없으므로 비교하는 저장을 `Unsupported`로 거부한다.

시험: `save::tests::a_save_between_another_saves_comparison_and_replacement_is_refused_not_lost`, `save::tests::other_writers_cannot_change_the_held_target_before_the_replacement`, `save::tests::a_file_created_after_a_compared_absence_stays_and_is_a_change_on_disk`, `saves::exclusive_lock_delete_lock_and_read_only_fail_at_their_steps_without_temp_files`.

**프로세스가 끝나도(BB-FN, 판정 BB-X의 BB-X-3).** 저장의 어느 걸음 사이에서 프로세스가 끝나도(시스템이 그 핸들을 닫는다) 마지막으로 저장된 바이트를 잃지 않는다. 끝난 뒤 남는 것은 셋 가운데 하나다.

| 끝난 자리 | 남는 것 |
|---|---|
| 임시 파일을 쓰고 내린 뒤, 옆으로 옮기기 전 | 대상 이름에 옛 바이트(그리고 임시 이름에 새 바이트) |
| 옆으로 옮긴 뒤, 게시 전 | 옆 이름 `.hbs-save-<pid>-<n>.old`에 옛 바이트(그리고 임시 이름에 새 바이트). 대상 이름은 비었다 |
| 게시한 뒤, 지움 표지 전 | 대상 이름에 새 바이트(그리고 옆 이름에 옛 바이트) |
| 지움 표지 뒤 | 대상 이름에 새 바이트 |
| 읽기 전용 대상: 새 파일을 거둔 뒤, 되돌리기 전 | 옆 이름에 옛 바이트. 대상 이름은 비었다 |

- 앞의 판은 지움 표지를 게시보다 먼저 달아서, 그 둘 사이에서 끝난 프로세스는 옛 바이트를 지우고 대상 이름을 비운 채 새 바이트를 임시 이름에만 남겼다.
- 끝난 프로세스가 남긴 `.tmp`(새 바이트)와 `.old`(옛 바이트)는 아무도 알리거나 지우지 않는다. 그것을 알릴 저장이 이미 끝났다. 뒤의 저장이 같은 이름(같은 프로세스 번호와 번호)을 배정받아도 그 파일을 지우거나 덮지 않는다: 임시 파일은 배타 생성이 실패하고(36절), 옆 이름은 덮어쓰기 없는 이름 바꾸기가 실패해 그 저장이 `Step`으로 거부된다.
- `Replace` 기준은 덮어쓰는 이름 바꾸기 한 번이라 그 앞(옛 바이트)이나 뒤(새 바이트)만 있다. `Absent`와 비교할 때 없던 대상에는 옛 바이트가 없다.
- 시험: `save::tests::a_process_ended_at_any_moment_of_a_replacement_keeps_the_last_saved_bytes`. 이 시험 실행 파일을 자식으로 다시 띄워 저장의 각 걸음 사이(위 표의 다섯 자리, 쓰기 가능한 대상의 넷과 읽기 전용 대상의 넷)에서 밖에서 끝내고(`hbs_testkit`의 `end_root_after`), 폴더에 남은 파일을 모두 그 바이트와 함께 본다.

**라이브러리 글의 언어(FR-FNB-15).** 뒤에 바뀜(꾸러미 UXR-L1): 실행 팩 설치의 글은 이제 짝이다(끝의 「UXR-L1」). 앞에는: 실행 팩 설치(`executable_pack`)와 저장의 고정 글은 영어다(`a zip archive is not a pack folder · an archive installs with its expected digest`(꾸러미 PKX 앞에는 `compressed input is not supported · a pack folder is required`), `conflicts with an installed version of the pack` 따위). 언어를 고른 호스트가 그 갈래를 옮길 수 없는 글은 받은 그대로 보인다.

## 꾸러미 FU-LIM: 한도 있는 읽기가 넘은 한도를 값으로

- **결함.** 한도 있는 읽기(`read_input_limited`, 사슬의 `read_profile_chain`)는 넘은 한도의 영어 글(`InputLimitExceeded`의 `Display`)을 `InputError::Read`의 `detail`에 실었다(35절). 그 글은 `InputError::message_in`에서 `운영체제 원문` / `OS message`라는 이름 아래 보였다. 그래서 작업공간이 읽은 `.dut.toml`이나 절차 파일이 2 MiB를 넘거나 64 KiB가 넘는 줄을 가지면, 한국어 창에 `DUT 프로필을 읽지 못함 · {경로} · 운영체제 원문: Unavailable (input limit): …`이 나왔다. 운영체제의 글이 아닌 것을 운영체제의 글이라 불렀다(AGENTS 2절의 5).
- **표면.** `InputError`에 갈래 `Limit { path: PathBuf, exceeded: InputLimitExceeded }`를 더했다(2절). 열거는 `#[non_exhaustive]`가 아니고, 빠짐없이 `match`하던 쪽(`hbs_cli`, `hbs_simhost`, `hbs_workspace`)을 같은 꾸러미에서 맞췄다. `read_input_limited`는 넘은 한도를 이 갈래로, 그 밖의 읽기 실패를 지금처럼 `Read`로 준다. 사슬은 층마다 그 읽기를 쓰므로 `ChainError::Input(InputError::Limit { .. })`다.
  - `read_input_limited_in`은 없앴다. 그 언어가 바꾸던 것은 한도의 글뿐이었다.
  - `read_profile_chain_in(leaf, expected, lang)`은 `read_profile_chain`과 같은 답이고 `lang`을 보지 않는다. 범위 밖의 조립(`crates/hbstudio`의 `list_profiles`와 그 시험)이 부르므로 남겼다. 그 호출이 `read_profile_chain`으로 바뀌면 없앤다. 뒤에 바뀜(꾸러미 FU3-UI): 없앴다. 그때 그것을 부르던 것은 조립의 시험(`tests/aic_f/pickers.rs`) 하나였고 이제 `read_profile_chain`을 부른다. 조립의 `list_profiles`(`assembly_operate_look.rs`)는 이미 `read_profile_chain`을 불렀다. `hbs_files`와 `hbs_workspace`의 공개 표면에서 그 이름이 빠졌다.
- **글.** `InputError::message_in`의 `Limit`은 `{경로} · {InputLimitExceeded::message_in(lang)}`이다. 예: `C:\…\base.dut.toml · 쓸 수 없음(입력 한도): 크기 2097153바이트, 한도 2097152바이트` / `C:\…\base.dut.toml · Unavailable (input limit): size 2097153 bytes, limit 2097152 bytes`. `ChainError::message_in`의 `Input`은 그 글이다. `Read`는 그대로 `{경로} · 운영체제 원문: {detail}` / `{경로} · OS message: {detail}`이다(꾸러미 UXR-L1 뒤 영어는 `{경로} · OS raw text: {detail}`).
- **그대로인 것.** import(`ImportRead::Unreadable`)와 팩의 나열 파일(`PartProblem::Unreadable`)은 글을 싣는 답이다. 그 `_in` 읽기(`read_import_in`, `read_pack_files_in`, `load_registry_with_drivers_in`)는 지금처럼 받은 언어의 한도 글을 싣는다. `read_limited_exact`, `check_input_limits`, `InputLimitExceeded`의 모양과 글, 35절의 한도 표와 검사의 차례도 그대로다.
- **기록의 바이트(꾸러미 판단 1).** `executable_pack`의 영어 글 둘(`pack manifest: …`, `vendor DLL identity: …`)은 읽기 오류의 `Debug` 꼴을 싣는다. 그 글은 실행 기록에 닿는다: 코드 명령의 `code-host-unavailable` 거절 `subject`는 `hbs_cli`가 그 영어 까닭을 싣는 자리이고, 드라이버(`hbs_driver_gdb`, `hbs_driver_t32`)가 시작에 실패하며 말한 글은 세션이 일찍 끝나면 고장의 `detail`이 된다(`hbs_cli`의 `session.rs`, `end_early`). 그래서 그 둘은 넘은 한도를 지금까지의 꼴, 곧 `Read { path, detail: "<한도의 영어 글>" }`의 `Debug`로 써서 바이트를 지킨다. 범위 밖의 `hbs_driver_std`(`load.rs`의 `manifest read: {e:?}`)는 같은 `Debug` 꼴을 stderr에 쓰고, 그 매니페스트가 1 MiB를 넘을 때만 그 글이 `Limit { .. }`의 꼴로 바뀐다. 호스트가 그 팩을 발견할 때 같은 한도로 읽으므로, 발견과 드라이버의 시작 사이에 파일이 커질 때뿐이다. 뒤에 바뀜(꾸러미 FU3-ENG, main `5c76336`): `hbs_driver_std`의 그 글은 이제 `Debug` 꼴이 아니라 `InputError::message_in`의 글이다(`load.rs`의 `unread`). 넘은 한도는 `manifest read: <경로> · Unavailable (input limit): size <n> bytes, limit <m> bytes`, 그 밖의 읽기 실패는 `manifest read: <경로> · OS message: <운영체제 원문>`이다(꾸러미 UXR-L1 뒤 `OS raw text: <운영체제 원문>`. [hbs_driver_std.md](hbs_driver_std.md#꾸러미-fu3-eng-팩-읽기의-글)). 위의 `executable_pack`의 두 글은 그대로다.
- **시험.** `tests/input_limits`: `every_byte_boundary_reads_exact_bytes_and_one_more_refuses_before_decoding`(열다섯 행의 한 바이트 초과가 `Limit`의 값), `import_and_each_chain_layer_use_the_same_budget_without_losing_error_paths`(줄 한도의 값, 조상 층의 값. `read_profile_chain_in`이 언어마다 같은 답이라는 확인은 그 함수와 함께 없앴다, 꾸러미 FU3-UI), `an_exceeded_limit_is_said_in_each_language_and_only_the_systems_words_are_named_so`(두 언어의 손 글, `Read`만 `운영체제 원문` / `OS message`). `tests/surface`의 갈래 표. `tests/install`의 `a_pack_manifest_and_a_vendor_library_over_their_limits_keep_the_words_of_before`(지킨 바이트의 손 글).

## 고른 파일: 연 핸들로 검사하고 읽고 쓰기 (꾸러미 BB2-FIX-FN, FU3-FIX-A)

AI 조작(계약 59의 4.4절)이 경로 인자로 고른 파일을 한 번 열고, 그 핸들의 최종 위치를 검사하고, 같은 핸들로 읽고 쓴다. 판정 J69·J72(BB2), J84·J85(독립 리뷰 FU3)가 정했다.

```rust
pub struct HeldPath { /* 비공개 */ }
impl HeldPath {
    pub fn open(path: &Path, for_save: bool) -> Result<HeldPath, HeldPathError>;
    pub fn path(&self) -> &Path;                 // 최종 이름(`\\?\…`). 없는 대상은 확인한 부모 + 이름
    pub fn reader(&self) -> io::Result<MutexGuard<'_, File>>;   // 0 바이트에 되감은 같은 핸들
    pub fn is_file(&self) -> bool;               // 열 때 본 일반 파일
    pub fn parent_exists(&self) -> bool;         // 없는 대상의 부모가 있었다
    pub fn existing(&self) -> bool;              // 열 때 대상이 있었다
}
#[derive(Debug)]
pub enum HeldPathError { System(io::Error), NameChanged, NoParent, NoFileName, NotAFolder }
impl HeldPathError { pub fn cause_in(&self, lang: Language) -> String; }
impl From<io::Error> for HeldPathError;
pub fn read_limited_file(path: &Path, file: &File, limits: InputLimits) -> io::Result<InputFile>;
pub fn relative_in(root: &Path, path: &Path) -> Option<PathBuf>;
impl InputError { pub fn message_with_paths(&self, lang: Language, show: impl Fn(&Path) -> String) -> String; }
impl ChainError { pub fn message_with_paths(&self, lang: Language, show: &dyn Fn(&Path) -> String) -> String; }
```

- **열기.** `open`은 주어진 이름을 한 번 따라 연다. 읽기만 공유한다(`FILE_SHARE_READ`): 핸들이 열린 동안 다른 쪽이 그 파일을 쓰거나, 이름을 바꾸거나, 지우지 못한다. `for_save`이면 같은 핸들이 DELETE 권한도 가진다(비교하는 저장이 그 파일을 옆으로 옮긴다).
  - 대상이 없으면(이름도 링크도 없음) 가장 가까운 있는 조상을 열고, 없는 이름들을 그 최종 이름에 잇는다(`parent_exists`는 거른 이름이 없을 때 참).
  - 부모 폴더의 최종 이름(`GetFinalPathNameByHandleW`)의 조상을 뿌리부터 모두 링크를 따르지 않고 열어 그 핸들을 쥔다. 다 연 뒤 폴더와 파일의 최종 이름을 다시 묻고, 처음과 다르면 `NameChanged`다.
  - 바로잡음(판정 J101, 꾸러미 BB3-FIX-OP의 관찰): 조상 폴더의 핸들은 속성만 읽는 열기(`FILE_READ_ATTRIBUTES`)이고 그 폴더의 이름 바꾸기를 막지 않는다. 앞 판의 「그 핸들들이 있는 동안 그 이름들은 바뀌지 않는다」는 사실이 아니다. 꾸러미 BB3-FIX-OP의 시험이 처음 돌 때, 쥔 동안에도 그 폴더의 이름이 바뀌었다. 핸들은 이름을 안정되게 쥐지 않는다. 지키는 성질은 「확인한 자리에 쓰거나, 아니면 거부한다」이다. 그 성질은 최종 이름을 다시 묻는 데서 온다: `open`은 위처럼 다시 묻고 다르면 `NameChanged`로 거부하며, 조립은 승인 뒤 수행하기 바로 전에 경로 검사를 다시 돌려 그 물음을 되풀이한다(계약 59의 4.1절, `hbstudio`의 `begin_check`). 위 「열기」의 공유 글은 고른 파일 자신의 핸들의 것이고 조상 폴더에는 닿지 않는다.
  - 조상은 폴더 속성(`FILE_ATTRIBUTE_DIRECTORY`)을 지니면 그 핸들을 쥔다. 재분석 지점 속성(클라우드 자리 표시자, 볼륨 마운트 지점)만으로는 거부하지 않는다(판정 J85): 최종 경로는 이미 풀렸고, 경계는 부르는 쪽이 `path()`로 판정한다. 폴더가 아니면 `NotAFolder`다.
  - 핸들은 `HeldPath`가 놓일 때까지 유지된다. 조립은 조작이 끝날 때까지(실행은 엔진이 시작을 답할 때까지, 새 파일의 제안은 검토가 끝날 때까지) 쥔다.
- **거부의 까닭(J85).** `cause_in`은 두 언어의 까닭이다. `System`은 시스템이 거부한 단계의 오류이고 그 글은 운영체제의 것이다. 나머지는 확인이 찾은 사실의 고정 글이다: `확인하는 동안 이름이 바뀜` / `The name changed while it was checked`, `경로에 상위 폴더가 없음` / `The path has no parent folder`(뿌리. 조립은 아직 없는 파일의 폴더가 없는 선택(`parent_exists`가 거짓)도 이 까닭으로 거부한다: 계약 59의 4.4절, 꾸러미 BB3-FIX-OP), `경로에 파일 이름이 없음` / `The path has no file name`, `경로의 한 부분이 폴더가 아님` / `A part of the path is not a folder`. Rust `ErrorKind`의 글을 쓰지 않는다. 이름 바뀜 둘은 두 물음 사이에 다른 쪽이 폴더의 이름을 바꾸면 닿는다(조상 핸들은 그것을 막지 않는다, 판정 J101). 시험은 최종 이름을 묻는 함수를 바꿔 끼워 본다(`a_name_that_changes_while_it_is_checked_is_said_so`: 폴더의 둘째 물음과 파일의 둘째 물음에서 다른 이름. 실제 폴더 이름 바꾸기로 보는 시험은 없다).
- **없는 선택의 읽기.** 없는 대상을 고른 선택의 `reader`는 그 열기에서 운영체제가 준 "없음"의 코드로 오류를 준다(`from_raw_os_error`). 그 글은 운영체제의 것이다.
- **읽는 쪽이 멈춘 핸들(리뷰 BB3-FN F11, 꾸러미 BB3-FIX-OP).** 핸들을 쥔 채 패닉한 읽는 쪽이 잠금을 독으로 남겨도 다음 `reader`는 같은 핸들을 0 바이트에 되감아 준다: 잠금이 지키는 상태는 없고(읽기마다 되감는다) 핸들은 그대로 쓸 수 있다. 이 크레이트가 지은 영어 글(앞 판의 `file reader interrupted`)이 운영체제의 글 자리에 실리지 않는다(판정 J85). `reader`의 오류는 모두 시스템의 것이다. 시험: `src/held_path.rs`의 `a_reader_that_panicked_leaves_the_selection_readable`.
- **저장.** `save_selected`는 고른 핸들을 비교와 교체에 쓴다(36절의 순서). 기준은 비교하는 것(`SelectedBaseline`)만 받는다. 고른 파일은 비교 없이 쓰는 전체 쓰기가 아니므로 `Replace`는 그 타입에 없고, 받은 값에서 멈추는 갈래가 없다(리뷰 FU3 렌즈 C 「확인하지 못한 것」). `From`으로 `save_file`의 기준이 된다.
- **삭제 예약.** `delete_on_close`는 DELETE 권한이 있는 핸들에 닫힐 때 지움을 건다(실행 기록 쪽의 롤백이 같은 핸들로 지운다).
- **한도 있는 읽기.** `read_limited_file`은 열린 핸들을 `read_limited_exact`와 같은 한도로 읽는다(35절).
- **자리의 이름(판정 J84).** `relative_in(root, path)`는 `path`가 폴더 `root` 아래이면 그 뒤의 이름들(`path`가 쓴 그대로)을, 아니면 `None`이다. 둘 다 드라이브나 공유의 절대 경로여야 한다. 이름은 대소문자 없이 견주고, `\\?\C:\`·`\\?\UNC\`는 그 보통 꼴과 같은 드라이브·공유다. 디스크를 보지 않는다: 한쪽에만 있는 링크, 연결점, 짧은 이름은 다른 자리다. `root` 자신, 밖의 경로, 상대 경로, 다른 접두어, `..`가 든 경로는 `None`이다(`.`은 경로의 조각이 아니다). AI 조작의 글이 열린 프로젝트의 자리를 이것으로 말한다(계약 59의 7절).
- **자리를 고르는 글.** `message_with_paths`는 `message_in`과 같은 글에 각 자리를 `show`가 고른 이름으로 싣는다. `message_in`은 `show`가 경로 그대로인 것이다.
- **시험.** `held_path.rs`: `a_folder_that_is_a_reparse_point_is_held_as_a_folder`(앞 이름은 「그 아래 이름을 붙든다」고 말했다. 쥔 핸들은 그 아래 이름을 붙들지 않으므로(J101) 판정 J105가 이름을 바꿨다), `a_name_that_changes_while_it_is_checked_is_said_so`, `a_drive_root_has_no_parent_to_hold`, `a_missing_selection_reads_as_the_systems_not_found`. `save.rs`: `a_selected_save_answers_every_baseline_it_takes`, `a_link_at_the_name_is_compared_as_itself_not_its_target`(새 이름 자리의 링크는 따라가지 않고 링크 자신으로 견준다, 리뷰 FU3 C-F21). `project.rs`: `a_path_below_the_root_is_named_from_it_and_any_other_is_not`.

## 41. 로컬 벤치 층의 짝 파일과 실행 묶음의 입력 (계약 변경 P2-C, ADR 0057·0058)

### 41.1 짝 파일 (`bench_local_beside`, `read_bench_layers`)

로컬 층의 자리는 하나다: 공용 층 파일과 같은 폴더의 `<이름>.bench.local.toml`([ADR 0057](../adr/0057-local-bench-layer.md)). 찾지 않고, 옵션·설정·환경 변수로 바꾸지 않는다.

```rust
pub mod bench_layers {                             // hbs_files::bench_layers (골격: P2-C, 몸: LB-N)
    pub struct BenchLayerFiles { pub shared: InputFile, pub local_path: PathBuf, pub local: Option<InputFile> }
    pub enum BenchLayerError {
        NotBenchName { path: PathBuf },            // 공용 층의 이름이 `<이름>.bench.toml`이 아니다
        Shared(InputError),                        // 공용 층을 읽지 못함(다이제스트 다름 포함)
        Local(InputError),                         // 로컬 층이 있는데 읽지 못함(다이제스트 다름 포함)
        LocalPresence { expected_present: bool },  // 클라이언트가 본 있음·없음과 다르다
        NotInThisStage,                            // 골격. LB-N이 없앤다
    }
    pub fn bench_local_beside(bench: &Path) -> Result<PathBuf, BenchLayerError>;                    // S
    pub enum LocalExpect { Unchecked, Absent, Present(Digest) }   // 엔진: 클라이언트가 본 것. 명령줄: Unchecked
    pub fn read_bench_layers(bench: &Path, expected_shared: Option<&Digest>, expected_local: &LocalExpect)
        -> Result<BenchLayerFiles, BenchLayerError>;                                               // S
}
```

- `bench_local_beside`: 마지막 경로 조각이 대소문자까지 `.bench.toml`로 끝나고 그 앞에 비지 않은 이름이 있어야 한다(아니면 `NotBenchName`). 답은 같은 폴더의 `<이름>.bench.local.toml`이다. 디스크를 보지 않는다.
- `read_bench_layers`: 공용 층을 `InputClass::Bench`의 한도로 읽고(`read_input_limited`), 짝의 자리를 `InputClass::BenchLocal`의 한도로 읽는다.
  - 로컬 층이 **없음**은 공용 층과 같은 폴더에 그 이름의 디렉터리 항목이 없을 때뿐이다(판정 J131): `local`이 `None`이다.
  - 이름이 있는데 닿지 못하면 `Local(InputError)`다: 대상이 없는 링크, 링크 고리, 권한, 폴더, 한도(UTF-8은 여기서 보지 않는다). 폴더 자체에 닿지 못하게 된 경우(공유가 끊긴 것 같은)도 「없음」이 아니라 `Local` 오류다. 빈 층으로 바꾸지 않는다(정직성 7).
  - `expected_shared`와 `expected_local`은 부르는 쪽(엔진)이 클라이언트에게서 받은 것이다. 공용 층의 다이제스트가 다르면 `Shared(InputError::DigestMismatch)`, 로컬 층이 `Present(d)`인데 다르면 `Local(InputError::DigestMismatch)`다. `Present`인데 로컬 층이 없거나 `Absent`인데 있으면 `LocalPresence { expected_present }`다: 엔진은 이 셋을 제어 통로의 `bench_local_mismatch`로 거부한다(`hbs_wire.md`의 「P2-C」). 명령줄(`--bench`)은 `None`과 `Unchecked`를 준다: 읽은 바이트가 그 실행의 것이다.
- `FileKind`에 `BenchLocal`(`.bench.local.toml`)과 `Suite`(`.suite.toml`)가 더해진다(LB-N, SUITE-N2). `kind_of`는 `.bench.local.toml`을 `.bench.toml`보다 먼저 본다(이름이 `.toml`로 끝나므로 지금은 `Other`다). `InputClass`에 `BenchLocal`과 `Suite`가 더해지고 한도는 `Bench`와 같은 글 한도다.

### 41.2 실행 묶음의 입력

- 묶음 파일은 `InputClass::Suite`의 한도로 읽는다. 범위 파일(`scope`)은 테스트 파일과 같은 한도(`InputClass::Test`)이고 그 `import`의 닫힘은 테스트 파일의 닫힘과 같은 길(`read_import`)이다.
- 묶음 실행의 입력은 `collect_run_inputs`가 계약 50의 차례로 모은다(39절). 차례는 `hbs_cli.md`의 「실행 묶음」이다.

### 41.3 실행 입력 다이제스트의 줄 (29.3절을 넓힘)

| 줄 | 몇 번 | 무엇 |
|---|---|---|
| `suite` | 묶음 실행에서 한 번 | 묶음 파일. 줄의 맨 앞이다 |
| `suite_scope` | 묶음에 `scope`가 있을 때 한 번 | 범위 파일. `suite` 바로 뒤 |
| (그 뒤) | | 29.3절의 표 그대로: `test`(항목 차례), `dut`, `sim`, `import`(범위 파일의 닫힘이 먼저, 그다음 항목 차례로 각 파일의 닫힘), `procedure`, `listed_dut`, `registry` |

- 묶음 없는 실행의 글은 바이트 그대로다(새 줄이 없다).
- 벤치의 두 층은 이 줄에 없다(지금의 벤치 파일처럼, 29.3절). 기록 머리의 `inputs`에는 든다(`hbs_record.md`의 「기록 판 5」).
- 손 값: `fixtures/s11/suites/nightly.run.jsonl` 머리의 `input_digest`(`25d0d49a…0181`)는 줄 일곱 `suite`, `suite_scope`, `test` 둘, `dut`, `sim`, `registry`의 글이다(`fixtures/README.md`의 「s11/suites」). 해시한 글을 꾸러미 worktree의 `target\` 아래에 써서 `Get-FileHash -Algorithm SHA256`으로 셌고, 같은 방법으로 `a_pass`의 값(`819d9885…15d2`)을 다시 내어 규칙을 확인했다.

### 41.4 시험

SUITE-N1: `suite_run_inputs_digest(suite, scope, inputs)`가 41.3절의 줄을 쓴다(`suite`, 범위가 있으면 `suite_scope`, 그다음 `run_inputs_digest`의 줄 그대로: 묶음 없는 실행의 글은 바뀌지 않는다). 범위 파일의 `import` 닫힘을 테스트 파일들의 닫힘 앞에 두는 것은 부르는 쪽(`hbs_cli`의 `run_inputs`)이 `RunInputs::imports`로 한다. 시험은 `tests/suites`(손 묶음의 복호와 거부 넷의 `.diag`, `InputClass::Suite`의 한도, `nightly.run.jsonl`의 `input_digest` 손 값과 묶음 없는 글)다.

P2-C 판: `tests/bench_layers`의 `the_bench_layer_reads_are_skeletons`(골격의 답). LB-N이 그 시험을 동작의 시험으로 바꿨다(`tests/bench_layers`): `the_local_layer_is_beside_the_shared_one_and_nowhere_else`(짝의 이름), `absent_is_only_a_name_the_system_does_not_have`(없음과 읽기 실패의 구별, 한글과 빈칸이 든 스크래치 폴더, 권한 없는 파일은 만들지 않고 폴더 자리로), `what_the_client_saw_must_be_what_is_read`(두 다이제스트의 다름과 있음·없음의 다름), `the_local_layer_is_read_under_the_bench_text_limits`(한도), `the_hand_layers_read_from_their_bytes_give_the_hand_answers`(`fixtures/s11/bench_layers/`의 손 사례를 이 크레이트의 TOML 읽기로). `tests/file_kinds`와 `tests/input_limits`가 `FileKind::BenchLocal`과 `InputClass::BenchLocal`을 본다. SUITE-N1·N2: 묶음의 줄(손 값), 묶음 없는 실행의 글이 바이트 그대로임.

### 41.5 LB-N이 정한 읽기

- **상태.** `bench_local_beside`, `read_bench_layers`는 진짜이고 `BenchLayerError::NotInThisStage`는 없앴다. `FileKind::BenchLocal`과 `InputClass::BenchLocal`(한도는 `Bench`와 같은 글 한도)을 더했다. `InputClass::Suite`는 엔진 제어의 묶음 시작이 묶음 파일을 읽으므로 SUITE-N1이 더했다(한도는 `Bench`와 같은 글 한도, `INPUT_LIMITS` 17개). `FileKind::Suite`(`.suite.toml`, 앞에 비지 않은 이름, 대소문자까지)는 SUITE-N2가 더했다: `kind_of`의 표가 아홉 줄이다. 시험은 `tests/file_kinds`(`suites/nightly.suite.toml`, 한글 이름, 그리고 `.suite.toml`, `nightly.SUITE.toml`, `nightly.suite.toml.bak`, `nightly.suite`는 `Other`)다. 앱의 무리(탐색기)는 SUITE-G의 몫이다. 뒤에 바뀜(꾸러미 SUITE-G): 작업공간은 이 종류를 TOML로 읽고 묶음 복호의 진단을 보인다(`hbs_workspace.md`의 「꾸러미 SUITE-G」). 앞 판은 `Unread`였다.
- **짝의 글.** 짝의 경로는 받은 경로의 글에서 끝의 `.bench.toml`을 `.bench.local.toml`로 바꾼 것이다: 부르는 쪽이 쓴 구분자(`/`, `\`)가 그대로다(`hbs_cli`의 첫 줄과 진단 줄이 공용 층과 같은 꼴로 짝을 이름 짓는다). 그래서 경로의 글이 그 마지막 조각으로 끝나야 한다: 끝에 구분자가 붙은 경로(`benches/desk3.bench.toml/`)나 유니코드가 아닌 경로는 `NotBenchName`이다.
- **없음(수정 회차 1, 판정 J131).** 읽기는 세 물음이다.
  1. 그 이름의 항목을 링크를 따라가지 않고 묻는다(`symlink_metadata`). 항목이 있으면 읽는다. 읽기의 실패는 무엇이든 오류다. 대상이 없는 링크의 읽기가 `NotFound`라도 오류다. 첫 구현(커밋 `ba3ffade`)은 읽기의 `NotFound`를 없음으로 받아, 대상이 없는 링크를 없는 층으로 읽고 공용 층만으로 진행했다(안전 검토 F1).
  2. 항목이 없다는 답(`NotFound`)이면 폴더를 나열한다(`read_dir`). 폴더가 답하면 없음이고, 답하지 않으면 그 실패가 오류다.
  3. 그 밖의 답은 오류다.
  - 오류는 한도 있는 읽기의 오류(`InputError::Limit` 또는 시스템 글의 `InputError::Read`)로 `Local`이고, 경로는 로컬 층의 것이다. 로컬 층을 읽지 못하면 기대(`LocalExpect`)를 보기 전에 그 오류다.
  - 시험: 디스크의 링크는 `tests/bench_layers`의 `a_link_that_cannot_be_read_is_an_error_and_a_link_to_a_file_is_read`(파일로 가는 링크, 대상이 없는 링크, 자기 자신을 가리키는 링크)다. 폴더가 답하지 않는 경우처럼 디스크로는 경합으로만 생기는 답은 `src/bench_layers.rs`의 단위 시험 `absent_is_only_no_entry_in_a_folder_that_answers`가 손으로 지은 답으로 본다.

## 팩 zip 설치 (꾸러미 PKX, [ADR 0060](../adr/0060-pack-install-ux-and-zip.md))

압축 해제는 이 크레이트에만 있다(`executable_pack::archive`, 의존 `miniz_oxide` =0.9.1의 `inflate::core`, 기본 기능 없이). `tools/policy/layers.json`의 api 규칙 `inflate-in-files`가 다른 크레이트에서 lock의 풀기 크레이트 다섯(`miniz_oxide`, `flate2`, `zune_inflate`, `fdeflate`, `zlib_rs`)의 경로를 막고, 시험 `no_other_manifest_declares_a_decompression_crate`가 다른 크레이트의 매니페스트에 그것을 이름이나 다른 이름(`package = "..."`)으로 들이는 줄이 없는지 본다(보안 검토 F5).

```rust
pub mod executable_pack::archive {
    pub const ARCHIVE_BYTES_MAX: u64;      // INSTALL_BYTES_MAX + 16 MiB = 272 MiB
    pub const ARCHIVE_ENTRIES_MAX: usize;  // 2 × INSTALL_MEMBERS_MAX = 8192
    pub const ENTRY_BYTES_MAX: u64;        // PACK_PAYLOAD_LIMITS.bytes = 64 MiB
    pub const NAME_SHOWN_MAX: usize;       // 거부의 글이 보이는 이름의 바이트 = 1024
    pub fn shown_name(raw: &[u8], lang: Language) -> String;     // 아래 「글」의 꼴
    pub fn is_archive(path: &Path) -> bool;                       // `.zip`(대소문자 무시)이고 폴더가 아님
    pub fn archive_digest(path: &Path) -> Result<Digest, ArchiveError>;
    pub fn stage(archive: &Path, expected: &Digest, parent: &Path) -> Result<Staged, ArchiveError>;
    pub struct Staged;   // folder(), discard() -> Result<(), ArchiveError>; 버리면 같은 것을 답 없이 지운다
    pub enum ArchiveError { Read, TooLarge, DigestMismatch { expected, actual }, Refused(Refusal), Staging { path, detail, cleanup: Option<Box<(PathBuf, LocalizedText)>> }, Cleanup }   // UXR-L1: Read·Staging·Cleanup의 detail은 LocalizedText
    pub enum Refusal { NotZip, AmbiguousEnd, Zip64, MultiDisk, Layout, Truncated, TooManyEntries, Encrypted, Method, Flags, NameEncoding, Path, Duplicate, FileFolder, Link, Special, Folder, HeaderMismatch, EntryTooLarge, TotalTooLarge, Larger, Smaller, Corrupt, Crc, NoManifest, Manifest, Unlisted, Missing }
}
```

**차례(`stage`).** 디스크를 바꾸는 것은 마지막 두 걸음뿐이다.

1. **바이트와 다이제스트.** 절대 경로(상대 성분 없음)를 쓰기를 막고 링크를 따라가지 않는 핸들 하나로 연다(폴더 설치의 `pin`과 같다. 다른 핸들이 쓰는 중이면 열지 못하고 `Read`다). 크기가 `ARCHIVE_BYTES_MAX`를 넘으면 읽기 전에 `TooLarge`다. 끝까지 읽은 바이트의 SHA-256이 `expected`와 다르면 `DigestMismatch { expected, actual }`이고 그 뒤는 하지 않는다.
2. **zip의 꼴.** 끝 레코드는 주석이 바이트의 끝에 닿는 것 하나다(없으면 `NotZip`, 둘이면 `AmbiguousEnd`). ZIP64 표지(크기·오프셋 `0xFFFFFFFF`, 항목 수 `0xFFFF`, ZIP64 끝 위치자, 덧붙임 필드 id 1)는 `Zip64`, 디스크 번호가 0이 아니면 `MultiDisk`다. 중앙 디렉터리는 끝 레코드에서 끝나고, 로컬 레코드는 바이트 0부터 중앙 디렉터리의 시작까지 빈틈과 겹침 없이 이어진다(데이터 서술자는 그 데이터 바로 뒤, 서명이 있어도 없어도 된다). 어기면 `Layout { at }`이다. 로컬 레코드의 플래그·방식·이름이 중앙 레코드와 같아야 하고, 크기와 CRC도 같아야 한다(서술자를 쓰는 항목은 0도 된다). 어기면 `HeaderMismatch`다.
3. **항목.** 플래그 0·6·13은 `Encrypted`, 1·2·3·11 밖의 플래그는 `Flags`, 방식 0(stored)과 8(deflate) 밖은 `Method`다. 이름은 ASCII이거나 플래그 11로 표시한 UTF-8이다(`NameEncoding { raw }`, 이름의 바이트). 이름은 `/`로 나눈 상대 경로이고 각 성분이 폴더 설치의 이름 규칙(빈 이름, `.`, `..`, 끝의 점·빈칸, 제어 문자, `<>:"/\|?*`, `CON`·`COM1` 같은 장치 이름)을 지난다. 절대 경로와 드라이브도 여기서 `Path`다. 이름의 `\`는 검사 전에 `/`로 읽는다(Windows PowerShell 5.1의 `Compress-Archive`가 쓰는 꼴. Windows의 이름에는 `\`가 없다). 거부의 글은 이름을 아카이브의 철자로 싣는다(아래 「글」의 꼴). 대소문자만 다른 이름이나 폴더 철자는 `Duplicate`, 파일이면서 다른 항목의 폴더인 경로는 `FileFolder`다. 외부 속성 위 절반의 링크 모드(`0o120000`)는 항목을 만든 시스템이 무엇이든 `Link`이고(보안 검토 F6), 재분석 지점(`0x400`)도 `Link`다. Unix가 만든 항목의 그 밖의 모드(일반 파일·폴더가 아닌 것)는 `Special`, 데이터가 있는 폴더 항목은 `Folder`다. 이름의 글자 수는 세지 않는다: NTFS가 받지 않는 255자 넘는 성분은 쓰기에서 `Staging`이다.
4. **크기.** 파일 항목은 `INSTALL_MEMBERS_MAX`개까지, 항목 전체는 `ARCHIVE_ENTRIES_MAX`개까지다(`TooManyEntries`). 선언 크기는 항목마다 `ENTRY_BYTES_MAX`(`EntryTooLarge`), 합계 `INSTALL_BYTES_MAX`(`TotalTooLarge`)까지이고 데이터를 읽기 전에 본다.
5. **팩.** `pack.toml`은 뿌리에 있거나, 모든 항목이 든 하나의 맨 위 폴더에 있다(아니면 `NoManifest`). 매니페스트는 폴더 설치처럼 한도를 보고 해석하고 복호하고 목록을 검사한다(`Manifest { detail }`, 두 언어). 아카이브의 파일은 모두 매니페스트가 나열한 것이어야 하고(`Unlisted`), 나열한 파일은 모두 아카이브에 있어야 하며(`Missing`), 폴더 항목은 나열한 파일의 폴더여야 한다(`Unlisted`).
6. **내용.** 모든 파일을 풀어 본다. stored는 데이터가 선언 크기와 같아야 한다. deflate는 선언 크기의 버퍼에 푼다: 더 나오려 하면 그 자리에서 멈추고 `Larger`(크기 폭탄), 덜 나오면 `Smaller { actual }`, 스트림이 데이터 안에서 끝나지 않거나 데이터를 다 쓰지 않거나 깨졌으면 `Corrupt`다. 결과의 CRC-32가 다르면 `Crc`다. 여기까지 디스크에는 아무것도 없다.
7. **남은 준비 폴더(보안 검토 F3).** 먼저 `parent` 안의 `.hbs-archive-`로 시작하는 폴더 가운데 링크가 아닌 진짜 폴더를 통째로 지운다(`remove_dir_all`. 안의 링크는 링크만 지운다). 끝난 프로세스가 남긴 것이다. 쓰는 중인 준비 폴더는 그 폴더와 파일을 지우기에서 잡고 있으므로 지워지지 않고 그대로 남는다. 지우지 못한 것은 이 설치의 오류가 아니다. 같은 이름 다른 것(파일, `.hbs-install-*`)에는 닿지 않는다.
8. **준비 폴더.** `parent` 아래 새 폴더 `.hbs-archive-<프로세스>-<n>`을 만든다. 이름이 이미 있으면(지우지 못한 남은 것) 다음 `n`을 쓰고, 64번까지 해 본다. 만든 폴더마다 바로 잡는다: 링크를 따라가지 않고 열어 링크나 폴더 아닌 것이면 실패하고, 읽기만 함께 쓰며(쓰기·지우기·이름 바꾸기를 막는다) `discard`까지 놓지 않는다. 파일은 다시 풀어 `create_new`로 만들고 만드는 순간부터 다른 쓰기와 지우기를 막는다. 다 쓰면 쓰기 핸들을 닫고 같은 막음으로 다시 열어, 같은 파일(볼륨·파일 번호·만든 시각)이고 같은 바이트인지 견준다(사이에 바뀐 것은 `the staged file was replaced while it was written`이나 `... changed while it was written`). 다시 연 핸들은 `discard`까지 놓지 않는다. 다 쓴 뒤 잡은 폴더 가운데 링크가 된 것이 있으면 실패한다. 실패하면 만든 것을 거꾸로 지우고 `Staging { path, detail, cleanup }`이다(`cleanup`은 지우지 못한 첫 것과 그 까닭).

**호출자의 몫(`hbs_cli`의 `pack.manage`).** 준비 폴더를 `Files::for_install`로 읽어 폴더 설치의 검사(고정 핸들, 재분석 지점, 나열 파일, 상한, 팩 다이제스트)를 그대로 지나고, 게시는 `install_to`다. 잡은 핸들은 읽기를 함께 쓰므로 폴더 설치의 고정 핸들과 함께 열린다. 읽은 `Files`를 놓은 뒤 `discard`가 잡은 핸들을 모두 닫고, 만든 것을 거꾸로 지운다. 지우기는 경로를 링크를 따라가지 않고 열어 만든 것과 같은 것(볼륨·파일 번호·만든 시각)일 때만 그 핸들로 지운다. 다른 것이 그 자리에 있으면 그대로 두고 말한다(`not the folder or file the staging made · left as it is`). 없어진 것은 지운 것으로 본다. 지우지 못한 것은 건너뛰고 다음을 지우며, 첫 것이 `Cleanup`이다.

**글.** `ArchiveError::message_in(lang)`과 `Refusal::message_in(lang)`은 두 언어다. `DigestMismatch`는 `다이제스트 불일치: 기대 <값>, 실제 <값>` / `Digest mismatch: expected <value>, actual <value>`(ux 3절의 낱말), `Refused`는 `팩 아카이브 거부: <이유>` / `pack archive refused: <reason>`이다. 이유는 항목 이름을 아카이브의 철자로 싣되 `shown_name`의 꼴로 쓴다(보안 검토 F2): 제어 문자(유니코드 Cc)와 보이지 않는 서식 문자(방향 표시·삽입·덮어쓰기·격리, 폭 없는 문자, 줄·문단 구분자, 바이트 순서 표시)는 `⟨U+001B⟩`처럼 코드로, UTF-8이 아닌 바이트는 `⟨0xFF⟩`로, 여는 괄호 `⟨` 자체는 `⟨U+27E8⟩`로 쓴다. 그 밖의 글자는 그대로다(`\` 포함). 그래서 그런 바이트는 터미널과 화면에 그대로 가지 않고, 글의 `⟨`는 늘 이 꼴을 연다(원문을 잃지 않는다). 보이는 꼴은 `NAME_SHOWN_MAX`(1024) 바이트까지이고 꼴 하나를 자르지 않는다. 길면 `…(잘림: 이름은 <n>바이트)` / `… (cut: the name has <n> bytes)`가 붙는다(`<n>`은 원래 이름의 바이트). `Staging`과 `Cleanup`의 경로도 같은 꼴이다. 그래서 거부의 글은 이름 길이와 상관없이 몇 KiB 안이고, `pack.manage`의 답은 제어 줄 한도(256 KiB) 안에 든다.

**픽스처.** `fixtures::zip`(기능 `fixtures`)은 시험이 쓰는 zip 바이트를 손으로 짓는다: 레코드를 필드마다(`ZipEntry`, `zip`, `central`. 중앙과 로컬의 덧붙임 필드 `extra`, `local_extra` 포함), DEFLATE를 비트마다(stored 블록, 고정 Huffman의 글자, 길이 258·거리 1의 되풀이 `bomb`), CRC-32는 표 없이 비트마다(읽는 쪽과 나누는 것이 없다). 읽는 쪽을 부르지 않는다.

**시험.** `tests/archive`: `a_checked_archive_stages_the_listed_files_and_reads_as_the_folder`(뿌리, 맨 위 폴더, 데이터 서술자. 손으로 만든 같은 폴더와 팩 다이제스트가 같고 지운 뒤 남는 것이 없다), `each_refused_archive_names_its_reason_and_writes_nothing`(경로 탈출 여섯, 나열 밖 파일·폴더, 빠진 파일, 암호 셋, 다른 방식, 플래그, 크기의 차와 폭탄과 상한, CRC, 링크·재분석 지점·특수, 이름, ZIP64, 겹침·빈틈·앞붙음, 로컬 이름, 매니페스트 없음. 각각 그 이유이고 준비 자리가 그대로다), `the_stated_digest_is_checked_first_and_names_both_values`, `the_refusals_are_said_in_each_language`, `an_archive_is_a_zip_file_read_only_while_no_one_writes_it`, `an_archive_of_compress_archive_stages_as_the_folder_it_was_made_from`(`fixtures/s10/pack_archive/compress-archive.zip`: `Compress-Archive`가 그 곁의 폴더로 지은 zip 그대로. `\` 구분자, 맨 위 폴더, 그 도구의 DEFLATE 블록). `src/executable_pack/archive.rs`의 `the_crc_is_the_crc_of_zip`(검사 값 `0xCBF43926`).

보안 검토의 경미 여섯(판정 J121)으로 더한 시험:
- `each_refused_archive_names_its_reason_and_writes_nothing`에 더한 것(F4, F6): 끝 레코드 둘, 다른 디스크 넷(끝 레코드의 두 번호, 디스크의 항목 수, 항목의 디스크), 항목 수(모두 8193, 파일 4097), ZIP64 위치자와 중앙·로컬 덧붙임 id 1, 끝을 넘는 덧붙임, 로컬의 플래그·방식·CRC·두 크기, 서술자 항목의 로컬 CRC, 서술자의 CRC·두 크기, 스트림 뒤의 바이트, 다른 시스템의 링크 모드, 표시하고 UTF-8이 아닌 이름.
- `a_descriptor_without_its_signature_is_read_too`.
- `the_staged_files_are_held_until_the_discard_and_a_drop_removes_them`(F1): 쓰기·지우기·이름 바꾸기가 막히고 폴더 설치는 읽는다. `discard` 없이 버려도 지운다.
- `a_write_that_fails_removes_what_the_stage_made`(F4): 300자 이름이 쓰기에서 실패하면 먼저 쓴 것까지 지운다.
- `leftover_staging_folders_are_removed_and_one_in_use_is_left`(F3).
- `a_refusal_says_a_long_name_with_escapes_and_within_its_limit`(F2).
- `no_other_manifest_declares_a_decompression_crate`(F5).
- `src/executable_pack/archive.rs`: `a_name_is_said_without_its_control_characters_and_within_its_limit`, `a_removal_leaves_what_the_staging_did_not_make`, `a_taken_staging_name_is_passed_over`.
- `hbs_cli`의 `an_archive_refusal_of_a_long_name_fits_the_control_line`(엔진의 답이 제어 줄 한도 안)와 `pack_commands::pkx`의 `a_failed_archive_install_leaves_no_staging_and_says_a_name_safely`(폴더 설치나 게시가 실패해도 준비 폴더가 남지 않는다).
- 시험하지 못한 것: 잡은 폴더가 쓰는 도중 링크가 되는 경우. 권한 없이 접합점을 만드는 도우미가 `hbs_testkit`에 없다(`hbs_workspace.md`의 확인할 것 6).

## 42. 키 파일의 행 패치 (계약 변경 KEY-C, ADR 0064)

사용자 키 파일 `keymap.toml`([hbs_keymap.md](hbs_keymap.md) 7절)의 행은 표의 배열(`[[bind]]`, `[[unbind]]`)의 원소다. 21절의 패치는 표의 배열의 원소에 닿지 않는다(31절의 11과 12). 키 편집기가 행 하나만 바꾸도록 패치 셋을 더한다.

- **상태.** 계약(KEY-C)의 설명과 손 fixture대로 구현 꾸러미 KEY-N2가 진짜 본문을 넣었다(`src/patch.rs`). `PatchError`에 갈래를 더하지 않는다: 지금의 다섯으로 답한다(다른 크레이트의 `match`가 그대로다). 계약의 글이 고르지 않은 자리에서 KEY-N2가 고른 읽기는 42.1절이다.

```rust
pub fn patch_append_row(source: &[u8], tree: &Tree, array: &str, entries: &[(String, TomlScalar)]) -> Result<Patch, PatchError>;
pub fn patch_remove_row(source: &[u8], tree: &Tree, array: &str, index: usize) -> Result<Patch, PatchError>;
pub fn patch_set_row_value(source: &[u8], tree: &Tree, array: &str, index: usize, key: &str, value: &TomlScalar) -> Result<Patch, PatchError>;
```

| 연산 | 범위와 바꿀 글 |
|---|---|
| `patch_append_row(array, entries)` | 파일 끝의 빈 범위. 바꿀 글은 `[[<array>]]`와 항목들(준 차례, `key = value`)이다. 줄바꿈은 파일의 것이다(21절). 문서가 줄바꿈으로 끝나면 머리 앞에 빈 줄 하나(줄바꿈 하나)를 두고 머리와 항목마다 뒤에 줄바꿈을 쓴다. 줄바꿈 없이 끝나면 줄바꿈 둘을 먼저 쓰고 마지막 항목에는 붙이지 않는다(21절 (b): 끝 줄바꿈 없음을 지킨다). 빈 문서(BOM만 있는 문서 포함)는 빈 줄 없이 줄마다 뒤에 LF다. 마지막 줄이 이미 빈 줄이면 빈 줄을 더하지 않는다(42.1절의 4, 판정 J139) |
| `patch_remove_row(array, index)` | 그 원소의 머리 줄의 처음부터 그 원소의 마지막 키/값 줄(같은 줄의 주석 포함)의 줄바꿈까지. 그 사이의 주석 줄과 빈 줄도 지운다. 그 뒤의 빈 줄, 주석, 다음 머리는 남는다. 그 뒤가 빈 줄이면 머리 줄 바로 위의 빈 줄들도 지운다(42.1절의 6, 판정 J144): 지운 자리에는 빈 줄의 틈이 하나만 남는다. 그 줄에 줄바꿈이 없으면(문서의 끝) 21절 (c)처럼 머리 앞의 줄바꿈 하나도 지운다 |
| `patch_set_row_value(array, index, key, value)` | 그 원소의 그 키의 값 토큰만(따옴표 포함). 21절의 `patch_set_value`와 같다 |

- `array`는 뿌리의 키 하나다. 그 키가 없거나, 표의 배열이 아니거나, `index`의 원소가 없거나, 원소에 그 키가 없으면 `NoSuchPath`다. 값이 스칼라가 아니면 `NotAScalar`, 원소가 인라인 표의 배열(`bind = [{ … }]`)이면 `NotATable`, 트리가 `source`의 것이 아니면 `StaleTree`다. `patch_append_row`는 같은 이름의 뿌리 키가 표의 배열이 아닌 값이면 `NotATable`, 항목의 키가 겹치면 `KeyExists`다.
- **원소의 범위.** 트리(`hbs_schema.md`의 범위 규칙 6)는 표의 배열의 원소마다 그 머리의 범위를 준다. 원소의 마지막 키/값 줄은 그 원소의 키/값 가운데 값의 끝이 가장 뒤인 것의 줄이다. 키/값이 없는 원소의 마지막 줄은 머리 줄이다.
- **국소성**(ACC-2.3과 같은 꼴). 패치를 적용한 결과의 `parse_toml`은 대상 원소 말고는 옛 트리와 같고(지운 원소 뒤의 원소는 자리가 하나씩 당겨진다), 패치 밖의 바이트, BOM, 줄바꿈은 같다. 주석과 CRLF가 섞인 파일에서도 같다.
- **손 fixture.** `fixtures/s12/keymap/mixed.keymap.toml`과 그 CRLF판(시험 코드)이 대상이다. 패치 뒤의 기대 바이트는 KEY-N2가 시험 코드에 손으로 쓴다. 시험 대상이 낸 바이트를 기대로 쓰지 않는다.
- **첫 쓰기.** 파일이 없으면 부르는 쪽(`hbs_workspace::Keymap`)이 빈 문서에 `patch_insert_key([], "version", 1)`을 하고, 그 결과에 `patch_append_row`를 한다. 두 패치를 36절의 저장 하나로 한 번에 쓴다.
- **키 파일의 읽기.** 바이트는 `read_input`(4절)과 `parse_toml`(3절)이 읽는다. 오류의 갈래(구문, 같은 키 둘, UTF-8이 아님)와 줄·칸·발췌는 그대로다. 행의 뜻은 `hbs_keymap::decode_keymap`이 푼다.
- **시험.** `tests/rows`: `mixed.keymap.toml`의 LF판과 CRLF판(끝 줄바꿈이 있고 없는 것, BOM 뒤), 연산마다 손으로 센 범위와 글, 결과 바이트, 다시 읽은 행. 첫 쓰기가 손 파일 `version-only`, `chord`, `unbind`의 바이트와 손 트리를 낸다. 지움이 가져가고 남기는 주석·빈 줄·점 키·여러 줄 값, 규칙 (c), 끝의 꼴, 모든 거부. `tests/locality`: 계약 23의 스키마와 키 파일(`[[bind]]`·`[[unbind]]`가 섞이고 머리 표가 끼인 것)에서 생성한 문서와 저장소의 자료 파일 열여덟(LF, CRLF)의 뿌리 표 배열마다, 행마다의 지움, 스칼라마다의 값 바꾸기, 배열마다와 새 배열의 더하기가 대상 행 말고는 옛 트리이고(속성), 생성한 문서에서는 결과 바이트가 그 문서의 줄에서 행의 줄을 뺀 것, 값 줄을 다시 쓴 것, 새 줄을 더한 것과 같다(줄마다 제 줄바꿈). 같은 시험이 마지막 행을 지우고 같은 행을 다시 더하면 원래 바이트인 것(판정 J139, `a_removed_row_appended_again_gives_the_bytes_back`)을 생성한 문서와 자료 파일에서 보고, `tests/rows`가 손 파일 `chord`와 `mixed`로 본다. 판정 J144: `tests/rows`의 `a_removal_leaves_one_gap_of_blank_lines`(손 바이트), `tests/locality`의 `the_key_file_the_app_writes_keeps_one_blank_line_before_each_row`(첫 쓰기에서 더하기·지우기·옮기기를 되풀이한 바이트가 행 머리마다 빈 줄 하나인 꼴과 같다, LF와 CRLF)와 `moving_middle_rows_again_and_again_piles_up_no_blank_lines`(생성한 문서에서 가운데 행을 지우고 다시 더하기를 되풀이해도 빈 줄의 가장 긴 연속이 늘지 않는다). 생성한 문서의 지움 바이트 기대도 이 규칙을 따른다.

### 42.1 KEY-N2가 정한 읽기

계약의 글이 고르지 않은 자리에서 KEY-N2가 구현하며 고른 읽기다. 주도 세션이 판정 J139로 확인했다: 1, 2, 3, 5는 받아들였고 4는 바꿨다(아래는 바꾼 뒤의 글이다). 6은 판정 J144(검토의 계약 문제 C1)를 따라 더했다.

| # | 읽기 | 계약이 말한 것 |
|---|---|---|
| 1 | 행의 한 부분이 뒤의 머리 아래에 있으면(`[[bind]]` 뒤의 `[bind.x]`, `[[bind.x]]`, 행의 점 키 아래 표를 이름 짓는 머리) `patch_remove_row`는 `NotATable`이다. 행의 몸은 그 머리 끝부터 다음 머리(어떤 머리든) 앞까지이고, 행의 모든 키(표와 배열 안의 것까지)가 그 몸에 쓰여 있어야 지운다. 바로 뒤에 붙은 아래 표도 거부한다: 그 줄을 함께 지우는 것은 다른 꼴을 지우는 일이다. 값 바꾸기는 그 행의 몸에 쓴 스칼라 토큰만 바꾸므로 영향이 없다 | 42절: 머리 줄부터 마지막 키/값 줄까지. 그대로 읽으면 아래 표의 머리 줄까지만 지우고 그 몸이 앞 꼴에 붙어 국소성(42절)을 깬다. 21절: 다른 꼴을 다시 써야 하는 연산은 `NotAScalar`나 `NotATable` |
| 2 | 지움과 값 바꾸기의 갈래 차례: 뿌리 키가 없거나 배열이 아니면 `NoSuchPath`, 그 `index`의 원소가 없으면 `NoSuchPath`, 원소가 인라인 표면 `NotATable`, 원소가 표가 아니면(스칼라나 배열의 배열) `NoSuchPath`(표의 배열이 아니다). 머리 표(`[bind]`), 점 키가 만든 표, 머리에 부모로만 있는 표는 배열이 아니므로 `NoSuchPath`다 | 42절: 그 키가 없거나, 표의 배열이 아니거나, 원소가 없거나, 원소에 그 키가 없으면 `NoSuchPath`, 원소가 인라인 표의 배열이면 `NotATable` |
| 3 | `patch_append_row`의 표의 배열은 원소가 모두 자기 `[[…]]` 머리를 가진 비지 않은 배열이다. 같은 이름의 뿌리 키가 그 밖의 값이면(스칼라, 빈 배열 `[]`을 포함한 인라인 배열, 인라인 표의 배열, 머리 표, 점 키의 표, 부모로만 있는 표) `NotATable`이다: TOML은 인라인 배열을 머리로 늘리지 못한다. 이 검사가 항목의 `KeyExists`보다 먼저다 | 42절: 같은 이름의 뿌리 키가 표의 배열이 아닌 값이면 `NotATable`, 항목의 키가 겹치면 `KeyExists` |
| 4 | (판정 J139로 바꿈) 새 머리 바로 앞에는 빈 줄이 정확히 하나 있다. 문서가 줄바꿈으로 끝나면 마지막 줄이 빈 줄이 아닐 때만 줄바꿈 하나를 먼저 둔다. 줄바꿈 없이 끝나면 줄바꿈 하나를 먼저 쓰고, 그 마지막 줄이 빈 줄이 아닐 때만 하나를 더 쓴다. 빈 줄은 아무것도 없거나 빈칸과 탭만 있는 줄이다. 이미 있는 빈 줄은 지우지 않는다(빈 줄 둘로 끝나는 문서에서는 둘이 남는다). 지움은 행 앞의 빈 줄을 남기므로, 줄바꿈으로 끝나는 문서에서 마지막 행을 지우고 같은 행을 다시 더하면 원래 바이트다. 줄바꿈 없이 끝나는 문서에서는 지움이 행 앞의 줄바꿈 둘 가운데 하나만 지우므로(21절 (c), 31절의 17) 다시 더한 행 뒤에 줄바꿈 하나가 더 있다. 문서의 줄바꿈은 21절대로 줄바꿈이 있는 첫 줄의 것이다(마지막 줄의 것이 아니다) | 42절: 문서가 줄바꿈으로 끝나면 머리 앞에 빈 줄 하나(줄바꿈 하나). 판정 J139: 새 머리 앞의 빈 줄은 정확히 하나, 이미 빈 줄로 끝나면 더하지 않는다, 지우고 다시 더하면 원래 바이트 |
| 5 | 배열 이름과 항목의 키는 31절의 16대로 쓴다(맨 키가 아니면 기본 글). `[[ '팩 행' ]]`처럼 다르게 쓴 이름도 같은 배열이고 새 머리는 `[["팩 행"]]`이다 | 42절: `[[<array>]]` |
| 6 | (판정 J144로 더함) 지움은 지운 자리에 빈 줄의 틈을 하나만 남긴다. 행의 줄 바로 뒤가 빈 줄이면(빈 줄은 4의 것: 아무것도 없거나 빈칸과 탭만 있는 줄) 머리 줄 바로 위에 이어진 빈 줄을 모두 함께 지운다: 남는 틈은 행 뒤의 빈 줄들이다. 행 바로 뒤가 주석이나 머리이거나 행이 문서의 끝이면 위의 빈 줄은 남는다. 그래서 마지막 행을 지우고 다시 더하면 원래 바이트이고(4), 앱이 쓴 키 파일(첫 쓰기와 더하기)에서는 어느 행을 지우고 다시 더하기를 몇 번 되풀이해도 행 머리마다 바로 앞에 빈 줄 하나다(마지막 행을 지운 뒤에는 끝에 빈 줄 하나). 어떤 문서에서도 지움과 더하기는 빈 줄의 가장 긴 연속을 늘리지 않는다(문서의 것, 적어도 하나). 지우는 것은 행의 줄과 빈 줄뿐이고 행 밖의 키/값과 주석은 남는다. 위의 빈 줄을 하나만이 아니라 모두 지우는 까닭: 하나만 지우면 위에 빈 줄 둘, 뒤에 하나인 자리에서 틈이 셋으로 이어져 되풀이할수록 길어질 수 있다 | 검토의 계약 문제 C1: 가운데 행을 지우면 빈 줄이 둘이 되고, 더하고 옛 행 지우기를 되풀이하면 빈 줄이 쌓인다. 판정 J144: 지운 행 앞에 빈 줄이 있고 지운 자리 뒤에 다음 머리가 오면 행 앞의 빈 줄 하나도 지운다. 규칙은 구현이 정하되 행 밖의 키/값과 주석은 남기고, 마지막 행의 왕복은 그대로이고, 되풀이해도 쌓이지 않음을 속성 시험으로 본다 |

## UXR-L1 · 두 언어의 글 (꾸러미 UXR-L1, ADR 0070)

- **짝으로 답하는 새 함수.** 실행 팩(`executable_pack`): `Files::read_paired`, `Files::for_install_paired`, `Files::member_paired`, `Files::native_driver_paired`, `Interpreter::pin_paired`, `VendorLibrary::pin_paired`. 디버거 배치(`debugger_layout`): `Layout::read_paired`, `settings_paired`. 모두 거부를 `LocalizedText`로 준다. 앞의 함수(`read`, `for_install`, `member`, `native_driver`, `pin`, `Layout::read`, `settings`)는 그대로 있고 그 짝의 영어 글을 `String`으로 준다.
- **영어의 바이트.** 실행 기록에 닿는 영어 글(드라이버가 시작에 실패하며 쓰는 글, 코드 명령의 `code-host-unavailable` `subject`)은 짝 앞과 같다: `pack manifest: …`, `pack manifest syntax: …`, `pack declaration: …`, `listed pack files: …`, `vendor DLL identity: …`, `target layout syntax: …`, `setting type: …`, `debugger setting <이름>: …`의 `Debug` 꼴. 한국어 글은 같은 사실을 낱말로 말한다(`InputError::message_in`, `TomlError::message_in`의 한국어). 운영체제의 글은 영어에도 표지가 붙었다: `pin pack path · OS raw text: …`(앞에는 `pin pack path: …`), `publishing the pack version folder · OS raw text: …`, 그 밖의 시스템 호출 실패는 `OS raw text: …`(앞에는 표지 없는 시스템의 글).
- **값의 타입.** `InstallRefusal::Other(LocalizedText)`(앞에는 `String`)와 `InstallRefusal::text()`. `Display`는 그 영어다. `ArchiveError`의 `Read`, `Staging`, `Cleanup`의 `detail`은 `LocalizedText`이고 `Staging`의 `cleanup`은 `Option<Box<(PathBuf, LocalizedText)>>`다. `ImageError::Malformed`의 `detail`은 영어 `String` 그대로이고 `ImageError::detail_in(lang)`이 그 언어의 글을 준다(이 크레이트의 이미지 읽기가 쓰는 세부는 정해진 짝 가운데 하나다. `Malformed`가 아니면 `None`).
- **원문 표지(`ux.md` 13.1).** `TomlError::message_in`: `TOML syntax[ <자리>] · Parser raw text: <해석기 글>` / `TOML 문법 오류[ <자리>] · 해석기 원문: <해석기 글>`(앞에는 `parser message` / `파서 원문`). `InputError::message_in`의 `Read`는 `<경로> · OS raw text: <글>` / `<경로> · 운영체제 원문: <글>`이다(꾸러미 UXR-L2. 앞에는 영어 표지가 `OS message`였다). 팩 대응표(`csv-map.toml`)의 TOML 진단: `TOML syntax · Parser raw text: <글>` / `TOML 문법 오류 · 해석기 원문: <글>`(앞에는 `TOML parser message · <글>` / `TOML 해석기 원문 · <글>`).
- **낱말과 수.** `InputError::message_in`의 `DigestMismatch` 한국어는 `다이제스트 불일치`다(앞에는 `해시 불일치`). 아카이브 거부의 크기는 `1 byte` / `<n> bytes` / `<n>바이트`다.
- **발견.** 기술 파일 적재기(`driver_descriptors`)의 발견(`key-conflict`, 템플릿의 타입과 전송)은 `Diagnostic::paired`로 짓는다. 영어 글은 앞과 같다.
- **시험.** `tests/language/mod.rs`: `image_refusals_say_their_detail_in_each_language`, `target_layout_refusals_are_said_in_each_language`, `a_toml_syntax_error_has_the_parser_raw_marker`, `archive_refusals_are_said_in_each_language`, `pack_folder_refusals_are_said_in_each_language`. `tests/descriptors/words.rs`의 `the_loaders_key_conflicts_are_said_in_each_language`. `tests/input_limits`의 `an_exceeded_limit_is_said_in_each_language_and_only_the_systems_words_are_named_so`가 새 영어 표지를 본다.

## UXR-L2 · 원문 표지를 선언에서 읽음 (꾸러미 UXR-L2, ADR 0070)

- **표지의 출처.** 이 크레이트의 제품 코드는 원문 표지를 글 리터럴에 다시 치지 않고 `hbs_schema::language::RawSource`에서 읽는다(`marked_in`, `LocalizedText::raw_marked`): `InputError::message_in`의 `Read`(`Os`), `TomlError::message_in`의 `Syntax`(`Parser`), 팩 대응표의 TOML 진단(`load.rs`, `Parser`), 실행 팩의 운영체제 글(`executable_pack.rs`의 `os`, 팩 경로 고정, 판 폴더 게시, 나열한 파일의 한국어 글: `Os`, `Parser`), 한도 있는 읽기의 짝 세부(`limits.rs`, `Os`). 글은 앞과 같다. 바뀐 것은 `InputError::message_in`의 `Read` 영어 표지 하나다: `OS message` → `OS raw text`.
- **시험.** `hbs_cli`의 `tests/language_sources/`의 `no_old_raw_marker_stands_in_product_code`(옛 꼴과 리터럴에 친 표지 `원문:`, `raw text:`가 없음). `tests/input_limits`의 `an_exceeded_limit_is_said_in_each_language_and_only_the_systems_words_are_named_so`가 새 영어 표지를 본다.

## 꾸러미 UXR-W3H · 프로젝트 팩 자리에 두기와 템플릿 자리 (계약 변경 UXR-C4의 구현, ADR 0072)

- **`Files::place_in_project(&self, place: &Path) -> Result<PathBuf, InstallRefusal>`.** 설치의 한계로 읽은 팩 폴더(`Files::for_install_paired`)를 프로젝트 팩 자리 `place`(`project_pack_place`)의 `<place>\<id>`에 둔다. 판 단계는 없다(로더가 읽는 프로젝트 자리의 꼴). 검사와 게시는 `install_to`와 같은 코드다: 설치 목록과 이름의 규칙, 바이트 합계 한도, 자리 곁(`place`의 부모, `.hbstudio`)의 준비 폴더, 덮지 않는 이름 바꾸기, 실패하면 만든 것을 지움. `<place>\<id>`에 무엇이 있으면 새 갈래 `InstallRefusal::Placed { folder }`(`already in the project pack location` / `프로젝트 팩 자리에 이미 있음`)이고 아무것도 쓰지 않는다. 두는 것은 허용이 아니다(이 크레이트는 신뢰를 쓰지 않는다). 엔진의 `pack.manage` `template`이 쓴다(`hbs_cli.md`의 「꾸러미 UXR-W3H」).
- **`AppPlaces::templates: PathBuf`와 `PRODUCT_TEMPLATES`(`"templates"`).** 실행 파일 곁의 `templates` 폴더다. 지을 뿐 보지 않는다. `hbs.exe`의 `Install::beside`는 같은 이름 `"templates"`를 글자로 짓는다(gate의 앱 폴더 규칙이 그 꼴을 읽는다): 엔진이 템플릿을 받는 자리와 앱이 목록을 읽는 자리가 하나다.
- **시험.** `tests/install`의 `a_pack_is_placed_in_the_project_pack_place_once_and_never_replaced`(나열 파일만 같은 바이트로, 판 단계 없음, 준비 폴더가 남지 않음, 두 번째는 `Placed`이고 바뀐 파일이 그대로, 상대 경로의 거부), `tests/places`의 `the_templates_are_beside_the_executable`. 망가진 매니페스트는 `Files`를 짓기 전에 거부되므로 둘 것이 없다(엔진 쪽 시험이 그 거부와 남은 것 없음을 본다).
