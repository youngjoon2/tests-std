# 접점 19 (저장 부분): 실행 폴더와 기록 파일 (`hbs_run_store`), 계약 29c의 저장 부분이 넓힘

계약 19의 설명 문서 가운데 저장 부분이다. 2단계의 계약 29c의 저장 부분(꾸러미 S2-C2 행 e2)이 기록의 단위 표와 첨부 파일로 넓혔다(14절). 기록 줄의 모델, fold, 종료 코드는 순수 부분인 [`hbs_record.md`](hbs_record.md)에, 줄을 바이트로 쓰고 읽는 코덱은 [`hbs_wire.md`](hbs_wire.md) 8절에 있다. 코드는 `crates/hbs_run_store/`에 있다.

- 크레이트: `hbs_run_store`. IO 계층이다. `hbs_schema`, `hbs_record`, `hbs_wire`, `hbs_files`에 의존한다. 외부 크레이트가 없다. 시험에서만 `hbs_record`의 fixture와 `hbs_testkit`을 쓴다.
- 하는 일: `--out` 아래에 실행 폴더를 배타적으로 만들고, 실행의 입력 파일을 내용 주소로 한 번만 저장하고, 기록 줄을 덧붙이고, 기록을 다시 읽는다. 기록은 그 기록 자기 머리로 지은 단위 표로 쓰고 읽는다(14절). 잡기의 첨부 파일을 쓰고 읽는다(14절, 이 단계의 골격).
- 하지 않는 일: 줄의 뜻을 보지 않는다. 줄 종류의 순서, 테스트의 판정, 종료 코드는 `hbs_record::fold`와 `exit_code`의 일이다. 줄의 바이트를 스스로 짓지 않는다(`hbs_wire::record`). 실행 폴더나 입력을 지우거나 고치지 않는다. 실행 id와 시각을 고르지 않는다(호출자, 계약 21).
- 상태: 1단계의 표면은 구현되었다(구현 꾸러미 S1-13, ACC-1.6의 저장 부분). 2절의 `// 29c` 표시 가운데 첨부 파일의 두 함수는 이 단계의 골격(`StoreError::NotInThisStage`)이고 구현 꾸러미 S2-N13이 채운다. 기록의 단위 표는 진짜다(14절).

## 1. 근거

| 이 문서의 내용 | 온 곳 |
|---|---|
| 기록은 `<…>\runs\<utc>-<id>\`에 쓴다. `run.jsonl`은 덧붙이기만 한다. `inputs\`는 정확한 바이트를 내용 주소로 저장해 실행 사이에 겹치는 것은 한 번만 둔다. `attachments\`가 있다. 기록은 자동으로 지우지 않는다 | 설계 7장 "기록" |
| 결과는 기록의 투영이다. 다시 읽으면 같은 판정이 나온다. 꼬리가 없으면 미완이다 | 설계 7장. `quality-rules.md` EXE-3 |
| 기록을 쓸 수 없으면 벤치 실행은 멈추고 안전 순서 | 설계 7장의 고장 표 |
| 실행 폴더를 다시 쓰거나 지우지 않는다 | `quality-rules.md` AR-7 |
| 시뮬레이션 실행의 모든 줄은 그렇다고 말한다 | `quality-rules.md` I13 |
| 한글과 공백이 든 경로가 동작한다 | `quality-rules.md` WU-4 |
| 다이제스트는 `hbs_files`만 계산한다 | `quality-rules.md` RS-8 |
| 표면(`StoreError`, `RunStore`, `create_run`, `store_input`, `append`, `RunRecord`, `read_run`), 폴더의 모양 | 꾸러미 S1-C 계획 계약 19 |
| `--out`은 부모 폴더다, `<utc>-<8 hex>`, 공유 `inputs\`, 호출자가 id를 고르고 겹치면 다음 것을 고른다(OD-11). 저장 실패는 종료 코드 4(계약 21) | 꾸러미 S1-C의 결정 |
| 계약 29c의 저장 부분: 기록은 그 머리로 지은 단위 표로 읽는다, `read_run`과 `read_attachment`는 표를 받지 않고 스스로 짓는다, 첨부 파일 `attachments\<handle>.jsonl`의 꼴과 수명 | 꾸러미 S2-C 계획 4절 계약 29("The unit table of a record"), 2절의 18. 부록 C(`part-proto.md`) 3.3.5절, 3.3.6절. 결정 OD-9, OD-P-8. [ADR 0028](../adr/0028-stage-2-contract-decisions.md) E |

계획과 설계의 글자가 정하지 않아 이 문서가 정한 것은 13절에 모았다. 주도 세션이 확인했다(꾸러미 S1-C 결정 9절 53, 15절). 계약 29c의 저장 부분(행 e2)이 정한 것은 13절의 13부터다.

## 2. 공개 표면

파생 trait은 따로 적지 않으면 `Clone, Debug, PartialEq, Eq`다. `Digest`, `Source`, `Name`은 `hbs_schema`의 것, `Event`, `EventBody`는 `hbs_record`의 것, `WireError`는 `hbs_wire`의 것이다. `// 29c` 표시는 계약 29c의 저장 부분이 더한 것이고, `S`는 이 단계의 골격이다.

