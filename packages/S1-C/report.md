# S1-C 보고
- rev: 14 | package: S1-C | status: done
- branch: pkg/S1-C | commit: 692cea276a1ba8258af5faeb418a4c8e6b0f3f14 | gate: PASS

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

### 행 a·b 보완

- 커밋: `76c6d9edc11a4042cae08e648f2afeebafc5479f` (부모 `4442869de85c1d6e0cf6f41a234282fd22f69a01`, 경로 8개, 91줄 추가 34줄 삭제). 작업 트리는 깨끗하다. 핵심 gate는 PASS다(아래 "gate 출력"). 머리의 commit을 이 커밋으로 바꿨다. 행 c~g가 남았다.
- 바뀐 경로는 모두 이 일의 경로 안이다: `crates/hbs_schema/src/decimal.rs`, `label.rs`, `crates/hbs_schema/tests/`의 `decimal/`, `label/`, `surface/`, `docs/interfaces/`의 `hbs_schema.md`, `hbs_text.md`, `hbs_rpc.md`. `hbs_text`와 `hbs_rpc`의 코드, `src/fixtures/`, 다른 공개 시그니처는 바뀌지 않았다. 바뀐 파일에 CR이 없다.
- 한 일 (decisions.md 6절의 답 가운데 코드와 문서가 바뀌는 것):
  - **hbs_schema 코드**
    - `DecimalError`에 갈래 `DivisionByZero`를 더했다(6절 17의 (b)). 자리는 `Inexact` 다음, 골격 갈래 `NotInThisStage` 앞이다. 문서 주석: `DivisionByZero`는 "나누는 수가 0이다. `Inexact`가 아니다", `checked_div`는 "`other`가 0이면 `DivisionByZero`", `Overflow`는 (c)에 맞춰 "결과의 mantissa나 그리로 가는 도중의 값이 들어가지 않는다". `checked_div`의 본문은 그대로 골격이다(`NotInThisStage`).
    - `Copy`와 `Hash`를 더했다(6절 19): `EffectClass`, `Origin`, `Source`, `ClockName`, `InconclusiveReason`, `NotEvaluatedReason`, `SkipReason`, `Verdict`. `Verdict`가 품는 이유 셋이 모두 `Copy`가 되므로 `Verdict`도 조건을 채운다.
  - **hbs_schema 시험** (통합 113 → 115. 새 시험마다 잡는 변이):
    - `decimal::division_by_zero_is_an_error_of_its_own_and_not_inexact`: 갈래를 지우거나 이름을 바꾸면 컴파일되지 않는다. 손으로 쓴 같음이 그 갈래를 `Inexact`, `Overflow`, `TooPrecise`, `Syntax`와 같다고 하면 실패한다.
    - `label::a_verdict_is_a_key_with_its_reason_and_a_copy_is_the_same_verdict`: 판정 15개가 `HashSet`의 키 15개다. 이유를 보지 않고 낱말만 보는 `Hash`와 같음이면 키가 합쳐져 실패한다. `Copy`를 빼면 옮긴 뒤 다시 쓰는 줄이 컴파일되지 않는다.
    - `surface::the_listed_types_are_copied_hashed_and_ordered`에 위 여덟 타입의 `copied`, `hashed` 16줄: 파생을 빼면 컴파일되지 않는다.
  - **`hbs_schema.md`**
    - 1절 근거 표에 이 결정들의 줄 하나.
    - 2절 표면: `DecimalError`에 `DivisionByZero`, 라벨 여덟에 `// + Copy, Hash`.
    - 2절: 오류 열거 셋(`DecimalError`, `QuantityError`, `QuantityParseError`)에 `Display`가 없고(그래서 `std::error::Error`도 없고), 사용자가 보는 글은 계약 21의 `hbs_cli.md`가 표로 가지며 CLI가 오류 값을 거기에 대응시킨다는 문장(6절 5와 23).
    - 3.4절: `checked_div`의 오류 칸에 `DivisionByZero`. (c)의 규칙: 계산은 `i128`의 검사하는 연산이고, 도중의 값이 넘으면 결과가 들어가더라도 `Overflow`이며, 어느 입력이 걸리는지는 구현의 시험이 정하고 기준 파일은 그 경계에 기대지 않는다. `Overflow`와 `Inexact`의 뜻 문장, 0으로 나누기 문장, 예 `1 / 0` → `DivisionByZero`.
    - 4.4절: 양의 계산도 도중의 값이 넘으면 `Number(Overflow)`라는 한 문장(3.4절을 가리킨다).
    - 11절: "중간값이 넘으면 `Overflow`일 수 있다. 어느 쪽인지 정하지 않는다"를 3.4절의 규칙을 가리키는 글로 바꿨다. 호출자가 가정하면 안 되는 것("정확한 결과가 들어가면 언제나 성공한다")은 그대로다.
    - 12절: 오류 열거의 `Display` 행을 "오지 않는다(2절). 사용자가 보는 글은 `hbs_cli.md`"로.
  - **`hbs_text.md`**
    - 1절 근거 표에 줄 하나.
    - 2절: 오류 열거(`TextError`, `EditError`)의 `Display` 문장(6절 5). `hbs_schema.md`와 같은 글이다.
    - 4.4절 5번에 "바이트 셈은 저장된 되돌리기와 다시 하기의 스냅샷만 세고, 지금 스냅샷은 세지 않는다"(6절 3). 7번의 셈("지금 것 포함")을 5번과 같게 고쳤다. 그래서 5절의 "지금 스냅샷을 셈에 넣느냐에 따라 갈리는 경우는 정하지 않는다" 항목을 지웠다.
    - 7절: 줄을 옮기며 id를 지키는 편집은 "계약 13에 들지 않는다. 2단계의 편집기 계약(계약 28)과 함께 계약 13을 넓혀 정한다. 1단계에는 쓰는 쪽이 없다"(6절 4). `Display` 행을 둘로 나눴다(아래 달라진 곳 2).
  - **`hbs_rpc.md`**: 328줄의 "계약 47의 `hbs_testkit.md`"를 같은 폴더의 `hbs_testkit.md`로 가는 링크로 바꿨다(6절 15).
- 계획과 달라진 곳과 이유:
  1. **`VerdictKind`에는 `Hash`를 주지 않았다.** 6절 19의 목록에 없고 "Other derives stay as planned"다. 이미 `Copy`다. `Severity`, `Layer`도 그대로다.
  2. **`hbs_text.md` 7절의 `Display` 행을 둘로 나눴다.** 6절 5는 오류 열거만 말한다. 오류 열거의 행은 "오지 않는다"로 바꾸고, 오류가 아닌 타입(`ByteRange`, `Revision` 등)의 `Display`는 결정 밖이라 원래 글("정해진 것이 없다. 더하려면 출력의 정확한 글을 이 문서에 먼저 적는다")을 그 행에 남겼다. 2절의 "이 계약의 타입에는 `Display`와 `std::error::Error` 구현이 없다"도 그대로다.
  3. **`0 / 0`도 `DivisionByZero`라고 적었다.** "division by zero is its own error"를 나뉘는 수와 관계없이 나누는 수가 0인 모든 경우로 읽었다.
  4. **(c)를 4.4절에도 한 문장으로 적었다.** 4.4절의 "곱과 몫은 정확한 수로 따진다"가 도중의 값에 한도가 없다고 읽힐 수 있어서다. 양의 계산은 수의 계산이므로 같은 규칙이다.
  5. **포맷**: gate 앞에 `.\tools\cargo.ps1 fmt -p hbs_schema`를 돌렸고 label 시험의 체인 한 줄이 나뉘었다. gate는 한 번 돌렸고 처음부터 통과했다. gate 뒤에 고친 것은 없다.
- 확인하지 못한 것: `DivisionByZero`를 내는 동작. `checked_div`가 골격이라 시험이 없다. S1-2가 3.4절 표의 `1 / 0`으로 시험한다(문서 14절의 "표에 든 사례를 그대로 시험한다").
- 주도 세션에 넘길 요청 (행 a·b 보완. 둘 다 문서를 고치지 않고 적어만 둔다):
  25. **hbs_schema: factor가 0인 `Unit`으로의 `convert`.** 필드가 공개라 손으로 만들 수 있다. 문서는 이 경우를 적지 않는다. 결정대로 읽으면 `Number(DivisionByZero)`다(전에는 (b)의 읽기로 `Number(Inexact)`였다). S1-2가 이 문서만 읽으므로 4.4절 표에 적을지 정해 달라.
  26. **hbs_text: 지금 스냅샷을 빼고 세면 `undo`와 `redo`가 셈을 늘릴 수 있다.** 예: 되돌리기 쪽에 30 MiB와 5 MiB, 지금 스냅샷 50 MiB(셈 35 MiB)에서 `undo` 한 번이면 지금 것이 5 MiB, 셈이 30 + 50 = 80 MiB가 된다. 4.4절 6번("상한을 넘으면 가장 오래된 걸음부터 버린다")이 `undo`·`redo` 뒤에도 적용되는지, 되돌리기 쪽을 다 버려도 넘을 때 다시 하기 쪽에서 무엇이 "가장 오래된" 걸음인지, 다시 하기 스냅샷 하나가 `HISTORY_BYTES`보다 클 때(8번은 되돌리기만 말한다) 무엇이 남는지 문서가 적지 않는다.

### 행 c

