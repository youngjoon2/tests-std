# S1-C 보고
- rev: 14 | package: S1-C | status: done
- branch: pkg/S1-C | commit: 4442869de85c1d6e0cf6f41a234282fd22f69a01 | gate: PASS

## 변경 요약

### 뼈대

- 커밋: `31247e96edc27776f24b92f84b77793ce6003c55` (base `93adee5b03bc4b2daf8a8d2a5d3e7d6b7b0df4bc`, 경로 56개). 작업 트리는 깨끗하다.
- 핵심 gate는 PASS다. 행은 OD-39 때문에 막혔다: `toml_edit`의 판을 정하지 않았다("리드에게 요청" 1).
- 한 일 (계획 7.1절 Step 1과 6장. 순서는 `tools\README.md`의 "Adding a crate"):
  - **`tools/policy/layers.json`**: 6장 표 그대로다.
    - `hbs_catalog.extraDeps = ["hbs_script"]`, `hbs_bench.extraDeps = ["hbs_script"]`, `hbs_engine.extraDeps = ["hbs_record", "hbs_sim"]`
    - `testBins.map = { "hbs_cli": ["hbs_simhost", "hbs_testkit"] }`
    - `knowledge` 규칙의 `paths`에 `hbs_rpc::connect_device`를 더했다.
    - 나머지(`sets`, `pureOrder`, `reach`, `integrationTests`, 다른 `api` 규칙, `devOnly`)는 그대로다.
  - **뿌리 `Cargo.toml`**: 구성원 15개를 더해 18개가 됐다. `[workspace.dependencies]`에는 다음을 넣었다.
    - 새 크레이트 15개의 경로 항목
    - `serde = "=1.0.229"`
    - `serde_json` (`=1.0.154`, `preserve_order`, `raw_value`)
    - `futures` (`=0.3.34`, 기본 기능 없이 `std`, `async-await`)
    - `proptest` (`=1.12.0`, 기본 기능 없이 `std`)
    - `sha2 = "=0.10.9"`
    - `toml_edit`은 없다(막힘).
  - **`Cargo.lock`**: `.\tools\cargo.ps1 metadata --offline --format-version 1`(`--locked` 없이)로 고쳤다. 이미 잠긴 판을 바꾸지 않는 해석이다.
    - 바뀐 것은 새 작업공간 패키지 15개의 항목과, `hbs_rpc`의 의존 목록에 든 `hbs_testkit` 한 줄뿐이다.
    - 173줄 추가, 0줄 삭제. 외부 패키지 항목은 바뀌지 않았다.
    - `cargo update`와 `generate-lockfile`은 쓰지 않았다.
  - **크레이트 15개의 매니페스트**: 6장 표의 일반 의존, dev 의존, `fixtures` 기능과 그 전달, 대상을 그대로 넣었다.
    - 모두 `[lints] workspace = true`다.
    - fixture가 있는 `hbs_` 크레이트에 대한 dev 의존은 `features = ["fixtures"]`를 적었다.
    - `hbs_simhost`는 `futures`에 `executor`를 더했다.
    - 대상은 다음과 같다. 셋 다 `[[bin]] path = "src/main.rs"`다.
      - `hbs_simhost`: 실행 파일 `hbs-sim`만
      - `hbs_cli`: 라이브러리와 `hbs`
      - `hbs_testkit`: 라이브러리와 `hbs-peer`
    - `cargo metadata`로 본 대상과 기능은 표와 같다. 자동 대상이 따로 생기지 않았다.
  - **`crates/hbs_rpc/Cargo.toml`**: dev 의존 `hbs_testkit` 한 줄만 더했다.
  - **`clippy.toml`**:
    - 순수 크레이트 아홉(text, schema, script, catalog, bench, plan, record, sim, engine)에 `tools\policy\clippy-pure.toml`의 사본을 두었다.
    - `crates\hbs_testkit\`에는 뿌리 `clippy.toml`에서 spawn-ban 블록을 뺀 사본을 두었다. `crates\hbs_rpc\clippy.toml`과 바이트가 같다.
  - **`tools/policy/wire-fields.txt`**: 계획 3.9절의 이름 16개와 주석 세 줄을 더했다.
  - **소스**:
    - 라이브러리가 있는 14개 크레이트에 `src/lib.rs`(크레이트 문서 줄)를 두었다.
    - fixture가 있는 8개 크레이트(text, schema, script, catalog, bench, plan, record, engine)에는 `#[cfg(feature = "fixtures")] pub mod fixtures;`를 넣었다. `src/fixtures/mod.rs`에는 문서 줄만 있다.
    - 실행 파일 셋은 빈 `main`이 든 `src/main.rs`다.
    - `NotInThisStage`는 없다.
  - **`fixtures/README.md`**: 한국어로 적었다. 계획 5장의 표와 규칙 1~8, C-2의 Rust fixture 규칙(기능, 전달, 손으로 만든 값, `panic!` 규칙, `--all-features`)이 들어 있다.
- 계획과 달라진 곳과 이유:
  1. **`toml_edit`이 없다.** OD-39의 결정은 "0.22(TOML 1.0) 줄이 Windows 그래프에 있으면 그것, 없으면 고르기 전에 보고"다. 두 판 모두 Windows 그래프에 없어서 고르지 않았다. 그래서 `hbs_files`의 매니페스트에 이 줄이 빠져 있다.
  2. **`hbs_record`의 `fixtures` 기능에 `dep:hbs_script`, `dep:hbs_catalog`, `dep:hbs_bench`를 같이 적었다.** `"hbs_script/fixtures"`만 적으면 cargo가 선택 의존마다 공개 기능(`hbs_script`, `hbs_catalog`, `hbs_bench`)을 만든다(`cargo metadata`로 확인). 그러면 fixture 없이 그 의존만 켜는 기능이 생긴다. `dep:`를 적어 기능을 `fixtures` 하나로 두었다. 켜지는 것은 계획과 같다.
  3. **`layers.json`의 `knowledge` 규칙 설명(`about`)에 `connect_device`를 더했다.** 경로 목록과 맞춘 것뿐이고 정책을 풀지 않는다.
  4. **`[workspace.dependencies]`의 경로 항목은 1단계 크레이트에만 두었다**(새 15개와 원래 있던 `hbs_rpc`). `hbs_ui`, `hbs_shell`은 손대지 않았다. `hbs_rpc`의 외부 의존 선언도 표대로 그대로다.
- 계획이 "Not verified"로 적은 것:
  - **OD-39, `toml_edit`: 계획과 다르다. 두 판 모두 Windows 대상 그래프에 없다.**
    - 0.22.27은 `cbindgen`(빌드 의존) → `gpui_apple`(macOS·iOS 전용) 경로로만 lock에 있다.
    - 0.25.19는 `proc-macro-crate` → `zbus_macros`·`zvariant_derive` → `oo7` → `gpui_linux`(Linux 전용) 경로로만 있다.
    - `.\tools\cargo.ps1 tree --locked --offline --target x86_64-pc-windows-msvc -e all --all-features --workspace -i 'toml_edit@<판>'`는 두 판 모두 "nothing to print"를 냈다(`-e no-dev`로도 같다). `--target all`로 돌리면 위 경로가 나온다.
  - **dev 전용 `hbs_testkit`의 실행 파일 대상은 `layers`를 지난다.** `layers` 단계가 18개 크레이트를 위반 없이 통과했다.
  - **gate의 인자로 `fixtures` 기능과 전달이 빌드된다.**
    - clippy 두 번과 시험이 선택된 16개 크레이트에서 `--all-features --locked`로 통과했다.
    - 전달 항목의 이름이 틀리면 cargo의 해석이 실패하므로, 전달 이름은 맞는 것이 확인됐다.
    - fixture 모듈이 비어 있어서, 하류 fixture가 상류 fixture를 부르는 경우는 행 a~g에서 처음 돈다.
    - 기능을 끈 빌드도 성공했다: `.\tools\cargo.ps1 check --workspace --exclude hbs_ui --exclude hbs_shell --lib --bins --locked`.
  - **덧붙여 확인한 것: 실행 파일 `hbs-sim`의 크레이트 이름은 `hbs_sim`이라 라이브러리 `hbs_sim`과 같다.**
    - `use hbs_sim as _;`를 잠시 넣고 `.\tools\cargo.ps1 check -p hbs_simhost --bins --all-features --locked`가 성공하는 것을 본 뒤 되돌렸다. 커밋에는 없다.
    - 작업공간 전체의 `cargo doc`에서는 문서 폴더 이름이 겹친다는 경고가 날 수 있다. 돌려 보지는 않았다.