```rust
pub enum StoreError { Create { path: PathBuf, detail: String }, Exists { path: PathBuf },
    Write { path: PathBuf, detail: String }, Read { path: PathBuf, detail: String },
    Line { number: u64, error: WireError }, UnknownFields { number: u64, fields: Vec<String> },
    SourceMismatch, InvalidName { name: String }, DigestMismatch { expected: Digest, actual: Digest },
    NotInThisStage }                                                     // 29c: NotInThisStage
pub struct RunStore { /* 비공개 */ }                                    // Debug만. Clone이 없다
pub fn create_run(out: &Path, started_utc: &str, run: &str, source: Source) -> Result<RunStore, StoreError>;
impl RunStore {
    pub fn folder(&self) -> &Path;
    pub fn run(&self) -> &str;
    pub fn store_input(&mut self, bytes: &[u8], digest: &Digest) -> Result<PathBuf, StoreError>;
    pub fn append(&mut self, body: &EventBody) -> Result<u64, StoreError>;
    pub fn append_attachment(&mut self, handle: &Name, body: &EventBody) -> Result<u64, StoreError>;   // 29c. S
}
pub struct RunRecord { pub events: Vec<Event>, pub trailing: Option<Vec<u8>> }
pub fn read_run(folder: &Path) -> Result<RunRecord, StoreError>;
pub fn read_attachment(folder: &Path, handle: &Name) -> Result<Vec<EventBody>, StoreError>;          // 29c. S
```

계획의 `StoreError`에 갈래 셋(`UnknownFields`, `InvalidName`, `DigestMismatch`)을 더했다(13절 1~3).

- 오류 열거에는 `Display`가 없다. 사용자가 보는 글은 계약 21의 `hbs_cli.md`가 가진다.

## 3. 폴더 (OD-11)

```
<out>\
  inputs\<64 hex>                      입력 파일 하나. 이름은 그 다이제스트의 16진 부분. 실행 사이에 같이 쓴다
  <started_utc>-<run>\run.jsonl        실행 하나의 기록
  <started_utc>-<run>\attachments\<handle>.jsonl   잡기 하나의 첨부(계약 29c, 14절. 이 단계에 만들지 않는다)
```