- 커밋: `ecbbfda7e3da6f7046b0da5218bad0eabad84fba` (부모 `76c6d9edc11a4042cae08e648f2afeebafc5479f`, 경로 78개, 5596줄 추가 0줄 삭제). 작업 트리는 깨끗하다. 핵심 gate는 PASS다(아래 "gate 출력"). 머리의 commit을 이 커밋으로 바꿨다. 행 d~g가 남았다.
- 단위 하나(hbs_script)가 같은 worktree에 커밋하지 않고 써 두었고, 행을 닫는 에이전트가 다음을 했다.
  - 바뀐 경로 78개(수정 2, 새 파일 76)가 모두 행 c의 경로 안인 것을 `git status --porcelain -uall`로 확인했다. 그 경로는 `crates/hbs_script/src/**`, `crates/hbs_script/tests/**`, `fixtures/s1/project/tests/**`, `fixtures/s1/script/**`, `fixtures/s1/digests/tests.txt`, `docs/interfaces/hbs_script.md`다. 밖은 바뀌지 않았다.
  - 바뀐 파일 78개에서 CR은 `fixtures/s1/script/lossless/bom_crlf.hbt`(8개)와 `mixed_endings.hbt`(5개)에만 있고, UTF-8 BOM은 `bom_crlf.hbt`에만 있다. 계획 5장 규칙 5가 허용한 바이트 사례다. 사용자 경로가 든 파일은 없다(grep).
  - `tests.txt`의 여덟 값을 Git Bash의 `sha256sum -c`로 다시 확인했다. 모두 OK다.
  - 핵심 gate를 한 번 돌렸고 처음부터 PASS였다. 그래서 단위의 파일을 하나도 고치지 않았다. 통과한 작업 트리를 그대로 커밋했다.
- 단위가 한 일 (**hbs_script, 계약 15**): 골격이다.
  - 표면: `src/node.rs`, `condition.rs`, `kind.rs`, `parse.rs`, 그리고 `lib.rs`의 재수출. 공개 시그니처와 파생 trait은 계획 계약 15의 블록 그대로다(갈래 하나를 더한 것은 아래 달라진 곳 1).
  - 동작하는 것: 모든 타입(평범한 데이터), `ScriptKind::as_str`.
  - `NotInThisStage`: 계획 4장이 S로 적은 두 자리뿐이다. `parse`는 노드 없이 종류 `not-in-this-stage`인 error 진단 하나(범위 `0..0`)를 내고, `parse_condition`은 같은 진단을 `Err`로 낸다. 갈래는 `ScriptKind::NotInThisStage` 하나다.
  - fixture 코드(`src/fixtures/`의 `mod.rs`, `builder.rs`, `corpus.rs`):
    - `TEXT_<ID>` 13개(시나리오 8, 바이트 사례 5), `TEXT_DIGESTS_TESTS`, `DIAG_CASES: [DiagCase; 22]`, `diag_case(name)`
    - `document_<id>()`와 `script_<id>()` 12쌍: 시나리오 8, `no_final_newline`, `hangul_title`, `comments_and_blanks`, `primary_value`
    - `script_bom_crlf(document)`, `script_mixed_endings(document)`: 문서를 인자로 받는다(달라진 곳 5)
    - `digest_<id>()` 8개
    - `ScriptBuilder`, `condition(text, left, check)`, 값 도우미 `number`, `quantity`, `word`, `compare`, `in_range`, 원문 위치 `token(..)`, `line_id(..)`
    - 해석기를 부르지 않는다. `unwrap`과 `expect`가 없고, 틀린 선언은 fixture 이름을 적은 `panic!`이다. 공개 표면만 부르므로 S1-4가 지켜야 할 크레이트 안쪽 시그니처가 없다.
  - 데이터:
    - `fixtures/s1/project/tests/`: `.hbt` 8개(아래 표).
    - `fixtures/s1/digests/tests.txt`: 첫 줄 `hbs-digests 1`, 그다음 줄마다 `sha256:<hex>`, 공백 둘, 저장소 뿌리 기준 경로. 아래 표의 순서로 여덟 줄이다.
    - `fixtures/s1/script/lossless/`: `bom_crlf`(137바이트, BOM, 8줄 모두 CRLF), `mixed_endings`(200바이트, 줄바꿈이 차례로 CRLF, LF, LF, CRLF, LF, CRLF, LF, CRLF, CRLF, LF), `no_final_newline`(88바이트, 7번 줄에 줄바꿈 없음), `hangul_title`(175바이트), `comments_and_blanks`(426바이트).
    - `fixtures/s1/script/diag/`: 사례 22개의 `.hbt`와 `.diag`(44개). 종류마다 하나(16개: 계획 2.1절의 15종과 단위가 더한 `line_invalid`), 그리고 계획이 이름 붙인 `broken_head`, `later_keywords`, `vendor_action`, `bare_source`, `primary_value`, `number_forms`.
  - 테스트 파일의 바이트 성질 (뒤 행이 인용할 값). 여덟 파일 모두 LF, BOM 없음, 2칸 들여쓰기, 탭 없음, 줄 끝 공백 없음, 끝 줄바꿈 하나다. 줄은 1부터 세는 물리 줄이다.

    | id | 바이트 | 줄 | sha256 |
    |---|---|---|---|
    | pass | 352 | 14 | c47131d30694374a6d38dc6961e8ca7c109812a98edfc9d8ffea00d8eed8a53e |
    | fail_current | 349 | 14 | 66cf99ca6ebfdf8de40e57e477f62e12cc38f402433fd85a304e0214cdaab7f7 |
    | fail_teardown | 555 | 23 | efa591204a3fcf3ec7276b2a057c5e7a0571d28f95942f390c8da2954d1d9a91 |
    | limit_static | 108 | 5 | 32c87acebc5c31a8520e33ddc70800e8a895794a7fda15b256d2fdefaa5d5a8b |
    | foreign_setpoint | 133 | 7 | 67c28bf8bb38f461846a42437adc9edc86e3c2eb023493f5936bed1a77a9cffe |
    | nothing | 42 | 2 | 52d487fb407d0b6f81e8146b6d2e78e21352853ea4b31d180c4c530eac23a7f8 |
    | no_verdict | 144 | 9 | f58db699d50e4b9772a7039229f28206b4c6e326d81ffbf209bfc9053270b755 |
    | peer_faults | 683 | 33 | b208e109d5900befc2d7627974ac4252c00dad698df840ae5f7c4d1bedf5a572 |

    - **pass**(계획 1.3절의 글 그대로): 1 `uses`, 3 `test`, 4 `about`, 5 `setup`, 6 `main.set voltage=12V limit=2A`, 7 `main.on`, 8 `within 1 s`, 9 `expect main.current in 0.1 A .. 0.5 A`, 10 `always main.voltage in 11 V .. 13 V`, 11 `wait 100 ms`, 12 `expect main.output == on`, 13 `teardown`, 14 `main.off`.
    - **fail_current**: pass와 3번 줄(제목 `Power on draws high current`)과 9번 줄(`0.4 A .. 0.5 A`)만 다르다.
    - **fail_teardown**: 테스트 1은 3 `test Current is in range from the first sample`, 4 `setup`, 5 `main.set`, 6 `main.on`, 7 `within 1 s`, 8 `always main.current in 0.1 A .. 0.5 A`, 9 `teardown`, 10 `main.off`. 테스트 2는 12~23번 줄이고 pass의 3~14번 줄에서 제목만 `Power on draws nominal current after a failed test`로 바꿨다(15 set, 16 on, 17 within, 18 expect, 19 always, 20 wait, 21 expect, 22 teardown, 23 off).
    - **limit_static**: 3 `test Setpoint above the rail maximum is refused`, 4 `setup`, 5 `main.set voltage=20V limit=2A`. 본문과 teardown이 없다. 토큰 `20V`는 5번 줄 22칸, 바이트 `95..98`이다.
    - **foreign_setpoint**, **no_verdict**: 계획 1.3절의 글 그대로다.
    - **nothing**: 1 `uses supply main`, 2 `# This file has no test.`
    - **peer_faults**: 결함 하나에 테스트 하나이고 teardown이 없다. (테스트 줄/본문 줄): 3(4 setup, 5 set, 6 on) 끝의 safe `commanded` false와 확인 읽기 `on`, 8/9 `main.set` outcome `rejected`, 11/12 `main.set` outcome `failed`, 14/15 `main.set` 오류 `not_sent`, 17/18 `main.set` 오류 `rejected`, 20/21 `main.off` 오류 `outcome_unknown`, 23/24 `main.off` 오류 `io`, 26/27 `expect main.output == on` 모르는 origin, 29/30 같은 줄 타입에 맞지 않는 값, 32/33 같은 줄 `t`의 이른 쪽 경계 알 수 없음.
  - 시험: 통합 102(대상 `tests/hbs_script.rs` 하나, 모듈 폴더 10개: `support`, `surface`, `kind`, `skeleton`, `test_files`, `lossless`, `diag`, `builder`, `scripts`, `condition`), 단위 0, 문서 예 0. fixture를 부르는 코드는 `tests/`와 `src/fixtures/`에만 있다.
  - 설명 문서 `docs/interfaces/hbs_script.md`(15절).
  - 단위가 따로 한 확인:
    - `.\tools\cargo.ps1`로 fmt(`-p hbs_script`, 이어서 `--all '--' --check`), clippy(`--all-targets --all-features`, 기능 없는 `--lib`, gate 1차 패스의 `-F` 일곱을 더한 `--lib --all-features`), `test -p hbs_script --all-features --locked`(102 통과), 하류 7개 크레이트(`hbs_catalog`, `hbs_bench`, `hbs_plan`, `hbs_record`, `hbs_sim`, `hbs_engine`, `hbs_files`)의 `check --all-targets --all-features --locked`. 모두 통과.
    - 다이제스트: PowerShell `Get-FileHash -Algorithm SHA256 -LiteralPath fixtures/s1/project/tests/<id>.hbt`와 Git Bash `sha256sum`의 여덟 값이 같았다.
    - `.diag`의 바이트 위치와 칸: 손으로 정한 (줄, 종류, 범위가 덮는 글)에서, 그 글을 줄 안에서 찾기만 하는 버리는 스크립트(저장소 밖)로 셌다. `tests/diag/`가 같은 105항목을 Rust 표로 다시 손으로 적어 모든 `.diag`와 견주고, 줄과 칸을 `TextDocument::position`과 견준다.
    - 문서 규칙과 기준의 일치: 문서 3~7절을 그대로 옮긴 버리는 스크립트(저장소 밖, 제품 코드 아님)를 기준을 다 쓴 뒤에 돌렸다. `.diag` 22개를 바이트 그대로 다시 냈고, 부분집합 안의 파일 13개(시나리오 8, 바이트 사례 5)에서 진단 0개를 냈고, 손으로 쓴 노드 윤곽과 같았다. 기준 파일은 이 스크립트의 출력이 아니다.
    - 변이 24개를 하나씩 넣어 24개 모두 시험이 실패했다: 종류 이름 철자, 골격 진단의 심각도, `parse`가 진단 없이 빈 결과를 주는 것, 단위 범위 1바이트 밀림, 선언 안 한 나머지 허용, `finish`의 줄 덮음 확인 제거, `token`의 순번 밀림, 연산자 경계 확인 제거, 긴 토큰의 앞부분 허용, 다이제스트 한 자리, `nothing`의 단위, 노드 범위와 조건 범위에 주석 포함, `.diag`의 범위·칸·줄 추가·줄 삭제, `pass.hbt`의 줄 끝 공백, `bom_crlf`의 CRLF 하나를 LF로, 제목 앞부분만 견주기, mantissa 틀림, `tests.txt`의 공백 하나, 주석 들여쓰기, 줄 번호 틀림. 끝난 뒤 모든 파일이 원래 바이트로 돌아온 것을 다이제스트와 시험으로 확인했다.
    - 바뀐 경로의 Rust 글 리터럴에 이름 훑기의 낱말, 사용자 경로, 전송 필드 이름 16개가 없다(스크립트로 확인).
  - 단위 보고는 다른 곳에서 가져온 코드를 적지 않았다.