- gpui 크레이트를 빌드하는 명령과 전체 gate는 돌리지 않았다.

### 뼈대 보완

- 커밋: `389b78e446c48af9d2885b67e2985bbcd5783096` (부모 `31247e96edc27776f24b92f84b77793ce6003c55`, 경로 3개, 3줄 추가 0줄 삭제). 작업 트리는 깨끗하다. 핵심 gate는 PASS다(아래 "gate 출력").
- 머리의 status는 지금까지 닫은 행(뼈대와 뼈대 보완)의 상태다. OD-39의 막힘은 풀렸다. 꾸러미 전체로는 행 a~g가 남았다.
- 한 일 (decisions.md 5절 그대로):
  - **뿌리 `Cargo.toml`**: `[workspace.dependencies]`의 `sha2` 다음 줄에 `toml_edit = { version = "=0.22.27", default-features = false, features = ["parse"] }`.
  - **`crates/hbs_files/Cargo.toml`**: 일반 의존에 `toml_edit.workspace = true`. 계획 6장 표의 순서대로 `hbs_schema`와 `sha2` 사이에 두었다.
  - **`Cargo.lock`**: 뼈대 행과 같은 방법으로 고쳤다. `.\tools\cargo.ps1 metadata --offline --format-version 1`(`--locked` 없이)이고, 잠긴 판을 바꾸지 않는 해석이다.
    - 바뀐 것은 `hbs_files`의 의존 목록에 든 `"toml_edit 0.22.27"` 한 줄뿐이다(1줄 추가, 0줄 삭제).
    - `toml_edit` 0.22.27, `toml_datetime` 0.6.11, `winnow` 0.7.15의 항목은 이미 lock에 있었고 바뀌지 않았다.
    - `cargo update`와 `generate-lockfile`은 쓰지 않았다.