- `out`은 `--out`이 준 부모 폴더다. 없으면 만든다(없는 부모 폴더도). 한글과 공백이 든 경로가 동작한다(WU-4).
- `started_utc`는 `YYYYMMDDThhmmssZ`의 16글자다: ASCII 숫자 여덟, `T`, 숫자 여섯, `Z`. `run`은 소문자 16진 숫자 여덟이다. 둘 다 호출자가 고른다. 저장소는 꼴만 보고(달력의 값은 보지 않는다) 꼴이 아니면 아무것도 만들지 않고 `InvalidName { name: "<started_utc>-<run>" }`이다. 그래서 폴더 이름이 `out` 밖을 가리킬 수 없다.
- 실행 폴더는 배타적으로 만든다. 이미 있으면 `Exists { path }`이고 그 폴더를 열지도 쓰지도 않는다. 호출자가 다음 id를 고른다. 아무것도 다시 쓰거나 덮지 않는다.
- `run.jsonl`은 빈 파일로 배타적으로 만든다. `inputs\`는 없으면 만들고 있으면 그대로 쓴다.
- `attachments\`는 이 단계에서 만들지 않는다. 첨부를 처음 덧붙일 때 만드는 것은 S2-N13이다(14절).
- 차례: 이름의 꼴, `out`(없는 부모 폴더도), `inputs\`, 실행 폴더, `run.jsonl`.
- 이 폴더들과 `run.jsonl`을 만들지 못하면 `Create { path, detail }`이고 `path`는 만들지 못한 것이다. `detail`은 시스템의 글이고 아무도 그 뜻을 읽지 않는다. 입력 파일을 만들지 못한 것은 `Create`가 아니라 `Write`다(4절).
- 실행 폴더를 만든 뒤 `run.jsonl`을 만들지 못하면 빈 실행 폴더가 남는다. 저장소는 지우지 않는다(AR-7, 8절 2). 오류는 `Create { path: <실행 폴더>\run.jsonl }`이고 그 경로를 보인다. 그 폴더는 그 뒤 같은 이름의 `create_run`에 `Exists`다.

## 4. 입력 저장 (`store_input`)

1. `hbs_files::digest(bytes)`가 `digest`가 아니면 아무것도 쓰지 않고 `DigestMismatch { expected: digest, actual }`이다. 내용 주소가 틀린 파일은 만들지 않는다.
2. 경로는 `<out>\inputs\<digest의 16진 64자>`다. 다이제스트의 글은 경로에 들어가기 전에 `hbs_schema::Digest`가 꼴을 보증한다.
3. 그 파일이 이미 있으면 읽어 바이트를 견준다. 같으면 아무것도 쓰지 않고 그 경로를 돌려준다. 다르면 `Exists { path }`이고 덮지 않는다. 읽지 못하면 `Read { path, detail }`이다.
4. 없으면 배타적으로 만들어 바이트를 다 쓰고 디스크에 내린 뒤(`sync_data`) 경로를 돌려준다. 만들기, 쓰기, 내리기 가운데 무엇이 실패해도 `Write { path, detail }`이다(만들지 못한 것도 `Create`가 아니다). 쓰다 만 파일이 남으면 다음 저장은 그것을 다른 내용으로 보고 `Exists`다. 저장소는 그것을 고치거나 지우지 않는다: 경로가 오류에 보인다.
5. 돌려준 경로는 그 실행의 입력을 읽는 다른 프로세스(시뮬레이터 호스트, 결정 OD-6)에 넘길 수 있다.

## 5. 줄 덧붙이기 (`append`)

1. 앞의 `append`가 `Write`로 실패했으면 아무것도 쓰지 않고 다시 `Write { path, detail }`이다. 찢긴 줄 뒤에 줄을 잇지 않는다.
2. `body`가 머리이고 그 `target`이 저장소를 만든 `source`가 아니면 아무것도 쓰지 않고 `SourceMismatch`다.
3. `Event { n, source, body }`를 짓는다. `n`은 이 저장소가 쓴 줄의 수(0부터)이고 `source`는 `create_run`의 `source`다. 호출자는 `n`과 원천을 고르지 않는다(I13).
4. `hbs_wire::record::encode_line`으로 줄을 쓴다. 단위 표는 이 저장소가 처음 쓴 머리의 표(`hbs_wire::record::unit_table`, `hbs_wire.md` 8.1절)이고, 그 머리 줄과 그 앞의 줄은 제품 표다(14절). 코덱이 거절하면 아무것도 쓰지 않고 `Line { number: n + 1, error }`이다. 이때 `n`은 쓰이지 않고 저장소는 그대로다(거절된 머리는 표를 정하지 않는다).
5. 줄과 그 LF를 한 번의 쓰기로 쓰고 디스크에 내린다(`sync_data`). 그 뒤에 `n`을 돌려준다. 그래서 `append`가 돌아온 줄은 디스크에서 온전하다. 실패하면 `Write { path, detail }`이고 그 뒤의 `append`는 1번이다.
6. 줄 종류의 순서(머리가 첫 줄인지, 꼬리 뒤에 줄이 있는지)는 보지 않는다. 그것은 fold가 본다(`hbs_record.md` 6.1절).

## 6. 기록 읽기 (`read_run`)

1. `<folder>\run.jsonl`을 다 읽는다. 읽지 못하면 `Read { path, detail }`이다.
2. LF로 끝나는 줄마다 하나의 사건이다. 줄 번호는 1부터다. 줄은 LF로만 나눈다: LF 앞의 CR은 줄의 일부이고 그대로 코덱에 간다. 그런 줄을 받는지는 코덱이 정한다(`hbs_wire.md` 5절). 저장소가 쓰는 줄에는 CR이 없다. UTF-8이 아닌 줄은 `Line { number, error: WireError::NotObject }`, 코덱이 거절한 줄은 `Line { number, error }`, 모르는 멤버가 든 줄은 `UnknownFields { number, fields }`다. 첫 문제에서 멈춘다. 받은 것을 버리거나 건너뛰지 않는다(FB-2).
3. 마지막 LF 뒤의 바이트는 `trailing`에 그대로 둔다(읽거나 고치지 않는다). 파일이 LF로 끝나거나 비어 있으면 `None`이다. 비어 있지 않은 `trailing`은 쓰다 찢긴 줄이고, 그런 기록은 꼬리가 없으므로 미완이다.
4. 순서, `n`, 원천은 보지 않는다. `fold`가 본다(`OutOfOrder`, `MixedSource`, `NoHeader`).
5. 줄은 그 기록 자기 단위 표로 읽는다: 처음 읽은 머리 줄과 그 앞의 줄은 제품 표, 그 뒤의 줄은 그 머리로 지은 표다(`hbs_wire::record::unit_table`, 14절). 호출자는 표를 주지 않는다. 살아 있는 레지스트리로 읽지 않으므로 팩이 바뀌거나 떠난 뒤에도 기록이 읽힌다.

## 7. 오류

| 오류 | 언제 |
|---|---|
| `Create { path, detail }` | `out`, `inputs\`, 실행 폴더, `run.jsonl`을 만들지 못했다(3절) |
| `Exists { path }` | 실행 폴더가 이미 있다. 같은 이름의 입력 파일이 다른 바이트를 가진다 |
| `Write { path, detail }` | 입력 파일을 만들거나 쓰거나 디스크에 내리지 못했다(4절). 기록 줄의 쓰기나 디스크 내리기가 실패했다. 또는 앞의 것이 실패해 기록이 더 받지 않는다 |
| `Read { path, detail }` | 기록이나 저장된 입력을 읽지 못했다 |
| `Line { number, error }` | 그 줄이 기록 줄이 아니다(읽기), 또는 그 줄을 쓸 수 없다(쓰기) |
| `UnknownFields { number, fields }` | 그 줄에 이 판이 모르는 멤버가 있다(읽기) |
| `SourceMismatch` | 머리의 `target`이 저장소의 원천이 아니다 |
| `InvalidName { name }` | `started_utc`나 `run`이 폴더 이름의 꼴이 아니다 |
| `DigestMismatch { expected, actual }` | 저장할 바이트가 함께 준 다이제스트를 갖지 않는다 |
| `NotInThisStage` | 계약 29c: 첨부 파일의 두 함수의 골격(14절). 아무것도 만들거나 쓰거나 읽지 않았다 |

실행 폴더가 생긴 뒤의 저장 오류는 호스트가 종료 코드 4로 돌려준다(계약 21).

## 8. 보장

1. 기록은 덧붙이기만 한다. `append`가 돌아온 줄은 디스크에서 온전하다.
2. 저장소는 실행 폴더를 다시 쓰거나 지우지 않고, 있는 폴더를 쓰지 않는다(AR-7). 입력 파일을 덮지 않는다.
3. 같은 내용의 `store_input`은 아무것도 쓰지 않는다. 같은 이름에 다른 내용은 오류다. 이름은 언제나 그 바이트의 다이제스트다.
4. 모든 줄에 저장소를 만든 원천이 찍힌다. `target`이 다른 머리는 `SourceMismatch`다.
5. `append`로 쓴 사건들을 `read_run`으로 읽으면 같은 사건들이다. 그래서 `fold(read_run(f).events)`는 엔진이 낸 사건의 fold와 같다(EXE-3).
6. 꼬리가 없거나 끝에 찢긴 바이트가 있는 기록은 `complete: false`로 접히고 `exit_code`가 무엇보다 먼저 4를 준다(`hbs_record.md` 7절).
7. 시뮬레이션 실행의 모든 줄이 그렇다고 말한다(I13).
8. 계약 29c: 기록은 그 머리로 지은 단위 표로 쓰고 읽는다. 그래서 5의 "같은 사건들"은 팩 단위의 양에도 선다(그 양을 쓰는 본문은 S2-N12). 첨부 함수의 골격은 실행 폴더와 기록을 바꾸지 않고 줄 번호를 쓰지 않는다.

## 9. 호출자가 가정하면 안 되는 것

- 사용법 오류나 적재 오류 뒤에 실행 폴더가 있다. 폴더는 `create_run`을 부른 뒤에만 생긴다.
- 실패한 `create_run` 뒤에 실행 폴더가 없다. `run.jsonl`을 만들지 못한 실패에는 빈 실행 폴더가 남는다(3절).
- 머리의 가릴 필드가 실행마다 같다.
- 저장소가 줄의 순서나 판정을 본다. 보지 않는다.
- 저장소가 다음 id를 골라 준다. `Exists`를 받은 호출자가 고른다.
- 같은 `out`을 두 실행이 동시에 쓸 때 입력 저장이 서로를 기다린다. 이 단계에서 보장하지 않는다: 한쪽이 쓰는 중인 입력을 다른 쪽이 다른 내용(`Exists`)으로 볼 수 있다.
- 디스크에 내린 줄이 전원이 꺼진 저장 장치에서도 남는다. 저장소는 운영체제에 내리기를 요청할 뿐이다.
- 찢긴 마지막 줄을 저장소가 고친다. 그대로 둔다.
- 기록을 읽을 때 오늘의 레지스트리가 쓰인다. 기록 자기 머리의 단위 선언이 쓰인다(14절).
- 이 단계에 첨부 파일이 있다. 두 함수는 `NotInThisStage`다.

## 10. 구현 꾸러미가 닫은 것

구현 꾸러미 S1-13이 계약 19의 저장 시험을 닫았다(ACC-1.6의 저장 부분). 시험은 통합 시험 대상 하나(`tests/hbs_run_store.rs`)의 모듈이고, 모두 `hbs_testkit::scratch_dir`의 폴더 안에만 쓴다(TS-12).

- 모든 시나리오에서 `events_<id>()`를 `append`하고 `read_run`하면 같은 사건이고, 파일 바이트가 기준 기록과 같고, 그 fold와 종료 코드가 `result_<id>()`, `exit_<id>()`다(`references::every_reference_record_written_and_read_back_is_its_events_and_its_bytes`).
- 실행의 값을 머리의 가릴 자리에 넣고 쓴 파일을 줄마다 견주면, 1줄은 `hbs_wire::record::mask_header` 뒤에, 나머지 줄은 그대로, 기준 기록(`fixtures/s1/runs/<id>.run.jsonl`)과 바이트로 같다. 줄 수가 같다(`references::a_record_with_the_values_of_a_run_is_the_reference_after_the_header_mask`).
- 줄 중간에서 끊긴 파일을 읽으면 그 바이트가 `trailing`에 그대로 있다: 찢긴 조각 여섯(`read::a_torn_last_line_is_kept_byte_for_byte`)과 기준 기록 아홉의 모든 줄을 네 자리에서 자른 것(`references::a_reference_record_cut_anywhere_reads_its_whole_lines_and_keeps_the_rest`).
- `--out`에 한글과 공백이 든 경로: 모든 시험의 `out`이 그런 경로이고 처음에는 부모 폴더가 없다.
- 있는 실행 폴더는 `Exists`이고 손대지 않는다. 같은 입력을 두 번 저장하면 두 번째는 쓰지 않는다. 다른 내용은 `Exists`, 틀린 다이제스트는 `DigestMismatch`다. 머리의 원천이 다르면 `SourceMismatch`다. 7절의 오류마다 사례 하나 이상이다(`tests/folder/`, `tests/inputs/`, `tests/append/`, `tests/read/`).
- 13절의 읽기마다 시험이 있다. 6번(`sync_data`)은 디스크 내림 자체를 시험으로 볼 수 없어, 돌아온 줄이 다른 핸들에서 온전하다는 것까지 본다(`append::a_line_is_whole_in_the_file_when_append_returns`).
- 시험으로 일으키지 않은 것: `run.jsonl`을 만들지 못해 빈 실행 폴더가 남는 경우(3절)와 LF 앞의 CR(6절)은 코드로만 확인했다. 이 크레이트에는 `proptest` dev 의존이 없어 속성 시험이 없다. 무손실 왕복은 기준 기록 아홉 모두로, 찢긴 줄의 성질은 모든 줄을 자른 768개로 본다.
- 계약 때의 `tests/skeleton/`은 동작 시험으로 바뀌었고, 시그니처 고정은 `tests/surface/`로 옮겨졌다. `fixtures/`와 이 문서는 계약의 것이다. 틀려 보이는 기준은 고치지 않고 보고한다.

## 11. 이 단계에 없는 것

| 없는 것 | 어디서 오나 |
|---|---|
| `attachments\`와 그 파일(`append_attachment`, `read_attachment`의 본문) | 표면과 꼴은 계약 29c(14절). 본문은 S2-N13 |
| 프로젝트 안의 `.hbstudio\runs\`(설계 7장), 그것을 git에서 빼는 줄 | 정해지지 않았다(주도 세션). 1단계는 `--out`을 쓴다 |
| "기록 정리"(크기를 보이고 사람이 고른다) | 5단계 |
| 같은 `out`을 쓰는 여러 실행의 입력 저장 조정 | 정해지지 않았다(주도 세션) |

## 12. 만든 방법

- 표면은 계획 계약 19의 것이다. 폴더의 모양과 쓰기 규칙은 설계 7장의 "기록"과 계획 OD-11에서 옮겼다.
- 계약 때의 시험은 시그니처를 함수 포인터에 묶어 고정했다. 그 고정은 S1-13 뒤에 `tests/surface/`에 있다.

## 13. 계획의 글자보다 더 정한 것

S1-13과 계약 21이 이 문서만 읽고 구현하므로 계약 단위가 1~9를 정했다(주도 세션이 확인했다, 꾸러미 S1-C 결정 9절 53). 10부터는 S1-13이 구현하며 고른 읽기이고 주도 세션이 받아들였다(결정 15절).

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
| 14 | 표를 지을 때 `with_units`가 준 문제는 저장소가 따로 알리지 않는다: 문제가 된 선언의 기호는 표에 없어 그 기호를 쓰는 줄에서 드러난다(`hbs_wire.md` 8.1절) | 계획은 그 문제의 자리를 말하지 않았다. `RunRecord`에 자리를 더하면 1단계 표면의 모양 바뀜이다 |
| 15 | `read_attachment`는 단위 표를 받지 않고(계획), 부록의 반환 `Vec<EventBody>` 그대로다 | 부록 C 3.3.5절은 `units: &UnitTable`을 받았다. 계획 계약 29가 "take no table"로 바꿨다 |
| 16 | `StoreError::NotInThisStage`를 더했다 | 계획 C-1: 골격은 그 크레이트의 오류 열거의 `NotInThisStage`다. `StoreError`는 `#[non_exhaustive]`가 아니어서 `hbs_cli`의 메시지 표에 갈래를 더했다(`hbs_wire.md` 17.7절) |

