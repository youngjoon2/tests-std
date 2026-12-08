# 접점 19 (저장 부분): 실행 폴더와 기록 파일 (`hbs_run_store`), 계약 29c의 저장 부분이 넓힘

계약 19의 설명 문서 가운데 저장 부분이다. 2단계의 계약 29c의 저장 부분(꾸러미 S2-C2 행 e2)이 기록의 단위 표와 첨부 파일로 넓혔다(14절). 기록 줄의 모델, fold, 종료 코드는 순수 부분인 [`hbs_record.md`](hbs_record.md)에, 줄을 바이트로 쓰고 읽는 코덱은 [`hbs_wire.md`](hbs_wire.md) 8절에 있다. 코드는 `crates/hbs_run_store/`에 있다.

- 크레이트: `hbs_run_store`. IO 계층이다. `hbs_schema`, `hbs_record`, `hbs_wire`, `hbs_files`에 의존한다. 외부 크레이트가 없다. 시험에서만 `hbs_record`의 fixture와 `hbs_testkit`을 쓴다.
- 하는 일: `--out` 아래에 실행 폴더를 배타적으로 만들고, 실행의 입력 파일을 내용 주소로 한 번만 저장하고, 기록 줄을 덧붙이고, 기록을 다시 읽는다. 기록은 그 기록 자기 머리로 지은 단위 표로 쓰고 읽는다(14절). 잡기의 첨부 파일에 줄을 덧붙이고 다시 읽는다(14.2절).
- 하지 않는 일: 줄의 뜻을 보지 않는다. 줄 종류의 순서, 테스트의 판정, 종료 코드는 `hbs_record::fold`와 `exit_code`의 일이다. 줄의 바이트를 스스로 짓지 않는다(`hbs_wire::record`). 실행 폴더, 첨부 파일, 입력을 지우거나 고치지 않는다. 실행 id와 시각을 고르지 않는다(호출자, 계약 21). 잡기가 언제 시작하고 끝나는지 보지 않는다(엔진의 일).
- 상태: 1단계의 표면은 구현되었다(구현 꾸러미 S1-13, ACC-1.6의 저장 부분). 계약 29c의 저장 부분도 구현되었다: 기록의 단위 표는 계약 때부터 진짜였고, 첨부 파일의 두 함수는 구현 꾸러미 S2-N13이 채우고 골격 `StoreError::NotInThisStage`를 없앴다(14.4절).

## 1. 근거

| 이 문서의 내용 | 온 곳 |
|---|---|
| 기록은 `<…>\runs\<utc>-<id>\`에 쓴다. `run.jsonl`은 덧붙이기만 한다. `inputs\`는 정확한 바이트를 내용 주소로 저장해 실행 사이에 겹치는 것은 한 번만 둔다. `attachments\`가 있다. 기록은 자동으로 지우지 않는다 | 설계 7장 "기록" |
| 결과는 기록의 투영이다. 다시 읽으면 같은 판정이 나온다. 꼬리가 없으면 미완이다 | 설계 7장. `quality-rules.md` EXE-3 |
| 기록을 쓸 수 없으면 벤치 실행은 멈추고 안전 순서 | 설계 7장의 고장 표 |
| 기록 쓰기는 실행 폴더를 재사용하지 않는다. 명시적 삭제는 5단계 정리 절을 따른다 | `quality-rules.md` AR-7 |
| 시뮬레이션 실행의 모든 줄은 그렇다고 말한다 | `quality-rules.md` I13 |
| 한글과 공백이 든 경로가 동작한다 | `quality-rules.md` WU-4 |
| 다이제스트는 `hbs_files`만 계산한다 | `quality-rules.md` RS-8 |
| 표면(`StoreError`, `RunStore`, `create_run`, `store_input`, `append`, `RunRecord`, `read_run`), 폴더의 모양 | 꾸러미 S1-C 계획 계약 19 |
| `--out`은 부모 폴더다, `<utc>-<8 hex>`, 공유 `inputs\`, 호출자가 id를 고르고 겹치면 다음 것을 고른다(OD-11). 저장 실패는 종료 코드 4(계약 21) | 꾸러미 S1-C의 결정 |
| 계약 29c의 저장 부분: 기록은 그 머리로 지은 단위 표로 읽는다, `read_run`과 `read_attachment`는 표를 받지 않고 스스로 짓는다, 첨부 파일 `attachments\<handle>.jsonl`의 꼴과 수명 | 꾸러미 S2-C 계획 4절 계약 29("The unit table of a record"), 2절의 18. 부록 C(`part-proto.md`) 3.3.5절, 3.3.6절. 결정 OD-9, OD-P-8. [ADR 0028](../adr/0028-stage-2-contract-decisions.md) E |

계획과 설계의 글자가 정하지 않아 이 문서가 정한 것은 13절에 모았다. 주도 세션이 확인했다(꾸러미 S1-C 결정 9절 53, 15절). 계약 29c의 저장 부분(행 e2)이 정한 것은 13절의 13부터, 구현 꾸러미 S2-N13이 첨부 파일의 본문을 쓰며 고른 읽기는 17부터다. 13~16은 확인했고(S2-C 결정 57절), 17~24는 받아들였다(꾸러미 S2-C 결정 46절의 1).

## 2. 공개 표면

파생 trait은 따로 적지 않으면 `Clone, Debug, PartialEq, Eq`다. `Digest`, `Source`, `Name`은 `hbs_schema`의 것, `Event`, `EventBody`는 `hbs_record`의 것, `WireError`는 `hbs_wire`의 것이다. `// 29c` 표시는 계약 29c의 저장 부분이 더한 것이다.

```rust
pub enum StoreError { Create { path: PathBuf, detail: String }, Exists { path: PathBuf },
    Write { path: PathBuf, detail: String }, Read { path: PathBuf, detail: String },
    Line { number: u64, error: WireError }, UnknownFields { number: u64, fields: Vec<String> },
    SourceMismatch, InvalidName { name: String }, DigestMismatch { expected: Digest, actual: Digest } }
pub struct RunStore { /* 비공개 */ }                                    // Debug만. Clone이 없다
pub fn create_run(out: &Path, started_utc: &str, run: &str, source: Source) -> Result<RunStore, StoreError>;
impl RunStore {
    pub fn folder(&self) -> &Path;
    pub fn run(&self) -> &str;
    pub fn store_input(&mut self, bytes: &[u8], digest: &Digest) -> Result<PathBuf, StoreError>;
    pub fn append(&mut self, body: &EventBody) -> Result<u64, StoreError>;
    pub fn append_attachment(&mut self, handle: &Name, body: &EventBody) -> Result<u64, StoreError>;   // 29c
}
pub struct RunRecord { pub events: Vec<Event> }
pub fn read_run(folder: &Path) -> Result<RunRecord, StoreError>;
pub fn read_attachment(folder: &Path, handle: &Name) -> Result<Vec<EventBody>, StoreError>;          // 29c
```

계획의 `StoreError`에 갈래 셋(`UnknownFields`, `InvalidName`, `DigestMismatch`)을 더했다(13절 1~3). 계약 29c가 더한 골격 갈래 `NotInThisStage`는 S2-N13이 없앴다(13절 16).

- 오류 열거에는 `Display`가 없다. 사용자가 보는 글은 계약 21의 `hbs_cli.md`가 가진다.

### 2.1 FX-RES · 내보낸 기록의 파일 (판정 97 2)

```rust
pub struct ExportVersion(/* 비공개: 있던 파일의 모든 바이트의 판 */);
pub enum ExportStep { Compare, WriteTemporary, Replace }                                        // + Copy
pub enum ExportWriteError { Exists { version: ExportVersion },
    Write { path: PathBuf, step: ExportStep, detail: String, leftover: Option<(PathBuf, String)> } }
pub fn write_export(path: &Path, bytes: &[u8], replace: Option<&ExportVersion>) -> Result<(), ExportWriteError>;
```

- 결과 화면이 내보낸 기록(바이트는 호출자의 `hbs_record::export`)을 사람이 고른 파일에 쓴다. 한 번의 원자적 저장이다(`hbs_files::save_file`: 이름 곁의 임시 파일에 쓰고 동기화한 뒤 자리에 둔다).
- `replace`가 없으면 자리에 있는 파일을 건드리지 않는다: 답은 `Exists`와 그 파일의 판이다. 사람이 바꾸기로 한 판을 주면 그 바이트의 파일만 바꾼다. 그 사이 바뀐 파일은 다시 `Exists`(새 판)다. 본 파일이 없어졌으면 바꿀 파일이 없으므로 새로 쓴다.
- 실패는 경로, 단계(있던 파일 비교, 임시 파일 쓰기, 자리에 두기), 시스템의 글, 지우지 못한 임시 파일이다. 폴더는 있어야 한다.
- 실행 폴더와 입력 저장소는 건드리지 않는다. 실행 폴더 안의 자리는 모델(`hbs_runs`)이 거절한다.
- 시험: `tests/export_file/`.

## 3. 폴더 (OD-11)

```
<out>\
  inputs\<64 hex>                      입력 파일 하나. 이름은 그 다이제스트의 16진 부분. 실행 사이에 같이 쓴다
  <started_utc>-<run>\run.jsonl        실행 하나의 기록
  <started_utc>-<run>\attachments\<handle>.jsonl   잡기 하나의 첨부(계약 29c, 14.2절. 그 잡기의 첫 줄이 만든다)
```