- 확인한 것:
  1. **`parse` 기능만으로 빌드된다.**
     - Windows 대상 그래프에서 `toml_edit` 0.22.27에 켜진 기능은 `parse` 하나다. `hbs_files`만 켠다.
     - 명령: `.\tools\cargo.ps1 tree --offline --locked --workspace --all-features --target x86_64-pc-windows-msvc -e features -i toml_edit@0.22.27`.
     - gate의 clippy 두 번과 시험이 이 구성으로 `toml_datetime` 0.6.11, `winnow` 0.7.15, `toml_edit` 0.22.27, `hbs_files`를 빌드했고 통과했다.
  2. **Windows 대상 그래프에 새로 드는 패키지는 3개다.**
     - 잰 방법: `.\tools\cargo.ps1 tree --offline --locked --workspace --all-features --target x86_64-pc-windows-msvc -e no-proc-macro --prefix none`의 패키지 집합을 바꾸기 전과 견줬다. 290개가 293개가 됐고 빠진 것은 없다.
     - `toml_edit` 0.22.27: MIT OR Apache-2.0
     - `toml_datetime` 0.6.11: MIT OR Apache-2.0
     - `winnow` 0.7.15: MIT
     - 라이선스는 내려받아 둔 각 크레이트의 `Cargo.toml`의 `license` 필드에서 읽었다.
     - `toml_write`는 들지 않는다. `display` 기능에서만 온다. decisions.md 5절이 "parse만으로도 끌어오면"이라고 단 조건이 거짓이었다.
     - `indexmap` 2.14.2와 그 의존(`hashbrown` 0.17.1, `equivalent` 1.0.3)은 이미 그래프에 있었다.
  3. **cargo-deny 통과.** gate의 `dependencies` 단계가 `licenses ok, sources ok`를 냈다. 대상 거르기 전 외부 패키지 수는 636개로 뼈대 행과 같다. lock에 새 패키지 항목이 없기 때문이다.
  4. **`parse`만으로 범위(span) 정보가 있는 해석기를 쓸 수 있다.** 기능을 넓히지 않았다.
     - 기능 표(`toml_edit` 0.22.27의 `Cargo.toml` `[features]`):
       - `default = ["parse", "display"]`
       - `parse = ["dep:winnow"]`, `display = ["dep:toml_write"]`
       - `serde`, `perf`, `unbounded`, `unstable-debug`
     - 공개 API 문서와 소스의 `cfg` 표시:
       - `ImDocument::parse`만 `parse` 뒤에 있다.
       - 다음은 기능 표시가 없다: `Item`, `Table`, `Value`, `Key`, `Array`, `InlineTable`, `ArrayOfTables`, `Repr`, `RawString`의 `span()`, `Table::get_key_value`, `TomlError::span()`과 `message()`.
       - `display`가 막는 것은 `Display` 구현, `display_repr`, `default_repr`, 내부 인코딩뿐이다.
       - 범위는 `ImDocument`에만 남는다. `DocumentMut`로 바꾸면(`into_mut`) 지워진다.
     - 덧붙여 확인한 것: 버리는 탐침으로 컴파일하고 실행했다.
       - 탐침은 작업공간 밖의 독립 패키지다. 같은 판과 같은 기능을 쓰고, `target\probe-s1c\probe\` 아래에 있으며 커밋하지 않았다.
       - 명령: `.\tools\cargo.ps1 run --offline --manifest-path target\probe-s1c\probe\Cargo.toml --target-dir target\probe-s1c\probe\target`.
       - `hbs_files`의 코드는 쓰지 않았다.
     - 관찰한 것. `hbs_files` 물결 꾸러미가 계약 14의 범위 규칙과 맞출 때 쓸 정보이고, 이 행에서 정한 것은 아니다.
       - 키는 점으로 나뉜 조각마다 자기 글자의 범위를 받는다.
       - 스칼라 값은 따옴표까지 든 토큰 전체를 받는다.
       - 인라인 표는 `{`부터 `}`까지, 배열은 `[`부터 `]`까지다.
       - 머리 표(`[rail.vbat]`)의 `span()`은 머리의 `[`부터 그 표의 마지막 항목 끝까지다. `]`에서 끝나지 않는다.
       - 머리나 점 키에서 부모로만 생긴 표(`rail`, `a.b = 1`의 `a`)는 `span()`이 없다. 그 키 조각의 범위는 있다.
       - 표 배열의 `span()`은 첫 `[[`부터 마지막 원소의 끝까지다.
       - 뿌리 표의 `span()`은 문서 전체가 아니다. 0부터 뿌리의 마지막 항목 끝까지다.
       - 같은 표에서 겹친 키는 `TomlError`로 거부된다. `span()`은 두 번째로 나온 키 글자이고(`"a = 1\nb = 2\na = 3\n"`에서 12..13), 종류는 글(``duplicate key `a` in document root``)로만 있다.
- 계획과 달라진 곳과 이유: 없다.
- gpui 크레이트를 빌드하는 명령은 돌리지 않았다. 빌드한 것은 gate의 선택(16개 크레이트)과 탐침뿐이다.

### 행 a

- 커밋: `5e8e463e10f7fd77cb787716cd53ad7d31c2ac79` (부모 `389b78e446c48af9d2885b67e2985bbcd5783096`, 경로 35개, 4624줄 추가 17줄 삭제). 작업 트리는 깨끗하다. 핵심 gate는 PASS다(아래 "gate 출력"). 머리의 commit을 이 커밋으로 바꿨다. 머리의 status는 이제 행 a까지의 상태다. 행 b~g가 남았다.
- 단위 셋(hbs_text, hbs_rpc, hbs_testkit)이 같은 worktree에 커밋하지 않고 써 두었고, 행을 닫는 에이전트가 다음을 했다.
  - 바뀐 경로 35개가 모두 행 a의 경로 안인 것을 `git status --porcelain -uall`로 확인했다. 그 경로는 세 크레이트의 `src/**`와 `tests/**`, 그리고 `docs/interfaces/`의 `hbs_text.md`, `hbs_rpc.md`, `hbs_testkit.md`다. 밖은 바뀌지 않았다.
  - 핵심 gate를 한 번 돌렸고 처음부터 PASS였다. 그래서 단위의 파일을 하나도 고치지 않았다. 통과한 작업 트리를 그대로 커밋했다.
- 단위마다 한 일:
  - **hbs_text (계약 13)**: 골격이다.
    - 표면: `src/document.rs`(`ByteRange`, `LineId`, `LineEnding`, `Line`, `Position`, `TextError`, `TextDocument`), `src/buffer.rs`(`Revision`, `Patch`, `EditOutcome`, `EditError`, `HISTORY_LIMIT`, `HISTORY_BYTES`, `TextBuffer`). 공개 시그니처와 파생 trait은 계획 그대로다.
    - 동작하는 것: `TextDocument`의 `as_bytes`, `as_str`, `bom`, `lines`, `text`, `line`, `position`. `TextBuffer`의 `new`, `snapshot`, `revision`, `can_undo`, `can_redo`. `fixtures::document_lf`.
    - `NotInThisStage`: `TextDocument::parse`, `TextBuffer::apply`, `undo`, `redo`. 계획 4장이 S로 적은 네 자리뿐이다.
    - 시험: 단위 8, 통합 26(대상 `tests/hbs_text.rs` 하나), 문서 예 `compile_fail` 2.
    - 설명 문서 `docs/interfaces/hbs_text.md`.
    - 옮긴 코드는 없다. `legacy\crates\hbs_doc`의 모양만 참고했다.
  - **hbs_rpc (계약 20)**: 골격이고, 계획이 동작한다고 적은 것은 본문이 있다.
    - 새 파일: `src/deadline.rs`(`Elapsed`, 동작하는 `wait_until`), `src/device.rs`(`Lane`, `Intake`, `DevicePolicy`, `DropCount`, `Reaped`, `connect_device`), `src/server.rs`(`Server`, `serve_stdio`, `Server::respond`, 그리고 본문이 있는 `close_output`, `end_reason`, `termination`).
    - 넓힌 열거: `EndReason::InputClosed`, `Event::Dropped(DropCount)`, `ErrorKind::AlreadyServing`, `ErrorKind::NotInThisStage`.
    - `Connection`에 더한 것: `request_in`(S), `reap_within`(S, `Reaped::Failed`로 `NotInThisStage`), `dropped()`(누적값, 동작).
    - `NotInThisStage` 자리: `connect_device`, `request_in`, `reap_within`, `serve_stdio`, `respond`. 계획 4장의 S 다섯 자리다.
    - `Core`와 `Writer`를 `pub(crate)`로 바꿨다. 계약 10의 동작은 그대로다.
    - 시험: `tests/contract.rs`에 4개를 더했다. `tests/transport.rs`의 시험 하나에 `dropped()` 단언 한 줄을 더했다. 기존 시험은 그대로 통과한다(단위 23 = 19 + 4, contract 6 = 2 + 4, mcp 14, transport 39).
    - `docs/interfaces/hbs_rpc.md`: "장비용 추가 (계약 20)" 절을 새로 썼다. 머리말, `Events` 행, 기다리는 실행기 문장(OD-38), "타이머 없음" 문장을 고쳤다.
  - **hbs_testkit (계약 47)**: 골격이 아니라 동작하는 코드다(decisions.md 2절 8번).
    - `src/supervisor.rs`(`Limits`, `Role`, `supervise`), `src/bounded.rs`(`Bounded`, `run_bounded`), `src/job.rs`(kernel32 FFI: kill-on-close Job, 구성원 목록으로 거두기, 기한 있는 대기, 멈춘 채 띄운 프로세스의 첫 스레드 깨우기), `src/scratch.rs`(`scratch_dir`), `src/peer.rs`(재생 상대의 파일 이름 규칙, 형식 줄, 종료 코드), `src/main.rs`(재생 상대 `hbs-peer.exe`).
    - 시험: 단위 17(감독기의 실패 경로), 통합 24(대상 `tests/hbs_testkit.rs` 하나). gate 뒤에 `target\testkit\`에는 남은 폴더가 없다.
    - 원료는 `legacy\salvage\supervisor\`다. 같은 저장소의 피벗 전 코드이고, 이 표면에 맞춰 다시 썼다.
    - 설명 문서 `docs/interfaces/hbs_testkit.md`.
- 계획과 달라진 곳과 이유:
  - **행을 닫으며 고친 것: 없다.** gate가 처음부터 통과했다.
  - **세 단위 공통: 포맷 명령.** hbs_text와 hbs_rpc 단위는 `fmt --all` 대신 `fmt -p <크레이트>`를 돌렸다. 같은 worktree에서 다른 단위의 파일을 다시 쓰지 않으려는 것이다. hbs_testkit 단위는 `fmt --all`을 돌렸다. gate의 `format` 단계(`cargo fmt --all -- --check`)가 통과했으므로 결과는 같다.
  - **hbs_text:**
    1. 크레이트 안쪽 생성자 둘을 더했다: `LineId::from_raw(u64)`, `TextDocument::from_parts(String, Option<ByteRange>, Vec<Line>)`. 둘 다 `pub(crate)`이고 fixture와 단위 시험이 쓴다.
       - 기능 없는 빌드에서는 쓰이지 않아 `cfg_attr(not(any(test, feature = "fixtures")), expect(dead_code, reason = ...))`를 붙였다.
       - S1-1이 `parse`에서 쓰기 시작하면 이 속성을 떼야 한다.
       - S1-1은 `src/fixtures/`를 못 고치므로 두 이름과 시그니처를 지켜야 한다. 문서 8절에 적었다.
    2. `src` 안에 단위 시험이 있다. `parse`가 비어 있어서 BOM, CRLF, 홀로 있는 CR, 순서대로가 아닌 id의 줄 표는 크레이트 안에서 손으로 만들어야 한다.
    3. 시험 모듈은 `tests/<모듈>/mod.rs`다. 순수 크레이트는 `#[path]`를 못 쓰고, `tests/` 바로 아래의 `.rs`는 시험 대상을 하나 더 만든다.
    4. 기능 없이 시험을 빌드하면 `compile_error!`가 이유를 말한다. 시험이 조용히 0개 도는 것을 막는다.
    5. `TextBuffer`도 `Clone, Debug, PartialEq, Eq`다. 계획 4장의 범례가 예외로 든 것은 `Effect`와 `CheckedCall`뿐이다. 복제한 버퍼는 다른 버퍼라고 문서 5절에 적었다.
    6. `Display`와 `std::error::Error` 구현은 없다. 계약 13의 블록에 없다.
    7. 설명 문서가 계획의 글자보다 더 정한 것((a)~(i), 근거는 문서에 있다):
       - (a) 줄 모형: 줄의 `range`가 문서를 빈틈없이 덮고 BOM은 1번 줄의 `range`에 든다. 빈 문서는 0줄이고 끝 줄바꿈 뒤에 빈 줄이 없다. BOM만 있는 문서는 내용이 빈 1줄이다.
       - (b) `position`: 칸은 `content` 시작부터 세고 BOM은 칸이 아니다. 끝 줄바꿈 뒤의 문서 끝은 (n+1, 1), 빈 문서는 (1, 1)이다. 문자 경계가 아니거나 길이를 넘으면 `None`이다.
       - (c) id 규칙의 "겹친다"는 반열린 범위의 겹침이다. 계획의 둘째 조건은 줄이 앞에 이어 붙을 때로 읽었다. 사례 13개를 표로 적었다.
       - (d) 줄 B의 시작에 `x\ny`를 넣으면 B가 `yb` 줄에서 id를 지키고 `x`가 새 id를 받는다(계획의 글자대로). 옛 알고리즘과 다르다.
       - (e) 여러 패치: 겹침의 식, 맞닿은 범위 허용, 같은 위치의 삽입은 준 순서대로, `Overlap`의 `first`, id는 "뒤쪽 패치부터 하나씩 적용한 것과 같다".
       - (f) 오류면 버퍼가 그대로다. 갈 걸음이 없는 `undo`/`redo`는 `Ok`이고 `changed`가 `false`다. `Exhausted`는 id나 판이 바닥난 것이다. 편집 뒤 스냅샷의 줄은 그 바이트를 `parse`한 것과 같다.
       - (g) 이력의 바이트 셈에 지금 스냅샷을 넣는지는 정하지 않았다. 어느 쪽에서든 성립하는 것만 보장으로 적었다.
       - (h) `document_lf`는 CR이 있거나 BOM으로 시작하면 `panic!`한다.
       - (i) `TextDocument`는 `Send + Sync`라고 적고 시험했다.
  - **hbs_rpc:**
    1. `Server`에는 derive가 없다. 연결 상태에 의미 있는 동등이 없어서 `Connection`처럼 비웠다.
    2. `Server`의 세 본문은 계약 10의 `Core`와 `Writer`를 다시 쓴다. 둘 다 private 필드라 물결 꾸러미가 구조를 바꿔도 된다.
    3. `dropped()`는 아직 아무도 올리지 않는 큐 계수를 읽는다. 그래서 `connect` 연결에서는 늘 0이다.
    4. `wait_until`은 비공개 `drive`를 거친다. `drive`는 시계와 park를 주입받는다. 폴링, limit 확인, park의 순서를 실제 시간 없이 시험하려는 것이다(시험 규칙 12).
    5. 실제 스레드 시험 하나가 `elapsed < 60 s`를 단언한다. 깨우지 않는 waker여도 limit 뒤의 마지막 폴링이 값을 찾으므로 결과만으로는 구분할 수 없어서다.
    6. 문서에 적은 해석 a~h:
       - a. `Lossy` 받기의 여유 칸 수는 값 없이 "코드 상수, 이유는 소스 주석"이다.
       - b. `Event::Dropped`는 앞의 `Dropped` 뒤로 버린 수(차이)이고 `dropped()`는 누적값이다. 큐 칸을 쓰지 않는다.
       - c. "프로토콜 메시지가 아닌 줄"은 `Message::parse`가 거절한 일곱 종류다(`InvalidUtf8`, `InvalidJson`, `DuplicateKey`, `BatchUnsupported`, `InvalidVersion`, `InvalidMessage`, `InvalidResponse`).
       - d. 받는 쪽은 `InputClosed` 뒤에도 출력이 열려 있다. `respond`는 `close_output`이나 쓰기 실패까지 쓴다.
       - e. 보내는 칸은 모든 `Connection`에 있고, 받는 쪽 분류는 `DevicePolicy`를 준 연결에만 있다. 긴급 대기 칸이 차 있으면 `PendingLimit`이다. `Server::respond`는 Normal 하나의 FIFO다. 받는 쪽 예약 칸까지 차면 Normal의 넘침과 같다.
       - f. `classify`는 `Event::Message`가 될 메시지에만 묻는다.
       - g. `serve_stdio`의 두 번째 호출은 첫 `Server`를 놓은 뒤에도 `AlreadyServing`이다.
       - h. `reap_within`은 stdin을 닫지 않는다.
  - **hbs_testkit:**
    1. **`run_bounded`는 프로그램마다 Job을 하나 더 만든다.** 이 Job은 작업자 Job 안에 든다. 프로그램을 CREATE_SUSPENDED로 띄워 Job에 넣은 뒤 첫 스레드를 깨운다.
       - 계획은 "두 번째 소유 단계가 필요 없다"고 했다. 그러면 "한도에 걸리면 트리를 거둔 뒤 panic"을 지킬 수 없다. 자손이 프로그램의 상속 가능한 std 핸들을 물려받기 때문이다. 단위의 변이 시험에서 stdout 파이프가 닫히지 않았다.
       - 그래서 끝났든 한도에 걸렸든 프로그램 트리를 거둔 뒤 출력을 모은다.
       - 프로그램이 남긴 프로세스는 끝내기만 하고 보고하지 않는다. `Bounded`에 담을 필드가 없다. 문서에 적었다.
    2. 표면을 더했다: `Bounded`에 `Clone, Debug, PartialEq, Eq`. `pub mod peer`(`SCRIPT_SUFFIX`, `JOURNAL_SUFFIX`, `SCRIPT_FORMAT`, `JOURNAL_ARG_PREFIX`, `EXIT_SETUP` = 90, `EXIT_BEYOND_SCRIPT` = 91, `EXIT_IO` = 92, `script_path`, `journal_path`). 계획은 "고정된 0 아닌 코드"라고만 해서 값은 단위가 정했다.
    3. 상대의 파일 이름은 자기 파일 이름 전체에 접미사를 붙인다(`hbs-sim.exe.script`, `hbs-sim.exe.journal`).
    4. 계획에 없던 대본 규칙: 첫 줄은 `hbs-transcript 1` 단독이거나 공백과 글이 뒤따른다. 지시(`!` 줄)는 마지막 줄이다. 요청 줄 앞의 지시는 시작하자마자 적용한다. `! exit`의 코드는 0~255다. 그 밖의 줄은 줄 번호를 적은 설정 실패다. 일지가 이미 있으면 설정 실패다(덮지 않음). 끝에 LF 없는 입력은 일지에 적되 답하지 않는다.
    5. `supervise`의 확인을 더했다: 작업자가 아닌 곳에서는 부른 스레드의 이름이 `test_name`과 같아야 한다. 작업자 안에서 다른 이름으로 부르거나 두 번 부르면 panic한다. 작업자의 작업 폴더는 사례 폴더(`target\testkit\case-*`)다. 환경은 물려받는다. 거두기 한도가 0이면 언제나 실패한다.
    6. 감독기 실패 경로의 회귀 시험은 내부 `run_case`가 필요해서 `src/supervisor.rs`의 단위 시험이다.
    7. 사례 한도 10 s짜리 멈춤 시험이 둘이다(감독기, `run_bounded`). TS-14는 넉넉한 기한의 멈춤 시험을 하나씩 두라고 한다. 둘은 다른 장치를 시험한다. 시험 시간이 약 20 s 는다(이 gate에서 단위 10.17 s, 통합 10.41 s).
- 확인하지 못한 것 (단위 보고에서):
  - hbs_text: `compile_fail,E0369`와 `E0423`의 오류 번호를 이 툴체인의 rustdoc이 대조하는지. 편집, 이력, 왕복의 보장(문서 4.1~4.4절)은 본문이 없어 시험이 없다(S1-1의 몫).
  - hbs_rpc: 골격(S)인 동작 전부(S1-3이 ACC-1.3으로 닫는다).
  - hbs_testkit: 장벽이 열리기 전에 작업자가 무언가를 띄우는 경합(구조로만 막음), Job 목록의 "구성원이 나가는 중" 상태와 재사용된 pid 분기, Job 배정이나 첫 스레드 깨우기가 실패하는 분기, 무거운 부하에서 10 s 안에 멈춤 지점에 닿는지.
- 주도 세션에 넘길 요청 (행 a):
  - hbs_text
    1. **(d)의 판정.** 줄의 시작에 `x\ny`를 넣는 사례를 문서대로 갈지 옛 알고리즘대로 갈지. 문서대로면 S1-1은 옛 대응 알고리즘을 그대로 옮길 수 없다.
    2. (a), (b), (c), (e), (f)의 확인.
    3. (g) 이력의 바이트 셈에 지금 스냅샷을 넣는지(OD-19, "can wait"). 넣으면 32 MiB를 넘는 문서는 되돌리기가 없고, 빼면 64 MiB까지 한 걸음이 남는다.
    4. 줄을 옮기면서 id를 지키는 편집의 계약이 없다. `ux.md` 4절의 "줄 옮기기와 복제"를 쓰면 그 줄에 건 중단점(설계 6.10)이 "위치 잃음"이 된다. 문서 7절에 "정해지지 않았다"로 적었다.
    5. `TextError`와 `EditError`의 `Display` 글. `hbs_cli`가 UTF-8 오류를 보이려면(ER-2) 글이 정해져야 한다. C-1은 설명 문서가 출력을 먼저 적으라고 하는데, 구현 꾸러미는 `docs/interfaces/`를 못 고친다.
    6. `line(id)`는 골격에서 선형 탐색이다. 색인이 필요하면 S1-1의 지시에 넣어 달라.
    7. S1-1의 지시에 넣을 것: `from_raw`와 `from_parts`의 시그니처 유지, `expect(dead_code)` 두 개 제거, `NotInThisStage`를 확인하는 시험 둘(`tests/document/`, `tests/buffer/`) 교체.
    8. 문서의 "골격" 서술(머리의 상태 줄, 2절의 표)은 S1-1 뒤에 낡는다. S1-1을 병합할 때 정리해 달라.
  - hbs_rpc
    9. `architecture/interfaces.md` 4.10을 고쳐 달라(결정 노트 6): "어긋난 입력은 버리지 않고"에 장비 연결 예외를 더하고, "기한 있는 대기는 계약 20이 더한다"를 `wait_until`이 있다는 문장으로 바꾼다.
    10. 해석 a~h의 확인. 특히 a의 여유 칸 수를 계약에 둘지. 물결 꾸러미는 `docs/interfaces/`를 못 고치므로 값을 계약에 박으려면 계약 변경이 필요하다.
    11. `dependencies.md`의 `block_on` 문장은 OD-38 (a)라 바꿀 것이 없다.
  - hbs_testkit
    12. 가짜 GDB 상대와 대역 디버거 DLL을 더할 때 계약 47을 넓히는 꾸러미를 정해 달라. 문서 9절에는 "5단계 디버거 드라이버 계약(40)이 쓴다, 넓히는 꾸러미는 주도 세션이 정한다"고 적었다.
    13. `quality-rules.md` TS-11의 본보기 경로(지금 `crates/hbs_rpc/tests/support/bounded.rs`)를 `hbs_testkit`으로 바꿔 달라. 계획 6장의 후속이고, 계획은 S1-3 뒤로 둔다.
    14. 판정: `run_bounded`의 두 번째 Job(위 1), 표면 추가(위 2), 멈춤 시험 둘(위 7).
  - 행을 닫으며 본 것
    15. `hbs_rpc.md`는 계약 47의 문서를 링크가 아닌 글("계약 47의 `hbs_testkit.md`")로만 가리킨다. 그 파일이 이 행에서 생겼으니 링크로 바꿀 수 있다. gate 실패가 아니어서 고치지 않았다.
    16. hbs_text의 시험 대상은 기능 없이 빌드하면 `compile_error!`로 멈춘다(위 hbs_text 4). OD-24의 "기능 없이 빌드하는 단계"가 계획대로 실행 파일만 빌드하면 부딪히지 않는다. 그 단계가 시험 대상까지 빌드하게 되면 이 크레이트에서 실패한다. 도구 꾸러미를 쓸 때 고려해 달라.

### 행 b

- 커밋: `4442869de85c1d6e0cf6f41a234282fd22f69a01` (부모 `5e8e463e10f7fd77cb787716cd53ad7d31c2ac79`, 경로 25개, 4976줄 추가 2줄 삭제). 작업 트리는 깨끗하다. 핵심 gate는 PASS다(아래 "gate 출력"). 머리의 commit을 이 커밋으로 바꿨다. 행 c~g가 남았다.
- 단위 하나(hbs_schema)가 같은 worktree에 커밋하지 않고 써 두었고, 행을 닫는 에이전트가 다음을 했다.
  - 바뀐 경로 25개가 모두 행 b의 경로 안인 것을 `git status --porcelain -uall`로 확인했다. 그 경로는 `crates/hbs_schema/src/**`, `crates/hbs_schema/tests/**`, `docs/interfaces/hbs_schema.md`다. 밖은 바뀌지 않았다.
  - 바뀐 파일 25개에 CR과 UTF-8 BOM이 없는 것을 확인했다.
  - 핵심 gate를 한 번 돌렸고 처음부터 PASS였다. 그래서 단위의 파일을 하나도 고치지 않았다. 통과한 작업 트리를 그대로 커밋했다.
- 단위가 한 일 (**hbs_schema, 계약 14**): 골격이다.
  - 표면: `src/decimal.rs`, `unit.rs`, `name.rs`, `value.rs`, `label.rs`, `time.rs`, `step.rs`, `note.rs`, `diagnostic.rs`, `tree.rs`, 그리고 `lib.rs`의 재수출. 공개 시그니처와 파생 trait은 계획 계약 14의 블록 그대로다. 부동소수 타입은 없다. `Display` 구현은 없다(C-1). `Decimal`, `Quantity`, `TypeId`의 정확한 출력은 문서 3.2절, 4.3절, 5절에 적었다.
  - 동작하는 것(시험 있음):
    - `Decimal`의 `from_parts`, `mantissa`, `scale`, `cmp_value`
    - `UnitTable`의 `product`, `units`, `lookup`. 제품 단위 26개가 `factor`와 함께 들어 있다.
    - `Name`과 `TypeName`의 `new`, `as_str`. `TypeId::parse`
    - 라벨 10개의 `as_str`, `parse`. `Origin`의 `is_weak`, `rank`. `Verdict`의 `kind`, `reason`, `from_parts`, `weight`
    - `Digest`의 `new`, `as_str`, `hex`. `ScopeSeg`의 `as_text`, `parse`
    - `Diagnostic`의 손으로 쓴 같음(`message` 제외). `TreeTable::get`
  - `NotInThisStage`: 계획 4장이 S로 적은 12자리뿐이다. `Decimal`의 `parse`, `checked_add`, `checked_sub`, `checked_mul`, `checked_div`. `Quantity`의 `parse`, `to_base`, `compare`, `convert`, `checked_add`, `checked_sub`, `to_nanos`.
  - fixture(`hbs_schema::fixtures`, `src/fixtures/mod.rs`와 `src/fixtures/tree.rs`): 값 도우미 `decimal`, `unit`, `volts`, `amps`, `millis`, `seconds`, `name`, `type_id`, `digest`, `step`, `limit_note`와 `TreeBuilder`, `TreeItem`. 부르는 쪽에서 실패하지 않고, 틀린 입력은 도우미 이름을 적은 `panic!`이다. 공개 표면만 부르므로 S1-2가 지켜야 할 크레이트 안쪽 시그니처가 없다. 데이터 파일은 없다.
  - 시험: 통합 113(대상 `tests/hbs_schema.rs` 하나, 모듈 폴더 10개: `decimal`, `unit`, `name`, `label`, `step`, `diagnostic`, `tree`, `fixture`, `tree_builder`, `surface`), 문서 예 1(`compile_fail,E0369`: `Decimal`에 순서가 없음). 단위 시험은 없다.
  - 설명 문서 `docs/interfaces/hbs_schema.md`(14절).
  - 단위가 따로 한 확인: `src`에 변이 13개를 하나씩 넣어 13개 모두 시험이 실패했다(`cmp_value`의 범위 초과 분기와 뒤집기, `Diagnostic` 같음의 `data`와 `message`, 앞자리 0 허용, `NoVerdict`의 무게, 출처 순위 겹침, 다이제스트의 16진수 범위, 규칙 4의 범위 갱신, 토큰 끝 확인, `finish`의 남은 글 확인, `ms`의 배율, `get`의 대소문자 무시). 기능 없는 `clippy --lib`와 하류 7개 크레이트의 `check`도 통과했다.
  - 옮긴 코드는 없다.
- 계획과 달라진 곳과 이유:
  - **행을 닫으며 고친 것: 없다.** gate가 처음부터 통과했다.
  - **단위에서:**
    1. **`DiagnosticData`에 `#[expect(clippy::large_enum_variant, reason = ..)]`를 붙였다.** 계획의 `Limit(LimitNote)` 그대로면 `-D warnings`에서 clippy가 실패한다(갈래 크기 272바이트 이상). 시그니처를 지키려고 `Box`로 바꾸지 않았다. 하류 fixture가 리터럴로 쓰기 쉽다.
    2. **`Dimension`에는 `as_str`/`parse`가 없다.** 계획 블록의 주석 "every closed enum above"를 "3.2절이 철자를 적은 열거"로 읽었다. 3.2절은 `Dimension`의 철자를 적지 않는다. 이유 열거 셋(`InconclusiveReason`, `NotEvaluatedReason`, `SkipReason`)은 3.2절에 철자가 있어 공개 `as_str`/`parse`를 두었다.
    3. **`TreeBuilder`는 "키 경로와 몇 번째인지로 찾기"가 아니라 파일 순서대로 선언하는 방식이다.**
       - 호출: `pair`, `dotted`, `header`, `array_header`, `finish`. 값은 `TreeItem`으로 선언한다(`text`, `text_as`, `integer`, `integer_as`, `boolean`, `other`, `array`, `inline`, `inline_dotted`).
       - 빌더는 글을 한 번 지나가며 선언한 토큰이 그 자리에 있는지 확인하고 범위를 가져온다. TOML을 해석하지 않는다. 아는 것은 구두점과 토큰 사이의 공백, 줄바꿈, `#` 주석, 맨 앞의 BOM뿐이다.
       - 이유 하나: 부분 문자열 찾기는 주석이나 다른 토큰 안의 같은 글자를 잡는다(시험 `what_is_written_in_a_comment_is_not_taken_for_a_key_or_a_value`).
       - 이유 둘: `finish`가 선언하지 않은 글이 남으면 `panic!`하므로 트리 fixture가 키를 빠뜨릴 수 없다.
       - 탈출이 든 따옴표 키는 다루지 않는다(`panic!`).
    4. **크레이트 안쪽 도우미 둘**: `Decimal::constant`(`pub(crate) const fn`, 단위 표용. scale이 넘으면 컴파일이 멈춘다), `name::plain_u32`(부호와 앞자리 0 없는 십진수. `TypeId`와 `ScopeSeg`가 함께 쓴다).
    5. **fixture 인자의 타입을 정했다**: `step(input: &Digest, line: u32, path: &[ScopeSeg])`, `limit_note(limit: &str, limit_kind: &str, bound: Quantity, got: Quantity, from: &str)`.
    6. **포맷 명령**: `fmt --all` 대신 `fmt -p hbs_schema`를 돌리고 `fmt --all -- --check`로 전체를 확인했다. 남의 경로를 다시 쓰지 않으려는 것이다. gate의 `format` 단계도 통과했다.
    7. **시험은 전부 통합 시험이다.** 기능 없이 빌드하면 `compile_error!`가 이유를 말한다(행 a의 hbs_text와 같은 방식). 속성 시험은 `failure_persistence: None`으로 돌린다. 기본값이면 실패할 때 소스 옆에 `proptest-regressions/`가 생기기 때문이다.
    8. **작은 라벨 열거에 `Copy`와 `Hash`가 없다**(계획이 적은 대로). 해당: `EffectClass`, `Origin`, `Source`, `ClockName`, 이유 셋, `Verdict`.
  - **설명 문서가 계획의 글자보다 더 정한 것** (S1-2가 이 문서만 읽고 구현하므로 단위가 정했다. 전부 확인이 필요하다):
    - (a) `Decimal::parse`의 문법은 `[+|-] 숫자 [. 숫자]`다. 정수부의 앞자리 0은 소수가 있어도 거부한다(`012`, `00.5`). 설계 6.3절은 "정수"만 말한다. `Syntax.at`은 "받아들이는 수의 앞부분이 될 수 있는 가장 긴 앞부분의 길이"다. 오류 순서는 `Syntax` → `TooPrecise` → `Overflow`다.
    - (b) 0으로 나누기는 `Inexact`다("정확한 몫을 담는 scale이 없다"는 규칙의 글자대로). 30자리를 넘겨야 끝나는 몫도 `Inexact`다.
    - (c) 결과는 들어가는데 중간값이 `i128`을 넘는 경우가 `Overflow`인지는 "정하지 않음"으로 적었다(문서 11절).
    - (d) `to_base`의 scale은 변환 규칙이다(값의 scale 이상에서 정확한 가장 작은 scale). `250 mA` → `0.25`. 곱셈 규칙으로 읽으면 `0.250`이 된다.
    - (e) `Quantity::parse`의 분해: 수 부분은 맨 앞의 `+ - 숫자 .` 구간, 공백은 U+0020만, 단위 부분은 공백 아닌 구간. 오류 순서는 수 → `UnitMissing` → `UnitUnknown` → `Trailing`이다.
    - (f) `to_nanos`: `Duration`이 아니면 `DimensionMismatch { right: Duration }`. 정수배가 아니면 `Number(Inexact)`. 음수와 `u64` 초과는 `Number(Overflow)`.
    - (g) `TypeId::parse`와 `ScopeSeg::parse`는 표준 철자 하나만 읽는다(부호와 앞자리 0 거부). `test:0`은 읽힌다(모양만 본다).
    - (h) 수의 값: `Origin::rank`는 0~5, `Verdict::weight`는 `Pass` 1 ~ `Aborted` 5. "견주는 데만 쓴다"고 적었다.
    - (i) `Verdict::from_parts`: 이유 없는 낱말에 이유가 오면 `None`이다(이유를 버리지 않는다).
    - (j) 트리: 표가 값일 때 `TreeValue::range`와 `TreeTable::range`는 같다. 여러 번 쓰인 키 조각의 `key_range`는 처음 쓰인 곳이다. 부모로만 있던 표가 나중에 자기 머리를 얻으면 규칙 4의 범위가 된다. 표 배열의 원소 아래에 쓴 머리는 마지막 원소에 든다. 뿌리 범위에는 BOM이 든다.
    - (k) 제품 단위 표의 순서와 `factor`의 철자(끝자리 0 없는 가장 작은 scale). `Unit`의 `==`가 `factor`를 철자로 견주기 때문이다.
- 확인하지 못한 것 (단위 보고에서. gate가 닫은 것은 뺐다):
  - 단위가 "확인하지 못한 것"으로 적은 gate의 `paths`, `layers`(금지 API 훑기), `scans`는 이 행의 gate가 통과했다.
  - S 본문의 보장(문서 3.2, 3.4, 4.3, 4.4절: 해석, 계산, 변환, 왕복)은 본문이 없어 시험이 없다. S1-2의 몫이다.
  - `TreeBuilder`를 실제 TOML 파일 다섯에 대어 보지 않았다(행 d의 파일이다). 같은 모양의 시험용 글과 규칙별 바이트 사례로만 봤다.
  - 트리 범위 규칙을 `toml_edit`의 범위에서 낼 수 있는지. 뼈대 보완의 관찰로는 머리 표와 뿌리 표의 `span()`이 규칙 4, 7과 달라서 S1-7이 직접 계산해야 한다. (j)의 읽기가 거기에 맞는지도 그때 처음 확인된다.
  - `proptest`가 시험 실행 때 환경 변수(`PROPTEST_*`)를 읽는지는 그 크레이트의 동작이고 확인하지 않았다.
- 주도 세션에 넘길 요청 (행 b):
  - hbs_schema
    17. **(a)~(k)의 확인.** 특히 다음 넷은 기준 파일의 철자나 진단에 닿는다: (a) 소수의 앞자리 0(`00.5`) 거부, (b) 0으로 나누기 = `Inexact`(전용 갈래가 낫다면 계약 변경이다), (d) `to_base`의 scale, (f) 음의 시간 = `Number(Overflow)`.
    18. **`Dimension`의 철자(`as_str`/`parse`)가 필요한지.** 필요하면 계약 14에 철자 표를 더해야 한다. 지금은 타입 낱말 표를 계약 17의 것으로 문서에 적었다.
    19. **작은 라벨 열거에 `Copy`(와 `Hash`)를 줄지.** 계획대로 안 줬다. 하류 골격은 `.clone()`을 쓰게 된다. 주려면 행 c가 시작하기 전이 싸다.
    20. **`DiagnosticData`**: `expect` 표시로 갈지 `Box<LimitNote>`로 갈지(위 단위 1).
    21. **`TreeBuilder`의 방식(위 단위 3)의 판정.** 행 d의 두 단위는 문서 13.2절의 API로 트리 fixture를 쓴다.
    22. **S1-2의 지시에 넣을 것**: `NotInThisStage`를 확인하는 시험 넷(`tests/decimal/`의 둘, `tests/unit/`의 둘)을 동작의 시험으로 교체. `Display` 셋을 문서의 글대로 추가. `DiagnosticData`의 `expect` 표시 유지. 속성 시험에 `failure_persistence: None`.
    23. **오류 타입(`DecimalError` 등)의 `Display` 글이 정해져 있지 않다.** `hbs_cli`가 사용자에게 보이려면(ER-2) 문서에 먼저 적어야 한다. 구현 꾸러미는 `docs/interfaces/`를 못 고친다(행 a 요청 5와 같은 문제).
  - 행을 닫으며 본 것
    24. hbs_schema의 시험 대상도 기능 없이 빌드하면 `compile_error!`로 멈춘다(위 단위 7). 행 a 요청 16과 같은 고려가 이 크레이트에도 걸린다.

## 수용 기준별 근거

뼈대 행에 걸린 것만 적는다.

- **1**: 구성원은 18개다. 전체 gate는 돌리지 않았다(지시: gpui 빌드 금지).
- **7**: 위 "한 일"과 달라진 곳 1~4에 적었다. `toml_edit`은 "뼈대 보완"에 적었다.
- **8**: 뼈대 보완으로 `toml_edit`이 들어가서, 6장의 의존(일반, dev, 기능 전달)이 매니페스트에 전부 있다. 행 a~g는 매니페스트를 고칠 일이 없다.
- **9**: `scans` 통과(글 파일 210개).
- **2~6**: 뼈대 행의 일이 아니다.

## 설계 결정과 이유

- 실행 파일 셋은 모두 `src/main.rs`에 두고 `[[bin]]`으로 이름만 준다. 계획 7.1을 따랐다.
- fixture는 디렉터리 모듈(`src/fixtures/mod.rs`)이다(C-2). 구현 꾸러미의 범위에서 빼기 쉽다.
- lock은 `cargo metadata --offline`으로 해석했다. 빌드 자리가 필요 없고, 내려받는 것이 없고, 잠긴 판을 바꾸지 않는다. diff로 확인했다.

## gate 출력

### 뼈대

```
[gate] mode=core tree=D:\hbstudio-wt\n2 scope=D:\hbstudio-wt\coord\packages\S1-C\scope.txt base=93adee5b03bc4b2daf8a8d2a5d3e7d6b7b0df4bc; 56 changed path(s)
[gate] policy from D:\hbstudio-wt\n2\tools; build slots in D:\hbstudio\.git\hbs-build-tokens
[gate] START toolchain
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc
[gate] START paths
[gate] Paths: 56 changed path(s) authorized (committed since base, index, working tree, untracked)
[gate] START format
[gate] START layers
[gate] Layers: 18 workspace crate(s) checked against the policy; API rules applied to 18 crate(s)
[gate] START scans
[gate] Scans: 210 files outside legacy/ (210 text, 0 binary and not read, 0 unreadable); 16 banned terms; 16 wire field names; stage-stub marker NotInThisStage found 0 time(s)
[gate] START dependencies
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features; 636 external packages before target filtering
[gate] Selection: owners of changed files [hbs_bench, hbs_catalog, hbs_cli, hbs_engine, hbs_files, hbs_plan, hbs_record, hbs_rpc, hbs_run_store, hbs_schema, hbs_script, hbs_sim, hbs_simhost, hbs_testkit, hbs_text, hbs_wire]; crate entries []
[gate] Note: workspace-wide files changed (Cargo.lock, Cargo.toml); core mode still checks only the selection; the full gate covers the rest
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 171 file(s) from 39 dep-info file(s); none under legacy/, every .rs file scanned
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

시험 단계에서 `hbs_rpc`의 기존 시험(19 + 2 + 14 + 39개)이 통과했다. 새 크레이트에는 아직 시험이 없다.

### 뼈대 보완

커밋 `389b78e446c48af9d2885b67e2985bbcd5783096`의 내용(커밋 직전 작업 트리)에서 돌렸다. `dependencies` 단계의 cargo-deny는 `licenses ok, sources ok`를 냈다.

```
[gate] START inputs
[gate] mode=core tree=D:\hbstudio-wt\n2 scope=D:\hbstudio-wt\coord\packages\S1-C\scope.txt base=93adee5b03bc4b2daf8a8d2a5d3e7d6b7b0df4bc; 56 changed path(s)
[gate] policy from D:\hbstudio-wt\n2\tools; build slots in D:\hbstudio\.git\hbs-build-tokens
[gate] START toolchain
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc
[gate] START paths
[gate] Paths: 56 changed path(s) authorized (committed since base, index, working tree, untracked)
[gate] START format
[gate] START layers
[gate] Layers: 18 workspace crate(s) checked against the policy; API rules applied to 18 crate(s)
[gate] START scans
[gate] Scans: 210 files outside legacy/ (210 text, 0 binary and not read, 0 unreadable); 16 banned terms; 16 wire field names; stage-stub marker NotInThisStage found 0 time(s)
[gate] START dependencies
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features; 636 external packages before target filtering
[gate] Selection: owners of changed files [hbs_bench, hbs_catalog, hbs_cli, hbs_engine, hbs_files, hbs_plan, hbs_record, hbs_rpc, hbs_run_store, hbs_schema, hbs_script, hbs_sim, hbs_simhost, hbs_testkit, hbs_text, hbs_wire]; crate entries []
[gate] Note: workspace-wide files changed (Cargo.lock, Cargo.toml); core mode still checks only the selection; the full gate covers the rest
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 171 file(s) from 39 dep-info file(s); none under legacy/, every .rs file scanned
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

경로 수가 뼈대와 같은 56개인 것은, 이 행이 고친 세 파일이 이미 base 이후 바뀐 경로에 들어 있었기 때문이다.

### 행 a

커밋 `5e8e463e10f7fd77cb787716cd53ad7d31c2ac79`의 내용(커밋 직전 작업 트리. gate 뒤에 고친 것이 없다)에서 한 번 돌렸다. `.\ops\env.ps1`은 `release: 1.98.1, host: x86_64-pc-windows-msvc`를 냈다. 아래는 `[gate]` 줄이다.

```
[gate] START inputs
[gate] mode=core tree=D:\hbstudio-wt\n2 scope=D:\hbstudio-wt\coord\packages\S1-C\scope.txt base=93adee5b03bc4b2daf8a8d2a5d3e7d6b7b0df4bc; 87 changed path(s)
[gate] policy from D:\hbstudio-wt\n2\tools; build slots in D:\hbstudio\.git\hbs-build-tokens
[gate] START toolchain
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc
[gate] START paths
[gate] Paths: 87 changed path(s) authorized (committed since base, index, working tree, untracked)
[gate] START format
[gate] START layers
[gate] Layers: 18 workspace crate(s) checked against the policy; API rules applied to 18 crate(s)
[gate] START scans
[gate] Scans: 234 files outside legacy/ (234 text, 0 binary and not read, 0 unreadable); 16 banned terms; 16 wire field names; stage-stub marker NotInThisStage found 16 time(s)
[gate] START dependencies
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features; 636 external packages before target filtering
[gate] Selection: owners of changed files [hbs_bench, hbs_catalog, hbs_cli, hbs_engine, hbs_files, hbs_plan, hbs_record, hbs_rpc, hbs_run_store, hbs_schema, hbs_script, hbs_sim, hbs_simhost, hbs_testkit, hbs_text, hbs_wire]; crate entries []
[gate] Note: workspace-wide files changed (Cargo.lock, Cargo.toml); core mode still checks only the selection; the full gate covers the rest
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 207 file(s) from 41 dep-info file(s); none under legacy/, every .rs file scanned
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

- 시험 단계의 결과: `hbs_rpc` 단위 23, contract 6, mcp 14, transport 39. `hbs_testkit` 단위 17, 통합 24. `hbs_text` 단위 8, 통합 26, 문서 예 2. 나머지 크레이트는 시험이 0개다. 실패와 `ignored`는 없다.
- `NotInThisStage` 16번의 내역: `hbs_rpc`의 `src` 6번(`error.rs`의 변형 1, `device.rs` 1, `rpc.rs` 2, `server.rs` 2), `hbs_text`의 `src` 6번(`document.rs` 2, `buffer.rs` 4), `hbs_text`의 `tests` 4번(골격의 S 자리를 확인하는 단언).

### 행 b

커밋 `4442869de85c1d6e0cf6f41a234282fd22f69a01`의 내용(커밋 직전 작업 트리. gate 뒤에 고친 것이 없다)에서 한 번 돌렸다. `.\ops\env.ps1`은 `release: 1.98.1, host: x86_64-pc-windows-msvc`를 냈다. 아래는 `[gate]` 줄이다.

```
[gate] START inputs
[gate] mode=core tree=D:\hbstudio-wt\n2 scope=D:\hbstudio-wt\coord\packages\S1-C\scope.txt base=93adee5b03bc4b2daf8a8d2a5d3e7d6b7b0df4bc; 110 changed path(s)
[gate] policy from D:\hbstudio-wt\n2\tools; build slots in D:\hbstudio\.git\hbs-build-tokens
[gate] START toolchain
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc
[gate] START paths
[gate] Paths: 110 changed path(s) authorized (committed since base, index, working tree, untracked)
[gate] START format
[gate] START layers
[gate] Layers: 18 workspace crate(s) checked against the policy; API rules applied to 18 crate(s)
[gate] START scans
[gate] Scans: 257 files outside legacy/ (257 text, 0 binary and not read, 0 unreadable); 16 banned terms; 16 wire field names; stage-stub marker NotInThisStage found 43 time(s)
[gate] START dependencies
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features; 636 external packages before target filtering
[gate] Selection: owners of changed files [hbs_bench, hbs_catalog, hbs_cli, hbs_engine, hbs_files, hbs_plan, hbs_record, hbs_rpc, hbs_run_store, hbs_schema, hbs_script, hbs_sim, hbs_simhost, hbs_testkit, hbs_text, hbs_wire]; crate entries []
[gate] Note: workspace-wide files changed (Cargo.lock, Cargo.toml); core mode still checks only the selection; the full gate covers the rest
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 242 file(s) from 42 dep-info file(s); none under legacy/, every .rs file scanned
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

- 시험 단계의 결과: `hbs_schema` 통합 113, 문서 예 1, 단위 0. `hbs_rpc` 단위 23, contract 6, mcp 14, transport 39. `hbs_testkit` 단위 17, 통합 24. `hbs_text` 단위 8, 통합 26, 문서 예 2. 나머지 크레이트는 시험이 0개다. 실패와 `ignored`는 없다.
- `NotInThisStage` 43번의 내역: 행 a까지의 16번에 `hbs_schema`의 27번이 더해졌다. `src` 15번(`decimal.rs` 6: `DecimalError`의 갈래 1과 본문 5, `unit.rs` 9: `QuantityError`와 `QuantityParseError`의 갈래 2와 본문 7), `tests` 12번(`tests/decimal/mod.rs` 5, `tests/unit/mod.rs` 7: 골격의 S 자리를 확인하는 단언).

## 계약과 다른 점, 남은 것

- 뼈대 행에서 빠졌던 `toml_edit`은 뼈대 보완 커밋에 들어갔다(decisions.md 5절).
- `tests/<crate>.rs`는 뼈대의 경로가 아니어서 만들지 않았다. 각 단위가 만든다. cargo가 자동으로 찾으므로 매니페스트를 고칠 일은 없다.

## 의존성과 lock 변경

- 새 외부 크레이트는 없다. 외부 항목은 모두 lock에 이미 있는 판이다.
  - `serde` 1.0.229, `serde_json` 1.0.154
  - `futures` 0.3.34: `hbs_cli`는 `executor` 없이, `hbs_simhost`는 `executor`와 함께
  - `proptest` 1.12.0: 순수 크레이트 아홉의 dev 의존
  - `sha2` 0.10.9: `hbs_files`
- lock은 작업공간 항목만 바뀌었다. Windows 그래프의 외부 패키지 집합은 그대로다. cargo-deny(라이선스, 출처)는 통과했다.
- 뼈대 보완:
  - `toml_edit` 0.22.27을 기본 기능 없이 `parse`만 켜서 넣었다. `hbs_files`의 일반 의존이다.
  - lock은 `hbs_files`의 의존 목록 한 줄만 바뀌었다.
  - Windows 그래프에 새로 드는 외부 패키지는 3개다. 셋 다 이미 lock에 있던 판이다.
    - `toml_edit` 0.22.27: MIT OR Apache-2.0
    - `toml_datetime` 0.6.11: MIT OR Apache-2.0
    - `winnow` 0.7.15: MIT
  - cargo-deny는 통과했다.

## 리드에게 요청

1. **(해결됨: decisions.md 5절, 커밋 `389b78e446c48af9d2885b67e2985bbcd5783096`) OD-39를 정해 달라.** 각 판을 이 worktree에서 잠시 넣어 재 본 뒤 되돌렸다.
   - 잰 방법: `toml_edit`을 뿌리와 `hbs_files`에 넣고, `.\tools\cargo.ps1 tree --offline --workspace --all-features --target x86_64-pc-windows-msvc -e no-proc-macro --prefix none`의 패키지 집합을 넣기 전과 견줬다. 기본 기능(`parse`, `display`)으로 쟀다.
   - **(a) `=0.22.27` (TOML 1.0)**
     - Windows 그래프에 새로 드는 패키지는 4개다: `toml_edit` 0.22.27, `toml_datetime` 0.6.11, `toml_write` 0.1.2, `winnow` 0.7.15.
     - 라이선스는 `winnow`가 MIT, 나머지가 MIT OR Apache-2.0이다.
     - lock은 한 줄 바뀐다: `hbs_files`의 의존 목록에 `"toml_edit 0.22.27"`.
     - `toml_write`는 `display` 기능에서 온다. `features = ["parse"]`만 켜면 빠질 것이다. 이것은 크레이트의 기능 표에서 읽은 것이고 재 보지 않았다.
   - **(b) `=0.25.19` (TOML 1.1)**
     - 새로 드는 패키지는 `toml_edit` 0.25.19 하나다.
     - 그 의존은 gpui → `embed-resource`(빌드 의존) → `toml` 1.2.1 경로로 이미 Windows 그래프에 있다: `toml_datetime` 1.1.3, `toml_parser` 1.1.5, `toml_writer` 1.2.0, `winnow` 1.0.5, `indexmap`.
     - lock은 두 줄 바뀐다: `hbs_files`의 의존 목록에 한 줄, lock의 `toml_edit` 0.25.19 항목의 의존에 `"toml_writer"` 한 줄.
   - 어느 쪽이든 고칠 곳은 이 범위 파일에 이미 있는 보호 경로 셋이다: 뿌리 `Cargo.toml`, `crates/hbs_files/Cargo.toml`, `Cargo.lock`. 행 a는 이것을 쓰지 않는다. 늦어도 행 d 앞에 이 행의 수정 회차로 넣으면 된다.
2. `tools\README.md`의 `knowledge` 설명(정책 결정 15와 "Forbidden APIs"의 knowledge 항목)은 아직 `LaunchSpec`, `run`, `connect`만 적는다. `connect_device`를 더해야 하는데, 이 꾸러미의 범위 밖이다.
3. 계획 6장의 "Document follow-ups for the lead"와 의존성 대장(`dependencies.md`)의 후속(`proptest`, `sha2`, `toml_edit`을 "도입됨"으로. `toml_edit`은 `parse`만 켠 0.22.27이고, Windows 그래프에 `toml_datetime` 0.6.11과 `winnow` 0.7.15를 같이 들인다)이 남아 있다.