- 계획과 달라진 곳과 이유:
  - **행을 닫으며 고친 것: 없다.** gate가 처음부터 통과했다.
  - **단위에서:**
    1. **종류 `line-invalid`를 더했다**(`ScriptKind::LineInvalid`). 계획 2.1절에는 "아는 꼴로 시작했는데 나머지가 맞지 않는 줄"(`uses supply`, `wait`, `expect main.output ==`)의 종류가 없다. 계약은 깨진 줄에 진단이 정확히 하나라고 하므로, 종류 없이는 `parse`를 전체 함수로 적을 수 없다.
    2. **`child-not-allowed`를 "이 자리가 이 줄을 받지 않는다" 전부로 읽었다**(문서 4.4절의 표, 파일 깊이의 명령 포함). 설계 6.2절은 자식을 가질 수 없는 줄 아래의 줄만 말한다. 계획 2.2절의 계획기 표에 잘못 놓인 타입 있는 줄(테스트 안의 `uses`, `within` 아래의 명령)의 행이 없어서 구문 층이 막아야 한다.
    3. **`parse_condition`에 `#[expect(clippy::result_large_err, reason = ..)]`.** 계획의 시그니처 `Result<Condition, Diagnostic>` 그대로면 `-D warnings`에서 clippy가 실패한다(`Err`가 336바이트 이상). 시그니처를 지켰다. 행 b의 `DiagnosticData`와 같은 처리다.
    4. **`ScriptBuilder`는 줄 번호와 선언한 토큰의 순서로 범위를 찾는다.** 계획의 "줄 번호, 토큰 글, 몇 번째" 찾기가 아니다. 부분 문자열 찾기는 다른 토큰의 일부(`main.voltage` 안의 글자)를 잡기 때문이다. 빌더는 줄을 한 번 지나가며 선언한 토큰이 그 자리에 있는지 확인하고, `finish`는 문서의 노드 줄을 하나라도 빠뜨리면 `panic!`한다. 계획이 적은 방식의 찾기는 하류 fixture용 `token(fixture, document, line, text, occurrence)`로 따로 두었다. 행 b의 `TreeBuilder`(decisions.md 6절 21에서 수용)와 같은 방식이다.
    5. **CRLF와 BOM이 든 두 바이트 사례에는 `document_<id>()`가 없다.** `hbs_text::fixtures::document_lf`는 LF 글만 받고 `TextDocument::parse`는 골격이다. 그래서 `script_bom_crlf`와 `script_mixed_endings`는 문서를 인자로 받고, S1-4가 실제 바이트를 `parse`한 문서를 준다. 계약 시점의 시험은 BOM과 CR을 뺀 글로 선언만 확인한다.
    6. **계획의 fixture 목록에 없는 것을 더했다**: 바이트 사례의 스크립트 fixture, `script_primary_value`(계획의 "말뭉치 파일마다 토큰 글 확인"과 "typed"를 손으로 쓴 값으로 확인하려는 것), `DIAG_CASES`(사례 22개의 경로를 한 곳에), `TEXT_DIGESTS_TESTS`, `token`, `line_id`.
    7. **빌더의 판정 줄 도우미 이름은 `expect_line`, `always_line`이다.** `b.expect(..)`가 `Option::expect`로 읽히지 않게 했다.
    8. **설명 문서가 계획의 글자보다 더 정한 것 21가지**(문서 15절). 기준 `.diag`가 여기에 기댄다. 위 1, 2번 말고 무게 있는 것:
       - 조건 안의 뒤 계약 값 꼴은 `Err(not-supported-yet)`이고 `.hbt`에서는 `Unsupported(Form)`이다. 그래서 `Ok`인 `Condition`에는 `ValueExpr::Unsupported`가 없다.
       - 명령·`within`·`wait`의 `Unsupported` 값은 줄이 타입을 지키고, 진단은 첫 그런 값에 하나다.
       - 종류마다의 층과 범위(문서 7절의 표). 층은 "그 줄의 글만으로 정해지면 syntax, 다른 줄과의 관계면 structure"로 갈랐다.
       - `Node::range`는 마지막 토큰에서 끝난다. 제목은 내용 끝까지이고 줄 끝 공백이 든다.
       - 들여쓰기 단위는 주석 줄도 정한다(설계의 "첫 들여쓴 줄" 글자대로). `orphan_indent` 사례가 이 읽기를 고정한다.
       - `orphan-indent`와 `indent-jump`는 "없는 부모 깊이만큼 들여쓴 주석 줄이 사이에 있는가"로 가른다.
       - 깊이를 모르는 깨진 줄은 사슬의 가장 깊은 줄의 자식이다. "머리 아래"는 들여쓰기가 머리의 들여쓰기로 시작하고 더 긴 것이다. `Uninterpreted`는 머리의 자식으로 나란히 놓인다.
       - 줄 머리 탭의 둘째 줄부터는 진단 없는 `Broken`이다.
       - `version-unknown`, `title-duplicate`, `section-order`의 줄은 타입을 지킨다.
       - `uses`의 점 있는 타입 이름은 `Unsupported(Form)`이다(`Uses::type_name`이 `Name`이라서).
       - 연산자, `in`, `..`은 띄어진 토큰이어야 한다.
       - `.diag`의 `줄:칸`은 범위 시작의 위치다.
    9. **테스트 파일에서 단위가 정한 글**: `fail_current`·`fail_teardown`·`limit_static`의 제목, `nothing`의 주석, `limit_static`이 setup 한 줄뿐이라는 것, `peer_faults`의 테스트 열. 계획은 `peer_faults`의 테스트를 계약 18과 19의 저자가 정한다고 적었지만 파일이 이 행의 경로라서, 계획 1.3절의 요구 열 가지를 하나씩 겨냥해 썼다.
    10. **포맷**: `fmt -p hbs_script`를 돌리고 `fmt --all -- --check`로 전체를 확인했다. 남의 경로를 다시 쓰지 않으려는 것이다. gate의 `format` 단계도 통과했다.
    11. **시험은 전부 통합 시험이다.** `proptest`는 계약 시점에 쓰지 않는다(본문이 없다). 기능 없이 빌드하면 `compile_error!`가 이유를 말한다(행 a, b와 같다).