- `out`은 `--out`이 준 부모 폴더다. 없으면 만든다(없는 부모 폴더도). 한글과 공백이 든 경로가 동작한다(WU-4).
- `started_utc`는 `YYYYMMDDThhmmssZ`의 16글자다: ASCII 숫자 여덟, `T`, 숫자 여섯, `Z`. `run`은 소문자 16진 숫자 여덟이다. 둘 다 호출자가 고른다. 저장소는 꼴만 보고(달력의 값은 보지 않는다) 꼴이 아니면 아무것도 만들지 않고 `InvalidName { name: "<started_utc>-<run>" }`이다. 그래서 폴더 이름이 `out` 밖을 가리킬 수 없다.
- 실행 폴더는 배타적으로 만든다. 이미 있으면 `Exists { path }`이고 그 폴더를 열지도 쓰지도 않는다. 호출자가 다음 id를 고른다. 아무것도 다시 쓰거나 덮지 않는다.
- `run.jsonl`은 빈 파일로 배타적으로 만든다. `inputs\`는 없으면 만들고 있으면 그대로 쓴다.
- `create_run`은 `attachments\`를 만들지 않는다. 그 실행에서 처음 덧붙는 첨부 줄이 만든다(14.2절).
- 차례: 이름의 꼴, `out`(없는 부모 폴더도), `inputs\`, 실행 폴더, `run.jsonl`.
- 이 폴더들과 `run.jsonl`을 만들지 못하면 `Create { path, detail }`이고 `path`는 만들지 못한 것이다. `detail`은 시스템의 글이고 아무도 그 뜻을 읽지 않는다. 입력 파일을 만들지 못한 것은 `Create`가 아니라 `Write`다(4절).
- 실행 폴더를 만든 뒤 `run.jsonl`을 만들지 못하면 빈 실행 폴더가 남는다. 저장소는 지우지 않는다(AR-7, 8절 2). 오류는 `Create { path: <실행 폴더>\run.jsonl }`이고 그 경로를 보인다. 그 폴더는 그 뒤 같은 이름의 `create_run`에 `Exists`다.

## 4. 입력 저장 (`store_input`)

1. `hbs_files::digest(bytes)`가 `digest`가 아니면 아무것도 쓰지 않고 `DigestMismatch { expected: digest, actual }`이다. 내용 주소가 틀린 파일은 만들지 않는다.
2. 경로는 `<out>\inputs\<digest의 16진 64자>`다. 다이제스트의 글은 경로에 들어가기 전에 `hbs_schema::Digest`가 꼴을 보증한다.
3. 그 파일이 이미 있으면 읽어 바이트를 견준다. 같으면 아무것도 쓰지 않고 그 경로를 돌려준다. 다르면 `Exists { path }`이고 덮지 않는다. 읽지 못하면 `Read { path, detail }`이다.
4. 없으면 고유 임시 파일에 다 쓰고 `sync_all`한 뒤 최종 이름을 원자적으로 공개한다(15.1·16절, S3-N4r). 만들기·쓰기·내리기·공개 실패는 실제 실패한 경로의 `Write`이며 기존 입력은 바뀌지 않는다. 자기 임시 파일의 정리 실패도 원인과 경로를 보인다.
5. 돌려준 경로는 그 실행의 입력을 읽는 다른 프로세스(시뮬레이터 호스트, 결정 OD-6)에 넘길 수 있다.

## 5. 줄 덧붙이기 (`append`)

1. 앞의 `append`가 `Write`로 실패했으면 아무것도 쓰지 않고 다시 `Write { path, detail }`이다. 찢긴 줄 뒤에 줄을 잇지 않는다.
2. `body`가 머리이고 그 `target`이 저장소를 만든 `source`가 아니면 아무것도 쓰지 않고 `SourceMismatch`다.
3. `Event { n, source, body }`를 짓는다. `n`은 이 저장소가 쓴 줄의 수(0부터)이고 `source`는 `create_run`의 `source`다. 호출자는 `n`과 원천을 고르지 않는다(I13).
4. `hbs_wire::record::encode_line`으로 줄을 쓴다. 단위 표는 이 저장소가 처음 쓴 머리의 표(`hbs_wire::record::unit_table`, `hbs_wire.md` 8.1절)이고, 그 머리 줄과 그 앞의 줄은 제품 표다(14절). 코덱이 거절하면 아무것도 쓰지 않고 `Line { number: n + 1, error }`이다. 이때 `n`은 쓰이지 않고 저장소는 그대로다(거절된 머리는 표를 정하지 않는다).
5. 줄과 그 LF를 한 번의 쓰기로 쓰고 디스크에 내린다(`sync_data`). 그 뒤에 `n`을 돌려준다. 그래서 `append`가 돌아온 줄은 디스크에서 온전하다. 실패하면 `Write { path, detail }`이고 그 뒤의 `append`는 1번이다.
6. 줄 종류의 순서(머리가 첫 줄인지, 꼬리 뒤에 줄이 있는지)는 보지 않는다. 그것은 fold가 본다(`hbs_record.md` 6.1절).

## 6. 기록 읽기 (`read_run`)

1. `<folder>\run.jsonl`을 줄 단위로 읽어 사건 목록을 만든다. 읽지 못하면 `Read { path, detail }`이다. S3-N4r부터 백만 줄 상한을 적용한다. 전체 사건 목록이 필요 없는 호출자는 같은 줄 읽기를 쓰는 `fold_run`으로 흐르게 접는다(15·16절).
2. LF로 끝나는 줄마다 하나의 사건이다. 줄 번호는 1부터다. 줄은 LF로만 나눈다: LF 앞의 CR은 줄의 일부이고 그대로 코덱에 간다. 그런 줄을 받는지는 코덱이 정한다(`hbs_wire.md` 5절). 저장소가 쓰는 줄에는 CR이 없다. UTF-8이 아닌 줄은 `Line { number, error: WireError::NotObject }`, 코덱이 거절한 줄은 `Line { number, error }`, 모르는 멤버가 든 줄은 `UnknownFields { number, fields }`다. 첫 문제에서 멈춘다. 받은 것을 버리거나 건너뛰지 않는다(FB-2).
3. 끝 LF가 누락된 줄은 `MissingLf { number, raw }`로 거부한다. 한도 안의 바이트는 그대로 보존한다. 빈 파일은 사건이 없는 기록이다.
4. 순서, `n`, 원천은 보지 않는다. `fold`가 본다(`OutOfOrder`, `MixedSource`, `NoHeader`).
5. 줄은 그 기록 자기 단위 표로 읽는다: 처음 읽은 머리 줄과 그 앞의 줄은 제품 표, 그 뒤의 줄은 그 머리로 지은 표다(`hbs_wire::record::unit_table`, 14절). 호출자는 표를 주지 않는다. 살아 있는 레지스트리로 읽지 않으므로 팩이 바뀌거나 떠난 뒤에도 기록이 읽힌다.

## 7. 오류

| 오류 | 언제 |
|---|---|
| `Create { path, detail }` | `out`, `inputs\`, 실행 폴더, `run.jsonl`을 만들지 못했다(3절). `attachments\`나 첨부 파일을 만들지 못했다(14.2절) |
| `Exists { path }` | 실행 폴더가 이미 있다. 같은 이름의 입력 파일이 다른 바이트를 가진다. 저장소가 만들지 않은 첨부 파일이 그 자리에 있다(14.2절) |
| `Write { path, detail }` | 입력 파일을 만들거나 쓰거나 디스크에 내리지 못했다(4절). 기록 줄이나 첨부 줄의 쓰기나 디스크 내리기가 실패했다. 또는 그 파일의 앞의 줄이 그렇게 실패해 그 파일이 더 받지 않는다 |
| `Read { path, detail }` | 기록, 첨부 파일, 저장된 입력을 읽지 못했다 |
| `Line { number, error }` | 그 줄이 기록 줄이 아니다(읽기), 또는 그 줄을 쓸 수 없다(쓰기). 기록과 첨부 파일에 같고, `number`는 그 줄이 든 파일의 줄 번호다(13절 17) |
| `UnknownFields { number, fields }` | 그 줄에 이 판이 모르는 멤버가 있다(읽기). 기록과 첨부 파일에 같다 |
| `SourceMismatch` | 머리의 `target`이 저장소의 원천이 아니다(기록과 첨부 파일에 같다) |
| `InvalidName { name }` | `started_utc`나 `run`이 폴더 이름의 꼴이 아니다. 잡기의 이름이 Windows가 장치에 쓰는 이름이다(14.2절, 13절 19) |
| `DigestMismatch { expected, actual }` | 저장할 바이트가 함께 준 다이제스트를 갖지 않는다 |

실행 폴더가 생긴 뒤의 저장 오류는 호스트가 종료 코드 4로 돌려준다(계약 21).

## 8. 보장

1. 기록은 덧붙이기만 한다. `append`가 돌아온 줄은 디스크에서 온전하다.
2. 기록 작성은 기존 실행 폴더를 재사용하지 않는다. 선택한 기록 정리는 5단계 절을 따른다(AR-7). 입력 파일을 덮지 않는다.
3. 같은 내용의 `store_input`은 아무것도 쓰지 않는다. 같은 이름에 다른 내용은 오류다. 이름은 언제나 그 바이트의 다이제스트다.
4. 모든 줄에 저장소를 만든 원천이 찍힌다. `target`이 다른 머리는 `SourceMismatch`다.
5. `append`로 쓴 사건들을 `read_run`으로 읽으면 같은 사건들이다. 그래서 `fold(read_run(f).events)`는 엔진이 낸 사건의 fold와 같다(EXE-3).
6. 모든 줄이 LF로 끝나지만 꼬리 사건이 없는 기록은 `complete: false`로 접히고 `exit_code`가 무엇보다 먼저 4를 준다(`hbs_record.md` 7절).
7. 시뮬레이션 실행의 모든 줄이 그렇다고 말한다(I13).
8. 계약 29c: 기록은 그 머리로 지은 단위 표로 쓰고 읽는다. 그래서 5의 "같은 사건들"은 팩 단위의 양에도 선다(그 양을 쓰는 본문은 S2-N12).
9. 계약 29c: 첨부 파일도 덧붙이기만 하고, 저장소는 그것을 지우거나 덮지 않는다. 첨부 줄은 그 파일 안에서 0부터 세고 기록의 줄 번호를 쓰지 않는다. 기록의 첫 머리 뒤에 덧붙인 첨부 줄은 기록과 같은 단위 표로 쓰이고 다시 읽혀, `append_attachment`로 쓴 본문을 `read_attachment`로 읽으면 같은 본문이다(14.2절, 13절 22).

## 9. 호출자가 가정하면 안 되는 것

- 사용법 오류나 적재 오류 뒤에 실행 폴더가 있다. 폴더는 `create_run`을 부른 뒤에만 생긴다.
- 실패한 `create_run` 뒤에 실행 폴더가 없다. `run.jsonl`을 만들지 못한 실패에는 빈 실행 폴더가 남는다(3절).
- 머리의 가릴 필드가 실행마다 같다.
- 저장소가 줄의 순서나 판정을 본다. 보지 않는다.
- 저장소가 다음 id를 골라 준다. `Exists`를 받은 호출자가 고른다.
- 같은 `out`의 입력 저장이 쓰는 중인 최종 파일을 노출한다. S3-N4r부터 완전한 임시 파일만 원자적으로 공개하므로 그렇지 않다. 같은 바이트의 동시 공개는 모두 성공한다(15.1절).
- 디스크에 내린 줄이 전원이 꺼진 저장 장치에서도 남는다. 저장소는 운영체제에 내리기를 요청할 뿐이다.
- 찢긴 마지막 줄을 저장소가 고친다. 그대로 둔다.
- 기록을 읽을 때 오늘의 레지스트리가 쓰인다. 기록 자기 머리의 단위 선언이 쓰인다(14절).
- 저장소가 잡기의 `start`와 `stop`을 안다. 모른다: 같은 이름의 다음 `append_attachment`는 언제나 같은 파일에 번호를 이어 덧붙인다.
- `read_attachment`가 줄의 `n`과 원천을 본다. 보지 않는다(13절 23).
- 기록의 첫 머리 앞에 덧붙인 첨부 줄이 쓴 표 그대로 다시 읽힌다. 그 줄은 제품 표로 쓰이고, 읽기는 기록의 첫 머리의 표다(13절 22).
- `Line`과 `UnknownFields`가 어느 파일의 줄인지 말한다. `read_attachment`의 그 오류는 첨부 파일의 줄이거나, 표를 지으려 읽은 기록의 첫 머리까지의 줄이다(13절 17).

## 10. 구현 꾸러미가 닫은 것

구현 꾸러미 S1-13이 계약 19의 저장 시험을 닫았다(ACC-1.6의 저장 부분). 시험은 통합 시험 대상 하나(`tests/hbs_run_store.rs`)의 모듈이고, 모두 `hbs_testkit::scratch_dir`의 폴더 안에만 쓴다(TS-12).

- 모든 시나리오에서 `events_<id>()`를 `append`하고 `read_run`하면 같은 사건이고, 파일 바이트가 기준 기록과 같고, 그 fold와 종료 코드가 `result_<id>()`, `exit_<id>()`다(`references::every_reference_record_written_and_read_back_is_its_events_and_its_bytes`).
- 실행의 값을 머리의 가릴 자리에 넣고 쓴 파일을 줄마다 견주면, 1줄은 `hbs_wire::record::mask_header` 뒤에, 나머지 줄은 그대로, 기준 기록(`fixtures/s1/runs/<id>.run.jsonl`)과 바이트로 같다. 줄 수가 같다(`references::a_record_with_the_values_of_a_run_is_the_reference_after_the_header_mask`).
- 줄 중간에서 끊긴 파일을 읽으면 그 바이트가 `MissingLf` 오류에 그대로 있다: 찢긴 조각 여섯(`read::a_torn_last_line_is_kept_byte_for_byte`)과 기준 기록 아홉의 모든 줄을 네 자리에서 자른 것(`references::a_reference_record_cut_anywhere_reads_its_whole_lines_and_keeps_the_rest`).
- `--out`에 한글과 공백이 든 경로: 모든 시험의 `out`이 그런 경로이고 처음에는 부모 폴더가 없다.
- 있는 실행 폴더는 `Exists`이고 손대지 않는다. 같은 입력을 두 번 저장하면 두 번째는 쓰지 않는다. 다른 내용은 `Exists`, 틀린 다이제스트는 `DigestMismatch`다. 머리의 원천이 다르면 `SourceMismatch`다. 7절의 오류마다 사례 하나 이상이다(`tests/folder/`, `tests/inputs/`, `tests/append/`, `tests/read/`).
- 13절의 읽기마다 시험이 있다. 6번(`sync_data`)은 디스크 내림 자체를 시험으로 볼 수 없어, 돌아온 줄이 다른 핸들에서 온전하다는 것까지 본다(`append::a_line_is_whole_in_the_file_when_append_returns`).
- 시험으로 일으키지 않은 것: `run.jsonl`을 만들지 못해 빈 실행 폴더가 남는 경우(3절)와 LF 앞의 CR(6절)은 코드로만 확인했다. 이 크레이트에는 `proptest` dev 의존이 없어 속성 시험이 없다. 무손실 왕복은 기준 기록 아홉 모두로, 찢긴 줄의 성질은 모든 줄을 자른 768개로 본다.
- 계약 때의 `tests/skeleton/`은 동작 시험으로 바뀌었고, 시그니처 고정은 `tests/surface/`로 옮겨졌다. `fixtures/`와 이 문서는 계약의 것이다. 틀려 보이는 기준은 고치지 않고 보고한다.

## 11. 이 단계에 없는 것

| 없는 것 | 어디서 오나 |
|---|---|
| 프로젝트 안의 `.hbstudio\runs\`(설계 7장), 그것을 git에서 빼는 줄 | 15.3절: 앱의 기본 경로는 계약 36(S3-CX), 저장소는 주어진 out을 받는다. git 제외 줄은 프로젝트 생성의 4단계 |
| "기록 정리"(크기를 보이고 사람이 고른다) | 5단계 |

## 12. 만든 방법

- 표면은 계획 계약 19의 것이다. 폴더의 모양과 쓰기 규칙은 설계 7장의 "기록"과 계획 OD-11에서 옮겼다.
- 계약 때의 시험은 시그니처를 함수 포인터에 묶어 고정했다. 그 고정은 S1-13 뒤에 `tests/surface/`에 있다.

## 13. 계획의 글자보다 더 정한 것

S1-13과 계약 21이 이 문서만 읽고 구현하므로 계약 단위가 1~9를 정했다(주도 세션이 확인했다, 꾸러미 S1-C 결정 9절 53). 10부터 12는 S1-13이 구현하며 고른 읽기이고 주도 세션이 받아들였다(결정 15절). 13부터 16은 계약 29c의 저장 부분이 정했고 주도 세션이 확인했다(S2-C 결정 57절. 근거는 S2-C2의 수용, 결정 24절의 C9, 31절의 12, 44절의 C4). 17부터 24는 구현 꾸러미 S2-N13이 첨부 파일의 본문을 쓰며 고른 읽기이고(꾸러미 S2-C 결정 17절) 주도 세션이 받아들였다(결정 46절의 1).

| # | 정한 것 | 계획과 설계가 말한 것 |
|---|---|---|
| 1 | `StoreError::UnknownFields { number, fields }`를 더했다. `read_run`은 모르는 멤버가 든 줄을 받지 않는다(6절) | 계획: `decode_line`은 `Received`로 모르는 멤버를 알린다. 버리지 않는다(FB-2). `RunRecord`에는 그것을 담을 자리가 없다 |
| 2 | `StoreError::InvalidName { name }`을 더했다. `started_utc`와 `run`의 꼴을 본다(3절) | 계획: "`<started>` = `YYYYMMDDThhmmssZ`", "`<run>` = 8 lowercase hex digits chosen by the caller". 틀린 꼴의 결과를 말하지 않았다. 보지 않으면 폴더 이름이 `out` 밖을 가리킬 수 있다 |
| 3 | `StoreError::DigestMismatch { expected, actual }`을 더했다. `store_input`은 바이트의 다이제스트를 다시 계산해 견준다(4절) | 계획: `store_input(bytes, digest)`. 다이제스트를 믿는지 말하지 않았다 |
| 4 | 같은 이름의 입력이 다른 바이트면 `Exists`다(4절) | 계획: "of different content under the same name is an error" |
| 5 | `out`이 없으면 만든다(3절) | 계획: "`--out` names the parent" |
| 6 | 줄과 입력은 `sync_data`로 디스크에 내린 뒤 돌아온다(4, 5절) | 계획: "a line is complete on disk before `append` returns". 줄마다 내리는 비용은 재지 않았다 |
| 7 | `Write`로 실패한 뒤의 `append`는 쓰지 않는다. 코덱이 거절한 줄과 `SourceMismatch`는 아무것도 쓰지 않고 저장소를 그대로 둔다(5절) | 계획에 없다. 찢긴 줄 뒤에 줄을 잇지 않으려는 것이다 |
| 8 | `Line`은 읽기와 쓰기에 함께 쓴다. 쓰기의 `number`는 `n + 1`이다 | 계획: `Line { number, error }` |
| 9 | 저장소는 줄 종류의 순서와 `n`을 읽을 때 보지 않는다(5, 6절). 그것은 fold의 `FoldError`다 | 계획: 저장소의 보장 목록에 순서가 없다 |
| 10 | 입력 파일을 만들거나 쓰거나 디스크에 내리지 못하면 모두 `Write`다(4절, 7절) | 4절은 `Write`라고 했고 7절의 `Create` 행("폴더나 파일을 만들지 못했다")은 입력 파일로도 읽혔다. S1-13 보고의 설계 결정 4, 결정 15절의 1 |
| 11 | 실행 폴더를 만든 뒤 `run.jsonl`을 만들지 못하면 빈 실행 폴더가 남는다. 저장소는 지우지 않고 오류가 그 경로를 보인다(3절) | 9절의 "폴더는 `create_run`이 성공한 뒤에만 있다"가 이 실패에서는 글자대로 서지 않았다. AR-7. S1-13 보고의 "남은 것" 2, 결정 15절의 2 |
| 12 | `read_run`은 LF로만 나누고 LF 앞의 CR은 줄의 일부로 코덱에 넘긴다(6절) | 정하지 않았다. S1-13 보고의 "남은 것" 3, 결정 15절의 2 |
| 13 | 저장소는 처음 쓴 머리의 표로 그 뒤의 줄을 쓰고, `read_run`은 처음 읽은 머리의 표로 그 뒤의 줄을 읽는다. 머리 줄과 그 앞의 줄은 쓸 때도 읽을 때도 제품 표다. 둘째 머리는 표를 바꾸지 않는다(5절, 6절). 두 쪽은 그 규칙을 크레이트 안의 한 타입(`src/units.rs`의 `LineUnits`)에서 가져온다 | 계획: "`read_run` and `read_attachment` take no table and build it themselves". 쓰는 쪽과 읽는 쪽이 같은 규칙이어야 8절의 5가 선다. 머리 줄이 제품 표인 것은 읽는 쪽이 머리를 읽기 전에 그 표를 알 수 없기 때문이다. 둘째 머리는 fold의 `Misplaced`다. S2-C2 행 e2. 행 e2의 저장소는 머리 줄을 그 머리의 표로 썼다. 검토 F19가 그것을 짚었고 수정 회차가 저장소를 이 규칙으로 맞췄다. S2-N12 전의 판에서는 그 차이가 공개 표면으로 보이지 않았다(머리 줄에는 양이 없고, `units`가 있는 머리는 쓰이지도 읽히지도 않았다). 그래서 규칙은 `LineUnits`의 단위 시험(`units::tests`)이 잡았다. 그때 거절된 머리가 표를 정하지 않는 것(5절의 4)은 `append::a_refused_header_gives_no_unit_table_to_the_lines_after_it`가 보았다. S2-N12부터는 `units`가 있는 머리가 쓰이므로 규칙이 공개 표면으로 보인다: `append::the_header_line_has_the_product_table_and_the_lines_after_it_that_headers_table`(머리 앞과 거부된 머리 뒤의 줄은 제품 표, 첫 머리 뒤의 줄은 그 머리의 표, 둘째 머리는 표를 바꾸지 않는다, `hbs_wire.md` 22.2절) |
| 14 | 표를 지을 때 `with_units`가 준 문제는 저장소가 따로 알리지 않는다. 그 문제는 두 자리에서 보인다(`hbs_record.md` 4.5절의 "머리 단위 선언의 문제가 보이는 자리"). 머리: 머리는 선언을 거르지 않고 쓴 그대로 지니고, 기록을 보여 주는 쪽이 `hbs_wire::record::unit_table(&header)`가 표와 함께 돌려주는 문제의 목록을 머리 곁에 보인다. 그 선언을 쓰는 값: 문제로 표에 들지 못한 기호의 값은 읽으면 쓴 그대로 지닌 값이고(양은 `UnknownUnit`, 단위 값은 `UnknownUnitValue`), 그 기호의 알려진 값을 쓰면 그 줄의 `Line` 오류(`Unencodable`)다. `read_run`이 돌려주는 머리에서 같은 목록이 언제든 다시 나오므로 저장소는 둘째 사본을 두지 않는다 | 계획은 그 문제의 자리를 말하지 않았다. `RunRecord`에 자리를 더하면 1단계 표면의 모양 바뀜이다. S2-C 결정 24절의 9. 이 행을 `hbs_record.md` 4.5절에 맞춘 것은 결정 31절의 12(S2-N13)다 |
| 15 | `read_attachment`는 단위 표를 받지 않고(계획), 부록의 반환 `Vec<EventBody>` 그대로다 | 부록 C 3.3.5절은 `units: &UnitTable`을 받았다. 계획 계약 29가 "take no table"로 바꿨다 |
| 16 | `StoreError::NotInThisStage`를 더했다. S2-N13이 첨부 함수의 본문과 함께 없앴고, 같은 꾸러미가 `hbs_cli`의 그 갈래(`src/text.rs`)와 그 글을 고정한 단위 시험, `hbs_cli.md` 8.3절의 그 행을 지웠다 | 계획 C-1: 골격은 그 크레이트의 오류 열거의 `NotInThisStage`다. `StoreError`는 `#[non_exhaustive]`가 아니어서 `hbs_cli`의 메시지 표에 갈래를 더했다(`hbs_wire.md` 17.7절). 없앤 것은 꾸러미 S2-C 결정 34절의 12 |
| 17 | 첨부 줄의 `n`과 오류의 줄 번호는 그 첨부 파일의 것이다: `append_attachment`의 `n`은 그 파일 안에서 0부터 세고, 코덱이 거절한 줄은 그 파일의 `Line { number: n + 1 }`이며, `read_attachment`가 그 파일에서 만난 `Line`과 `UnknownFields`의 `number`는 그 파일의 줄 번호다(1부터). `read_attachment`가 표를 지으려 읽은 기록의 줄에서 만난 오류는 `read_run`의 그 오류이고 줄 번호는 `run.jsonl`의 것이다(22). 두 갈래는 경로가 없어 어느 파일의 줄인지 말하지 않는다: 호출자는 `read_run`으로 기록을 먼저 읽어 가를 수 있다 | 부록 C 3.3.5절과 14.2절: "`n` counts within the file from 0". 오류의 자리는 말하지 않았다. 새 갈래나 경로 멤버는 표면의 모양 바뀜이라 더하지 않았다(주도 세션에 요청했다). 2단계의 한계로 받아들였고 9절이 적는다(꾸러미 S2-C 결정 46절의 3) |
| 18 | `Write`로 실패한 뒤 더 받지 않는 것(5절의 1)은 그 파일에만 선다: 한 첨부의 실패는 기록과 다른 첨부를 멈추지 않고, 기록의 실패는 첨부를 멈추지 않는다 | 14.2절: "기록의 `append`와 같은 규칙". 그 규칙은 찢긴 줄 뒤에 줄을 잇지 않으려는 것이고(13절 7), 찢긴 줄은 그 파일 안에만 있다 |
| 19 | 잡기의 이름이 Windows가 장치에 쓰는 이름(`con`, `prn`, `aux`, `nul`, `com0`~`com9`, `lpt0`~`lpt9`, 대소문자를 가리지 않는다)이면 두 함수 모두 `InvalidName { name: <잡기의 이름> }`이고 아무것도 만들거나 열거나 읽지 않는다. `read_attachment`는 기록보다 먼저 이름을 본다 | 계획은 파일을 `attachments\<handle>.jsonl`로만 말했다. 잡기의 이름은 식별자(`Name`)라 경로를 벗어나지 않지만, 그 이름의 파일은 Windows에서 파일이 아니라 장치다: `nul.jsonl`은 줄을 버리고 `com1.jsonl`은 직렬 포트를 연다(설계 원칙의 장비 안전, `AGENTS.md` 3절). 새 갈래 대신 이름의 꼴을 보는 갈래(2)를 넓혔다. `hbs_cli.md` 8.3절의 그 행의 글은 실행 폴더 이름만 말했다(주도 세션에 요청했다). S2-N16b가 그 글에 잡기의 이름을 더했다(꾸러미 S2-C 결정 46절의 2, `hbs_cli.md` 8.3절) |
| 20 | 첨부 파일은 배타적으로 만든다: 이 저장소가 만들지 않은 같은 이름의 파일이 있으면 `Exists { path }`이고 그 파일을 열지 않는다. 대소문자를 가리지 않는 파일 시스템(NTFS의 기본)에서는 앞의 잡기와 대소문자만 다른 이름(`bus`와 `BUS`)도 그렇다: 두 잡기가 한 파일을 나누지 않는다. `attachments\`가 이미 폴더로 있으면 그대로 쓰고, 폴더가 아닌 것이 그 자리에 있으면 `Create { path: <실행 폴더>\attachments }`다. 만들지 못한 첨부는 저장소에 남지 않아 다음 호출이 다시 만들어 본다 | AR-7, 8절의 2. 계획이 살아 있는 이름의 둘째 `start … as`를 거절하는 것은 같은 `Name`의 것이고 대소문자가 다른 이름은 가리지 않는다 |
| 21 | `read_attachment`는 찢긴 줄을 `MissingLf { number, raw }`로 알린다. 빈 첨부는 빈 목록이다 | 원문 읽기는 그 줄의 원문과 오류를 함께 보존한다(판정 53.2·66) |
| 22 | 첨부의 단위 표. 쓰기: `append_attachment`는 기록의 줄이 다다른 표로 쓴다(기록의 첫 머리가 디스크에 있기 전에는 제품 표, 그 뒤에는 그 머리의 표). 첨부의 머리 줄은 어느 표도 정하지 않는다. 읽기: `read_attachment`는 `run.jsonl`을 `read_run`처럼 첫 머리까지(그 머리를 포함해) 읽어 그 머리의 표로 첨부의 모든 줄을 읽는다. 그 뒤의 기록 줄은 읽지 않는다. 온전한 줄에 머리가 없으면 제품 표다. 머리 찾기 도중 LF가 없는 줄을 만나면 거부한다. 두 쪽은 기록의 첫 머리 뒤에 덧붙인 첨부 줄에서 같다. 그 머리 앞에 덧붙인 줄이 머리가 선언한 기호의 값을 지니면 두 쪽이 다르다(쓰기는 제품 표로 거절하거나 쓴 그대로 지닌 값을 쓰고, 읽기는 머리의 표로 읽는다). 저장소는 그 차례를 보지 않는다 | 14.2절: "코덱은 기록의 단위 표", "단위 표는 그 실행 폴더의 기록 자기 머리의 것이고(`read_run`처럼)". 머리는 기록의 첫 줄이고(`hbs_record.md` 3절) 엔진은 그 뒤에만 잡는다. 머리 앞의 첨부 줄을 거절하려면 새 오류 갈래가 든다(주도 세션에 요청했다). 엔진은 머리 뒤에만 잡으므로 닿지 않는다: 규칙만 적고 새 오류는 두지 않는다(꾸러미 S2-C 결정 46절의 4) |
| 23 | `read_attachment_lines`는 각 줄의 원문 바이트(LF 포함)와 사건 또는 해석 실패를 함께 준다 | 판정 53.2. 핸들의 경로 제한, 기록 머리의 단위표와 줄 수 상한은 본문 읽기와 같다. 찢긴 마지막 줄도 원문과 오류를 가진 항목이다. 결과 모델은 사건의 번호·원천과 실제 수를 기록의 attach와 대조한다. `read_attachment`는 같은 읽기에서 성공한 본문을 차례로 요구하는 호출이다. |
| 24 | `read_attachment`의 차례: 잡기의 이름(19), 기록(표, 22), 첨부 파일. 없는 기록은 `Read { path: <폴더>\run.jsonl }`, 없는 첨부 파일(또는 `attachments\`)은 `Read { path: <첨부 파일> }`이고 빈 목록이 아니다 | 정직성 규칙 6: 없는 것은 없다고 보인다 |

## 14. 계약 29c의 저장 부분 (S2-C2 행 e2)

### 14.1 기록의 단위 표

- 기록 줄의 양은 그 기록의 단위 표로 읽는다: 제품 단위 표에 머리의 `units`(실행의 레지스트리가 가진 제품 밖의 단위 선언, `hbs_record.md` 4.2절)를 더한 것이다. 짓는 것은 `hbs_wire::record::unit_table` 하나다(`hbs_wire.md` 8.1절). 살아 있는 레지스트리로 읽지 않는다(계획 2절의 18, 설계 7장: 결과는 기록의 투영이다).
- `RunStore::append`와 `read_run`이 그 표를 스스로 짓고 쓴다(5절의 4, 6절의 5). 호출자(`hbs_cli`)는 표를 주지 않는다. 1단계의 기록에는 `units`가 없으므로 표는 제품 표이고, 쓰고 읽는 바이트와 답은 넓힘 전과 같다(W-1).
- 이 판(S2-N12부터)에서 `units`가 있는 머리는 쓰이고 읽힌다. 그래서 저장소가 쓴 기록의 표는 처음 쓴 머리의 표이고, 머리가 선언한 팩 단위의 양은 그 표로 쓰이고 오늘의 레지스트리 없이 다시 읽힌다(13절의 13, `hbs_wire.md` 8.1절). 머리가 선언하지 않은 기호의 값은 줄 오류가 아니라 쓴 그대로 지닌 값이다: 양은 `UnknownUnit`, 단위 값은 `UnknownUnitValue`이고, 그 줄은 같은 바이트로 쓰이고 같은 값으로 읽힌다(`hbs_wire.md` 8.1절의 "표에 없는 기호", `hbs_record.md` 4.5절). 다시 읽어 같은 값이 되지 않는 것(빈 기호, 쓰는 표가 가진 기호)은 쓰기의 `Line` 오류다(`WireError::Unencodable`). S2-N12 전에는 `units`가 있는 머리가 쓰이지 않아(`hbs_wire`가 `Unencodable`로 거절했다) 저장소가 쓴 기록의 표는 언제나 제품 표였고, 머리가 선언하지 않은 기호의 값은 그 줄의 `Line` 오류였다.

### 14.2 첨부 파일 (부록 C 3.3.5절, OD-P-8 (a))

- `<run folder>\attachments\<handle>.jsonl`. 잡기(`start … as h`) 하나의 항목을 잡는 동안 기록의 줄 꼴로 적는다: 줄마다 같은 코덱, 같은 `source`의 온전한 기록 줄이고 `n`은 그 파일 안에서 0부터 센다. 기록 작성 중에는 그 파일을 지우지 않는다. 한 실행의 두 잡기는 이름을 나누지 않는다(계획이 살아 있는 이름의 둘째 `start … as`를 거절한다). `stop` 뒤에 다시 쓴 이름은 같은 파일에 번호를 이어 덧붙인다.
- `append_attachment(handle, body)`: 첫 호출에 파일을 만들고, 기록 줄 하나를 덧붙이고 디스크에 내린 뒤 그 `n`을 돌려준다. 기록의 `append`와 같은 규칙(5절)이다: 원천은 저장소의 것, 코덱은 기록의 단위 표.
- `read_attachment(folder, handle)`: 그 파일의 줄을 파일 차례의 본문으로 읽는다. 단위 표는 그 실행 폴더의 기록 자기 머리의 것이고(`read_run`처럼) 호출자가 주지 않는다.
- 본문(S2-N13, 14.4절). `append_attachment`: 잡기의 이름을 보고(장치 이름은 `InvalidName`, 13절 19), 그 파일의 앞 줄이 `Write`로 실패했으면 다시 `Write`, 다른 원천의 머리는 `SourceMismatch`, 코덱이 거절한 줄은 그 파일의 `Line { number: n + 1 }`이고 이 셋은 아무것도 만들거나 쓰지 않는다. 그다음 그 이름의 첫 줄이면 `attachments\`(없을 때)와 파일을 배타적으로 만들고(`Create`, `Exists`, 13절 20), 줄과 LF를 한 번에 쓰고 디스크에 내린 뒤 `n`을 돌려준다. 기록의 `n`과 단위 표는 움직이지 않는다(13절 17, 18, 22). `read_attachment`: 이름, 기록의 표, 첨부 파일의 차례로 읽고(13절 24), 온전한 줄마다 본문 하나이며 `read_run`의 줄 오류를 그 파일의 줄 번호로 주고, 찢긴 마지막 줄은 `MissingLf`다(13절 21). `n`과 원천은 보지 않는다(13절 23).
- `attach h`의 `resource` 줄이 그 파일을 결과에 넣는다(`hbs_record.md` 4.2절의 `path`). 잡았으나 붙이지 않은 파일도 남고, 그 `stop`(또는 엔진의 해제)의 `resource` 줄이 그것을 부른다. 숨지 않는다.

### 14.3 S2-N13이 닫는 것

부록 C 3.3.6절의 저장 부분: 첨부의 덧붙이기와 다시 읽기, 첨부가 있는 실행 폴더가 `mask_header` 뒤에 기준과 같다는 것, 1단계 저장 시험이 그대로라는 것. 머리가 선언한 단위로 쓴 기록이 오늘의 레지스트리 없이 다시 읽힌다는 것은 S2-N12(`hbs_wire`)의 본문과 `hbs_schema`의 `with_units` 본문 위에서 선다. 이 크레이트의 `NotInThisStage`가 없어진다. 모두 닫혔다(14.4절).

### 14.4 S2-N13이 닫은 것

시험은 통합 시험 대상 하나의 모듈 `tests/attachments/`와 `tests/stage_two/`, 그리고 `src/lib.rs`의 단위 시험이다. 모두 `hbs_testkit::scratch_dir`의 폴더 안에만 쓴다(TS-12). 1단계 저장 시험(10절)은 고치지 않았고 그대로 통과한다.

- 첨부가 있는 실행 폴더: `s3_cycle`의 사건을 실행의 값을 머리에 넣어 `append`하고, 잡기 `trace`가 살아 있는 동안 그 스트림의 줄마다 `trace_s3_cycle()`의 다음 줄을 `append_attachment`하면, 실행 폴더에는 `attachments\`와 `run.jsonl`만 있고 `attachments\`에는 `trace.jsonl`만 있다. 기록은 1줄이 `mask_header` 뒤에, 나머지 줄은 그대로 `fixtures/s2/runs/s3_cycle.run.jsonl`과 같고, 첨부는 `s3_cycle.trace.jsonl`과 바이트로 같다. 기록의 `attach` 줄과 fold의 `attachments`가 그 파일을 이름 짓고, 두 파일은 `read_run`과 `read_attachment`로 타입 있는 꼴로 다시 읽힌다(`attachments::the_run_folder_of_s3_cycle_with_its_attachment_is_the_reference_after_the_header_mask`).
- 같은 이름을 `stop` 뒤에 다시 쓰면 같은 파일에 번호를 이어 세고, 첨부마다 제 줄을 세며, 기록은 제 번호를 지킨다(`attachments::a_name_used_again_goes_on_in_its_file_and_each_file_counts_its_own_lines`).
- 단위 표: 기록의 첫 머리 앞은 제품 표, 뒤는 그 머리의 표로 쓰고 레지스트리 없이 다시 읽는다. 첨부의 머리와 기록의 둘째 머리는 표를 정하지 않고, 읽기는 기록의 첫 머리의 표다(`attachments::an_attachment_is_written_and_read_with_the_unit_table_of_its_record`, `attachments::the_record_is_read_up_to_its_first_header_for_the_table`).
- 2단계 기준 기록 여덟(`s1_boot`, `s2_flash`, `s3_cycle`, `suite`, `stream_faults`, `pair`, `demo_fan`, `demo_fan_limit`)을 `append`하면 파일이 기준과 바이트로 같고, `read_run`이 같은 사건을 주며, 그 fold와 종료 코드가 `result_<id>()`, `exit_<id>()`다. `demo_fan`과 `demo_fan_limit`은 머리가 선언한 `rpm`의 양을 기록의 표로 쓰고 읽는다(`stage_two::every_stage_two_reference_record_written_and_read_back_is_its_events_and_its_bytes`).
- 오류: 거절된 줄과 다른 원천의 머리는 아무것도 쓰지 않는다, 실패한 쓰기 뒤에 그 첨부만 더 받지 않는다, 장치 이름, 저장소가 만들지 않은 파일과 대소문자만 다른 이름, 만들 수 없는 폴더와 파일, 없는 기록과 첨부, 첨부의 찢긴 줄과 나쁜 줄(`attachments`의 나머지 시험). 장치 이름의 전체 목록은 아무것도 열지 않는 단위 시험이 본다(`tests::the_device_names_of_windows_in_any_case_and_nothing_else`). 파일 시스템에서는 `nul`만 해 본다: 검사가 틀려도 장치를 여는 해가 없는 이름이다.
- 시험으로 일으키지 않은 것: 기록의 첫 머리 앞에 덧붙인 첨부 줄이 머리의 표로 다르게 읽히는 경우(13절 22)는 저장소가 막지 않는 차례라 규칙만 적었다. 대소문자를 가리는 파일 시스템에서 `bus`와 `BUS`가 두 파일이 되는 것은 이 PC의 NTFS에서 일으킬 수 없다.

## 15. 계약 53의 저장 부분 (S3-C2a r1)

기록 타입과 상한은 `hbs_record.md` 20절, 바이트는 `hbs_wire.md` 26절이다. S3-N4r가 다음 공개 입구와 상한·동시 입력 공개를 구현하고 StoreError의 단계 오류를 없앴다(16절).

```rust
pub struct RunEntry { pub folder: PathBuf, pub started_utc: String, pub run: String }
pub struct FoldedRun { pub header: Header, pub result: RunResult }
pub fn list_run_folders(out: &Path) -> Result<Vec<ListedRun>, StoreError>;   // 판단 D-12(FX-CLI). 처음의 list_runs는 FX-CLI3이 지웠다
pub fn read_input(out: &Path, digest: &Digest) -> Result<Vec<u8>, StoreError>;
pub fn fold_run(folder: &Path) -> Result<FoldedRun, StoreError>;
// StoreError의 추가 갈래
// Fold { error: hbs_record::FoldError }
// TooManyLines { path: PathBuf, limit: u64 }
```

### 15.1 같은 out의 입력 저장 (R11)

`store_input`은 먼저 주어진 바이트의 SHA-256을 확인한다. 입력 저장소의 최종 이름은 기존처럼 그 digest의 이름이다. 최종 파일에 create_new 후 내용을 쓰는 중간 상태를 다른 실행에게 노출하지 않는다. 같은 디렉터리에 **고유한** 임시 파일을 create_new로 만들고, 전부 쓰고 flush한 뒤 최종 이름에 원자적으로 공개한다. 최종 이름이 이미 있으면 덮지 않고 완전한 기존 바이트와 견준다. 같으면 둘 다 성공, 다르면 Exists다. 경쟁자의 아직 쓰는 임시 파일을 기존 입력으로 읽어 거짓 Exists를 내지 않는다. 전역 임시 번호는 재사용하지 않으며 다른 실행의 임시 파일을 지우지 않는다.

실패는 원래 오류를 보존한다. 임시 파일을 지우지 못한 일도 원문에 추가하여 보인다. 오류 뒤에 다른 저장 경로/방식으로 돌리지 않는다. 성공한 입력은 완전한 파일이고, 실패한 저장이 기존 입력 바이트를 바꾸지 않는다. 실제 쓰기·공개와 동시 쓰기 시험은 N4r 소유다. r1은 옛 store_input의 본문을 바꾸지 않는다.

### 15.2 흐르는 읽기와 상한 (R10)

fold_run은 run.jsonl을 줄 단위로 읽는다. 첫 머리에서 units를 얻고 같은 표로 후속 줄을 decode한 뒤 RecordFold에 넘긴다. 머리와 최종 결과, 찢긴 마지막 줄 이외의 전체 사건 Vec를 만들지 않는다. header는 실제 머리이고 result의 단위/원천을 외부 레지스트리로 대신하지 않는다. 완전한 나쁜 줄·모르는 필드·접기 오류는 각각 기존 Line/UnknownFields/새 Fold 오류다. 끝 LF가 없는 바이트는 MissingLf 오류에 보존하며 접은 결과는 발행하지 않는다. 판단 D-11(판정 96)부터 `fold_run_to_torn`은 끝 LF가 없는 마지막 줄을 찢긴 줄로 보고, 그 앞의 온전한 줄까지 접은 미완 결과와 찢긴 줄의 번호·바이트를 함께 낸다(아래 "FR 수정 FX-CLI"). `fold_run`과 `fold_run_with`는 지금처럼 거부한다.

MAX_RECORD_LINES는 run.jsonl과 각 첨부 파일마다 따로 적용한다. 머리와 꼬리도 센다. 정확히 상한까지 허용하고 다음 줄을 쓰기/접기 전에 TooManyLines로 거부한다. append 실패 뒤 그 파일은 이미 실패한 파일로 남고 줄을 버리며 계속 쓰지 않는다. read_run/read_attachment도 같은 상한을 지킨다. 호스트는 이 오류를 계약 32a의 “기록을 쓸 수 없음”으로 보낸다. 크기 제한을 숨기기 위해 부분 결과를 정상 결과로 내지 않는다.

### 15.3 나열과 입력 읽기 (R14)

실행 목록 `list_run_folders`는 주어진 out의 바로 아래 실행 폴더를 `<started_utc>-<run>` 파일 이름의 오름차순으로 돌려준다. 시작 시각/실행 id 문법은 3절 그대로다. inputs는 실행이 아니므로 제외한다. 판단 D-12(판정 96)부터 이름 꼴이 틀린 폴더(InvalidName)와 종류를 읽지 못한 폴더(Read)는 그 항목 하나의 읽지 못함(이유)이고 나머지 실행은 목록에 남는다(아래 "FR 수정 FX-CLI"). 뿌리를 나열하지 못하면 목록 전체가 Read다. 그 첫 문제로 실패하던 엄격한 나열 `list_runs`는 쓰는 곳이 없어 FX-CLI3이 지웠다. 나열은 기록의 완전성·유효성 판정이 아니며 폴더가 존재한다는 값이다. 개별 기록을 읽지 않아 나열 비용이 전체 기록 바이트에 비례하지 않는다.

read_input은 out/inputs 안에서 지정 digest의 파일을 읽고 SHA-256을 확인한 뒤 바이트를 준다. 없음/IO는 Read, 내용이 다르면 DigestMismatch다. 프로젝트 원본 경로를 찾아 대신 읽거나 깨진 저장 파일을 덮어 고치지 않는다. out은 호출자가 정한다. 앱의 기본 `.hbstudio/runs` 계산은 계약 36(S3-CX)의 몫이고 저장소가 환경/PATH/현재 디렉터리를 추측하지 않는다. `.gitignore`는 프로젝트 생성이 생기는 4단계다.

### 15.4 구현 경계와 시험

새 입구 셋은 S3-N4r에서 동작한다. surface 시험은 testkit의 target 아래 없는 경로를 넘겨 각각 Read 오류와 파일 부작용 없음을 확인한다. 원자적 공개 경쟁, 같은/다른 바이트, 줄 상한 경계, 기록 머리의 단위, 찢긴 줄, 폴더 순서와 입력 digest는 16절의 실제 IO 시험이 확인한다. 기존 저장/읽기/바이트·판정·종료 코드는 유지한다.

## 16. S3-N4r 구현과 검증

- read_run/read_attachment/fold_run은 공통 Lines 읽기를 쓴다. 한 줄을 복호하고 다음으로 가며, fold_run은 실제 머리와 집계 상태만 보관한다. 완전한 나쁜 줄은 즉시 Line/UnknownFields/Fold 오류다. 꼬리 뒤의 찢긴 줄도 MissingLf다. 빈 파일은 Fold(NoHeader)다.
- 파일마다 줄 수를 따로 센다. 쓰기·읽기의 백만 번째 줄은 허용하고 다음 완전한 줄은 복호·쓰기 전에 TooManyLines다. 상한 이후 쓰기는 계속 거부되며 기존 바이트가 변하지 않는다. 상한 시험은 이미 성공한 접두의 개수를 주입하고 실제 마지막 줄 쓰기와 그 뒤 파일 바이트를 검사한다. 순수 집계 시험은 백만 줄을 실제 push한다.
- 입력 저장은 digest를 먼저 확인하고 완전한 기존 파일을 비교한다. 없으면 같은 디렉터리의 `.hbs-input-<pid>-<번호>.tmp`를 create_new로 만든다. 프로세스 전역 원자 번호는 실패해도 재사용하지 않는다. 충돌이면 실패하며 다른 프로세스의 파일을 지우지 않는다. 바이트를 모두 쓰고 sync_all한 뒤 hard_link로 최종 이름을 배타적으로 공개한다. 같은 파일 시스템 안의 원자 이름 추가이며 덮어쓰지 않는다. 지원하지 않는 파일 시스템의 오류는 그대로 Write이고 다른 방식으로 돌리지 않는다.
- 공개 경쟁에서 이미 최종 이름이 있으면 완전한 바이트를 다시 비교한다. 같으면 성공, 다르면 Exists다. 자기 임시 파일만 지운다. 지우기 실패는 Write로 임시 경로와 원인을 보이며, 앞 실패의 전체 원인 또는 이미 공개된 경로를 detail에 함께 보존한다. 성공 뒤 임시 파일을 남기고 조용히 성공하지 않는다. 파일을 만들지 못한 입력 시험은 이제 실제 실패한 임시 경로를 기대한다.
- 실행 목록(처음에는 list_runs, 지금은 `list_run_folders`)은 바로 아래 실제 디렉터리의 이름만 읽고 inputs와 일반 파일은 제외한다. 이름의 오름차순이며 개별 기록은 열지 않는다. 디렉터리 심볼릭 링크를 따라가지 않는다. read_input은 주어진 out/inputs의 바이트만 읽고 digest를 다시 검사한다.
- `tests/stage_three/`: 동결된 기록 26개와 재발행한 정적 거부 둘을 읽어 통째/흐르는 결과·머리를 대조하고 각각의 뒤에 찢긴 바이트를 붙여 원문을 담은 읽기 거부를 확인한다. 새 벤치 머리와 상태 사건도 저장하고 독립 타입 값과 대조한다. 첫 잘못된 줄, 폴더 정렬·기록 없는 폴더 나열, 입력 무결성, 두 감독된 자식 프로세스의 같은 32 MiB 입력 공개를 검사한다. 최종 입력은 하나이고 임시 파일은 없다. 기존 다른 바이트 Exists·같은 바이트 재사용·단위·첨부·찢긴 접두 시험도 유지한다.
- `src/store.rs`와 `src/read.rs`의 상한 시험, `src/input.rs`의 정리 실패 시험은 각각 쓰기 뒤 상한 검사, 상한 초과 줄 복호, 앞 오류를 삼키는 정리를 잡는다. 손 기준 `fixtures/s3/runs/storage-errors.lines`(판 `hbs-lines 1 record`)에 마지막 허용 번호·잘못된 번호·미지 멤버를 독립적으로 적었다. 전송 키 리터럴을 저장소 소스에 복제하지 않는다. 새 환경 변수·설정·의존성과 lock 변경은 없다. 실제 포트나 네트워크를 열지 않는다.

기록과 첨부의 한 줄은 끝 LF를 포함해 `hbs_record::MAX_RECORD_LINE_BYTES`(4 MiB)까지다. 256 KiB RPC 원문에서 제어 문자가 JSON 이스케이프로 여섯 배까지 늘어날 수 있다. 쓰기는 한도를 넘는 줄을 추가하기 전에 기록 실패를 낸다. 읽기는 한도보다 한 바이트까지만 더 읽고 초과한 줄을 거부한다. LF가 없는 마지막 줄은 번호와 원문 바이트를 담은 오류다.

`fold_run_with(folder, observe)`는 `fold_run`과 같은 한도와 접기를 쓰며 검증한 각 줄을 순서대로 관찰하게 한다. 결과 모델은 원본 판정, 채널 끝 이유 및 첨부 참조를 보존하고 다른 줄을 쌓아 두지 않는다.

## 5단계 · 기록 정리

명시적으로 선택한 한 실행의 started_utc 및 run ID와 출력 뿌리를 받는다. 실행 목록·머리·폴더 이름을 대조한다. 사용자에게 보여 준 선택과 삭제 직전의 파일 정체가 달라지면 거부한다. 쓰는 중인 기록은 지우지 않는다. 다른 실행과 공유하는 inputs는 어떤 선택에서도 지우지 않는다. 출력 뿌리 밖, 재분석 지점 또는 알 수 없는 파일이 포함된 폴더는 거부한다. 진행 중 오류는 식별 가능한 경로와 함께 반환한다. 자동 정리는 없다.

선택 확인은 Windows 파일의 볼륨·파일 ID와 생성 시각, 파일별 크기·수정 시각을 비교한다. 확인한 디렉터리를 핸들로 출력 뿌리 안의 .hbs-removed로 옮기면 목록에서 사라진다. 각 파일도 확인한 핸들로 삭제한다. 정리 중 오류는 실제 경로로 돌아오고 같은 선택으로 남은 파일을 다시 정리할 수 있다. [Windows 핸들 기반 이름 변경과 삭제](https://learn.microsoft.com/en-us/windows/win32/api/fileapi/nf-fileapi-setfileinformationbyhandle)

유휴 수동 조작의 기록은 화면에서 선택한 실행 출력 뿌리의 독립 실행 폴더에 남긴다. 테스트 없는 수동 기록은 읽은 DUT·벤치·팩과 장비의 실제 선언을 머리에 담고 무엇을 검사했는지 밝힌다. 일시 정지 중의 수동 조작은 열린 실행 기록에 덧붙인다.

## FR 수정 FX-CLI (판정 96, 판단 D-11·D-12)

```rust
pub struct FoldedRun { pub header: Header, pub result: RunResult, pub torn: Option<TornLine> }   // torn을 더함
pub struct TornLine { pub number: u64, pub raw: Vec<u8> }
pub enum ListedRun { Run(RunEntry), Unreadable { folder: PathBuf, error: StoreError } }
pub fn fold_run_to_torn(folder: &Path, observe: impl FnMut(&Event)) -> Result<FoldedRun, StoreError>;
pub fn list_run_folders(out: &Path) -> Result<Vec<ListedRun>, StoreError>;
```

- **찢긴 마지막 줄(D-11).** `fold_run_to_torn`은 끝 LF가 없는 마지막 줄을 복호하지 않고 접기를 멈춘다. 그 앞의 온전한 줄까지 접은 결과는 꼬리가 없으므로 `complete = false`(기록 미완)이고, `torn`에 그 줄의 번호(1부터)와 받은 바이트가 그대로 있다. 첫 줄이 찢겼으면 접을 머리가 없어 지금처럼 `MissingLf`다. 중간의 나쁜 온전한 줄은 지금처럼 그 줄의 오류다. `fold_run`과 `fold_run_with`는 `fold_run_to_torn` 위에서 `torn`을 `MissingLf`로 돌려준다(엄격한 읽기, `torn`은 늘 `None`). 시험: `stage_three::a_torn_last_line_folds_the_whole_lines_as_an_incomplete_run`.
- **실행 목록(D-12).** `list_run_folders`는 `inputs`와 지운 폴더 격리 자리를 뺀 바로 아래 폴더를 모두 낸다. 실행 폴더는 지금의 차례(시작, 실행 id)로 먼저, 그 뒤에 이름 꼴이 틀렸거나 종류를 읽지 못한 폴더가 이름의 바이트 차례로 각각 `Unreadable { folder, error }`(`InvalidName`이나 `Read`)다. 일반 파일은 실행이 아니므로 빠진다. 뿌리를 읽지 못하거나 항목을 이어 읽지 못하는 것만 목록 전체의 실패다. 시험: `stage_three::a_misnamed_folder_is_one_unreadable_item_and_the_other_runs_stay_listed`, `stage_three::listing_is_sorted_metadata_and_input_reading_verifies_content`.
- **엄격한 나열은 없다(FX-CLI3).** 첫 `Unreadable`을 그 오류로 돌려주던 `list_runs`를 지웠다. 제품에서 쓰는 곳이 없어졌다(FX-UI2c). 이 크레이트의 시험은 `list_run_folders`로 나열한다.
- **소비자.** `hbs export`는 `fold_run_to_torn`을 쓴다(`hbs_cli.md` "기록 내보내기"). 결과 패널의 이력과 기록 열기(`hbs_runs`)도 `list_run_folders`와 `fold_run_to_torn`을 쓴다(FX-UI2c).
- 라이브러리의 글(`input published: …`, `the record size is out of range` 따위)은 제품의 기본 언어인 영어다(ADR 0037). 사람에게 보이는 호스트가 그 갈래를 자기 언어로 옮긴다.

## P3-C2 · 실행의 아티팩트 자리와 호스트의 잼 (계약 변경 P3-C2, ADR 0061 결정 9)

[ADR 0061](../adr/0061-session-resources-aggregates-artifacts.md)의 저장 몫이다. 선언은 [hbs_catalog.md](hbs_catalog.md)의 「P3-C1」(`artifacts = [{ name, media, max_bytes }]`), 전송의 `artifact_dir`와 보고는 [hbs_wire.md](hbs_wire.md)의 「P3-C2」, 기록의 `artifact` 줄은 [hbs_record.md](hbs_record.md)의 「기록 판 7」이다.

```text
<out>\
  <started_utc>-<run>\artifacts\<call>\<name>     P3-C2: 호출 하나가 선언한 아티팩트 하나