## 14. 계약 29c의 저장 부분 (S2-C2 행 e2)

### 14.1 기록의 단위 표

- 기록 줄의 양은 그 기록의 단위 표로 읽는다: 제품 단위 표에 머리의 `units`(실행의 레지스트리가 가진 제품 밖의 단위 선언, `hbs_record.md` 4.2절)를 더한 것이다. 짓는 것은 `hbs_wire::record::unit_table` 하나다(`hbs_wire.md` 8.1절). 살아 있는 레지스트리로 읽지 않는다(계획 2절의 18, 설계 7장: 결과는 기록의 투영이다).
- `RunStore::append`와 `read_run`이 그 표를 스스로 짓고 쓴다(5절의 4, 6절의 5). 호출자(`hbs_cli`)는 표를 주지 않는다. 1단계의 기록에는 `units`가 없으므로 표는 제품 표이고, 쓰고 읽는 바이트와 답은 넓힘 전과 같다(W-1).
- 이 판(S2-N12부터)에서 `units`가 있는 머리는 쓰이고 읽힌다. 그래서 저장소가 쓴 기록의 표는 처음 쓴 머리의 표이고, 머리가 선언한 팩 단위의 양은 그 표로 쓰이고 오늘의 레지스트리 없이 다시 읽힌다(13절의 13, `hbs_wire.md` 8.1절). 머리가 선언하지 않은 기호의 값은 줄 오류가 아니라 쓴 그대로 지닌 값이다: 양은 `UnknownUnit`, 단위 값은 `UnknownUnitValue`이고, 그 줄은 같은 바이트로 쓰이고 같은 값으로 읽힌다(`hbs_wire.md` 8.1절의 "표에 없는 기호", `hbs_record.md` 4.5절). 다시 읽어 같은 값이 되지 않는 것(빈 기호, 쓰는 표가 가진 기호)은 쓰기의 `Line` 오류다(`WireError::Unencodable`). S2-N12 전에는 `units`가 있는 머리가 쓰이지 않아(`hbs_wire`가 `Unencodable`로 거절했다) 저장소가 쓴 기록의 표는 언제나 제품 표였고, 머리가 선언하지 않은 기호의 값은 그 줄의 `Line` 오류였다.