- 확인하지 못한 것 (단위 보고에서. gate가 닫은 것은 뺐다):
  - 단위가 "확인하지 못한 것"으로 적은 gate의 `paths`, `layers`(금지 API 훑기), `scans`, `dependencies`는 이 행의 gate가 통과했다. `include_str!`의 상대 경로(`../../../../fixtures/..`)도 gate의 `Compiled sources` 확인(dep-info의 파일이 `legacy/` 밖)을 지났다.
  - **fixture 경로 규칙, 전송 필드 키 꼴 훑기, 기능 없는 실행 파일 빌드는 돌지 않았다.** main의 S1-T1·S1-T2 도구(`b9396f5`, `2fc3dc3`, `f7447f5` 등)가 이 가지(base `93adee5`)에 없고, gate는 worktree의 `tools\`를 쓴다(`policy from D:\hbstudio-wt\n2\tools`). 행 a, b도 같다.
  - `parse`와 `parse_condition`의 동작. 본문이 골격이라 시험이 없다. 문서 3~8절은 S1-4의 몫이다. 버리는 스크립트의 일치는 "문서의 규칙이 기준과 모순되지 않는다"까지만 보인다.
  - `script_bom_crlf`와 `script_mixed_endings`를 실제 바이트(BOM, CR)의 문서에 대어 보지 못했다. `document_<id>()`가 그 바이트를 `TextDocument::parse`한 것과 같은지도 S1-1 뒤에야 확인된다.
  - 다이제스트 fixture가 `hbs_files::digest`와 같은지. 독립 도구 둘로만 확인했다(S1-7의 몫).
  - `peer_faults.hbt`의 테스트 열이 계약 18과 19의 대화록과 기록에 맞는지. 그 fixture가 아직 없다(행 e, f).
- 주도 세션에 넘길 요청 (행 c):
  27. **`hbs_script.md` 15절의 21가지 읽기의 확인.** 특히 다음이 기준 `.diag`와 표면에 닿는다: 새 종류 `line-invalid`(달라진 곳 1), `child-not-allowed`의 넓힌 뜻(2), 조건에는 `Unsupported` 값이 없다, 층과 범위의 표, 단위를 주석 줄도 정한다, orphan과 jump를 가르는 규칙, 나무 안의 자리와 나란한 `Uninterpreted`, 줄 머리 탭 둘째 줄부터는 진단 없는 `Broken`, 띄어진 연산자. 바뀌면 `.diag`와 문서가 함께 바뀐다.
  28. **`peer_faults.hbt`를 행 e·f(계약 18, 19)의 저자에게 넘겨 확인.** 테스트를 바꿔야 하면 이 행의 경로 넷이 함께 바뀐다: 파일, `tests.txt`, `digest_peer_faults()`, `script_peer_faults()`와 그 시험.
  29. **`limit_static`은 setup 한 줄뿐이다.** 계획 1.4절의 `limit_runtime`("the body of `limit_static`")은 이 한 동작이 거부되는 사례가 된다(본문 없음, teardown 없음). 본문과 teardown을 넣어 "거부 뒤 본문은 안 돌고 정리는 돈다"까지 보이게 하려면 행 d 앞에 정해야 다이제스트가 한 번만 바뀐다.
  30. **행 d·e의 저자에게 알릴 것.**
      - 조건 fixture: `hbs_script::fixtures::condition("output == off", &["output"], compare(CompareOp::Eq, word("off")))` 꼴이다. `tests/condition/`에 계획 1.2절의 조건 넷의 기대값이 바이트 위치까지 있다.
      - 원문 위치: `token(fixture, &document_<id>(), line, text, occurrence)`와 `line_id(..)`.
      - 다이제스트 파일의 줄 꼴: `sha256:<hex>`, 공백 둘, 저장소 뿌리 기준 경로. `types.txt`, `duts.txt`, `runs.txt`가 같은 꼴을 쓰면 `hbs_files`의 시험이 한 가지로 읽는다.
  31. **S1-4의 지시에 넣을 것**(`hbs_script.md` 13절에 적혀 있다):
      - `tests/skeleton/`의 둘을 동작의 시험으로 교체. `NotInThisStage`를 없앨 때 `tests/kind/`의 표와 `tests/diag/`의 한 시험도 함께 고친다.
      - 같음 시험 열둘과 바이트 사례 둘, `.diag` 22개의 바이트 같음.
      - 속성 시험은 `failure_persistence: None`.
      - `parse_condition`의 `expect` 표시 유지.
      - `Diagnostic::message`의 문구는 S1-4가 쓴다(계약 아님).
  32. **CRLF와 BOM 문서의 손 빌더가 `hbs_text::fixtures`에 없다.** 지금은 스크립트 fixture 둘이 문서를 인자로 받는다(달라진 곳 5). `document_bom_crlf()`를 원하면 계약 13의 fixture를 넓혀야 한다(행 c의 경로 밖).
  33. **`Keyword`와 `CompareOp`에는 철자 함수가 없다**(계획에 없다). 1단계에 쓰는 쪽이 없어 더하지 않았다. 필요하면 계약 변경이다.
  34. **설계 6.9절에 없는 종류 이름 14개**(`hbs_script.md` 7절)가 이 계약에서 고정된다. 계약 22의 오류 말뭉치에 합칠 때 설계 쪽을 맞춰야 한다(OD-27의 뒷일).
  35. **(행을 닫으며 본 것) 이 가지의 gate에는 main의 S1-T1·S1-T2 도구가 없다.** 위 "확인하지 못한 것"의 둘째 항목. 병합 전에 그 도구로 이 가지를 한 번 돌려야 fixture 경로 규칙과 전송 필드 키 꼴 훑기를 이 행의 코드가 지나는지 알 수 있다.

### 행 d

- 커밋: `99283028db681a41c339c7552994e34e73d2a251` (부모 `13386cc990ea3caa29ad369a412e51f4d8e3a0f4`, 경로 53개, 5446줄 추가 1줄 삭제). 작업 트리는 깨끗하다. 핵심 gate는 PASS다(아래 "gate 출력"). 머리의 commit을 이 커밋으로 바꿨다. 행 e~g가 남았다.
- main의 도구를 들인 커밋(`13386cc`, decisions.md 7절 35) 뒤에 처음 닫는 행이다. 범위 파일의 base는 `bfbb3e9`다.
  - 이 gate는 fixture 경로 규칙("fixture paths checked in 102 file(s)")과 전송 키 꼴 훑기("0 wire key names")를 돌렸다. 행 a~c의 코드도 이 두 단계를 함께 지났다.
  - 기본 기능으로 실행 파일을 빌드하는 단계는 `-Mode full`에만 있어 이 gate에서는 돌지 않았다.
- 단위 둘(hbs_catalog, hbs_bench_files)이 같은 worktree에 커밋하지 않고 써 두었고, 행을 닫는 에이전트가 다음을 했다.
  - 바뀐 경로 53개(수정 5, 새 파일 48)가 모두 행 d의 경로 안인 것을 `git status --porcelain -uall`로 확인했다. 그 경로는 다음과 같고, 밖은 바뀌지 않았다.
    - `crates/hbs_catalog/src/**`, `crates/hbs_catalog/tests/**`, `packs/std/**`, `fixtures/s1/digests/types.txt`, `docs/interfaces/hbs_catalog.md`
    - `crates/hbs_bench/src/**`, `crates/hbs_bench/tests/**`, `crates/hbs_files/src/**`, `crates/hbs_files/tests/**`, `fixtures/s1/project/duts/**`, `fixtures/s1/digests/duts.txt`, `docs/interfaces/hbs_bench.md`, `docs/interfaces/hbs_files.md`
  - 바뀐 파일 53개에 CR, UTF-8 BOM, 사용자 경로가 없다(Git Bash의 grep).
  - `types.txt`(1줄)와 `duts.txt`(4줄)의 값을 Git Bash의 `sha256sum -c`로 다시 확인했다. 다섯 모두 OK다.
  - 두 복호기의 철자와 층을 견줬다(bench 단위의 요청 6).
    - `hbs_bench.md` 6절이 "계약 17과 같은 철자"라고 적은 종류 열 개가 모두 `CatalogKind::as_str`에 같은 철자로 있다: `key-unknown`, `key-missing`, `value-type`, `schema-unknown`, `name-invalid`, `unit-missing`, `unit-unknown`, `dimension-mismatch`, `condition-invalid`, `operand-not-allowed`.
    - 이 열 개의 층도 `hbs_catalog.md` 5.2절의 표와 `hbs_bench.md` 6절의 표가 같다. `name-invalid`, `condition-invalid`, `unit-missing`, `unit-unknown`은 syntax이고, 나머지 여섯은 structure다.
  - 핵심 gate를 한 번 돌렸고 처음부터 PASS였다. 그래서 단위의 파일을 하나도 고치지 않았다. 통과한 작업 트리를 그대로 커밋했다.
  - 커밋 메시지를 한 번 다시 썼다(보고 전).
    - 처음 커밋(`eef7950460ddc2a4926c8df20a7c759062e8db9f`)의 메시지 맨 앞에 UTF-8 BOM이 들어갔다. PowerShell 5.1의 `Out-File -Encoding utf8`로 메시지 파일을 쓴 탓이다.
    - BOM 없는 같은 글로 `git commit --amend -F`를 해서 메시지만 바꿨다. 트리 해시가 같은 것을 확인했으므로 gate가 본 트리가 곧 커밋의 트리다.
    - 보고한 커밋은 위의 `9928302…` 하나다.
- 단위마다 한 일:
  - **hbs_catalog (계약 17)**: 골격이다.
    - 데이터: `packs/std/types/supply.type.toml`. 계획 1.2절의 내용 그대로이고 1411바이트, 71줄이다. ASCII, LF이고 BOM과 주석이 없다. 줄 순서는 설계 14장의 발췌를 따르고, 계획이 더한 키는 그 자리에 넣었다. `fixtures/s1/digests/types.txt`의 줄 꼴은 `tests.txt`와 같다(`hbs-digests 1`, 그다음 `sha256:cb7c4bada546b7e703405ff75895a9a0f3d8818925b07523965074bddc08eef7  packs/std/types/supply.type.toml`).
    - 표면: `src/model.rs`, `kind.rs`, `decode.rs`, `registry.rs`, 그리고 `lib.rs`의 재수출. `CatalogKind`는 갈래가 21개다(아래 달라진 곳 1).
    - 동작하는 것(시험 있음): `Registry::lookup`, `types`, `units`, `DeviceType::verb`, `DeviceType::reading`, `CatalogKind::as_str`.
    - `NotInThisStage`: 계획 4장이 S로 적은 두 자리뿐이다.
      - `decode_type`은 `value: None`과 진단 하나를 돌려준다. 진단은 종류 `not-in-this-stage`, error, structure, 범위 `0..0`이다.
      - `Registry::new`는 `Err(RegistryError::NotInThisStage)`를 돌려준다.
    - fixture(`src/fixtures/`의 `mod.rs`, `supply.rs`, `registry.rs`):
      - 값: `TEXT_SUPPLY_V1`, `tree_supply_v1()`, `supply_v1()`, `digest_supply_v1()`, `registry_std()`, `registry_two_majors()`, `registry_with_destructive()`, 그리고 계획에 없던 `TEXT_DIGESTS_TYPES`.
      - 트리는 `hbs_schema::fixtures::TreeBuilder`로 지었고, 조건은 `hbs_script::fixtures::condition(..)` 꼴로 지었다.
      - 해석기, 복호기, `parse_condition`은 부르지 않는다.
    - 시험: 통합 36(대상 `tests/hbs_catalog.rs` 하나, 모듈 `device_type`, `forms`, `kind`, `registry`, `skeleton`, `support`, `surface`, `type_file`), 단위 0, 문서 예 0.
    - 설명 문서 `docs/interfaces/hbs_catalog.md`(15절).
    - 단위가 따로 한 확인: `.\tools\cargo.ps1`로 다음을 돌렸고 모두 통과했다.
      - `fmt --all`
      - `clippy -p hbs_catalog --all-targets --all-features --locked '--' -D warnings`, 그리고 기능 없는 clippy
      - `test -p hbs_catalog --all-features --locked`(36 통과)
      - 다이제스트는 `Get-FileHash -Algorithm SHA256`과 `sha256sum`의 값이 같았다.
      - 자기 파일에 옛 낱말(`names.json`), 전송 필드 이름 16개(`limit_kind` 포함), 사용자 경로가 없는 것을 손으로 훑었다.
  - **hbs_bench, hbs_files (계약 16)**: 골격이다. 계획이 real로 적은 것은 본문이 있다.
    - 데이터: `fixtures/s1/project/duts/`의 `board_a.dut.toml`(172바이트, 13줄), `board_a.sim.toml`(123바이트, 4줄), `board_a_foreign.dut.toml`(188바이트, 13줄), `board_a_foreign.sim.toml`(170바이트, 8줄). 계획 1.2절 그대로이고 LF, BOM 없음이다. `fixtures/s1/digests/duts.txt`의 줄 꼴은 `tests.txt`와 같고, 위 순서로 네 줄이다.
    - hbs_bench 표면: `src/profile.rs`, `model.rs`, `kind.rs`, `decode.rs`, `lib.rs`.
      - 타입: `DutProfile`, `Rail`, `Role`, `LimitBinding`, `LimitLookup`, `SimModel`, `InitialState`, `Rule`, `RuleEffect`, `BenchKind`(`as_str` 포함, 갈래 17개).
      - 동작하는 것: `DutProfile::limit`, `BenchKind::as_str`.
      - `NotInThisStage`: 골격 복호기 둘(`decode_dut_profile`, `decode_sim_model`)이다. 각각 `value: None`과 종류 `not-in-this-stage`인 진단 하나를 낸다.
    - hbs_bench fixture(`src/fixtures/`의 `mod.rs`, `files.rs`, `models.rs`):
      - 데이터 쪽: `TEXT_*` 넷과 `TEXT_DIGESTS_DUTS`, `TreeBuilder`로 지은 `tree_*` 넷, `digest_*` 넷.
      - 모델 쪽: `dut_board_a`, `dut_board_a_foreign`, `sim_board_a`, `sim_board_a_foreign`, 그리고 처리 없는 사례의 `dut_no_feeds`, `dut_two_roles`.
    - hbs_files 표면: `src/codec.rs`, `input.rs`, `digests.rs`, `lib.rs`.
      - `TomlError`와 `parse_toml`(S).
      - `InputFile`, `InputError`, `read_input`, `resolve_sibling`, `profile_name_of`(셋 다 S).
      - 동작하는 것: `digest`, `registry_digest`, `run_input_digest`.
    - 시험:
      - hbs_bench 통합 42(대상 `tests/hbs_bench.rs`, 모듈 `files`, `trees`, `models`, `limit`, `kind`, `skeleton`, `surface`, `support`).
      - hbs_files 통합 18(대상 `tests/hbs_files.rs`, 모듈 `digests`, `fixture_files`, `skeleton`, `surface`).
      - 두 크레이트 모두 단위 0, 문서 예 0이다.
    - 설명 문서: `docs/interfaces/hbs_bench.md`(14절), `docs/interfaces/hbs_files.md`(13절).
    - 단위가 따로 한 확인: `.\tools\cargo.ps1`로 다음을 돌렸고 모두 통과했다.
      - `fmt --all`과 `fmt --all '--' --check`
      - clippy: 두 크레이트의 `--all-targets --all-features '--' -D warnings`, 기능 없는 `--lib`, gate 1차 패스의 `-F` 일곱을 더한 `--lib --all-features`
      - test: hbs_bench 42, hbs_files 18
      - 하류 7개 크레이트(`hbs_plan`, `hbs_record`, `hbs_sim`, `hbs_engine`, `hbs_simhost`, `hbs_cli`, `hbs_run_store`)의 `check --all-targets --all-features --locked`
    - 변이 16개를 하나씩 넣어 16개 모두 시험이 잡았다. 각각 끝난 뒤 원래 바이트로 되돌렸다. 넣은 변이:
      - 한계의 출처와 최소값, 없는 레일을 `NoSuchRole`로 답하기
      - `sim` 범위 1바이트 밀기, 레일 값, 끌어 쓰는 양, 조건의 scale, 시작 값
      - 다이제스트 한 자리, 종류 철자, 골격 진단의 층
      - 정렬 빼기, 대문자 16진수, LF 빼기와 CRLF, `sim` 줄을 둘로
    - 다이제스트 확인:
      - `Get-FileHash -Algorithm SHA256`과 Git Bash `sha256sum` 두 도구의 값이 같았다. `duts.txt`는 `sha256sum -c`로 다시 봤다.
      - hbs_files 시험의 기대값 9개도 두 도구로 계산했다. 해시한 글은 `hbs_files.md` 12절에 있다.
    - `toml_edit` 0.22.27의 기능 `parse`만으로 범위 규칙을 채울 수 있는지 버리는 탐침으로 봤다. 모자란 기능은 없었고 기능을 넓히지 않았다(decisions.md 5절).
      - 탐침은 `target\probe-s1c-d\` 아래에 있고 커밋하지 않았다. 규칙 4~7은 원문에서 맞춰 구했다.
      - 그렇게 구한 트리가 DUT 파일 넷의 트리 fixture와 모두 같았다.
      - BOM은 받고, 범위에 BOM의 바이트가 든다.
      - 겹친 키는 범위 `12..13`과 글로 거부된다.
      - 다섯째 차이를 새로 찾았다(아래 요청 43).
  - 두 단위 모두 다른 곳에서 가져온 코드를 적지 않았다.
- 계획과 달라진 곳과 이유:
  - **행을 닫으며 고친 것: 없다.** gate가 처음부터 통과했다(커밋 메시지의 BOM은 위에 적었다).
  - **hbs_catalog:**
    1. **종류를 더했다.** 그래서 `CatalogKind`는 갈래가 21개다. 근거는 OD-27이다.
       - 새 종류: `key-conflict`(서로 배제하는 키), `member-unknown`(`safe.verb`가 가리키는 동작이 없다).
       - 이웃 계약과 같은 실패에는 그 계약의 철자를 썼다: `operand-not-allowed`(계약 43, `when`의 피연산자 꼴), `name-invalid`, `schema-unknown`(선택 키 `schema`, OD-21), `unit-missing`, `dimension-mismatch`(시간이 아닌 `poll_period`, 계약 16).
       - 계획 3장의 목록만으로는 이런 경우에 이름을 붙일 수 없었다.
    2. **층을 계약 16에 맞췄다.** 같은 행의 `hbs_bench.md` 6절의 원칙과, 이름이 같은 종류의 층을 따랐다. 골격 진단의 층도 bench와 같이 structure다.
    3. **`registry_two_majors()`의 순서는 `[supply@2, supply@1]`이다.** 이렇게 해야 `Ambiguous`가 major 순서로 답하고 첫 일치를 고르지 않는다는 것을 시험할 수 있다.
    4. **`registry_with_destructive()`의 동작 이름은 `erase`다.** destructive이고, 인자가 없고, 쌍둥이 항목도 없다. 계획은 이름을 정하지 않았다.
    5. **레지스트리 fixture는 크레이트 안의 `Registry::assemble`(`#[cfg(feature = "fixtures")] pub(crate)`)로 짓는다.** 계획의 말은 "private fields"였다. 이렇게 하면 S1-5는 비공개 필드를 바꿀 수 있고 이 시그니처만 지키면 된다.
    6. **복호 규칙의 세부를 문서에 정했다.** S1-5가 문서만 읽고 구현하기 때문이다. 문서 15절에 21항목으로 모았다. 예:
       - `group` 키, `class = "event"`, 참거짓이 아닌 `per_channel`은 `not-supported-yet`이다.
       - 필수 키와 선택 키를 나눴다.
       - 읽기의 값 타입은 `unit`, `values`, `field` 가운데 정확히 하나에서 온다.
       - `poll_period`는 0보다 크고 ns의 정수배다.
       - 쌍둥이 식은 `{p}`면 인자, 상태 변수나 입력의 이름이면 변수, 그 밖이면 리터럴로 푼다.
       - `when`과 `otherwise`는 `value`와만 함께 쓴다.
       - 키나 값 하나에 진단은 하나이고, 진단이 꼬리를 물지 않는다.
       - 진단의 순서는 시작이 같은 경우까지 정했다.
    7. 포맷: 단위는 `fmt --all`을 다른 단위가 일하는 중에 돌렸다. 행을 닫을 때 바뀐 경로가 모두 행 d 안이었고 gate의 `format` 단계가 통과했으므로, 밖의 파일에 남은 영향은 없다.
  - **hbs_bench, hbs_files:**
    1. **`parse_toml`과 `read_input`을 동작하게 만들지 않았다(지시와 계획이 어긋난 곳).**
       - 단위 지시의 괄호는 "계획이 계약 때 동작한다고 적은 것: Tree 해석, 입력 읽기, 다이제스트"였다.
       - 계획 4장 계약 16은 `parse_toml`, `read_input`, `resolve_sibling`, `profile_name_of`를 `// S`로 적고, 다이제스트 셋만 real로 적는다. 계획 7.2절은 트리의 같음과 겹친 키 거부를 S1-7의 수용으로 둔다.
       - brief가 "계획이 규범"이라고 하므로 계획을 따랐다. 네 함수는 `NotInThisStage`를 돌려준다. 판정은 요청 41이다.
    2. **`BenchKind::as_str`를 더했다.** 계획의 블록에는 없다. 진단의 `kind`에 철자가 필요하고, `ScriptKind`와 같은 모양이다.
    3. **종류 `operand-not-allowed`를 더했다.** 모델의 `when`에서 왼쪽이 맨 이름인 조건에 쓴다. 계획 2.4절("문맥이 받지 않는 피연산자는 그 문맥의 진단")을 따랐고, 철자는 계약 17·43과 같다.
    4. **`LimitLookup`에 `#[expect(clippy::large_enum_variant, reason = ..)]`를 붙였다.** 계획 그대로면 `-D warnings`가 실패한다. 행 b의 `DiagnosticData`와 같은 처리다.
    5. **설명 문서를 둘로 나눴다**(`hbs_bench.md`, `hbs_files.md`). 계획 7.2절은 S1-7이 "`hbs_bench.md`(파일 부분)"을 읽는다고 적었다(요청 44).
    6. **계획이 정하지 않아 문서에 정한 것**: `hbs_bench.md` 14절에 17가지, `hbs_files.md` 13절에 11가지다. 주요한 것:
       - 종류마다의 심각도, 층, 범위.
       - 진단은 범위 시작 순서다. 시작이 같은 것끼리의 순서는 계약이 아니다(catalog 문서와 다르다, 요청 37).
       - 양으로 읽지 못한 글과 `after`의 `to_nanos` 실패는 `value-type`이다.
       - 시작 상태 값은 이름이면 낱말, 아니면 양이다.
       - `when`의 빈 배열은 언제나 참이다.
       - `draw`는 입력 키마다 효과 하나이고, `effect-missing`의 두 경우를 정했다.
       - 판이 붙은 역할 `type`은 `name-invalid`다.
       - `feeds`가 프로필에 없는 레일을 가리키면 `limit`은 `Unbound`다.
       - `resolve_sibling`이 거부하는 글: 빈 글, `\`, 맨 앞 `/`, `:`, 빈 조각.
       - `profile_name_of`의 끝맺음은 대소문자까지 같아야 한다.
       - 처리 없는 사례의 프로필 값: `board_no_feeds`, `board_two_roles`, `vaux` 5 V, 4.5~5.5 V, 1 A.
       - 외부 모델에서 `[initial.main]`이 규칙 앞에 있다.
    7. **`digest`는 직접 만든 16진수 글이 `Digest::new`를 통과하지 못하면 `unreachable!`이다.** 깨진 내부 불변식이라서다(ER-5).
- 확인하지 못한 것 (단위 보고에서. gate가 닫은 것은 뺐다):
  - 단위들이 "확인하지 못한 것"으로 적은 gate 단계(paths, layers, scans, fixture 경로 규칙, 전송 키 꼴 훑기)는 이 행의 gate가 통과했다.
  - `parse_toml(파일 바이트) == 트리 fixture`. 다섯 TOML 파일 모두 확인하지 못했다(`parse_toml`이 골격이다. S1-7의 몫이다).
    - 타입 파일은 `TreeBuilder`가 파일 전체를 받아들였고 `tests/forms`의 범위 검사가 통과한 것까지만 안다.
    - DUT 파일 넷은 bench 단위의 탐침이 같은 트리를 냈다. 탐침은 제품 코드가 아니다.
  - 복호기 셋(`decode_type`, `decode_dut_profile`, `decode_sim_model`)과 `hbs_files`의 S 넷의 동작. S1-5, S1-6, S1-7의 몫이다.
  - `types.txt`, `duts.txt`의 값과 `hbs_files::digest`의 대조, `runs.txt`의 다이제스트 대조. S1-7의 몫이다.
  - 기본 기능으로 실행 파일을 빌드하는 단계. full gate에만 있다.
- 주도 세션에 넘길 요청 (행 d):
  - hbs_catalog
    36. **`hbs_catalog.md` 15절의 21개 판단의 확인.** 특히 이 셋이다: 더한 종류의 이름(위 1), 그룹 키의 철자 `group`, 쌍둥이 식을 푸는 규칙.
    37. **두 복호기의 규칙 맞추기.**
        - 층은 지금 두 문서가 같다. 행을 닫으며 공유하는 열 종류에서 확인했다. 한쪽이 층을 바꾸면 다른 쪽도 함께 바꿔야 한다.
        - 시작이 같은 진단의 순서가 다르다. `hbs_catalog.md`는 순서를 정했고(갈래 순서), `hbs_bench.md` 6절은 "계약이 아니다"라고 적었다. 둘에 같은 규칙을 정해 달라.
    38. **설계 14장의 타입 파일 예에 계획 1.2절이 더한 키를 고쳐 넣기**(OD-3, decisions.md 4절의 설계 고침).
    39. **행 e(`hbs_plan`, `hbs_record`, `hbs_sim`)의 지시에 넣을 것.**
        - 처리 없는 사례 `effect_refused`의 동작은 `main.erase`다(`registry_with_destructive()`).
        - `registry_two_majors()`의 `types()` 순서는 v2, v1이다.
        - `SafeState::confirm`의 범위는 문자열 안의 위치다.
    40. **S1-5의 지시에 넣을 것.** `Registry::assemble`의 시그니처 유지(위 5). `tests/skeleton/`을 동작의 시험으로 바꿀 것. `NotInThisStage`를 없앨 때 `tests/kind/`의 표도 함께 고칠 것. 이 행의 catalog 단위 보고에는 이 항목이 따로 없다. 행 a~c에서 한 요청과 같은 모양으로 행을 닫으며 더했다.
  - hbs_bench, hbs_files
    41. **위 1의 판정.** `parse_toml`과 `read_input`을 계획대로 S로 둘지, 단위 지시의 괄호대로 지금 동작하게 할지 정해 달라. 동작하게 하면 S1-7의 몫이 바뀐다.
    42. **두 문서의 "정한 것" 표 확인.** 특히 `operand-not-allowed`를 더한 것, 층의 구분, `value-type`의 넓은 뜻, 빈 `when`, 시작 값의 규칙, `resolve_sibling`의 거부 목록이다.
    43. **다섯째 범위 차이.** 부모로만 있던 표가 나중에 자기 머리를 얻는 경우다(`[a.x]`, `[b]`, `[a.y]`, `[a]`).
        - `toml_edit`의 자료로는 순서가 `b, a`이고 `a`의 키 범위가 `17..18`이다.
        - `hbs_schema.md` 10절은 순서 `a, b`, 키 범위 `1..2`로 적었다(decisions.md 6절 17이 확인한 (j)의 읽기).
        - 앞 머리의 글에서 맞춰 구할 수 있으므로 기능의 문제는 아니다. `hbs_files.md` 3.3절에 적었다.
        - 지금 규칙을 두고 S1-7이 원문에서 구할지, 계약 14의 읽기를 바꿀지 정해 달라. 바꾸면 행 b의 `TreeBuilder`도 바뀐다. S1-7 시작 전에 정해야 한다.
        - 점 키가 든 인라인 표의 부모가 범위를 갖지 않는 것은 규칙 5와 같은 처리다.
    44. **S1-7의 지시에 `hbs_files.md`를 넣기.** 계획 7.2절은 "`hbs_bench.md`(파일 부분)"이라고 적었다.
    45. **S1-6, S1-7의 지시에 넣을 것.**
        - `tests/skeleton/`을 동작의 시험으로 바꾼다. 갈래를 없앨 때 `tests/kind/`의 표도 함께 고친다.
        - `LimitLookup`의 `expect` 표시를 유지한다.
        - 속성 시험은 `failure_persistence: None`으로 돌린다.
  - 행을 닫으며 본 것
    46. bench 단위의 탐침 폴더 `target\probe-s1c-d\`는 지우지 않고 두었다. `target\` 아래라 커밋되지 않는다.

### 계약 13 보완

- 커밋: `692cea276a1ba8258af5faeb418a4c8e6b0f3f14` (부모 `99283028db681a41c339c7552994e34e73d2a251`, 경로 5개, 77줄 추가 17줄 삭제). 작업 트리는 깨끗하다. 핵심 gate는 PASS다(아래 "gate 출력"). 머리의 commit을 이 커밋으로 바꿨다. 행 e~g가 남았다.
- 바뀐 경로는 모두 이 행의 경로 안이다.
  - `crates/hbs_text/src/buffer.rs`, `crates/hbs_text/tests/buffer/mod.rs`, `crates/hbs_text/tests/surface/mod.rs`
  - `docs/interfaces/hbs_text.md`, `docs/interfaces/hbs_schema.md`
  - fixture(`crates/hbs_text/src/fixtures/`, `fixtures/`), `hbs_schema`의 코드, 매니페스트는 바뀌지 않았다. 바뀐 파일에 CR이 없다.
- 한 일:
  1. **`TextBuffer::apply_merged`** (S1-CG 계획 GD-11과 3.7절, S1-CG decisions.md 2절 2번, S1-C decisions.md 7절 끝)
     - 코드: `src/buffer.rs`에 `pub fn apply_merged(&mut self, patches: &[Patch]) -> Result<EditOutcome, EditError>`를 더했다.
       - 본문은 `apply`와 같은 골격 자리다: `Err(EditError::NotInThisStage)`. 인자와 결과의 타입은 `apply`와 같다.
       - 문서 주석: `apply`와 같되 다음 `undo`가 되돌릴 걸음에 합쳐지고, 합칠 걸음이 없으면(`can_undo()`가 false) `apply`다.
       - `TextBuffer`의 문서 주석("모든 편집이 `apply`를 지난다")에 `apply_merged`를 더했다. `HISTORY_BYTES`의 문서 주석에 "저장된 되돌리기·다시 하기 스냅샷만 센다, 확인하는 때와 순서는 설명 문서 4.4절"을 더했다.
     - 시험 (통합 26 → 27. 새 시험이나 바뀐 시험마다 잡는 변이):
       - `buffer::the_edit_calls_answer_with_the_stage_error_and_leave_the_buffer_as_it_was`에 `apply_merged` 줄을 더했다. `apply_merged`가 골격 오류가 아닌 값(`Ok`나 다른 갈래)을 돌려주거나, 오류를 돌려주면서 스냅샷·판·`can_undo`·`can_redo`를 바꾸면 실패한다. `apply` 줄은 패치를 빌려 주게(`std::slice::from_ref`) 바꿨다. 확인하는 것은 같다.
       - `surface::the_edit_calls_have_their_listed_signatures`(새): 네 편집 호출(`apply`, `apply_merged`, `undo`, `redo`)을 계약의 함수 포인터 타입에 묶는다. `apply_merged`가 없어지거나, 인자(`&[Patch]`)나 결과(`Result<EditOutcome, EditError>`)가 `apply`와 달라지면 컴파일되지 않는다. 모듈 주석을 "trait과 편집 호출의 시그니처"로 고쳤다.
     - `hbs_text.md`:
       - 1절 근거 표에 두 줄(GD-11과 그 결정, 요청 26의 답).
       - 2절: 표면에 `apply_merged`, 타입 표의 `TextBuffer` 칸에 4.7절, 골격 표의 오른쪽 칸에 `apply_merged`.
       - 4.2절 3번: `apply_merged`에서는 한 호출의 패치 전부가 함께 합칠 걸음에 든다. 이 절의 다른 번호는 `apply_merged`에도 그대로다.
       - 4.4절 1, 2, 4번: 걸음을 시작하는 편집, 다시 하기를 비우는 편집, 판을 올리는 편집에 `apply_merged`를 더했다.
       - 새 4.7절 "합치는 편집" 1~8번: 합칠 걸음의 정의(다음 `undo`가 되돌릴 걸음, 없으면 `apply`), 타입·패치·id 규칙은 `apply`와 같음, 바이트가 같은 호출, 판과 다시 하기 버리기, 합친 뒤 `undo` 한 번이 합쳐진 변경 전체를 되돌림(그 걸음이 시작되기 전의 스냅샷과 id로, 중간 스냅샷은 없음, 그 뒤의 `redo`는 합친 끝으로), 걸음 수와 바이트 셈(합칠 걸음이 있으면 늘지 않고 버려진 다시 하기만큼 준다, 그래서 상한 때문에 걸음을 버리지 않는다), `undo`·`redo` 뒤의 합치기, 오류면 버퍼가 그대로.
       - 5절 세 줄: `apply_merged`가 합쳐도 되는 변경인지 가린다, 합친 걸음 안의 중간 스냅샷으로 돌아갈 수 있다, `undo`와 `redo`는 걸음을 버리지 않는다.
       - 6절 한 줄(옛 핵에는 묶기가 없었다), 7절(`apply_merged`의 본문은 S1-1), 9절 두 줄(S1-1이 `undo`·`redo` 뒤의 상한과 합치는 편집을 시험한다).
  2. **이력 바이트 상한의 규칙** (decisions.md 7절 26). `hbs_text.md` 4.4절의 옛 6~8번을 6~10번으로 바꿨다.
     - 6번: 상한은 `apply`, `apply_merged`, `undo`, `redo` 뒤마다 확인한다. 지금 스냅샷을 세지 않으므로 `undo`와 `redo`도 셈을 늘릴 수 있다.
     - 7번: 걸음 수가 넘으면 가장 오래된 걸음부터 버린다.
     - 8번: 바이트가 넘는 동안 되돌리기 쪽을 가장 오래된 것부터, 그것이 다하면 다시 하기 쪽을 지금 상태에서 가장 먼 것부터 버린다. 요청 26의 예(30 MiB, 5 MiB, 지금 50 MiB에서 `undo`)를 이 순서로 푼 것을 예로 붙였다.
     - 9번: 혼자서 `HISTORY_BYTES`를 넘는 스냅샷은 저장하지 않고 그것을 쥘 걸음은 생기지 않는다. 그런 편집 뒤에 `can_undo()`는 false다.
     - 10번: 버린 걸음은 되돌릴 수 없고, 2번과 7~9번 밖에서는 버리지 않는다.
     - `Exhausted`의 문장은 9번에서 11번이 됐다.
  3. **`hbs_schema.md` 4.4절** (decisions.md 7절 25).
     - 표의 `convert(to)` 오류 칸에 "`to.factor`가 0이면 `Number(DivisionByZero)`"를 넣었다.
     - 표 아래에 한 문장을 더했다: 제품 단위 표에는 없지만 필드가 공개라 손으로 만들 수 있고, 그런 단위로 `convert`하면 `Number(DivisionByZero)`이며 `Number(Inexact)`가 아니다.
     - 1절 근거 표에 한 줄.
- 계획과 달라진 곳과 이유:
  1. **"가장 새 이력 걸음"을 "다음 `undo`가 되돌릴 걸음"으로 적었다**(4.7절 1번, 7번).
     - 그래서 `undo` 뒤의 `apply_merged`는 방금 되돌린 걸음이 아니라 그 앞 걸음에 합쳐진다. 되돌린 걸음은 다시 하기 쪽과 함께 버려진다. `redo` 뒤에는 방금 다시 한 걸음에 합쳐진다.
     - 다시 하기 쪽 걸음에 합친다고 읽으면 지금 상태가 그 걸음 앞이라 "합친 뒤 `undo` 한 번이 합쳐진 변경 전체를 되돌린다"가 서지 않는다.
     - 계약 45의 작업공간은 `undo`, `redo`, 저장 시작 뒤에는 합치지 않는다(S1-CG 계획 3.7절 "Edit"). 그래서 그쪽 동작은 이 정의로 바뀌지 않는다. 이 크레이트는 합칠지 가리지 않는다고 5절에 적었다.
  2. **혼자 넘는 스냅샷(26의 3)의 결과를 `undo`와 `redo`까지 적었다**(4.4절 9번의 둘째와 셋째 항목). 결정은 편집 뒤의 `can_undo`만 적는다.
     - 이렇게 적었다: `undo`와 `redo`는 한 걸음씩만 가므로, 저장하지 않는 스냅샷 너머의 같은 쪽 걸음에는 갈 수 없어 남지 않는다. `undo`가 떠나는 스냅샷이면 `can_redo()`가 false이고, `redo`가 떠나는 스냅샷이면 `can_undo()`가 false다.
     - 또 저장하지 않는 스냅샷은 셈에 들지 않으므로, 그 때문에 반대쪽 걸음을 버리지 않는다고 적었다.
     - 반대 읽기도 있다: 그 스냅샷을 셈에 넣고 26의 2 순서로 되돌리기 쪽부터 버린 뒤 그것까지 버리는 읽기다. 이 읽기는 "never stored"와 맞지 않고, 큰 문서에서 `undo` 한 번에 되돌리기 쪽 전부를 잃는다. 편집의 경우는 두 읽기의 결과가 같다(결정의 "`can_undo` is false"). 아래 요청 47.
  3. **걸음 수 상한의 순서에 이유를 붙였다**(4.4절 7번).
     - 옛 6번의 "가장 오래된 걸음부터"를 그대로 두었다.
     - 거기에 "걸음 수는 걸음을 새로 만드는 편집 뒤에만 늘고, 그때 다시 하기는 비어 있으므로 되돌리기 쪽의 가장 오래된 것"을 붙였다. 결정 26은 바이트만 말하므로 새 규칙이 아니고 옛 규칙에서 나온 것이다.
  4. **4.7절을 4.6절 뒤에 두었다.**
     - 4.4절 뒤에 넣으면 4.5, 4.6절의 번호가 바뀐다. 그런데 `hbs_script.md` 477줄이 `hbs_text.md` 4.6절을 가리키고, 그 파일은 이 행의 경로 밖이다.
     - 4.4절 안의 번호는 바뀌었다(9 → 11). 그 번호를 가리키는 곳은 이 문서 안뿐이고 함께 고쳤다(5절, 4.7절 8번).
  5. **`hbs_schema.md`에 `checked_add`, `checked_sub`도 적었다.** 두 함수는 `other`를 `self`의 단위로 `convert`한다(표). 그래서 `self`의 `factor`가 0이면 같은 오류다. 이것은 표에서 바로 나오는 것이고 새 규칙이 아니다.
  6. **9절에 S1-1이 시험할 두 줄을 더했다.** 상한의 시험이 `undo`·`redo` 뒤도 다루는 것, 합치는 편집의 속성 시험이다. 계약 13의 수용(ACC-1.1)이 이력 상한을 이미 들고 있으므로, 새 보장의 시험 자리를 적었다.
  7. **포맷**: `.\tools\cargo.ps1 fmt -p hbs_text`가 `buffer` 시험의 `assert_eq!` 한 줄을 나눴다. 그 뒤에 gate를 한 번 돌렸고 처음부터 통과했다. gate 뒤에 고친 것은 없다.
- 확인하지 못한 것: `apply_merged`와 상한 규칙의 동작. 본문이 골격이라 동작의 시험이 없다. S1-1의 몫이다.
- 주도 세션에 넘길 요청 (계약 13 보완):
  47. **`hbs_text.md` 4.4절 9번과 4.7절의 읽기 확인.** 위 달라진 곳 1, 2다.
      - 합칠 걸음은 다음 `undo`가 되돌릴 걸음이다. `undo` 뒤에는 그 앞 걸음에 합쳐진다.
      - 혼자 넘는 스냅샷을 `undo`·`redo`가 떠날 때는 그 너머의 같은 쪽 걸음이 없어진다. 반대쪽 걸음은 그 때문에 버리지 않는다.
  48. **`hbs_schema.md` 4.4절: 차원이 다르면서 `to.factor`가 0일 때 어느 오류가 오는지 적혀 있지 않다**(`DimensionMismatch`와 `Number(DivisionByZero)`). 4.3절은 해석 오류의 순서를 적지만 4.4절은 순서를 적지 않는다. 지시가 4.4절의 한 문장이어서 정하지 않고 두었다. 정할지, 11절에 "가정하면 안 되는 것"으로 둘지 정해 달라.
  49. **S1-1의 지시에 넣을 것.** `apply_merged`의 본문, 4.4절 6~10번(`undo`·`redo` 뒤의 확인과 버리는 순서), 4.7절의 시험. 골격 시험 둘 가운데 `tests/buffer/`의 것은 `apply_merged`도 함께 동작의 시험으로 바꾼다. `tests/surface/`의 시그니처 시험은 그대로 둔다.
  50. **S1-CGb의 지시.** S1-CG 계획 3.7절의 "Dependency on contract 13" 문단("The skeleton of contract 13 ... has `apply`, `undo` and `redo` only")은 이 행 뒤에 맞지 않는다. 계약 45 문서를 쓸 때 이 계약의 4.7절을 가리키게 해 달라.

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

### 행 a·b 보완

커밋 `76c6d9edc11a4042cae08e648f2afeebafc5479f`의 내용(커밋 직전 작업 트리. gate 뒤에 고친 것이 없다)에서 한 번 돌렸다. `.\ops\env.ps1`은 `release: 1.98.1, host: x86_64-pc-windows-msvc`를 냈다. 아래는 `[gate]` 줄이다.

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

- 시험 단계의 결과: `hbs_schema` 통합 115(행 b의 113에 2), 문서 예 1, 단위 0. `hbs_rpc` 단위 23, contract 6, mcp 14, transport 39. `hbs_testkit` 단위 17, 통합 24. `hbs_text` 단위 8, 통합 26, 문서 예 2. 나머지 크레이트는 시험이 0개다. 실패와 `ignored`는 없다.
- 바뀐 경로 수(110)와 `NotInThisStage` 수(43)는 행 b와 같다. 이 커밋의 여덟 경로는 이미 base 이후 바뀐 경로였고, 새 시험은 그 이름을 쓰지 않는다.

### 행 c

커밋 `ecbbfda7e3da6f7046b0da5218bad0eabad84fba`의 내용(커밋 직전 작업 트리. gate 뒤에 고친 것이 없다)에서 한 번 돌렸다. `.\ops\env.ps1`은 `release: 1.98.1, host: x86_64-pc-windows-msvc`를 냈다. 아래는 `[gate]` 줄이다.

```
[gate] START inputs
[gate] mode=core tree=D:\hbstudio-wt\n2 scope=D:\hbstudio-wt\coord\packages\S1-C\scope.txt base=93adee5b03bc4b2daf8a8d2a5d3e7d6b7b0df4bc; 186 changed path(s)
[gate] policy from D:\hbstudio-wt\n2\tools; build slots in D:\hbstudio\.git\hbs-build-tokens
[gate] START toolchain
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc
[gate] START paths
[gate] Paths: 186 changed path(s) authorized (committed since base, index, working tree, untracked)
[gate] START format
[gate] START layers
[gate] Layers: 18 workspace crate(s) checked against the policy; API rules applied to 18 crate(s)
[gate] START scans
[gate] Scans: 333 files outside legacy/ (333 text, 0 binary and not read, 0 unreadable); 16 banned terms; 16 wire field names; stage-stub marker NotInThisStage found 52 time(s)
[gate] START dependencies
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features; 636 external packages before target filtering
[gate] Selection: owners of changed files [hbs_bench, hbs_catalog, hbs_cli, hbs_engine, hbs_files, hbs_plan, hbs_record, hbs_rpc, hbs_run_store, hbs_schema, hbs_script, hbs_sim, hbs_simhost, hbs_testkit, hbs_text, hbs_wire]; crate entries []
[gate] Note: workspace-wide files changed (Cargo.lock, Cargo.toml); core mode still checks only the selection; the full gate covers the rest
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 383 file(s) from 43 dep-info file(s); none under legacy/, every .rs file scanned
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

- 시험 단계의 결과: `hbs_script` 통합 102, 단위 0, 문서 예 0. `hbs_schema` 통합 115, 문서 예 1, 단위 0. `hbs_rpc` 단위 23, contract 6, mcp 14, transport 39. `hbs_testkit` 단위 17, 통합 24. `hbs_text` 단위 8, 통합 26, 문서 예 2. 나머지 크레이트는 시험이 0개다. 실패와 `ignored`는 없다.
- 바뀐 경로 186개 = 행 a·b 보완까지의 110개 + 이 행의 새 파일 76개(수정한 두 파일 `lib.rs`, `fixtures/mod.rs`는 이미 뼈대에서 바뀐 경로였다).
- `NotInThisStage` 52번의 내역: 행 a·b 보완까지의 43번에 `hbs_script`의 9번이 더해졌다. `src/kind.rs` 3번(갈래, `as_str`의 철자, 골격 진단을 만드는 `stage_stub`), `tests` 6번(`tests/skeleton/mod.rs` 2, `tests/kind/mod.rs` 2, `tests/diag/mod.rs` 2: 골격의 S 자리와 철자 표를 확인하는 곳).

### 행 d

커밋 `99283028db681a41c339c7552994e34e73d2a251`의 트리(커밋 직전 작업 트리. gate 뒤에 고친 파일이 없고, 메시지만 바꾼 다시 쓰기 뒤에도 트리 해시가 같다)에서 한 번 돌렸다. `.\ops\env.ps1`은 `release: 1.98.1, host: x86_64-pc-windows-msvc`를 냈다. 아래는 `[gate]` 줄이다.

```
[gate] START inputs
[gate] mode=core tree=D:\hbstudio-wt\n2 scope=D:\hbstudio-wt\coord\packages\S1-C\scope.txt base=bfbb3e97dad3ec9cc40bad7d50e0b8c03e780c2c; 234 changed path(s)
[gate] policy from D:\hbstudio-wt\n2\tools; build slots in D:\hbstudio\.git\hbs-build-tokens
[gate] START toolchain
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc
[gate] START paths
[gate] Paths: 234 changed path(s) authorized (committed since base, index, working tree, untracked)
[gate] START format
[gate] START layers
[gate] Layers: 18 workspace crate(s) checked against the policy; API rules applied to 18 crate(s); fixture paths checked in 102 file(s) outside tests/ and src/fixtures/
[gate] START scans
[gate] Scans: 382 files outside legacy/ (382 text, 0 binary and not read, 0 unreadable); 16 banned terms; 16 wire field names and 0 wire key names (as keys also allowed in hbs_rpc); stage-stub marker NotInThisStage found 86 time(s)
[gate] START dependencies
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features; 636 external packages before target filtering
[gate] Selection: owners of changed files [hbs_bench, hbs_catalog, hbs_cli, hbs_engine, hbs_files, hbs_plan, hbs_record, hbs_rpc, hbs_run_store, hbs_schema, hbs_script, hbs_sim, hbs_simhost, hbs_testkit, hbs_text, hbs_wire]; crate entries []
[gate] Note: workspace-wide files changed (Cargo.lock, Cargo.toml); core mode still checks only the selection; the full gate covers the rest
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 456 file(s) from 46 dep-info file(s); none under legacy/, every .rs file scanned
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

- 시험 단계의 결과:
  - 이 행: `hbs_catalog` 통합 36, `hbs_bench` 통합 42, `hbs_files` 통합 18. 셋 다 단위 0, 문서 예 0이다.
  - 앞 행: `hbs_script` 통합 102, `hbs_schema` 통합 115와 문서 예 1, `hbs_rpc` 단위 23·contract 6·mcp 14·transport 39, `hbs_testkit` 단위 17·통합 24, `hbs_text` 단위 8·통합 26·문서 예 2.
  - 나머지 크레이트는 시험이 0개다. 실패와 `ignored`는 없다.
- 바뀐 경로 234개는 새 base `bfbb3e9`(main의 도구를 들인 뒤 decisions.md 7절 35로 옮긴 base) 기준이다. 행 c까지와 수를 바로 견줄 수 없다. 이 행의 커밋이 더한 경로는 53개다.
- `NotInThisStage` 86번의 내역: 행 c까지의 52번에 이 행의 34번이 더해졌다.
  - `hbs_catalog` 10번: `src/kind.rs` 3(갈래, `as_str`의 철자, `stage_stub`), `src/registry.rs` 2(`RegistryError`의 갈래와 `Registry::new`), `tests/kind/mod.rs` 2, `tests/skeleton/mod.rs` 3.
  - `hbs_bench` 8번: `src/kind.rs` 3, `tests/kind/mod.rs` 4, `tests/skeleton/mod.rs` 1.
  - `hbs_files` 16번: `src/codec.rs` 3(`TomlError`의 갈래, `parse_toml`의 본문과 문서 주석), `src/input.rs` 7(`InputError`의 갈래, S 셋의 본문과 문서 주석), `tests/skeleton/mod.rs` 6.
  - 복호기 셋(`hbs_catalog`과 `hbs_bench`의 `decode.rs`)은 `stage_stub`을 불러 이름을 직접 쓰지 않는다.

### 계약 13 보완

커밋 `692cea276a1ba8258af5faeb418a4c8e6b0f3f14`의 트리(커밋 직전 작업 트리. gate 뒤에 고친 파일이 없다)에서 한 번 돌렸다. `.\ops\env.ps1`은 `release: 1.98.1, host: x86_64-pc-windows-msvc`를 냈다. 아래는 `[gate]` 줄이다.

```
[gate] START inputs
[gate] mode=core tree=D:\hbstudio-wt\n2 scope=D:\hbstudio-wt\coord\packages\S1-C\scope.txt base=bfbb3e97dad3ec9cc40bad7d50e0b8c03e780c2c; 234 changed path(s)
[gate] policy from D:\hbstudio-wt\n2\tools; build slots in D:\hbstudio\.git\hbs-build-tokens
[gate] START toolchain
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc
[gate] START paths
[gate] Paths: 234 changed path(s) authorized (committed since base, index, working tree, untracked)
[gate] START format
[gate] START layers
[gate] Layers: 18 workspace crate(s) checked against the policy; API rules applied to 18 crate(s); fixture paths checked in 102 file(s) outside tests/ and src/fixtures/
[gate] START scans
[gate] Scans: 382 files outside legacy/ (382 text, 0 binary and not read, 0 unreadable); 16 banned terms; 16 wire field names and 0 wire key names (as keys also allowed in hbs_rpc); stage-stub marker NotInThisStage found 88 time(s)
[gate] START dependencies
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features; 636 external packages before target filtering
[gate] Selection: owners of changed files [hbs_bench, hbs_catalog, hbs_cli, hbs_engine, hbs_files, hbs_plan, hbs_record, hbs_rpc, hbs_run_store, hbs_schema, hbs_script, hbs_sim, hbs_simhost, hbs_testkit, hbs_text, hbs_wire]; crate entries []
[gate] Note: workspace-wide files changed (Cargo.lock, Cargo.toml); core mode still checks only the selection; the full gate covers the rest
[gate] START clippy
[gate] Clippy pass: non-test targets, unwrap family forbidden
[gate] Clippy pass: all targets
[gate] Compiled sources: 456 file(s) from 46 dep-info file(s); none under legacy/, every .rs file scanned
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

- 시험 단계의 결과:
  - 이 행: `hbs_text` 통합 27(행 a의 26에 `surface::the_edit_calls_have_their_listed_signatures` 하나), 단위 8, 문서 예 2.
  - 앞 행: `hbs_catalog` 통합 36, `hbs_bench` 통합 42, `hbs_files` 통합 18, `hbs_script` 통합 102, `hbs_schema` 통합 115와 문서 예 1, `hbs_rpc` 단위 23·contract 6·mcp 14·transport 39, `hbs_testkit` 단위 17·통합 24.
  - 나머지 크레이트는 시험이 0개다. 실패와 `ignored`는 없다.
- 바뀐 경로 234개는 행 d와 같다(base `bfbb3e9`). 이 행이 바꾼 5개는 모두 이미 바뀐 경로였다.
- `NotInThisStage` 88번의 내역: 행 d까지의 86번에 이 행의 2번이 더해졌다. `hbs_text`의 `src/buffer.rs`(`apply_merged`의 본문) 1, `tests/buffer/mod.rs`(그 골격 오류를 확인하는 줄) 1.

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