```

### 표면

P3-C2가 둔 것(`hbs_run_store::artifacts`):

```rust
pub const ARTIFACTS_DIR: &str = "artifacts";
pub const MAX_RUN_ARTIFACT_BYTES: u64 = 16 << 30;               // 한 실행이 잰 아티팩트 파일 모두의 합(16 GiB, 결과와 상관없이)
pub const ARTIFACT_DISK_RESERVE_BYTES: u64 = 1 << 30;           // 드라이브에 남기는 기록의 몫(1 GiB, 수정 회차 1)
pub struct Declared<'a> { pub name: &'a str, pub max_bytes: u64, pub reported: Option<&'a ArtifactReport> }
pub struct Measured { pub outcome: ArtifactOutcome, pub bytes: Option<u64>, pub digest: Option<Digest> }
pub enum ArtifactError { NotInThisStage }                       // P3-N4가 없앤다
pub fn create_artifact_dir(run: &Path, call: &str) -> Result<PathBuf, ArtifactError>;            // 골격
pub fn measure_artifact(dir: &Path, declared: &Declared<'_>, run_left: u64) -> Result<Measured, ArtifactError>;   // 골격
```

`ArtifactOutcome`, `ArtifactReport`는 `hbs_record::version7`의 것이다. P3-N4가 본문을 쓰고 `ArtifactError`에 실제 실패(만들 수 없음, 이미 있음: `StoreError`의 갈래와 같은 뜻)를 두고 골격의 갈래를 없앤다.

### 자리

- 호스트는 아티팩트를 선언한 멤버의 호출마다, 그 요청을 보내기 전에 `<run>\artifacts\<call>\`을 새로 만든다(처음에는 `artifacts\`도). `<call>`은 장비 호출과 세션 시작의 호출 일련(`c<n>`), 코드 명령 실행의 `cmd<n>`이다. 이미 있으면 다시 쓰지 않고 거부한다(`Exists`의 뜻). 그 절대 경로가 그 호출의 `artifact_dir`이다.
- 시뮬레이터에 가는 호출에는 자리를 만들지 않는다(쌍둥이는 아티팩트를 만들지 않는다). 시뮬레이션 실행의 코드 명령에는 만든다.
- 자리를 만들지 못하면 그 호출을 보내지 않는다: 그 줄은 결과 `not_sent`이고 원인이 그 경로와 시스템의 글이다. 자리 없이 보내 아티팩트가 아무 데나 쓰이게 하지 않는다.

### 잼 (호스트가 스스로)

호출이 끝나면(답, 오류 답, 기한, 연결 상실 어느 것이든) 호스트는 그 호출의 선언한 아티팩트마다 선언 차례로 잰다. 보고(`artifacts`)를 믿지 않는다. 이 차례로 보고 처음 맞는 것이 결과다.

| 차례 | 조건 | 결과 | 줄에 남는 것 |
|---|---|---|---|
| 1 | 그 이름에 실행 폴더 안의 보통 파일이 없다: 없음, 폴더·링크·재분석 지점·장치 이름(`detail` `not_a_file`), 또는 실행 폴더 아래 경로의 마디(`artifacts`, 호출 폴더, 그 파일) 가운데 링크나 재분석 지점이 있음(`detail` `outside_run_folder`) | 보고가 있으면 `missing`, 없으면 `not_produced` | 보고와 위의 `detail` |
| 2 | 크기가 선언의 `max_bytes`보다 크다 | `too_large` | 크기, 보고. `detail` `max_bytes`. 더 읽지 않는다 |
| 3 | 크기가 실행에 남은 양(`MAX_RUN_ARTIFACT_BYTES` − 이 실행이 저장한 합)보다 크다 | `too_large` | 크기, 보고. `detail` `run_total` |
| 4 | 끝까지 읽지 못했다(읽기 실패, 읽는 동안 크기가 바뀜) | `incomplete` | 크기, 보고. `detail` `read_failed`와 시스템의 글 |
| 5 | 알아들은 답의 보고에 그 이름이 없다(답이 없었거나 알아듣지 못한 경우 포함) | `incomplete` | 크기, 다이제스트. `detail` `not_reported` |
| 6 | 잰 크기나 다이제스트가 보고와 다르다 | `mismatch` | 크기, 다이제스트, 보고 |
| 7 | 그 밖 | `saved` | 크기, 다이제스트 |

- **읽는 것.** 호스트는 그 자리 안의 선언한 이름만 연다(`<dir>\<name>` 하나, 하위 폴더나 `..`가 없다: 이름은 `Name`이다). 실행 폴더 아래의 마디마다(`artifacts`, 호출 폴더, 그 파일) 재분석 지점과 링크를 따라가지 않는다: 팩이 호출 폴더를 다른 곳을 가리키는 접합점으로 바꾸어도 실행 폴더 밖의 파일을 재지 않고 「저장됨」으로 적지 않는다(수정 회차 1, 판정 J206의 F6). 마디마다 연 핸들로 다음 마디를 열어, 확인과 열기 사이에 경로가 바뀌어도 밖으로 나가지 않는다(정리의 핸들 기반 확인과 같은 방식, 「5단계 · 기록 정리」). 장치 이름(`CON`, `NUL`, `COM1` 같은 것)을 열지 않는다. 읽는 양은 `max_bytes` + 1바이트까지다. 다이제스트는 SHA-256(`hbs_files::digest`와 같은 꼴)이다.
- **선언 밖의 파일.** 그 자리에 선언 밖의 파일이 있어도 호스트는 읽지도 적지도 않는다. 팩은 사용자 권한의 코드라 다른 곳에도 쓸 수 있다: 호스트는 그것을 막지 못하고 화면은 막는다고 말하지 않는다(ADR 0061 결정 9).
- **실행의 합(수정 회차 1, 결정 13).** `MAX_RUN_ARTIFACT_BYTES`는 그 실행이 잰 모든 아티팩트 파일의 크기의 합을 묶는다: 결과와 상관없다(`too_large`, `incomplete`, `mismatch`의 파일도 남으므로 센다). 호스트는 선언 `max_bytes`의 합이 남은 양을 넘는 호출을 보내지 않고(`hbs_cli.md`의 「P3-C2」), 남은 양을 넘는 파일은 `too_large`(`run_total`)다. `too_large`의 파일은 지우지 않고 그 자리에 남는다(기록 정리가 지운다). 팩이 선언 밖의 이름이나 자리 밖에 쓰는 것은 호스트가 재지도 묶지도 못한다.
- **여유.** 호스트는 아티팩트를 선언한 호출마다 드라이브의 여유가 그 선언 합 + `ARTIFACT_DISK_RESERVE_BYTES`(기록과 첨부의 몫) 이상일 때만 보낸다(`hbs_cli.md`의 「P3-C2」). 실행 전의 사전 점검(`artifact-space`)은 `hbs_plan`의 몫이다. 쓰는 중 디스크가 차면 어댑터의 일이고 호스트는 그 결과를 위 표로 잰다(대개 4나 5).
- **세션.** 세션의 아티팩트는 시작의 자리에 있고 정지(엔진의 해제 포함)의 답 뒤에 잰다. 정지의 답이 없으면(안전 순서, 연결 상실) 실행의 끝 안전화 뒤에 잰다(그때 보고는 없다).

### 정리와 크기

- `owned_bytes`와 `delete_selected`(「5단계 · 기록 정리」)는 `artifacts\`와 그 아래 모든 것을 그 실행의 것으로 센다: 호출 폴더 아래의 파일과 폴더는 알 수 없는 항목(`UnexpectedEntry`)이 아니다. 재분석 지점은 지금처럼 거부한다. 꾸러미 P3-N3R이 바꾸었다.
- 결과 화면과 「기록 정리」가 아티팩트 크기를 함께 보이는 것은 P3-G2다.

### 손 기준과 시험

| 파일 | 판 | 무엇 |
|---|---|---|
| `fixtures/s15/artifacts/outcomes.cases` | `hbs-artifact-outcomes 1` | 위 표의 사례 열하나: 저장됨, 없음(선언만), 파일 없음 셋(파일 없음, 폴더, 실행 폴더 밖, 수정 회차 1), 해시 불일치, 한도 초과 셋(선언, 실행의 합, 보고 없이 넘음), 미완 둘(보고 없음, 읽기 실패) |
| `fixtures/s15/artifacts/trace.csv`, `dump.txt` | 없음(바이트) | 손 아티팩트의 내용. 다이제스트는 `fixtures/s15/record7/files.txt`이고 손 대화록과 판 7 손 기록이 그 값을 쓴다 |

- 이 꾸러미(P3-C2)의 시험(`tests/artifacts`): `the_place_and_the_bound_are_the_contracts_and_the_calls_are_skeletons`, `the_hand_digests_are_the_files`(`files.txt`가 그 파일의 `hbs_files::digest`), `the_hand_cases_keep_the_rule`(사례가 위 표의 차례대로이고 결과 여섯에 사례가 있다), `the_digest_sample_is_its_text_and_the_record_cites_it`(수정 회차 1, 판정 J206의 F9: `digests.txt`의 견본이 그 해시한 글의 SHA-256이고 줄이 `test`, `dut`, `table`, `registry`이며 판 7 손 기록의 머리 둘이 그 값을 쓴다).
- P3-N4의 시험: 스크래치 폴더(TS-12)에 사례마다 파일을 두고 `measure_artifact`가 사례의 결과·크기·다이제스트·까닭을 냄, 자리의 배타적 만들기, 재분석 지점과 장치 이름을 열지 않음. P3-N3R의 시험(`tests/cleanup`): `a_run_s_artifacts_are_counted_and_removed_with_it`(`artifacts\`가 있는 실행의 정리와 크기).