### 14.2 첨부 파일 (부록 C 3.3.5절, OD-P-8 (a))

- `<run folder>\attachments\<handle>.jsonl`. 잡기(`start … as h`) 하나의 항목을 잡는 동안 기록의 줄 꼴로 적는다: 줄마다 같은 코덱, 같은 `source`의 온전한 기록 줄이고 `n`은 그 파일 안에서 0부터 센다. 저장소는 그 파일을 지우지 않는다. 한 실행의 두 잡기는 이름을 나누지 않는다(계획이 살아 있는 이름의 둘째 `start … as`를 거절한다). `stop` 뒤에 다시 쓴 이름은 같은 파일에 번호를 이어 덧붙인다.
- `append_attachment(handle, body)`: 첫 호출에 파일을 만들고, 기록 줄 하나를 덧붙이고 디스크에 내린 뒤 그 `n`을 돌려준다. 기록의 `append`와 같은 규칙(5절)이다: 원천은 저장소의 것, 코덱은 기록의 단위 표.
- `read_attachment(folder, handle)`: 그 파일의 줄을 파일 차례의 본문으로 읽는다. 단위 표는 그 실행 폴더의 기록 자기 머리의 것이고(`read_run`처럼) 호출자가 주지 않는다.
- 둘 다 이 단계의 골격이다: `StoreError::NotInThisStage`이고 `attachments\`도 파일도 만들지 않으며 기록의 줄 번호를 쓰지 않는다. 시험: `tests/attachments/`(시그니처, 골격이 아무것도 바꾸지 않음).
- `attach h`의 `resource` 줄이 그 파일을 결과에 넣는다(`hbs_record.md` 4.2절의 `path`). 잡았으나 붙이지 않은 파일도 남고, 그 `stop`(또는 엔진의 해제)의 `resource` 줄이 그것을 부른다. 숨지 않는다.

### 14.3 S2-N13이 닫는 것

부록 C 3.3.6절의 저장 부분: 첨부의 덧붙이기와 다시 읽기, 첨부가 있는 실행 폴더가 `mask_header` 뒤에 기준과 같다는 것, 1단계 저장 시험이 그대로라는 것. 머리가 선언한 단위로 쓴 기록이 오늘의 레지스트리 없이 다시 읽힌다는 것은 S2-N12(`hbs_wire`)의 본문과 `hbs_schema`의 `with_units` 본문 위에서 선다. 이 크레이트의 `NotInThisStage`가 없어진다.
