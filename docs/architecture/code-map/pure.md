# 코드 지도: 순수 계층

main `20eff48` 기준. 개수는 이 커밋에서 `git ls-files`로 센 것이고, 줄 수는 물리 줄이다. 후속 정리 꾸러미(FU-GA `2dbda47`부터 FU-LIM `2461e1b`까지)가 바꾼 자리는 꾸러미 FU-DOC이 main `2461e1b`의 코드로 맞췄고 그 자리마다 꾸러미와 main 커밋을 적었다. 남은 후속의 정리(FU3, main `7edf2ef`까지)가 바꾼 자리는 꾸러미 FU3-DOC이 맞췄다(`hbs_plan`의 `words.rs`, `scenario_csv`, `fixtures/csv.rs`). 개수는 다시 세지 않았다. 세 번째 블랙박스 검토 뒤의 고침(main `6756685e`까지)이 바꾼 자리(`hbs_plan`의 `words.rs`, `scenario_csv/values.rs`)는 꾸러미 BB3-FIX-DOC가 맞췄다. 개수는 다시 세지 않았다. 뒤에 바뀜(꾸러미 CLEAN-1): 크레이트 머리 표의 `src` 칸(`src` 아래 `.rs` 파일 수와 물리 줄의 합)은 main `b5cd2fa`의 트리로 다시 셌다. 파일 표의 목록은 앞의 기준 그대로다.

순수 계층 크레이트 열의 지도다. 크레이트마다 어떤 파일이 무엇을 하고, 다른 크레이트가 어디로 들어오며, 고친 뒤 무엇을 돌리는지 적는다. 책임은 [설계 11장](../../design/11-modules.md), 지켜야 할 규칙은 [overview.md](../overview.md), 보장은 크레이트마다의 계약 문서가 규범이다. 이 파일은 그것을 되풀이하지 않고 가리킨다.

| 파일 | 다루는 것 |
|---|---|
| [README.md](README.md) | 코드 지도의 색인 |
| `pure.md`(이 파일) | 순수 계층: `hbs_text`, `hbs_schema`, `hbs_script`, `hbs_catalog`, `hbs_bench`, `hbs_keymap`, `hbs_plan`, `hbs_engine`, `hbs_record`, `hbs_sim`, `hbs_debug` |
| [io.md](io.md) | IO 계층, 창 없는 실행 파일, 개발 전용 [`hbs_testkit`](io.md#hbs_testkit), 데이터 폴더 |
| [app.md](app.md) | 모델 계층, UI 계층, 조립 [`hbstudio`](app.md#hbstudio) |

열 크레이트의 `src`는 합쳐서 263개 파일, 120,560줄이다(꾸러미 P3-N1이 그 꾸러미의 트리로 다시 셌다. 그 앞의 수는 계약 변경 P3-C1의 261개 파일, 117,169줄, 꾸러미 SLOT-N1 회차 2의 249개 파일, 111,499줄이었다. 계약 변경 KEY-C가 들인 열한째 `hbs_keymap`은 따로 센다). 크레이트 머리 표의 `src` 칸 가운데 `hbs_script`, `hbs_catalog`, `hbs_plan`, `hbs_engine`, `hbs_record`는 꾸러미 P3-N1의 트리로, `hbs_schema`, `hbs_sim`은 계약 변경 P3-C1의 트리로 다시 셌고(칸에 적었다), `hbs_debug`는 꾸러미 SLOT-N1의 트리로 다시 셌다(그 밖의 칸은 칸에 적은 꾸러미의 수다). 총계는 열 크레이트의 `src` 아래 모든 파일을 센 것이다. 절의 차례는 의존의 층 차례다(`AGENTS.md` 5절 1번). 끝의 넷(`hbs_engine`, `hbs_record`, `hbs_sim`, `hbs_debug`)은 같은 다섯째 층이다.

## 순수 계층의 공통 사항

### 지키는 것

- 외부 크레이트, IO, 시계, 스레드가 없다([overview.md](../overview.md#3-의존-규칙) DR-1). 매니페스트의 외부 의존은 dev 의존 `proptest` 하나다.
- 시간은 입력으로 받는다. 엔진은 호스트가 넣는 `Input`의 시각만 쓰고, 쌍둥이의 가상 시계는 부르는 쪽이 `World::advance`로 움직인다. 시간에 기대는 논리는 주입한 시계로 시험한다([quality-rules.md](../quality-rules.md#5-테스트-ts) TS-13).
- 금지 API는 시험 코드에도 걸린다. 그래서 이 계층의 시험은 파일을 열지 않고(데이터는 `include_str!`로 컴파일 때 싣는다), 프로세스를 띄우지 않고, 장비와 네트워크에 닿지 않는다.
- `f32`와 `f64`는 열 크레이트의 `src`와 `tests`에 없다. 수는 `hbs_schema`의 `Decimal`로 쓴 그대로 두고 정확히 계산한다(RS-7. gate가 막지 않고 검토가 본다).
- `Digest`는 `sha256:`과 16진 64자리의 불투명한 글이다. 다이제스트는 IO 계층이 계산해 넘긴다(RS-8).
- 같은 층의 의존은 `tools/policy/layers.json`의 `extraDeps`가 허락한 것뿐이다: `hbs_catalog`과 `hbs_bench` → `hbs_script`, `hbs_engine` → `hbs_record`(일반 의존)와 `hbs_sim`(매니페스트에서는 dev 의존만).

### gate가 이 계층에 거는 것

| 규칙 | 정의 자리 | 내용 |
|---|---|---|
| 층과 의존 | [`layers.json`](../../../tools/policy/layers.json)의 `pureOrder`, `crates`, `pureDevExternal` | 엄격히 아래 층과 `extraDeps`에만 의존한다. 외부 일반 의존과 build script가 없다. dev 의존의 외부 크레이트는 `proptest`뿐이다. 모든 의존 종류(일반, build, dev)에 걸린다 |
| 금지 API, 훑기 | `layers.json`의 `api` 규칙 `pure` | `std::fs`, `std::net`, `std::process`, `std::thread`, `std::env`, `std::path`, `std::time::Instant` 같은 경로, `println!`, `dbg!`, `include!` 같은 매크로, extern 블록. 그런 항목이 든 모듈을 들여오는 것도 거부한다(`moduleImports`가 `forbid`). `src`, `tests`, `examples`, `benches`, `build.rs`를 모두 본다 |
| 금지 API, clippy | 크레이트마다의 `clippy.toml` | [`tools/policy/clippy-pure.toml`](../../../tools/policy/clippy-pure.toml)의 사본이어야 한다. 같은 금지를 타입으로 푼 목록이다. `clippy.toml`은 보호 경로다 |
| 모든 크레이트의 `api` 규칙 | `spawn`, `no-window-control`, `end-recorded-cli-only` | 프로세스 띄우기, 창을 다루는 식별자, `hbs_rpc::end_recorded` |
| fixture 경로 | 기능 `fixtures`와 `src/fixtures/` | 어느 크레이트의 `fixtures` 모듈이든 `tests/` 아래와 `src/fixtures/` 안에서만 부른다. `src`의 `#[cfg(test)]` 모듈에서도 안 된다 |
| 글 훑기 | `tools/policy/names.json`, `wire-fields.txt`, `wire-keys.txt` | 전송 필드 이름을 [`hbs_wire`](io.md#hbs_wire) 밖의 문자열에 쓰지 않는다. 바깥 팩 `demo`의 이름을 `src/fixtures/` 밖의 `src`에 쓰지 않는다(proof pack). 옛 이름을 쓰지 않는다 |

자세한 것은 `tools/README.md`의 [Layer policy](../../../tools/README.md#layer-policy-policylayersjson), [Forbidden APIs](../../../tools/README.md#forbidden-apis-process-spawning-and-device-communication), [Fixture paths](../../../tools/README.md#fixture-paths-s1-c-plan-c-2-od-24), [Scans](../../../tools/README.md#scans-policynamesjson-policywire-fieldstxt-policywire-keystxt) 절이다. 한 크레이트에만 걸리는 규칙은 그 크레이트의 "주의" 칸에 있다.

### 의존 그림

화살표는 "의존한다"이다. 그림을 읽기 쉽게 다른 화살표로 이어지는 직접 의존은 뺐다. 직접 의존 전부는 각 절의 "의존" 칸에 있다.

```mermaid
flowchart TD
    hbs_debug[hbs_debug]
    hbs_engine[hbs_engine]
    hbs_sim[hbs_sim]
    hbs_record[hbs_record]
    hbs_plan[hbs_plan]
    hbs_catalog[hbs_catalog]
    hbs_bench[hbs_bench]
    hbs_script[hbs_script]
    hbs_schema[hbs_schema]
    hbs_text[hbs_text]
    hbs_debug --> hbs_plan
    hbs_engine --> hbs_plan
    hbs_engine --> hbs_record
    hbs_engine -.->|dev 의존| hbs_sim
    hbs_sim --> hbs_catalog
    hbs_sim --> hbs_bench
    hbs_record --> hbs_script
    hbs_record -.->|기능 fixtures| hbs_catalog
    hbs_record -.->|기능 fixtures| hbs_bench
    hbs_plan --> hbs_catalog
    hbs_plan --> hbs_bench
    hbs_catalog --> hbs_script
    hbs_bench --> hbs_script
    hbs_script --> hbs_schema
    hbs_schema --> hbs_text
```

### 시험

- 크레이트마다 통합 시험 대상은 `tests/<크레이트>.rs` 하나다(`layers.json`의 `integrationTests`). 무리마다 `tests/<무리>/mod.rs` 폴더가 하나다. `tests/` 바로 아래에 `.rs` 파일을 더하면 둘째 대상이 되어 gate가 거부한다. `src` 안에도 `#[cfg(test)] mod tests` 단위 시험이 있는 파일이 있다.
- `--all-features`로 돌린다. `hbs_text`, `hbs_schema`, `hbs_script`, `hbs_catalog`, `hbs_bench`, `hbs_plan`, `hbs_engine`, `hbs_record` 여덟 크레이트의 시험 대상은 기능 `fixtures`가 꺼져 있으면 `compile_error!`로 멈춘다. `hbs_sim`과 `hbs_debug`에는 그 기능이 없고 dev 의존에서 상류의 `fixtures`를 켠다. gate의 시험 단계도 `cargo test --all-features --locked`다.

  ```powershell
  .\tools\cargo.ps1 test -p hbs_plan --all-features
  ```

- 핵심 gate는 바뀐 파일의 주인 크레이트, 바뀐 파일을 컴파일 때 읽는 크레이트, 범위 파일의 `crate` 줄만 시험한다. 의존하는 크레이트가 바뀌었다고 하류를 고르지 않는다([tools/README.md](../../../tools/README.md#gate-stages)의 Selection). 그래서 순수 크레이트를 고치면 각 절의 "시험" 칸에 적은 하류를 직접 돌리거나, 주도 세션이 범위 파일의 `crate` 줄로 넣는다.
- 몇 크레이트의 시험은 규범 문서를 컴파일 때 읽고 코드와 견준다. 그 문서를 고치면 이 시험이 돈다.

  | 크레이트 | 읽는 문서 | 시험 무리 |
  |---|---|---|
  | `hbs_schema` | `docs/spec/ux.md` | `language/` |
  | `hbs_script` | `docs/design/06-script-format.md`, `docs/design/14-example.md` | `s2_files/` |
  | `hbs_catalog` | `docs/interfaces/hbs_catalog.md`, `docs/design/06-script-format.md` | `keywords/` |
  | `hbs_bench` | `docs/design/14-example.md` | `example/`, `ecu_a_model/` |
  | `hbs_plan` | `docs/design/06-script-format.md` | `checks/` |
  | `hbs_debug` | `docs/interfaces/hbs_debug.md` | `support/`를 거쳐 `document/` |

- 검증 수준: 이 계층의 시험은 모두 프로세스 없는 자동 시험이다. 쌍둥이(`hbs_sim`)와 엔진 시험의 손 하네스 위에서 통과한 것은 시뮬레이션의 통과이고 실장비 검증이 아니다([requirements.md](../../spec/requirements.md#4-수용-체크리스트) 4장, TS-10).

### 이 파일을 읽는 법

- 크레이트 절마다 여섯 칸이 있다: 한 줄 표, 의존, 모듈, 입구, 주의, 시험.
- 모듈 표의 파일은 그 크레이트 `src/`에서의 경로다. `fixtures/`는 폴더 하나를 한 줄로 묶고 그 안의 파일을 모두 적었다.
- 모듈 표의 "계약 절"은 그 크레이트 계약 문서의 절이다. 모듈의 문서 주석이 가리키는 절이거나, 그 모듈의 대표 식별자가 나오는 절이다. 번호 없는 절은 제목으로 링크했다.
- 코드 주석의 "gate item I3" 같은 번호는 안전 관문의 항목([safety-gate.md](../../interfaces/safety-gate.md)의 G1~G7, I1~I13, Q1~Q7, R1~R4)이다. [overview.md](../overview.md#4-불변식)의 불변식 I1~I15와 다른 번호다.
- 다른 계층의 크레이트는 [io.md](io.md)와 [app.md](app.md)의 절로 링크했다.

## hbs_text

### 한 줄 표

| 경로 | 계층 | 실행 파일 | 계약 | 책임(설계 11장) | `src` |
|---|---|---|---|---|---|
| `crates/hbs_text` | 순수, 첫째 층 | 없음 | [hbs_text.md](../../interfaces/hbs_text.md)(계약 13) | 무손실 핵: 원문, 물리 줄, 패치와 재해석, `LineId`, 상한 있는 이력, 판, 줄 비교 | 6개, 1,615줄 |

### 의존

- 쓰는 것: `hbs_*` 없음. 외부는 dev 의존 `proptest`.
- 쓰는 쪽(일반 의존 25개): 순수 `hbs_schema`, `hbs_script`, `hbs_catalog`, `hbs_bench`, `hbs_plan`, `hbs_record`, `hbs_sim`, `hbs_debug`. IO와 실행 파일 [`hbs_wire`](io.md#hbs_wire), [`hbs_files`](io.md#hbs_files), [`hbs_agent`](io.md#hbs_agent), [`hbs_knowledge_mcp`](io.md#hbs_knowledge_mcp), [`hbs_cli`](io.md#hbs_cli). 모델과 UI [`hbs_workspace`](app.md#hbs_workspace), [`hbs_runs`](app.md#hbs_runs), [`hbs_assist`](app.md#hbs_assist), [`hbs_view_source`](app.md#hbs_view_source), [`hbs_view_steps`](app.md#hbs_view_steps), [`hbs_view_diagram`](app.md#hbs_view_diagram), [`hbs_view_command`](app.md#hbs_view_command), [`hbs_view_problems`](app.md#hbs_view_problems), [`hbs_view_dut`](app.md#hbs_view_dut), [`hbs_view_run`](app.md#hbs_view_run), [`hbs_view_results`](app.md#hbs_view_results), [`hbstudio`](app.md#hbstudio). dev 의존만: `hbs_engine`, [`hbs_simhost`](io.md#hbs_simhost), [`hbs_view_review`](app.md#hbs_view_review).

### 모듈

| 파일 | 하는 일 | 대표 타입·함수 | 계약 절 |
|---|---|---|---|
| `lib.rs` | 모듈 선언과 재수출 | | 2 |
| `document.rs` | 불변 스냅샷. 바이트를 해석해 물리 줄 표(범위, 내용, 줄 끝, id)를 만든다. UTF-8이 아니면 오류 하나다 | `TextDocument`(`parse`, `lines`, `line`, `text`, `position`, `bom`), `Line`, `LineId`, `ByteRange`, `LineEnding`, `Position`, `TextError` | 3, 4.1, 4.3, 4.6 |
| `buffer.rs` | 편집 버퍼. 패치 묶음을 한 걸음으로 적용하고 줄 id를 잇는다. 합치는 편집, 줄 옮기기, 되돌리기와 다시 하기, 두 상한이 있는 이력, 기준 판을 확인하는 적용 | `TextBuffer`(`apply`, `apply_merged`, `apply_at`, `move_lines`, `undo`, `redo`, `snapshot`), `Patch`, `EditOutcome`, `EditError`, `ReviewedEditError`, `Revision` | 4.2~4.5, 4.7, 4.8, [제안의 기준 판과 편집 묶음](../../interfaces/hbs_text.md#제안의-기준-판과-편집-묶음-6단계-계약-13) |
| `compare.rs` | 두 스냅샷의 줄을 내용으로 잇는다(가장 긴 공통 부분열). 앞뒤의 같은 줄은 바이트로 잇고, 가운데는 칸 수 상한 안일 때만 견준다 | `compare_lines`, `LineLink`, `CompareError`, `COMPARE_CELLS` | 10 |
| `review.rs` | 두 문서의 바뀐 줄 범위를 쌍으로 낸다. 줄 끝만 바뀐 줄도 든다 | `changed_lines`, `ChangedLines` | [제안의 기준 판과 편집 묶음](../../interfaces/hbs_text.md#제안의-기준-판과-편집-묶음-6단계-계약-13) |
| `fixtures/mod.rs` | 손 fixture(기능 `fixtures`). LF 글의 문서를 해석기 없이 짓는다 | `document_lf` | 8 |

### 입구

- 다른 크레이트가 가장 많이 들여오는 것은 `ByteRange`, `TextDocument`, `LineId`, `Revision`, `Patch`다. 바이트를 스냅샷으로 만드는 길은 `TextDocument::parse` 하나다.
- 편집: `TextBuffer`. [`hbs_workspace`](app.md#hbs_workspace), [`hbs_assist`](app.md#hbs_assist), [`hbs_cli`](io.md#hbs_cli), [`hbs_view_review`](app.md#hbs_view_review), [`hbstudio`](app.md#hbstudio)가 쓴다. 제안을 수락할 때는 `TextBuffer::apply_at`이 기준 판을 확인한다.
- 비교: `compare_lines`([`hbs_view_results`](app.md#hbs_view_results), [`hbstudio`](app.md#hbstudio)), `changed_lines`([`hbs_assist`](app.md#hbs_assist), [`hbs_workspace`](app.md#hbs_workspace), [`hbstudio`](app.md#hbstudio)).

### 주의

- 상한: `HISTORY_LIMIT`(200걸음), `HISTORY_BYTES`(64 MiB), `COMPARE_CELLS`(2048 × 2048칸). 가운데가 상한을 넘는 비교는 줄마다의 답 없이 `CompareError::OverLimit` 하나다.
- 불변식 I1(무손실)과 I2(줄 id 안정)가 이 크레이트의 일이다. `LineId`에는 공개 생성자와 순서가 없다. `document.rs`의 `compile_fail` 문서 시험 둘이 그것을 확인한다.
- `compare.rs`는 표준 라이브러리의 해시 표를 쓴다. 씨앗은 실행마다 다르지만 표를 훑지 않으므로 답에 닿지 않는다(계약 10.11절).
- 순수 계층에서 의존하는 `hbs_*`가 없는 크레이트는 이것뿐이다. 공통 규칙 말고 이 크레이트에만 걸리는 gate 규칙은 없다.

### 시험

| 무리 | 보는 것 |
|---|---|
| `parse/`, `document/`, `fixture/` | 3절의 줄 표와 왕복, 접근자, fixture가 짓는 문서의 바이트 성질 |
| `edit/`, `buffer/`, `history/`, `line_move/` | 패치와 줄 id 규칙, 버퍼의 상태, 이력과 두 상한, 합치는 편집, 줄 옮기기 표 |
| `compare/`(파일 넷) | 10.8절의 사례 표, 한도의 행, 독립 읽기와 견주는 속성 시험 |
| `review/` | `apply_at`의 판 확인과 `changed_lines` |
| `surface/` | 계약이 적은 trait, 시그니처, 비교 한도의 값. trait가 빠지면 컴파일이 실패한다 |
| `support/` | 도우미 |

- fixture 폴더: 없다. 시험의 글은 시험 코드 안의 리터럴이다.
- 돌릴 명령: `.\tools\cargo.ps1 test -p hbs_text --all-features`
- 하류: 위 "쓰는 쪽" 전부가 이 크레이트에 기댄다. 바꾼 표면을 쓰는 크레이트를 함께 돌린다(편집이면 [`hbs_workspace`](app.md#hbs_workspace), [`hbs_assist`](app.md#hbs_assist), 비교면 [`hbs_view_results`](app.md#hbs_view_results)).

## hbs_schema

### 한 줄 표

| 경로 | 계층 | 실행 파일 | 계약 | 책임(설계 11장) | `src` |
|---|---|---|---|---|---|
| `crates/hbs_schema` | 순수, 둘째 층 | 없음 | [hbs_schema.md](../../interfaces/hbs_schema.md)(계약 14) | 정확한 십진수, 단위와 차원, 값과 인자 타입, 효과 등급, 출처, 판정 | 21개, 4,243줄(main `14f634d`에서 다시 셈) |

### 의존

- 쓰는 것: `hbs_text`. 외부는 dev 의존 `proptest`.
- 쓰는 쪽(일반 의존 40개): `hbs_text`를 뺀 순수 크레이트 전부, IO와 실행 파일 [`hbs_wire`](io.md#hbs_wire), [`hbs_files`](io.md#hbs_files), [`hbs_run_store`](io.md#hbs_run_store), [`hbs_machine_store`](io.md#hbs_machine_store), [`hbs_link`](io.md#hbs_link), [`hbs_engine_client`](io.md#hbs_engine_client), [`hbs_adapter`](io.md#hbs_adapter), [`hbs_knowledge_mcp`](io.md#hbs_knowledge_mcp), [`hbs_cli`](io.md#hbs_cli), [`hbs_simhost`](io.md#hbs_simhost), [`hbs_driver_std`](io.md#hbs_driver_std), [`hbs_driver_gdb`](io.md#hbs_driver_gdb), [`hbs_driver_t32`](io.md#hbs_driver_t32), [`hbs_transport`](io.md#hbs_transport), [`hbs_cmd_calc`](io.md#hbs_cmd_calc), 모델 [`hbs_workspace`](app.md#hbs_workspace), [`hbs_station`](app.md#hbs_station), [`hbs_runs`](app.md#hbs_runs), [`hbs_assist`](app.md#hbs_assist), 뷰 열하나([`hbs_view_source`](app.md#hbs_view_source), [`hbs_view_steps`](app.md#hbs_view_steps), [`hbs_view_diagram`](app.md#hbs_view_diagram), [`hbs_view_command`](app.md#hbs_view_command), [`hbs_view_problems`](app.md#hbs_view_problems), [`hbs_view_bench`](app.md#hbs_view_bench), [`hbs_view_dut`](app.md#hbs_view_dut), [`hbs_view_packs`](app.md#hbs_view_packs), [`hbs_view_monitor`](app.md#hbs_view_monitor), [`hbs_view_run`](app.md#hbs_view_run), [`hbs_view_results`](app.md#hbs_view_results)), [`hbstudio`](app.md#hbstudio).

### 모듈

| 파일 | 하는 일 | 대표 타입·함수 | 계약 절 |
|---|---|---|---|
| `lib.rs` | 모듈 선언과 재수출. 부동소수 타입이 없다는 크레이트 문서 | | 2 |
| `decimal.rs` | 정확한 십진수. 글 읽기와 정규 철자, 비교, 정확한 계산. 0으로 나누기는 자기 오류다 | `Decimal`(`parse`, `from_parts`, `cmp_value`, `checked_add`, `checked_div`), `DecimalError` | 3 |
| `unit.rs` | 차원, 단위, 제품 단위 표, 팩 단위 선언, 양. 양의 읽기, 변환, 비교, 더하기 | `Dimension`, `Unit`, `UnitTable`(`product`, `with_units`, `lookup`), `UnitDecl`, `UnitProblem`, `Quantity`(`parse`, `convert`, `to_nanos`), `QuantityError` | 4.1~4.6 |
| `tolerance.rs` | 허용 오차 `v +- tol`의 끝 | `Tolerance` | 4.7 |
| `name.rs` | 이름, 타입 이름, 타입 id | `Name`, `TypeName`, `TypeId` | 5 |
| `value.rs` | 값과 그 값 타입. 꾸러미 CALC-N1이 코드 명령만 쓰는 따르는 타입 셋(`AnyQuantity`, `Like`, `LikeUnit`)을 더했다. 계약 변경 P3-C1이 비밀의 값 타입 `Secret`(낱말 `secret`)을 더했다(ADR 0062. 이 타입의 값은 없다) | `Value`, `ValueType` | 6 |
| `rating.rs` | 정격과 주소 범위 | `Rating`, `AddressRange` | 6.1 |
| `label.rs` | 고정 라벨의 닫힌 철자 표: 효과 등급, 출처, 원천, 시계 이름, 판정과 그 이유. 계약 변경 P2-C가 벤치 값의 층과 실행 묶음의 멈춤 낱말을 더했다(벤치 모델과 기록이 한 표를 쓴다). 꾸러미 CALC-N1이 출처 `Computed`(사다리 밖, `rank`는 `Option`, 상한 대조 `at_most`)를 더했다 | `EffectClass`, `Origin`, `Source`, `ClockName`, `Verdict`, `VerdictKind`, `InconclusiveReason`, `NotEvaluatedReason`, `SkipReason`, `BenchLayer`, `StopOn`(`stops`) | 7, [hbs_bench.md](../../interfaces/hbs_bench.md) 33·34 |
| `time.rs` | 이름 있는 시계 위의 나노초. 시계 이름은 값을 담는 자리가 붙인다 | `Nanos`, `TimeSpan`, `TimeInterval` | 8.1 |
| `utc.rs` | 1970년부터의 초를 UTC의 날짜와 시각으로(꾸러미 UXR-T3). 시계를 읽지 않는다. 제품의 날짜 계산은 이것 하나다 | `UtcTime`(`from_unix`) | [꾸러미 UXR-T3](../../interfaces/hbs_schema.md#꾸러미-uxr-t3-utc-날짜-계산-한-곳) |
| `step.rs` | 내용 다이제스트와 단계 참조 | `Digest`, `StepRef`, `ScopeSeg` | 8.2, 8.3 |
| `note.rs` | 지적과 결과에 붙는 주석: 한계에 견준 값 하나, 상대가 한 말 | `LimitNote`, `Detail` | 9.1 |
| `diagnostic.rs` | 지적의 꼴과 모든 복호기가 쓰는 두 운반 타입. 다른 언어의 문장은 `translation`에 둔다 | `Diagnostic`(`message_in`), `DiagnosticKind`, `DiagnosticData`, `Severity`, `Layer`, `Decoded`, `Spanned` | 9.2, 9.3, [진단의 두 언어](../../interfaces/hbs_schema.md#진단의-두-언어-adr-0037) |
| `tree.rs` | 범위 있는 TOML 트리. IO 계층이 짓고 순수 크레이트가 복호한다 | `Tree`, `TreeTable`, `TreeEntry`, `TreeValue`, `TreeKind` | 10 |
| `language.rs` | 화면과 명령줄의 표시 언어, 상태 낱말 표, 두 언어 문구. 출처 축의 낱말 `Origin::word`(꾸러미 CALC-G) | `Language`, `Phrase`, `StatusWord`, `LocalizedText`, `unavailable`, 매크로 `human_text!`, `human_format!` | [화면과 명령줄의 언어](../../interfaces/hbs_schema.md#화면과-명령줄의-언어) |
| `size_words.rs` | 바이트 크기의 글(`ux.md` 13.2): 수를 그대로, 언어마다 한 꼴 | `byte_size` | |
| `next_step.rs`, `next_step/tests.rs`, `next_step/cases.txt` | 팩 거부의 다음 할 일의 글(꾸러미 PKG-HINT-G, R-11): `<이유> · 다음 할 일: <할 일>`. 명령줄과 엔진(`hbs_cli`의 `packs/next_step.rs`)과 팩 관리자의 꺼진 단추(`hbs_view_packs`의 `manager.rs`)가 쓰는 한 원천. 경로는 부르는 쪽이 지은 글로 받는다. `cases.txt`는 세 크레이트의 시험이 함께 읽는 손 기준 표 | `next_step::{then, Verb, Pack, Project, outside_places, not_permitted, development_needs_project, interpreter, confirmation, installed, PROJECT_PACKS, INTERPRETER}` | [꾸러미 PKG-HINT-G](../../interfaces/hbs_schema.md#꾸러미-pkg-hint-g-팩-거부의-다음-할-일-next_step-r-11-판정-j172) |
| `fixtures/`: `mod.rs`, `tree.rs` | 손 fixture(기능 `fixtures`). 값 도우미(가수와 자릿수로 준다)와 손 트리 빌더 | `decimal`, `volts`, `name`, `type_id`, `digest`, `step`, `TreeBuilder`, `TreeItem` | 13.1, 13.2 |

### 입구

- 거의 모든 크레이트가 쓰는 낱말이다. 가장 많이 들여오는 것은 `Name`, `Value`, `Digest`, `Nanos`, `UnitTable`, `StepRef`, `TypeName`, `ClockName`, `ValueType`, `Diagnostic`, `Severity`다.
- 화면과 명령줄의 두 언어 문구는 `human_text!`(두 언어 문장을 함께 만든다)와 `human_format!`(고른 언어로 만든다), `language::LocalizedText`, `language::Language`로 만든다.
- 상태 낱말은 `language::StatusWord`다. 화면의 고정 어휘([ux.md](../../spec/ux.md#3-상태-낱말) 3절)를 의미별로 하나씩 가진다.

### 주의

- `StatusWord`의 짝은 `language.rs`의 `vocabulary!` 표에 손으로 쓴다. 시험 `tests/language/`가 그 표를 `docs/spec/ux.md` 3절의 두 표와 견준다. `ux.md` 3절에 낱말을 더하거나 바꾸면 이 표도 바꿔야 시험이 지난다.
- `Decimal`의 자릿수 상한은 `MAX_SCALE`(30)이다. 계산은 정확한 값이나 오류이고 반올림하지 않는다.
- 철자 표는 닫혀 있다. `parse`는 `as_str`가 주는 철자만 알고, 모르는 철자는 부르는 쪽이 원문으로 둔다(`label.rs`의 문서).
- 시계 이름 없는 시각은 뜻이 없다(I5). `time.rs`의 타입은 수만 담는다.
- 공통 규칙 말고 이 크레이트에만 걸리는 gate 규칙은 없다.

### 시험

| 무리 | 보는 것 |
|---|---|
| `decimal/`, `arithmetic/` | `Decimal`의 생성, 같음, 비교, 철자, 정확한 결과와 자릿수, 부동소수가 틀리는 사례 |
| `unit/`, `pack_units/`, `tolerance/` | 제품 단위 표, 양의 읽기·쓰기·변환·비교, 팩 단위 `with_units`, 허용 오차의 끝 |
| `name/`, `label/`, `step/`, `diagnostic/`, `tree/` | 이름의 받기와 거부, 닫힌 철자 표와 판정 함수, 다이제스트와 단계 참조, 진단, `TreeTable::get` |
| `language/` | 언어 코드, `StatusWord`와 `ux.md` 3절의 두 표, 번역문의 인자 |
| `fixture/`, `tree_builder/` | 값 도우미, `TreeBuilder`의 여덟 범위 규칙과 거부 |
| `surface/` | 계약이 적은 trait |

- fixture 폴더: 없다. `tests/language/`가 `docs/spec/ux.md`를 읽는다.
- 돌릴 명령: `.\tools\cargo.ps1 test -p hbs_schema --all-features`
- 하류: 위 "쓰는 쪽" 전부. `StatusWord`나 문구를 바꾸면 그 낱말을 쓰는 뷰와 [`hbs_cli`](io.md#hbs_cli)를 함께 돌린다.

## hbs_script

### 한 줄 표

| 경로 | 계층 | 실행 파일 | 계약 | 책임(설계 11장) | `src` |
|---|---|---|---|---|---|
| `crates/hbs_script` | 순수, 셋째 층 | 없음 | [hbs_script.md](../../interfaces/hbs_script.md)(계약 15, 22) | `.hbt` 구문을 명령 지식 없이 깊이 상한 `MAX_DEPTH`까지 해석, 조건 문법, 구조 편집 | 20개, 10,457줄(꾸러미 P3-N1에서 다시 셈) |

### 의존

- 쓰는 것: `hbs_text`, `hbs_schema`. 외부는 dev 의존 `proptest`. `hbs_catalog`과 `hbs_plan`에 의존하지 않는다(DR-1).
- 쓰는 쪽(일반 의존 14개): 순수 `hbs_catalog`, `hbs_bench`, `hbs_plan`, `hbs_engine`, `hbs_record`, `hbs_sim`. IO와 실행 파일 [`hbs_wire`](io.md#hbs_wire), [`hbs_knowledge_mcp`](io.md#hbs_knowledge_mcp), [`hbs_cli`](io.md#hbs_cli). 모델과 UI [`hbs_workspace`](app.md#hbs_workspace), [`hbs_assist`](app.md#hbs_assist), [`hbs_view_source`](app.md#hbs_view_source), [`hbs_view_steps`](app.md#hbs_view_steps), [`hbs_view_command`](app.md#hbs_view_command). dev 의존만: [`hbs_files`](io.md#hbs_files).

### 모듈

| 파일 | 하는 일 | 대표 타입·함수 | 계약 절 |
|---|---|---|---|
| `lib.rs` | 모듈 선언과 재수출. 이 크레이트는 동작, 읽기, 타입이 무엇을 선언하는지 묻지 않는다는 크레이트 문서 | | 2, 16.1 |
| `node.rs` | 해석 결과의 모양. 빈 줄도 주석 줄도 아닌 줄마다 노드 하나 | `Script`, `Node`, `NodeKind`, `Keyword`, `ValueExpr`, `Reference`, `Call`, `Judge`, `Within`, `MAX_DEPTH`, CSV 초안의 줄 `Unconverted`, `UnconvertedReason`, `UNCONVERTED`(꾸러미 CSVD. 머리 낱말은 `Keyword`가 아니다) | 2, 16.1, 17.10, 31 |
| `parse.rs` | 문서를 위에서 아래로 한 번 읽는다: 줄의 자리, 머리, 부모가 받는지, 꼴. 노드는 평평한 목록에 두고 끝에 나무로 묶어, 파일의 깊이만큼 재귀하지 않는다. `unconverted` 줄은 항목 줄이고 `form`이 그룹 안(조상 사슬)을 거절한다(꾸러미 CSVD) | `parse` | 3, 4.1~4.3, 17~20, 31.3 |
| `scan.rs` | 줄의 토큰, 따옴표 구간, 조각, 따옴표 밖에 올 수 없는 글자 | (내부) `Scan`, `Pieces`, `OPERATORS` | 3.2, 5.2, 17.1, 17.3 |
| `form.rs` | 줄의 꼴: 무엇이 줄을 시작하는지, 머리와 자리를 안 뒤 조각이 무엇인지 | (내부) `Head`(꾸러미 CSVD의 `Head::Unconverted`), `LineForm` | 17.2, 18.1, 18.2, 31.2 |
| `value.rs` | 글이 주는 값. 수는 쓴 그대로, 단위는 쓴 낱말 그대로(찾지 않는다), 글은 풀고, 참조는 이름을 둔다 | (내부) `read`, `Place` | 17.4~17.9 |
| `condition.rs` | 조건 문법. `.hbt`의 판정 줄, 시뮬레이션 모델과 타입 파일의 `when`, `safe.confirm`이 같은 문법을 쓴다 | `parse_condition`, `Condition`, `Operand`, `ConditionTest`, `CompareOp` | 6, 21 |
| `kind.rs` | 이 크레이트가 내는 지적의 고정 이름과 문장 | `ScriptKind` | 7, 20 |
| `lines.rs` | 도구가 보는 줄: 글로 본 줄의 모양, 주석 줄의 소속, 노드의 차례와 부모 | (내부) `shape`, `owners`, `entries` | 22 |
| `edit.rs` | 구조 편집: 노드와 함께 움직이는 줄, 끼워 넣기, 형제 옮기기, 편집 계획. 패치만 내고 적용하지 않는다. 나올 글을 다시 해석해 뜻이 달라지거나 새 지적이 생기면 거부한다 | `block_of`, `edit`, `EditOp`, `EditPlan`, `EditRefusal`, `insert_at`, `insertion_rules`, `move_sibling`, `review_blocks` | 22, 23, [루트 삽입과 복제](../../interfaces/hbs_script.md#루트-삽입과-복제-계약-2223-확장-adr-0037) |
| `fix.rs` | 빠른 수정이 있는 지적의 수정. 지적 하나에 수정 하나, 패치로 | `quick_fix`, `FixRefusal` | 24 |
| `standard.rs` | 표준 표기. 제목, 주석, 빈 줄, 따옴표 안, 수의 철자, BOM, 줄 끝은 그대로 둔다 | `format`, `FormatRefusal` | 25 |
| `session.rs` | 세션의 꼴과 비밀 참조의 낱말, `update` 줄의 값(계약 변경 P3-C1, ADR 0061·0062). 해석기가 `update` 줄을 `NodeKind::Update`(`Keyword::Update`)로, `$secret.<이름>`을 `Reference::Secret`으로 읽는다(꾸러미 P3-N1) | `session::UPDATE`, `SECRET`, `Update` | 33 |
| `slot.rs` | 슬롯의 꼴의 낱말과 머리 줄의 값(계약 변경 SLOT-C, ADR 0067). 해석기가 그 꼴을 읽는 곳은 `form.rs`(`slot`, `then_line`, `judge`의 `at end`)와 `parse.rs`(32.3절의 자리)이고, 노드는 `NodeKind::Slot`, `NodeKind::Then`, `Judge::at_end`, 지적은 `ScriptKind`의 `slot-not-first`, `then-needs-expect`, `at-end-needs-slot`이다(꾸러미 SLOT-N1) | `slot::SLOT`, `slot::THEN`, `slot::AT_END`, `slot::Slot` | 32 |
| `view.rs` | 레지스트리에 묻지 않고 편집기가 보이는 것: 토큰 부류와 개요 | `tokens`, `Token`, `TokenClass`, `outline`, `OutlineItem`, `OutlineKind` | 26 |
| `fixtures/`: `mod.rs`, `builder.rs`, `corpus.rs`, `scenarios.rs`, `stage2.rs` | 손 fixture(기능 `fixtures`). 말뭉치 파일을 싣고, 손 빌더로 그 파일의 문서와 스크립트를 짓는다. 빌더는 해석기가 아니다: 선언한 토큰이 그 자리에 있는지만 본다 | `ScriptBuilder`, `token`, `line_id`, `condition`, `document_pass`, `DIAG_CASES`, `S2_DIAG_CASES`, `FIX_CASES` | 12.2, 27.2 |

### 입구

- `parse`(문서 → `Script`)와 `parse_condition`(글 한 줄 → `Condition`). 가장 많이 쓰이는 타입은 `NodeKind`, `Script`, `Node`, `ValueExpr`, `Operand`, `Condition`, `CompareOp`, `Keyword`다.
- 편집기 쪽: `edit`, `block_of`, `review_blocks`, `quick_fix`, `format`, `tokens`, `outline`. 주로 [`hbs_workspace`](app.md#hbs_workspace)와 뷰([`hbs_view_source`](app.md#hbs_view_source), [`hbs_view_steps`](app.md#hbs_view_steps), [`hbs_view_command`](app.md#hbs_view_command))가 부른다.

### 주의

- 깊이 상한은 `MAX_DEPTH`(16)다. 그 깊이에 닿은 줄은 지적 `depth-limit`(`ScriptKind::DepthLimit`)과 함께 깨진 줄로 남는다.
- 해석이 줄을 버리지 않는다. 자리나 꼴이 맞지 않는 줄은 노드로 남고 지적 하나를 단다(I1, I4). 노드가 뜻을 정하지 않는다: 돌 수 있는지는 `hbs_plan`이 묻는다.
- 편집 함수(`edit`, `quick_fix`, `format` 등)는 받은 스냅샷에 대한 패치를 낼 뿐 적용하지 않는다. 적용은 글의 주인(`hbs_text::TextBuffer`)이 한다.
- 시험 `s2_surface/`가 `src`의 `lib.rs`, `node.rs`, `condition.rs` 등의 글을 읽어 부분집합 표지가 남지 않았는지 본다.
- 공통 규칙 말고 이 크레이트에만 걸리는 gate 규칙은 없다.

### 시험

| 무리 | 보는 것 |
|---|---|
| `surface/`, `s2_surface/`(파일 다섯), `kind/` | 계약이 적은 trait, `Keyword`와 `CompareOp`의 철자, `MAX_DEPTH`, 지적 종류의 이름 |
| `scripts/`, `scripts_read/`, `s2_scripts/`, `builder/` | 손으로 지은 스크립트와 그 빌더, `parse`가 말뭉치 파일에서 정확히 그 스크립트를 내는지 |
| `test_files/`, `lossless/`, `s2_files/`, `s2_scenarios/` | 말뭉치 파일의 바이트 성질(TS-8)과 다이제스트, 설계 글과의 대조 |
| `diag/`, `s2_diag/`, `reference/` | 진단 말뭉치(`.diag`)의 꼴과 `parse`가 내는 진단 |
| `unconverted/` | CSV 초안의 줄(꾸러미 CSVD): 이유 낱말, 자리, 꼴의 거절, 토큰, 표준 표기, 원문이 CSV 행과 같다는 속성 시험 |
| `slot_forms/` | 슬롯의 꼴(꾸러미 SLOT-N1): 손 기준 `fixtures/s13/slot/syntax/slot.hbt`의 무손실과 노드, `refused.diag`, 단위로 읽히는 `at`, 꼴이 아닌 것, 토큰과 개요, 삽입 규칙. 속성 시험(`properties/trees.rs`)의 생성기도 슬롯의 꼴을 쓴다 |
| `session_forms/` | 세션의 꼴(꾸러미 P3-N1): 말뭉치 `fixtures/s15/session/syntax/session.hbt`의 무손실·표준 꼴·줄마다 노드, `refused.diag`와 바이트로 같음, 비밀 참조, 토큰과 개요, 삽입 규칙과 `AddArgument` |
| `condition/`, `conditions_read/` | 조건 fixture와 `parse_condition` |
| `rules/` | 계약의 규칙 하나씩 |
| `properties/`(파일 셋) | 아무 글에 대한 `parse`, `parse_condition`, `tokens`의 성질 |
| `support/` | 도우미 |

- fixture 폴더: `fixtures/s1/script/`, `fixtures/s1/project/`, `fixtures/s1/digests/`, `fixtures/s2/script/`, `fixtures/s2/example/`, `fixtures/s2/demo/`, `fixtures/s2/errors/`, `fixtures/s2/digests/`, `fixtures/s9/operator/`, `fixtures/s13/slot/syntax/`. 규칙은 [fixtures/README.md](../../../fixtures/README.md)다.
- 돌릴 명령: `.\tools\cargo.ps1 test -p hbs_script --all-features`
- 하류: `hbs_catalog`, `hbs_bench`, `hbs_plan`, `hbs_record`, `hbs_sim`, `hbs_engine`. 편집 함수를 바꾸면 [`hbs_workspace`](app.md#hbs_workspace)와 그 함수를 부르는 뷰.

## hbs_catalog

### 한 줄 표

| 경로 | 계층 | 실행 파일 | 계약 | 책임(설계 11장) | `src` |
|---|---|---|---|---|---|
| `crates/hbs_catalog` | 순수, 셋째 층 | 없음 | [hbs_catalog.md](../../interfaces/hbs_catalog.md)(계약 17, 24, 26의 몫) | 레지스트리: 타입, 동작, 명령, 팩, 단위의 타입 있는 모델과 검색, 세대 id | 38개, 17,064줄(꾸러미 P3-N2K에서 다시 셈) |

### 의존

- 쓰는 것: `hbs_text`, `hbs_schema`, `hbs_script`(`extraDeps`: 타입 파일의 조건을 같은 조건 문법으로 읽는다). 외부는 dev 의존 `proptest`.
- 쓰는 쪽(일반 의존 18개): 순수 `hbs_plan`, `hbs_engine`, `hbs_record`, `hbs_sim`. IO와 실행 파일 [`hbs_wire`](io.md#hbs_wire), [`hbs_files`](io.md#hbs_files), [`hbs_machine_store`](io.md#hbs_machine_store), [`hbs_cli`](io.md#hbs_cli), [`hbs_simhost`](io.md#hbs_simhost), [`hbs_driver_std`](io.md#hbs_driver_std), [`hbs_driver_gdb`](io.md#hbs_driver_gdb), [`hbs_driver_t32`](io.md#hbs_driver_t32). 모델과 UI [`hbs_workspace`](app.md#hbs_workspace), [`hbs_view_source`](app.md#hbs_view_source), [`hbs_view_command`](app.md#hbs_view_command), [`hbs_view_bench`](app.md#hbs_view_bench), [`hbs_view_packs`](app.md#hbs_view_packs), [`hbs_view_monitor`](app.md#hbs_view_monitor). dev 의존만: [`hbs_knowledge_mcp`](io.md#hbs_knowledge_mcp).

### 모듈

| 파일 | 하는 일 | 대표 타입·함수 | 계약 절 |
|---|---|---|---|
| `lib.rs` | 모듈 선언과 재수출. 이름이나 열거 낱말에서 뜻을 읽지 않는다는 크레이트 문서 | | 2, 16.1 |
| `model.rs` | 타입 파일 하나의 타입 있는 모델. 모든 필드가 공개된 평범한 데이터이고, 불변식은 `decode_type`이 낸 값에만 선다 | `DeviceType`(`verb`, `reading`, `safe_for`, `effect_of`, `protects`), `Verb`, `Reading`, `Param`, `SafeDecl`, `SafeState`, `Twin`, `TwinRule`, `WriteSpan` | 3, 16.1, 16.2 |
| `decode.rs` | 타입 복호기. 트리를 뿌리부터 표마다 끝까지 읽고 지적을 모두 남긴다. 지적이 없을 때만 값을 낸다. 쌍둥이의 완전성(`twin-incomplete`)도 여기서 본다 | `decode_type` | 5, 16.5, 16.9 |
| `declared.rs` | 복호 전에 트리의 키에서 선언을 읽어, 이름 참조를 쓴 그대로의 키에 대어 푼다 | (내부) `Declared`, `members` | 5.1, 5.3, 16.10 |
| `findings.rs` | 복호 한 번의 지적 모음과 키마다의 사전 검사(TOML 종류, 이름의 꼴) | (내부) `Findings`, `slots` | 5.2, 16.11 |
| `kind.rs` | 복호기 지적의 고정 이름, 층, 한 범위 위의 차례 | `CatalogKind` | 5.2, 16.11 |
| `members.rs` | `[verb.<v>]`, `[reading.<r>]`, `[stream.<s>]`의 복호. 뿌리와 그룹 안 | (내부) | 4.2, 16.5, 26.3 |
| `safe.rs` | `safe` 키의 세 꼴(`{ verb, confirm }`, `"none"`, 역할이 고르는 위치) | (내부) | 4.2, 16.5 |
| `twin.rs` | 데이터 쌍둥이의 복호. 여기서는 기술만 하고 실행은 `hbs_sim`이 한다 | (내부) | 4.2, 4.4, 16.5, 16.6 |
| `session_decl.rs` | 3단계 선언의 복호(꾸러미 P3-N1): 세션 표, 집계 `aggregate`, `artifacts`, 표 인자의 `columns`, `max_rate`, 쌍둥이의 세션과 집계 원시, 그리고 파일 전체를 보는 규칙(멈추는 동작, 집계의 거르기와 필드의 타입, 쌍둥이 완전성의 멈추는 동작) | (내부) | 「P3-C1」 |
| `twin_fit.rs` | 쌍둥이 세션이 주는 값(`set`, `emit`, `fields`)이 그 자리의 타입에 맞는지(꾸러미 P3-N2K). 규칙은 `hbs_sim`의 `World::new`와 같다 | (내부) `SessionFit` | 「P3-C1」 |
| `forms.rs` | 타입 파일의 낱말과 값의 꼴. 매개변수 타입 낱말, 선언된 타입으로 읽는 값, 범위의 문법을 공개한다 | `read_type_word`, `read_typed_value`, `read_setting_value`, `read_typed_range`, `hbt_value` | 4.3, 16.4, 27 |
| `extract.rs` | 파생 읽기의 추출기 `number`. 계획기는 패턴을 검사하고 엔진은 값을 뽑는다. 규칙은 이 함수 하나다 | `extract::NumberPattern`(`parse`, `extract`), `extract::number_source`, `extract::number_value` | 16.4.1 |
| `rules.rs` | 3단계 안전 관문이 타입에 거는 규칙 둘. 그 규칙을 지키는 자리가 모두 이 함수를 부른다 | `safe_verb_faults`, `release_faults`, `SafeVerbFault`, `ReleaseFault` | 26.1, 26.2 |
| `registry.rs` | 레지스트리: 불변 타입 모음과 그 단위 표, 팩, 명령, 문제. 맨 타입 이름으로 찾는다 | `Registry`(`new`, `build`, `lookup`, `type_by_id`, `command`, `members_of`, `search`), `RegistryError`, `TypeLookup`, `RegistryProblem` | 7, 23.1, 23.2 |
| `build.rs` | `Registry::build`의 본문: 팩을 id로 묶어 고르고, 단위 선언을 합치고, 타입 파일을 복호하고, 명령을 만든다. 실패하지 않고 문제를 내용으로 둔다 | (내부) `build` | 23.4 |
| `parts.rs` | 적재기가 순수 빌더에 넘기는 것. 여기서는 아무것도 복호하지 않는다 | `RegistryParts`, `PackPart`, `ManifestPart`, `TypeFilePart`, `GroupFilePart`, `PartProblem`, `PlaceProblem`, `PinFit` | 23.1, 23.3 |
| `pack.rs` | 레지스트리가 쥔 팩: 찾은 자리, 쓰인 상태, 다이제스트, 타입 밖의 선언 | `PackEntry`, `PackPlace`, `PackState`, `DriverSummary` | 23.2, 23.3 |
| `command.rs` | 명령 정의의 한 꼴과 타입이 만드는 멤버 명령 | `CommandDef`, `CommandId`, `CommandKind`, `CommandOrigin`, `Effects`, `member_commands`, `group_command`, `MAX_CALL_DEPTH` | 23.5, 23.6 |
| `group.rs` | 그룹 명령: `group` 줄 하나의 정의와 그 줄들에서 도출하는 효과 | (내부) `define`, `derive` | 23.6 |
| `code_command.rs` | 코드 명령 선언의 값을 고른 팩의 단위로 푼다. 꾸러미 CALC-N1이 넓힌 선언(인자 `quantity`·`like:`, 출력의 네 꼴, 출처 `computed`와 그 규칙, 지적 `like-unknown`·`computed-mixed`·`computed-reaches-device`)을 묶는다 | `CodeDeclaration`, `CodeParameter`, `CodeOutput`, `CodeOutputKind`, `is_computed` | [5단계 계약 39 · 코드 명령](../../interfaces/hbs_catalog.md#5단계-계약-39--코드-명령) |
| `csv.rs` | 테스트 문서를 CSV와 주고받을 때 쓰는 명령 철자 선언(`csv-map.toml`)의 복호 | `decode_csv_map`, `CsvMapFile`, `CsvCommand`, `CsvCommands`, `CsvLookup`, 판 2(꾸러미 CSVD)의 `CsvTarget`, `CsvSource`, `CsvKey`(빌린 보기), `CsvKind::Call`, `EXPECTED_MIN`, `EXPECTED_MAX`. 판 1과 판 2를 읽고, 판 2는 `const`, `words`, `unit`, `kind = "call"`, 기대의 범위를 더 받는다. 판 3(꾸러미 REV-CSV1, ADR 0066)은 뿌리 표 `[roles]`(`CsvRoles`, `CsvRole::Spelled`)를 더 받는다. 색인은 항목마다 대응표의 팩(`CsvOrigin`)을 지니고 다른 팩의 타입을 받으며(없는 타입은 그 팩의 발견 `csv_unprovided`), `Registry::csv_maps`가 팩마다의 요약(`CsvMapSummary`)을 준다 | [테스트 문서의 CSV 형식](../../interfaces/hbs_catalog.md#테스트-문서의-csv-형식) |
| `keyword.rs` | 엔진 키워드의 카탈로그 항목. `hbs_script`의 줄 머리 키워드마다 한국어 제목과 도움말 한 줄 | `KEYWORD_ENTRIES`, `keyword_entry`, `KeywordEntry` | 25 |
| `search.rs` | 명령 검색. 어디에 어떻게 맞는지로만 순위를 매기고 뜻이나 쓰임으로 매기지 않는다 | `Hit`, `HitField` | 23.7 |
| `snapshot.rs` | 주고받는 값: 레지스트리 하나와 세대, 내용 다이제스트. 복제는 포인터 복사다 | `RegistrySnapshot`, `Generation` | 23.8 |
| `session.rs` | 3단계의 타입 파일 선언(계약 변경 P3-C1, ADR 0061·0062): 세션과 그 상태 낱말·`resides`·`ends`, 필드, 표 인자, 집계, 아티팩트, 쌍둥이 세션과 집계 원시, 선언 묶음 `ResourceDecls`(값은 `DeviceType::resources`), 상한 셋. `decode_resources`는 복호한 타입의 그 멤버다(꾸러미 P3-N1) | `session::Session`, `SessionState`, `state_field`, `Resides`, `Ends`, `Aggregate`, `ArtifactDecl`, `TableParam`, `TwinSession`, `TwinAggregate`, `ResourceDecls`, `decode_resources` | 「P3-C1」 |
| `vendor.rs` | 고른 팩의 벤더 확장. 바탕 타입을 바꾸지 않고 이름으로 쌍둥이를 얻지 않는다 | `VendorDeclaration`, `VendorSet`, `VendorConflict`, `bind_vendor` | 28 |
| `fixtures/`: `mod.rs`, `builders.rs`, `csv_draft.rs`, `csv_slot.rs`, `demo.rs`, `demo_v2.rs`, `registry.rs`, `rules.rs`, `std_pack.rs`, `supply.rs` | 손 fixture(기능 `fixtures`). 1단계와 얼린 std 팩의 타입 파일, `demo` 팩, 부품으로 조립한 레지스트리, 안전 동작 규칙의 사례 표, 2단계에 넓힌 구조체의 빌더, CSV 초안의 판 2 대응표와 그 레지스트리(`csv_draft.rs`, 꾸러미 CSVD: `fixtures/s7/csv/draft/bench-map.toml`, 타입 `example.bench@1`, 그룹 `example.cycle@1`), 슬롯의 판 4 대응표와 std 레지스트리(`csv_slot.rs`, 꾸러미 SLOT-N3: `fixtures/s13/slot/csv/slot-map.toml`과 거부되는 대응표 둘의 손 나무) | `registry_std`, `std_registry`, `registry_demo`, `std_snapshot`, `supply_v1`, `safe_verb_cases`, `device_type`, `TEXT_PRODUCT_SUPPLY`, `registry_csv_draft`, `csv_draft_commands`, `tree_csv_draft_map`, `registry_csv_slot`, `csv_slot_commands`, `tree_csv_slot_map`, 3단계 선언의 손 타입 `rig.bus@1`(`session.rs`, 꾸러미 P3-N1: `TEXT_RIG_BUS`, `rig_bus_resources`, `rig_bus_v1`, `registry_rig_bus`) | 12.2, 19.2, 23.10 |

### 입구

- `Registry`가 중심이다. `Registry::build`는 적재기([`hbs_files`](io.md#hbs_files), [`hbs_cli`](io.md#hbs_cli))가 부르고, 결과는 `RegistrySnapshot`으로 돈다. 가장 많이 쓰이는 것은 `Registry`, `DeviceType`, `CommandId`, `ReadingClass`, `PackState`, `PackPlace`, `Param`, `TypeLookup`, `Reading`, `CommandKind`다.
- 스키마를 다른 데서 읽는 쪽은 `read_type_word`, `read_typed_value`, `read_setting_value`, `read_typed_range`를 부른다(`hbs_plan`의 `settings` 검사). 복사본을 쓰지 않는다.
- 안전 관문 규칙: `safe_verb_faults`(복호기와 `hbs_engine`의 `Engine::new`가 부른다), `release_faults`(`Registry::build`가 팩 자리의 타입을 받을 때 부른다).

### 주의

- 상한: `MAX_CALL_DEPTH`(8, 그룹 호출의 중첩). 레지스트리가 그룹 효과를 도출할 때 쓰고 `hbs_plan`과 `hbs_engine`이 같은 값을 쓴다.
- `model.rs`의 값은 손으로 지으면 불변식을 깰 수 있다. 검사는 `decode_type`에 있고 모델에는 없다.
- `decode_type`은 지적을 모두 남기고, 지적이 하나라도 있으면 타입을 내지 않는다. `Registry::build`는 실패하지 않고 문제를 `RegistryProblem`으로 내용에 남긴다. 어느 것도 몰래 이기지 않는다(I4, I6).
- `fixtures/std_pack.rs`는 `packs/std/types/supply.type.toml`(제품 팩)과 `fixtures/s4/frozen-product/`(얼린 사본)을 싣는다. 제품 팩을 고치면 이 크레이트의 시험이 바뀐 바이트를 본다.
- 코드 주석의 "gate item I1, I3, I9, I11"은 안전 관문의 항목이다(이 파일 머리의 "읽는 법").
- 공통 규칙 말고 이 크레이트에만 걸리는 gate 규칙은 없다.

### 시험

| 무리 | 보는 것 |
|---|---|
| `surface/`, `s2_surface/`, `kind/` | 계약이 적은 trait, `CatalogKind`의 이름 |
| `type_file/`, `decode/`, `forms/`, `cases/`, `principles/`, `diagnostics/`, `schema/`, `properties/` | `decode_type`: 1단계 타입 파일, 5.1절의 원칙과 5.3절의 참조, 5.2절의 지적 종류마다의 사례, 16.5~16.11절의 키 전체, std 파일 근처의 무작위 트리 |
| `std_files/`, `std_types/`, `std_decode/`, `std_limit/`, `safe_lookup/`, `protects/`, `twin_cases/`, `twin_complete/`, `extract/`, `grammar/`, `gate_rules/`, `device_type/` | std 팩의 바이트와 타입, 안전 상태 고르기, 그룹의 보호, 쌍둥이 읽기의 갈래, 추출기 `number`, 공개 문법, 안전 관문 규칙, 멤버 찾기 |
| `registry/`, `build/`, `packs/`, `commands/`, `search/`, `search_rules/`, `keywords/`, `pack_fixtures/`, `demo_pack/`, `vendor_contract/` | 레지스트리의 짓기, 팩과 고정, 멤버 명령과 그룹 명령, 검색, 키워드 항목, 계약 26의 손 값, `demo` 팩, 벤더 색인 |
| `csv_map/` | CSV 대응표 판 1과 판 2의 해석과 거부(꾸러미 CSVD), 판 3의 `[roles]`(꾸러미 REV-CSV1) |
| `session_decl/` | 3단계의 타입 파일 선언(꾸러미 P3-N1): `decl.cases`의 사례마다 지적의 종류, 층, 자리, 받는 사례가 손 타입과 손 선언, 세션의 멤버 명령, 낱말과 상한, 거르기·집계·쌍둥이 세션의 값의 타입(꾸러미 P3-N2K) |
| `builders/`, `support/` | 빌더와 도우미 |

- fixture 폴더: `fixtures/s1/types/`, `fixtures/s1/digests/`, `fixtures/s2/demo/`, `fixtures/s2/digests/`, `fixtures/s3/catalog/`, `fixtures/s3/digests/`, `fixtures/s4/frozen-product/`, `fixtures/s7/csv/`, `fixtures/s9/twin/`, `fixtures/s13/slot/csv/`, 제품 팩 `packs/std/`.
- 돌릴 명령: `.\tools\cargo.ps1 test -p hbs_catalog --all-features`
- 하류: `hbs_plan`, `hbs_engine`, `hbs_record`, `hbs_sim`. 적재와 팩이면 [`hbs_files`](io.md#hbs_files), [`hbs_cli`](io.md#hbs_cli), [`hbs_workspace`](app.md#hbs_workspace). 쌍둥이면 [`hbs_simhost`](io.md#hbs_simhost).

## hbs_bench

### 한 줄 표

| 경로 | 계층 | 실행 파일 | 계약 | 책임(설계 11장) | `src` |
|---|---|---|---|---|---|
| `crates/hbs_bench` | 순수, 셋째 층 | 없음 | [hbs_bench.md](../../interfaces/hbs_bench.md)(계약 16, 23의 몫, 계약 35의 기술 파일) | 벤치, DUT 프로필(`extends`), 시뮬레이션 모델, 매니페스트, 기술 파일, 복호기, 템플릿 파서, 역할 해석, 한계, 안전 지문 | 38개, 10,778줄 |

### 의존

- 쓰는 것: `hbs_text`, `hbs_schema`, `hbs_script`(`extraDeps`: 시뮬레이션 모델의 `when`과 프로필의 `[identify]`가 같은 조건 문법이다). 외부는 dev 의존 `proptest`.
- 쓰는 쪽(일반 의존 18개): 순수 `hbs_plan`, `hbs_engine`, `hbs_record`, `hbs_sim`. IO와 실행 파일 [`hbs_wire`](io.md#hbs_wire), [`hbs_files`](io.md#hbs_files), [`hbs_machine_store`](io.md#hbs_machine_store), [`hbs_link`](io.md#hbs_link), [`hbs_transport`](io.md#hbs_transport), [`hbs_cli`](io.md#hbs_cli), [`hbs_simhost`](io.md#hbs_simhost), [`hbs_driver_std`](io.md#hbs_driver_std), [`hbs_driver_gdb`](io.md#hbs_driver_gdb), [`hbs_driver_t32`](io.md#hbs_driver_t32). 모델과 UI [`hbs_workspace`](app.md#hbs_workspace), [`hbs_assist`](app.md#hbs_assist), [`hbs_view_command`](app.md#hbs_view_command), [`hbs_view_dut`](app.md#hbs_view_dut). dev 의존만: [`hbs_knowledge_mcp`](io.md#hbs_knowledge_mcp).

### 모듈

| 파일 | 하는 일 | 대표 타입·함수 | 계약 절 |
|---|---|---|---|
| `lib.rs` | 모듈 선언과 재수출. 파일을 읽지 않고 다이제스트를 계산하지 않는다는 크레이트 문서 | | 2, 15 |
| `profile.rs` | DUT 프로필의 모델. 역할이 묶인 한계, 테스트가 `$dut.<경로>`로 읽는 값 | `DutProfile`(`limit`, `value_at`, `values`, `source_of`), `Role`, `Rail`, `Limit`, `LimitBinding`, `LimitLookup`, `DutValue`, `Image`, `ImageFormat`, `Var` | 3, 15, 18, 31.5 |
| `dut_file.rs` | DUT 프로필 파일 하나를 읽는다. 키마다 따로 검사하고, 다른 표나 상위 프로필에 기대는 검사는 푼 프로필에서 한다 | (내부) `read_dut_file`, `DutFile` | 16.1~16.6 |
| `decode_profile.rs` | `extends`가 없는 프로필 하나의 복호 | `decode_dut_profile` | 4, 16.7 |
| `layer.rs` | `extends` 사슬: 파일마다 한 층으로 복호하고, 잎을 위로 겹쳐 하나로 푼다 | `DutLayer`, `decode_dut_layer`, `resolve_profile` | 17 |
| `model.rs` | 시뮬레이션 모델: 쌍둥이의 시작 상태와 규칙, 효과 `emit`과 `put`, 응답 규칙 `on` | `SimModel`, `InitialState`, `Rule`, `RuleEffect` | 5, 5.1, 5.5 |
| `decode_model.rs` | 시뮬레이션 모델 트리의 복호 | `decode_sim_model` | 5, 5.1, 5.5 |
| `bench.rs` | 벤치 파일: 책상 하나의 장비 인스턴스와 역할의 배선(공통, DUT 프로필마다) | `Bench`, `Device`, `Address`, `Wire`, `DutWiring`, `decode_bench`, `wires_for` | 19, 20 |
| `wiring.rs` | 프로필 하나에 대한 벤치의 배선을 열린 장비의 보고와 견주어 풀기, DUT 한계와 장비 정격의 교집합 | `resolve_wiring`, `Wiring`, `ResolvedRole`, `WiringProblem`, `intersect`, `EffectiveLimit`(`min_from`), `RatingCheck` | 20, 21, 31.4 |
| `fingerprint.rs` | 안전 지문: 무장한 세션이 묶이는 글. 그 다이제스트는 IO 계층이 계산한다 | `safety_fingerprint_text`, `IdentityNote`, `FingerprintError` | 22 |
| `identity.rs` | 연 장비의 신원 상태: 벤치가 선언한 단서와 열기 응답의 보고를 견준다. 실패하면 닫힌 쪽이다 | `identity_state`, `IdentityState`, `ReportedIdentity`, `IdentityGap` | 31.3 |
| `address.rs` | 전송마다 장비 주소의 꼴과 정규형(장비 잠금의 열쇠). OS 열거와 무관하게 읽는다 | `TransportAddress`(`read`, `normal_form`), `AddressProblem`, `UsbSelection`, `UsbTransport` | 31.2, [4단계 주소 계약](../../interfaces/hbs_bench.md#4단계-주소-계약) |
| `project.rs` | 프로젝트 파일 `hbstudio.toml`: 팩 판과 타입의 주 판 고정, 판과 판 요구의 읽기 | `Project`, `PackPin`, `TypePin`, `Version`, `VersionReq`, `decode_project` | 23 |
| `manifest.rs` | 팩 매니페스트 `pack.toml`: 팩이 선언하는 것 전부(정적으로). 꾸러미 CALC-N1이 출력의 네 종류 키와 뿌리의 `command_vectors`를 더했다 | `PackManifest`, `DriverDecl`, `DriverBody`, `RunSpec`, `CodeCommandDecl`, `ParamSchema`, `OutputSchema`, `OutputKind`, `decode_manifest` | 24, 35 |
| `profile_edit.rs` | 검토 중인 DUT 프로필 편집이 닿는 의미 경로를 확인한다. 범위를 모르면 거부다 | `profile_edit`, `ProfileKeyChange`, `ProfileEditError` | [DUT 프로필 제안 검사](../../interfaces/hbs_bench.md#dut-프로필-제안-검사-6단계-계약-23) |
| `kind.rs` | 복호기 지적의 고정 이름, 심각도, 층. 계약 변경 P2-C가 로컬 층의 둘과 골격 표시 `not-in-this-stage`를 더했고, SUITE-N1이 마지막 골격(`suite.rs`)을 채우며 골격 표시를 없앴다(40개) | `BenchKind` | 6, 25, 33.6 |
| `local.rs` | 벤치의 로컬 층(P2-C, ADR 0057; 본문 꾸러미 LB-N): 로컬 층 파일의 복호(공용 층의 키 `name`·`wiring`·`dut`·`driver`는 `local-key-not-allowed`)와, 두 층을 키 단위로 합친 벤치와 값마다의 층(공용 층에 없는 장비는 `local-device-unknown`). 공용 층의 판 2(`address` 선택)는 `bench.rs`가 읽는다 | `local::BenchLocal`, `local::LocalDevice`, `local::DeviceLayers`, `local::LayeredBench`, `local::decode_bench_local`, `local::layer_bench`, `local::LOCAL_SUFFIX` | 33 |
| `suite.rs` | 실행 묶음 파일(P2-C, ADR 0058)의 모델과 복호(SUITE-N1): 이름, 범위 파일, 중단 낱말, 프로필, 항목(파일과 그 선택). 경로의 꼴과 겹침을 보고 파일을 읽지 않는다 | `suite::Suite`, `suite::SuiteEntry`, `suite::decode_suite`, `suite::SUITE_SUFFIX` | 34 |
| `read.rs` | 복호기들이 함께 쓰는 것: 파일 하나의 지적 모음과 값 하나의 읽기. `None`을 준 읽기는 그 값에 지적 하나를 더했다 | (내부) `Findings`, `text`, `name`, `quantity` | 6, 25 |
| `descriptor.rs` | 기술 파일의 데이터 모델과 순수 복호의 경계. 타입 레지스트리를 모르고, 타입에 대는 검사는 `hbs_plan`이 한다 | `descriptor::Descriptor`, `descriptor::decode_descriptor`, `descriptor::DescriptorKind`, `descriptor::FramingKind`, `descriptor::MAX_CHANNELS` | 32.1, 32.2, 32.4 |
| `descriptor/decode.rs`와 `descriptor/decode/`: `basic.rs`, `encoding.rs`, `exchanges.rs`, `limits.rs`, `simulation.rs` | 기술 파일의 구조 복호. `limits.rs`가 템플릿 수를 먼저 보고, `basic.rs`가 프레이밍·채널·전송·스키마, `exchanges.rs`가 교환·동작·읽기·스트림, `simulation.rs`가 `[sim]` 표, `encoding.rs`가 전송과 프레이밍의 맞음(HID 등)을 본다 | (내부) `Reader` | 32.2, 32.5, 32.6 |
| `descriptor/rsp.rs` | 실행 드라이버 `[driver.test_peer]`의 RSP 가상 타깃 선언(`framing.kind = "rsp"`)의 모델과 구조 복호. 기술 파일이 아니다: 템플릿도 `[sim]`도 없다(꾸러미 REV-DBG-C가 골격, REV-DBG-N이 본문, ADR 0068) | `descriptor::rsp::RspPeer`, `decode_rsp_peer`, `block_bytes`, `RSP_FRAMING` | 36 |
| `template.rs`, `template/parser.rs` | 템플릿 문법. 실행은 기술 파일 드라이버의 몫이다. 부분의 범위는 `Template::text` 안의 UTF-8 위치다 | `template::parse_template`, `template::Template`, `template::TemplatePart`, `template::ValueFormat`, `template::MAX_TEMPLATES` | 32.3, 32.3.1 |
| `fixtures/`: `mod.rs`, `builders.rs`, `demo.rs`, `demo_descriptor.rs`, `demo_v2.rs`, `descriptor.rs`, `descriptor_corpus.rs`, `example.rs`, `files.rs`, `models.rs` | 손 fixture(기능 `fixtures`). 1단계 DUT 파일, 설계 14장 예제 프로젝트, `demo` 프로젝트, 기술 파일의 손 값과 부정 말뭉치. 범위는 실은 글에서 손으로 센다 | `dut_board_a`, `dut_ecu_a`, `bench_desk3`, `sim_ecu_a`, `descriptor_relay8`, `DESCRIPTOR_CORPUS`, `dut_profile`, `role` | 11.2, 27.2 |

### 입구

- 가장 많이 쓰이는 것은 `DutProfile`, `ParamSchema`, `DriverDecl`, `descriptor::Descriptor`, `IdentityState`, `Device`, `Bench`, `ReportedIdentity`, `identity_state`, `Role`, `wires_for`, `TransportAddress`다.
- 복호기: `decode_dut_layer`와 `resolve_profile`(사슬), `decode_bench`, `decode_sim_model`, `decode_project`, `decode_manifest`, `descriptor::decode_descriptor`. 트리는 [`hbs_files`](io.md#hbs_files)가 짓는다.
- 벤치 길: `resolve_wiring`, `intersect`, `identity_state`, `safety_fingerprint_text`. [`hbs_cli`](io.md#hbs_cli)가 벤치를 열 때 부르고, `hbs_engine`도 `identity_state`와 `safety_fingerprint_text`를 부른다. 주소: `TransportAddress::read`와 `normal_form`(드라이버, 장비 잠금의 [`hbs_machine_store`](io.md#hbs_machine_store), [`hbs_cli`](io.md#hbs_cli)).

### 주의

- 상한: 템플릿 `template::MAX_TEMPLATES`(256), `template::MAX_PLACEHOLDERS`(64), `template::MAX_TEMPLATE_BYTES`(4096), `descriptor::MAX_CHANNELS`(1024).
- 쌍둥이 쪽은 기술 파일을 해석하지 않는다(DR-6). `layers.json`의 `api` 규칙 `twins-no-descriptor-parsing`이 `hbs_sim`과 [`hbs_simhost`](io.md#hbs_simhost)에서 이 크레이트의 `descriptor`, `template` 모듈과 기술 파일 fixture(`descriptor_relay8`, `DESCRIPTOR_CORPUS` 등)를 부르지 못하게 한다. 이 모듈에 공개 항목을 더하거나 옮길 때 그 규칙의 경로 목록을 본다.
- 한계, 단위, 배선의 기본값이 없다(I6, I11). 역할의 타입은 여기서 이름뿐이고, 레지스트리에 있는지는 계획이 묻는다.
- `fixtures/descriptor_corpus.rs`는 `macro_rules!` 안의 `include_str!(concat!(..))`로 `fixtures/s3/descriptors/corpus/`를 읽는다. gate는 이 둘을 풀 수 없는 읽기로 본다(기준 커밋에서 작업공간의 풀 수 없는 읽기는 이 둘뿐이다). 그래서 핵심 gate는 `.rs`가 아닌 파일이 바뀔 때마다 이 크레이트를 고르고 시험한다([tools/README.md](../../../tools/README.md#gate-stages)의 Compile-time reads).
- 이 크레이트 자신에게 걸리는 gate 규칙은 공통 규칙뿐이다. 위의 `twins-no-descriptor-parsing`은 이 크레이트의 모듈을 남에게서 지키는 규칙이다.

### 시험

| 무리 | 보는 것 |
|---|---|
| `surface/`, `kind/`, `skeleton/`, `builders/` | 계약이 적은 trait, 지적 종류의 이름, 단계 골격이었던 함수의 답, 빌더 |
| `files/`, `trees/`, `decoded/`, `models/`, `limit/`, `profile_findings/`, `model_findings/` | 1단계 DUT 파일과 트리, 복호, 한계 묶기, 지적 종류마다의 사례 |
| `profile_keys/`, `chains/`, `dut_values/`, `model_effects/`, `model_answers/`, `ecu_a_model/` | 계약 23의 프로필 키, `extends` 사슬, `$dut` 값, 모델의 `emit`·`put`과 응답 규칙, 예제 모델 |
| `bench_files/`, `wire_lists/`, `wiring_table/`, `ratings/`, `fingerprints/`, `project_files/`, `versions/`, `manifest_files/` | 벤치 파일, 배선, 정격 교집합, 안전 지문, 프로젝트 파일과 판, 매니페스트 |
| `addresses/`, `identities/` | 주소의 꼴과 정규형, 신원 상태(계약 변경 S3-CB) |
| `descriptors/`(파일 셋) | 기술 파일의 복호, 말뭉치, 레지스터 형식 |
| `example/`, `example_trees/`, `decode_files/`, `demo_project/` | 예제 프로젝트와 `demo` 프로젝트의 파일과 그 손 값 |
| `properties/` | 아무 트리에 대한 복호기의 성질 |
| `support/` | 도우미 |

- fixture 폴더: `fixtures/s1/project/`, `fixtures/s1/digests/`, `fixtures/s2/example/`, `fixtures/s2/demo/`, `fixtures/s2/digests/`, `fixtures/s3/demo/`, `fixtures/s3/descriptors/`, `fixtures/s3/digests/`, `fixtures/s9/register/`.
- 돌릴 명령: `.\tools\cargo.ps1 test -p hbs_bench --all-features`
- 하류: `hbs_plan`, `hbs_engine`, `hbs_record`, `hbs_sim`. 기술 파일이면 [`hbs_driver_std`](io.md#hbs_driver_std), [`hbs_link`](io.md#hbs_link). 프로필과 벤치면 [`hbs_files`](io.md#hbs_files), [`hbs_cli`](io.md#hbs_cli), [`hbs_workspace`](app.md#hbs_workspace).

## hbs_keymap

계약 변경 KEY-C(ADR 0064, 0065)가 들인 크레이트다. 타입, 상수, 낱말은 KEY-C가, 판정하는 함수(키 글자, 카탈로그, 파일의 행, 유효 표와 충돌, 녹화 후보, 대기)와 표의 읽기 둘은 KEY-N1이 넣었다. 부르는 쪽은 `hbs_workspace`(키 파일의 읽기와 쓰기), `hbs_shell`(기본 표의 선언과 등록된 표), `hbs_view_settings`(키 편집기), `hbstudio`(카탈로그와 적용 함수)다(꾸러미 KEY-G1~G3. 앞의 문장 「부르는 쪽은 아직 없다」는 KEY-N1 때의 것이었다).

### 한 줄 표

| 경로 | 계층 | 실행 파일 | 계약 | 책임(설계 11장) | `src` |
|---|---|---|---|---|---|
| `crates/hbs_keymap` | 순수, 셋째 층 | 없음 | [hbs_keymap.md](../../interfaces/hbs_keymap.md) | 키 글자, 닫힌 문맥, 동작의 정책과 카탈로그, 잠긴 묶음, 사용자 키 파일의 행, 유효 표와 충돌 | 8개, 1,878줄 |

### 의존

- 쓰는 것: `hbs_text`, `hbs_schema`(트리와 범위). 외부 의존은 없다.
- 쓰는 쪽: [`hbs_shell`](app.md#hbs_shell)이 의존할 수 있다(`layers.json`). 모델 `hbs_workspace`와 조립 `hbstudio`는 KEY-G1이 잇는다.

### 모듈

| 파일 | 하는 일 | 대표 타입·함수 | 계약 절 |
|---|---|---|---|
| `lib.rs` | 모듈 선언과 재수출 | | 1 |
| `keys.rs` | 키 글자의 문법(`parse`: 판정의 차례는 모듈 문서), 키 이름 87개, 부품의 키와 시스템 키, 정규형, 잠긴 키의 키 하나 | `Keystroke`, `KeySequence`, `Modifiers`, `KeyError`, `KEY_NAMES`, `COMPONENT_KEYS`, `SYSTEM_KEYS`, `KEY_SEQUENCE_MAX` | 3, 11.3 |
| `context.rs` | 닫힌 문맥 아홉과 그 조상 | `KeyContext` | 4 |
| `action.rs` | 동작 id, 키 정책, 동작의 선언 | `ActionId`, `KeyPolicy`, `ActionDecl` | 5 |
| `catalog.rs` | 잠긴 묶음의 상수, 기본 묶음의 선언, 카탈로그(5.3절의 규칙, id 색인, 잠긴 묶음 둘) | `Catalog`, `DefaultDecl`, `BindingSource`, `CatalogError`, `LOCKED_KEYS`, `LOCKED_ACTION`, `LOCKED_CONTEXTS` | 5, 6, 11.3 |
| `file.rs` | 키 파일 `keymap.toml`의 행과 한도, 트리에서 행 풀기(머리로 쓴 표의 배열만 행) | `UserKeymap`, `Row`, `RowKind`, `RawField`, `KeymapFileError`, `decode_keymap`, `KEYMAP_FILE`, `KEYMAP_VERSION`, `KEYMAP_MAX_BYTES`, `KEYMAP_ROWS_MAX` | 7, 11.3 |
| `reason.rs` | 적용하지 않은 행의 이유 낱말 | `RowReason` | 8 |
| `table.rs` | 행의 판정(8.1절의 차례), 유효 표, 충돌(같은 키·문맥의 무리와 도는 묶음), 후보 판정, 대기의 잇기, 보이는 키와 조합 중의 묶음 | `EffectiveTable`, `Binding`, `RowOutcome`, `Conflict`, `ConflictKind`, `Candidate`, `effective`, `check_candidate`, `continuations` | 8, 9, 10, 11.3 |

### 입구

- `Catalog::new`(조립이 선언들로 짓는다), `decode_keymap`(작업공간이 트리로 부른다), `effective`(적용 함수와 모든 표시의 유일한 원천), `check_candidate`(키 편집기의 녹화), `continuations`(셸의 대기 표시), `EffectiveTable::shown_key`(메뉴·팔레트·툴팁의 키), `EffectiveTable::composition_bindings`(키트의 조합 보호).

### 주의

- 잠긴 `ctrl-shift-f12`는 카탈로그의 상수이고 기본 표가 아니다. 유효 표의 계산 밖에서 마지막에 붙는다(ADR 0065). 이 상수와 정책 표는 안전 렌즈의 별도 검토 대상이다.
- 정책은 이름에서 추정하지 않는다: 선언이 준다. 명령의 정책 원문은 계약 12.2절이다.
- 한도(`KEYMAP_MAX_BYTES`, `KEYMAP_ROWS_MAX`, `KEY_SEQUENCE_MAX`)는 코드 상수이고 설정이 아니다(ST-9).

### 시험

| 무리 | 보는 것 |
|---|---|
| `words/` | 낱말의 철자, 키 이름, 정규형 상수, 잠긴 상수, 생성자 |
| `fixtures/` | `fixtures/s12/keymap/`의 바이트(LF, BOM 없음)와 손 카탈로그·사례 파일의 꼴 |
| `cases/` | `keymap.cases`의 모든 사례를 코드에 비춘다(파일 오류, 행의 줄·결과·이유, 모르는 칸, 표, 충돌), CRLF판, 2049행, 행이 되는 꼴, 파일 오류의 차례. 트리는 `cases/trees.rs`가 `TreeBuilder`로 손으로 짓는다 |
| `grammar/` | 키 글자의 오류마다의 갈래와 낱말, 대소문자와 수식키 차례, 빼기 키, 정규형 왕복과 임의의 글(속성) |
| `catalog/` | 5.3절의 오류마다, 판정의 차례, 기본 묶음의 차례와 출처 |
| `rows/` | 8.1절의 이유마다와 그 차례, `unbind`가 빼는 것, `bind`가 더하는 것 |
| `table/` | 충돌 넷과 이기는 쪽, 잠긴 묶음의 자리, 녹화 후보, 대기, 보이는 키, 조합 중의 묶음 |
| `properties/` | 임의의 행 목록에서 잠긴 묶음과 8·10절의 규칙(속성), 임의의 트리에서 panic 없음(속성) |
| `support/` | 시드를 정한 생성기(`Rng`), 선언·행·키의 도우미, `catalog.lines`로 지은 카탈로그 |

- fixture 폴더: `fixtures/s12/keymap/`(사용자 파일 열여섯, `catalog.lines`, `keymap.cases`).
- 돌릴 명령: `.\tools\cargo.ps1 test -p hbs_keymap --all-features`
- 하류: [`hbs_shell`](app.md#hbs_shell). KEY-G1부터 [`hbs_workspace`](app.md#hbs_workspace), [`hbstudio`](app.md#hbstudio).
## hbs_plan

### 한 줄 표

| 경로 | 계층 | 실행 파일 | 계약 | 책임(설계 11장) | `src` |
|---|---|---|---|---|---|
| `crates/hbs_plan` | 순수, 넷째 층 | 없음 | [hbs_plan.md](../../interfaces/hbs_plan.md)(계약 43, 25) | 결합과 계획: 스키마에 인자 묶기, 바이트 범위 진단, 계획 IR, 정적 검사, 자원 관계, 편집 영향 | 58개, 29,271줄(꾸러미 P3-N1에서 다시 셈) |

### 의존

- 쓰는 것: `hbs_text`, `hbs_schema`, `hbs_script`, `hbs_catalog`, `hbs_bench`. 허가된 예외는 없다. 외부는 dev 의존 `proptest`.
- 쓰는 쪽(일반 의존 13개): 순수 `hbs_engine`, `hbs_debug`. IO와 실행 파일 [`hbs_wire`](io.md#hbs_wire), [`hbs_files`](io.md#hbs_files), [`hbs_knowledge_mcp`](io.md#hbs_knowledge_mcp), [`hbs_cli`](io.md#hbs_cli). 모델과 UI [`hbs_workspace`](app.md#hbs_workspace), [`hbs_assist`](app.md#hbs_assist), [`hbs_view_source`](app.md#hbs_view_source), [`hbs_view_steps`](app.md#hbs_view_steps), [`hbs_view_diagram`](app.md#hbs_view_diagram), [`hbs_view_command`](app.md#hbs_view_command), [`hbstudio`](app.md#hbstudio). dev 의존만: [`hbs_view_review`](app.md#hbs_view_review).

### 모듈

| 파일 | 하는 일 | 대표 타입·함수 | 계약 절 |
|---|---|---|---|
| `lib.rs` | 모듈 선언과 재수출. 계획은 허가가 아니고 가드가 호출마다 선언을 읽는다는 크레이트 문서 | | 2, 18.2 |
| `input.rs` | 계획을 짓는 입력: 테스트 파일과 import 닫힘, 팩 그룹의 명령 파일, 레지스트리, 실행의 DUT 프로필, `duts` 줄이 이름 대는 다른 프로필. 모두 참조이고 계획은 아무것도 쥐지 않는다 | `PlanInput`, `SourceFile`, `ImportTarget`, `DutInput`, `ProcedureLayers`, `Listed` | 2, 4.10 |
| `build.rs` | 한 실행의 테스트 파일을 레지스트리와 DUT 프로필에 묶는다: 파일, 역할, 파일 범위, 진단의 차례. 실행 묶음(SUITE-N1)은 범위 파일을 먼저 묶어 바깥 범위 노드(경로 `suite`)로 두고, 항목마다 그 선택으로 묶고, `suite-scope-test`와 `suite-entry-empty`를 낸다(내부 `build_units`가 둘의 공통 몸) | `build`, `build_run`, `build_with`, `build_run_with`, `build_selected`, `build_run_selected`, `build_suite`. 꾸러미 CSVD의 `unconverted_lines`(내부)가 테스트 파일의 모든 `unconverted` 줄에 `unconverted-line`을 낸다 | 4, 4.11, 4.12, 「실행 묶음의 계획」 |
| `assemble.rs` | 두 적재기(명령줄과 앱)가 같은 한 길로 테스트 파일 하나의 입력을 모은다. 파일은 부르는 쪽이 읽어 준다 | `assemble`, `build_assembled`, `Assembly`, `ListedSource`, `FileOrigin`, `ProfileProcedures` | 4.10.1 |
| `bind.rs` | 입력 하나의 결합 상태와 실행 줄 걷기: 파일과 줄 번호, 줄이 읽는 이름, 칸, 단계 번호, 줄마다의 노드 | (내부) `Binder`, `Unit`, `Ctx` | 3.2, 3.3, 4.10 |
| `roles.rs` | `uses` 줄을 레지스트리의 타입과 DUT 프로필의 역할에 묶고 역할의 안전 상태를 정한다 | (내부) `RoleSlot`, `SafeVerb` | 4.1, 4.10 |
| `head.rs` | 테스트와 파일 범위: 테스트 머리(`id`, `tags`, `duts`, `needs`, `on fail`, `watch`), 실행 프로필에 맞는지, 구획 | (내부) `FileParts`, `polled` | 3.1, 3.2, 4.2, 4.10 |
| `action.rs` | 동작 줄과 `start` 줄: 역할, 타입의 멤버, 이름으로 묶은 인자, 선언된 기본값과 범위, 한계에 묶인 값의 정적 검사 | (내부) `defaults`, `written_arguments` | 3.4, 4.3, 4.7 |
| `observe.rs` | 조건과 창: 조건이 읽는 것, 레벨과 사건의 부류 규칙, 시험과 값, `within` 줄과 그 판정 줄, `let` 줄 | (내부) `Site`, `Source` | 3.5, 3.6, 4.4, 4.5, 4.10 |
| `expand.rs` | 파일, 이름, 호출: `import` 줄과 파일마다의 이름 공간, `call` 줄을 그룹으로 풀어 호출 자리에 펼치기. 코드 명령의 인자 묶기는 따르는 차원(`quantity`, `like:`)과 출력의 타입(`output_type`)을 푼다(꾸러미 CALC-N1) | (내부) `Space`, `Group`, `Procedure` | 3.2, 4.10 |
| `value.rs` | 쓴 값을 선언이 준 타입에 묶는다. 단위는 쓴 단위를 표에서 찾고 바꾸지 않는다. `$dut.<경로>`는 실행 프로필의 값이다 | (내부) `literal`, `fits`, `range_fault` | 3.3, 3.4, 4.3, 4.10 |
| `sequence.rs` | 범위 안 줄의 차례가 쥐는 것: `energize-unset`, `left-held`, `stop-without-start`, `start-duplicate` | (내부) `LineWalk`, `Owner` | 4.13 |
| `node.rs` | 계획의 노드: 실행 줄마다 무엇이 되는지, 창, 판정 줄, 값, 실행이 채우는 이름 | `PlanNode`, `PlanNodeKind`, `PlanValue`, `PlanWindow`, `WindowAnchor`, `Observation`, `PlanTestExpr`, `SlotId`, `Invoke` | 3 |
| `plan.rs` | 계획 IR과 실행 전 문. 필드가 비공개라 이 크레이트 밖에서 계획을 짓거나 바꾸지 못한다. 실행 묶음의 계획은 묶음 범위(`SuiteScope`: 이름, 중단 낱말, 범위 파일, 준비·정리, 항목의 선택, 묶음 파일의 진단)를 지닌다 | `Plan`(`into_runnable`, `suite`, `suite_runs`), `RunnablePlan`, `PlanRole`, `PlanTest`, `FileScope`, `SuiteScope`, `SourceMap`, `RoleSafe` | 2, 3, 6.1, 「실행 묶음의 계획」 |
| `kind.rs` | 결합 층 지적의 고정 이름과 심각도, 파일 하나의 결합이 모으는 지적. 종류는 매크로 `kinds!`의 선언 하나에 철자와 함께 있고, 그 선언에서 `PlanKind::ALL`(모든 종류, 선언의 차례로 한 번씩)과 `as_str`이 생긴다. 그래서 `ALL`은 종류를 빠뜨리지 못한다. 종류를 손 목록으로 아는 시험은 그 목록을 `ALL`에 댄다(꾸러미 BB3-FIX-PROP, 판정 J108. 시험 `tests/scenarios/binding/properties`의 `the_list_of_kinds_holds_every_kind_of_the_crate`) | `PlanKind`, `PlanKind::ALL`, (내부) `kinds!` | 2, 4.9, 4.12 |
| `message.rs` | 줄에서 낱말이 오는 지적의 사람이 읽는 문장. 설계 6.9절의 줄이 규범이다 | (내부) `unresolved_type`, `unit_missing` | 4.13.3 |
| `limits.rs` | 계획의 상한. 넘은 파일은 그 지적을 받고, 계획을 몰래 자르지 않는다 | `MAX_REPEAT`, `MAX_LOOP_DEPTH`, `MAX_EACH_VALUES`, `MAX_PLAN_NODES` | 4.10 |
| `record_lines.rs` | 한 테스트가 기록 한 개에 담기는 줄보다 많이 쓸 것을 실행 전에 알린다. 아래로만 센다 | `warn_record_lines` | 4.12 |
| `render.rs` | 계획 글 `hbs-plan 1`을 쓴다. 다시 읽는 쪽은 없다. 실행 묶음의 계획은 `suite` 블록(준비, 항목, 정리)과 묶음 파일의 진단(`diagnostic suite …`)을 지닌다(꾸러미 SUITE-N2) | `render` | 5 |
| `preflight.rs` | 사전 점검: 돌 수 있는 계획이 대상에서 돌 수 있는지, 아무것도 열기 전에 | `preflight`, `PreflightInput`, `PreflightTarget`, `Preflight`, `Refusal`, `PreflightKind`, `Selection`, `ImageFact`, `selected_tests`, `required_commands` | 6.2, 6.3 |
| `identity.rs` | 프로필의 `[identify]`를 계획에 대기: 가드가 실행의 신원을 먼저 읽는 호출, 역할의 레벨 읽기에 묶인 조건. 사전 점검과 엔진의 맞춤이 이 둘만 쓴다 | `needs_identity`, `identity_check`, `identity_check_for_type`, `bench_role`, `code_needs_identity`, `IdentityCheck` | 6.2, 6.4 |
| `closure.rs` | 테스트 파일의 import 닫힘과 `duts` 줄이 이름 대는 프로필. 읽기는 부르는 쪽이 준다 | `close_imports`, `listed_profiles`, `Closure`, `ImportSource`, `RootFile`, `MAX_CLOSURE_FILES` | 7 |
| `complete.rs` | 테스트 파일의 한 위치에서의 완성. 꾸러미 CALC-G가 `call`의 코드 명령(`CandidateKind::Command`), `call`의 인자와 따르는 차원(`like:<a>`, `quantity`, `unit`)의 값, 값의 `call`(창 밖 `let`·`expect`)과 그 비교 값, 코드 명령의 `let`의 타입을 더했다 | `complete`, `CompletionInput`, `Completion`, `Candidate`, `CandidateKind`, `COMPLETION_ITEMS_MAX` | 8 |
| `declare.rs` | 테스트 파일의 이름과 그것이 선언된 자리(꾸러미 UXR-NAV): `call`의 그룹, 역할, `$dut.` 값, `import`의 파일. 결합의 찾기를 그대로 쓴다 | `name_uses`, `declared_names`, `NameUse`, `Declared`, `NameKind` | 19 |
| `form.rs`, `form/keyword.rs` | 명령 줄 하나의 폼 값(레지스트리 선언, DUT 한계로 좁힘). `keyword.rs`는 키워드 줄(`within`, `wait`, `expect`, `ask` 등)의 폼. 값이 `call`의 출력인 `let` 줄은 그 `call`의 폼이다(꾸러미 CALC-G) | `form`, `FormAnswer`, `Form`, `FormCommand`, `FormField`, `FieldLimit`, `FormError` | 18.3, 18.3.1 |
| `projection.rs` | 테스트 파일 하나의 투영: 화면이 그리는 카드와 타임라인. 반복을 펼치지 않고, 계획이 모르는 길이를 만들지 않는다. 값은 계획의 값이고 측정이 아니다 | `project`, `Projection`, `TestProjection`, `Projected`, `Lane`, `Length`, `LengthUnknown`, `ProjectionError` | 18.4 |
| `reach.rs` | 입력의 `call` 줄이 닿는 팩 그룹 파일. 명령줄과 앱이 이 함수 하나를 부른다 | `reached_pack_groups`, `ReachedGroups`, `OfferedGroup`, `ReachError` | 18.5 |
| `settings.rs` | 벤치 장비의 `settings`와 DUT 역할의 `target`을 드라이버의 매개변수 스키마에 대는 검사. 고치거나 깎거나 버리지 않는다 | `check_device`, `check_target`, `check_table`, `DriverSchema`, `DeviceCheck`, `KeyState` | 18.6 |
| `step_slot.rs` | step의 슬롯의 계획 자료(계약 변경 SLOT-C, ADR 0067)와 그 결합(꾸러미 SLOT-N1): 길이와 계획의 기준점, 슬롯 아래 줄, 순서 기대와 그 보는 열쇠, 끝 읽기, 지적 `slot-length`, `slot-overrun`, `then-other-source`, `then-needs-event`, `at-end-needs-level`. 슬롯 아래 줄은 창의 줄과 같은 `observe.rs`의 `entries`가 묶고, 기준점은 `bind.rs`의 `listed_line`이, 사람의 줄의 `ask-in-slot`·`operator-in-slot`은 `bind.rs`의 `person_refused`가 정한다. 판정 J177의 단계 거부 `not-in-this-stage`는 SLOT-N2가 없앴다. `StepSlot::step`은 `slot` 줄의 단계 참조이고 엔진의 `slot` 줄이 쓴다(SLOT-N2). 투영의 슬롯(`ProjectedSlot`, `MarkMode::Ordered`·`EndRead`)은 `projection.rs`다 | `step_slot::StepSlot`, `PlannedAnchor`, `SlotEntry`, `OrderedExpect`, `EndRead`, `ObservedKey`, `observed_key` | 「SLOT-C」 |
| `session.rs` | 세션, 핸들 읽기, 비밀의 계획 자료(계약 변경 P3-C1, ADR 0061·0062): 세션의 `start`, `update`, 핸들 읽기와 그 필드, 비밀 값의 출처, 잡기의 어림, 표 파일의 꼴 검사 | `session::PlanSessionStart`, `PlanUpdate`, `HandleRead`, `HandleField`, `SecretSource`, `capture_items`, `table_rows`, `TableFileFault` | 「P3-C1」 |
| `session_bind.rs` | 세션의 꼴의 결합(꾸러미 P3-N1): 세션의 `start`(`session-max-live`), `update`(`update-not-allowed`, `handle-not-session`), 핸들 읽기(원천의 첫 이름), `attach-no-artifact`. 묶인 줄의 단계 거부 `not-in-this-stage` | (내부) | 「P3-C1」 |
| `descriptor.rs`와 `descriptor/`: `check.rs`, `parameters.rs`, `rsp.rs`, `simulation.rs`, `templates.rs`, `vendor.rs` | 기술 파일 선언과 벤더 호출의 호스트 쪽 타입 검사. `rsp.rs`는 RSP 가상 타깃의 binding 검사(`validate_rsp_peer`, 꾸러미 REV-DBG-N)다. 드라이버 프로세스에는 레지스트리가 없다. `check.rs`가 본 검사, `parameters.rs`가 값과 타입의 맞음, `simulation.rs`가 `[sim]`, `templates.rs`가 템플릿의 자리 이름과 필드, `vendor.rs`가 벤더 제공자 | `validate_descriptor`, `DescriptorValidation`, `TypedPlaceholder`, `bind_vendor_call`, `BoundVendor`, `VendorBindingError` | 19 |
| `impact.rs`, `impact/discharge.rs` | 따로 묶은 두 계획의 읽기 전용 비교(제안 검토). 반복은 횟수를 곱하고 펼치지 않는다. `discharge.rs`는 역할마다의 방전 대기 구간 | `impact::compare_plans`, `impact::PlanImpact`, `impact::Impact`, `impact::ImpactKind`, `impact::ImpactInput` | [제안에서 달라진 계획](../../interfaces/hbs_plan.md#제안에서-달라진-계획-6단계-계약-25) |
| `scenario_csv/`: `mod.rs`, `cells.rs`, `draft.rs`, `forward.rs`, `reverse.rs`, `state.rs`, `values.rs` | `.hbt`와 여섯 칸 테스트 CSV 사이의 변환. `forward.rs`는 CSV → `.hbt`(엄격한 변환과 초안이 함께 쓰는 슬롯: `operations`, `shape`), `draft.rs`는 CSV 초안과 변환 안 된 줄의 다시 변환(꾸러미 CSVD: `draft`, `reconvert`, `unconverted_lines`), `reverse.rs`는 `.hbt` → CSV(변환 안 된 줄은 그 줄이 원인, 판 2의 `call`·상수·범위), `cells.rs`는 칸 읽기와 쓰기, `values.rs`는 값과 대응(판 2의 낱말·단위·상수), `state.rs`는 끝에 쥔 자원 견주기(`Effect`, 초안의 `hold` 줄). 꾸러미 REV-CSV1(ADR 0066): `cells.rs`가 머리 `Timeout`(`time_header`, `TimeHeader`)과 번호 0·`0x`를 읽고, `forward.rs`가 `[roles]`의 철자(`spelled_role`, `Spellings`)와 충돌 세부의 팩(`lookup_problem`)을, `values.rs`가 없는 타입의 `Declaration`을 맡는다. `Format::csv_table`은 `.hbt`의 CSV 꼴을 행(`CsvRow`: CSV 줄, 레코드, 인용 전의 셀 여섯, 슬롯 줄과 자기 줄)의 `CsvTable`로 주고, `convert`는 그 `text()`다. 거부 이유의 낱말은 `Reason::label` 한 표이고 세부는 `Refusal::detail_in`이다. `Reason::Unmapped`(대응 없음)는 줄이 풀리지만 팩이 CSV 꼴을 선언하지 않은 것이고, `Unresolved`는 이름이 선언되지 않은 것뿐이다(꾸러미 FU3-PLAN, main `fd9a222`, 판정 J47). 뒤에 바뀜(검토 BB3-FN의 F1, 꾸러미 BB3-FIX-FN): `.hbt` → CSV는 대응표를 보기 전에 줄이 풀리는지 본다. `values.rs`의 `declared`가 `reverse_map` 앞에서 역할 타입의 동작·읽기와 인자 이름을 보고, 선언 없는 동작은 `Unresolved`(세부 `역할.동작`), 선언 없는 인자는 `Unresolved`(세부 `역할.동작 · 인자`)다. 대응의 유무와 상관없다. `Unmapped`는 선언된 줄에만 남는다(시험 `tests/scenario_csv/mod.rs`의 `an_undeclared_member_or_argument_is_unresolved_whatever_the_map`). 꾸러미 SLOT-N3(ADR 0067): `forward.rs`의 `test_head`가 테스트마다 `on fail continue`를 쓰고, `shape`가 슬롯을 `slot W ms`와 그 아래 기대(같은 열쇠는 `then`, `level-end`는 `at end`, `absent`는 `never`)로, 기대 없이 W가 직접 대기 이하인 슬롯은 맨 step으로 쓰며, 기대의 대기가 W를 채우면 `waits_fill_the_slot`이다. `reverse.rs`의 `slot_step`과 `expectation`이 `slot` step을 행(동작 먼저, 기대 뒤)으로 쓰고 `on fail continue`가 없는 테스트와 블록 자리의 `within`을 거부한다. `values.rs`의 `Key`가 사건 기대의 열쇠(해석한 값, 선언된 기본값, 이름 차례)이고 `member`가 `absent`의 읽기를 사건으로 본다(`absent / event`) | `scenario_csv::convert`, `scenario_csv::Format`, `Format::csv_table`, `scenario_csv::CsvTable`, `scenario_csv::CsvRow`, `scenario_csv::Refusal`, `scenario_csv::Reason`, `scenario_csv::HEADER`, `scenario_csv::draft`, `scenario_csv::reconvert`, `scenario_csv::unconverted_lines`, `scenario_csv::unconverted_label` | [테스트 CSV 변환의 Rust 표면](../../interfaces/hbs_plan.md#테스트-csv-변환의-rust-표면) |
| `words.rs` | 화면의 계획 낱말을 짓는 한 곳(꾸러미 FU3-PLAN, FU3-KIT): 길이, 기준에서 센 구간, 줄 아래의 창, 지령부터 응답까지의 빗금. 줄바꿈할 덩이(`Words`)로 주어, 단계 보기와 다이어그램이 쉼표나 단위 낱말로 다시 자르지 않는다. 위치 낱말 `POSITION`(= `StatusWord::Plan`), 시계 `RELATIVE`와 머리 `anchored`(`계획 · 상대 · 기준 <기준>`)도 여기다. `hbs_workspace`가 `plan_words`로 다시 내보낸다. 꾸러미 BB3-FIX-UI(검토 BB3-UI의 F6)가 `relative_length`(`Relative · 3 s` / `상대 · 3 s`)와 `slot_unknown`(`Unknown (slot n)` / `모름(슬롯 n)`)을 더했고 `length`의 슬롯 길이도 그것을 쓴다(시험 `a_relative_span_and_a_slot_s_unknown_are_the_plan_s_words`). 단위 시험이 있다 | `Words`, `length`, `interval`, `window`, `anchored`, `command_to_response`, `hatched`, `window_anchor`, `relative_length`, `slot_unknown`, `POSITION`, `RELATIVE` | [계획의 낱말](../../interfaces/hbs_plan.md#계획의-낱말-꾸러미-fu3-plan) |
| `fixtures/`: `mod.rs`, `checks.rs`, `completion.rs`, `csv.rs`, `forms.rs`, `parts.rs`, `scenarios.rs`, `shapes.rs`, `stage2.rs`, `stage3.rs` | 손 fixture(기능 `fixtures`). 시나리오의 계획과 돌 수 있는 계획, 정적 검사 사례, 완성의 손 표, CSV 두 형식의 손 짝과 그 대응표의 레지스트리(`csv.rs`: `fixtures/s7/csv/action-event.*`, 팩 `example`, 꾸러미 FU3-PLAN. 변환기의 시험과 원문 뷰의 CSV 표가 같은 값을 쓴다. 꾸러미 CSVD의 `csv_key`는 키 하나의 짝 `(String, CsvTarget)`), 계획 글의 모든 꼴, 3단계 폼 값과 투영 | `plan_pass`, `runnable_pass`, `plan_s1_boot`, `check_cases`, `completion_cases`, `plan_every_form`, `form_suite_set` | 12.2, 4.13.6, 18.8 |

### 입구

- 계획을 짓는 길: 앱과 명령줄은 `assemble`로 입력을 모으고 `build_assembled`로 묶는다. 한 파일은 `build`, 여러 파일은 `build_run`이다. 결과 `Plan`은 `Plan::into_runnable`을 지나야 `RunnablePlan`이 된다.
- 실행 전: `preflight`(사전 점검), `identity_check`와 `needs_identity`([`hbs_cli`](io.md#hbs_cli)와 `hbs_engine`), `warn_record_lines`([`hbs_cli`](io.md#hbs_cli)의 적재기).
- 화면: `form`(인자 폼), `project`(카드와 타임라인), `complete`(완성), `reached_pack_groups`. 부르는 쪽은 [`hbs_workspace`](app.md#hbs_workspace)이고, 뷰([`hbs_view_command`](app.md#hbs_view_command), [`hbs_view_steps`](app.md#hbs_view_steps), [`hbs_view_diagram`](app.md#hbs_view_diagram))는 그 결과 타입(`FormAnswer`, `Projection`)을 그린다. `project`는 [`hbs_wire`](io.md#hbs_wire)의 지식 계산도 부른다.
- 다른 크레이트가 가장 많이 쓰는 타입은 `RunnablePlan`([`hbs_cli`](io.md#hbs_cli), `hbs_debug`, `hbs_engine`), `Selection`, `SlotId`, `Plan`, `PlanValue`다.

### 주의

- 상한(`limits.rs`, RS-5): `MAX_REPEAT`(1,000,000), `MAX_LOOP_DEPTH`(8), `MAX_EACH_VALUES`(1024), `MAX_PLAN_NODES`(65,536). 그 밖에 `MAX_CLOSURE_FILES`(64), `COMPLETION_ITEMS_MAX`(200), `scenario_csv::MAX_BYTES`(8 MiB), `scenario_csv::MAX_ROWS`(100,000). 그룹 호출의 중첩은 `hbs_catalog::MAX_CALL_DEPTH`다.
- 묶이지 않은 줄은 노드가 없고 지적이 이유를 말한다. 빠진 것을 채우지 않는다(I4, I6). 풀리지 않은 이름이 든 계획은 `into_runnable`을 지나지 못한다.
- 계획은 허가가 아니다. 엔진의 가드가 호출마다 레지스트리와 DUT 프로필의 선언을 다시 읽는다(I12).
- 모든 함수는 순수하다. 파일은 부르는 쪽이 읽어 주고(`assemble`, `close_imports`), 경로를 풀지 않는다.
- 같은 규칙을 두 자리에서 쓰는 곳은 함수 하나를 부른다: `[identify]`는 `identity.rs`(사전 점검과 엔진), 닿는 그룹은 `reached_pack_groups`(명령줄과 앱), `settings` 검사는 `hbs_catalog`의 공개 문법.
- 공통 규칙 말고 이 크레이트에만 걸리는 gate 규칙은 없다.

### 시험

| 무리 | 보는 것 |
|---|---|
| `kind/`, `skeleton/`, `handover/`, `nodes/`, `runnable/`, `selection/` | 지적 종류의 이름과 심각도, 계약 25 골격의 함수, 경계 넘김, 손 계획과 다른 손 꼴의 대조, `into_runnable`, 테스트 고르기 |
| `scenarios/`(파일 스물넷), `cases/`, `checks/`, `profile_column/`, `safe_forms/`, `stage2_fixtures/` | 결합과 정적 검사: 시나리오별 묶음, 지적 종류마다의 사례, `fixtures/s2/checks/`의 사례 파일과 설계 6.9절 말뭉치, 표의 프로필 칸, 안전 선언 |
| `preflight/`(파일 셋) | `preflight`의 거절 종류마다의 사례 |
| `plan_texts/` | `render`의 계획 글과 `fixtures/s2/plans/`의 기준 |
| `completion_table/` | 완성의 손 표 |
| `stage3/`(파일 일곱), `keyword_form/` | 3단계 넓힘: 폼 값, 투영, 닿는 그룹, `settings`·`target` 검사, 키워드 줄의 폼 |
| `descriptor_contract/`(파일 셋) | 기술 파일의 타입 검사와 벤더 결합 |
| `impact/`, `scenario_csv/`, `csv_draft/`, `csv_external/`, `csv_slot/` | 계획 비교, CSV 변환, CSV 초안과 다시 변환과 대응표 판 2의 두 방향(꾸러미 CSVD), 외부 CSV의 관례·`[roles]`·다른 팩의 타입(꾸러미 REV-CSV1), 슬롯·순서 기대·끝 읽기·부재 기대의 두 방향과 `fixtures/s13/slot/csv/`의 손 기준(꾸러미 SLOT-N3). s7의 기대 `.hbt`는 `fixtures/s13/slot/csv/restated/`를 읽는다 |
| `properties/` | 생성한 파일에 대한 `build`의 성질 |
| `slot_plan/` | 슬롯의 계획(꾸러미 SLOT-N1): 열쇠의 사례, `fixtures/s13/slot/syntax/plan-refused.diag`의 결합 지적 일곱, `plan/slot.timeline`과 계획의 슬롯, 기준점, `slot-overrun`의 알려진 대기, 완성의 `slot`·`then`, 계획 글의 `step_slot`, 손 파일의 계획이 돌 수 있음(SLOT-N2) |
| `session_plan/` | 세션과 비밀의 계획(꾸러미 P3-N1): `plan-refused.diag`와 결합 진단, `session.hbt`의 단계 거부, 원천의 첫 이름, 계획 글, 잡기 어림, 표 파일 셋, 완성 |
| `support/` | 도우미 |

- fixture 폴더: `fixtures/s2/checks/`, `fixtures/s2/plans/`, `fixtures/s2/errors/`, `fixtures/s6/review/`, `fixtures/s7/csv/`, `fixtures/s13/slot/`.
- 돌릴 명령: `.\tools\cargo.ps1 test -p hbs_plan --all-features`
- 하류: `hbs_engine`, `hbs_debug`, [`hbs_cli`](io.md#hbs_cli), [`hbs_workspace`](app.md#hbs_workspace). 투영과 폼이면 [`hbs_view_steps`](app.md#hbs_view_steps), [`hbs_view_diagram`](app.md#hbs_view_diagram), [`hbs_view_command`](app.md#hbs_view_command). 투영의 전송 모양이면 [`hbs_wire`](io.md#hbs_wire).

## hbs_engine

### 한 줄 표

| 경로 | 계층 | 실행 파일 | 계약 | 책임(설계 11장) | `src` |
|---|---|---|---|---|---|
| `crates/hbs_engine` | 순수, 다섯째 층 | 없음(엔진 프로세스 `hbs.exe engine`은 [`hbs_cli`](io.md#hbs_cli)가 이 상태 기계를 몬다) | [hbs_engine.md](../../interfaces/hbs_engine.md)(계약 21의 엔진 몫, 29d, 32a), [safety-gate.md](../../interfaces/safety-gate.md)(32a의 관문 목록) | IO 없는 실행 핵: 가드, 관측자, 판정 규칙, 자원, 안전 계획과 사다리, 디버그 제어 | 30개, 24,934줄(꾸러미 P3-N1에서 다시 셈) |

### 의존

- 쓰는 것: `hbs_schema`, `hbs_script`, `hbs_catalog`, `hbs_bench`, `hbs_plan`, `hbs_record`(`extraDeps`: 엔진이 기록 줄을 `hbs_record::EventBody`로 낸다). dev 의존: `hbs_sim`(시나리오 시험만), `hbs_text`, `proptest`.
- 쓰는 쪽: [`hbs_cli`](io.md#hbs_cli), [`hbs_link`](io.md#hbs_link). 다른 크레이트는 없다.

### 모듈

| 파일 | 하는 일 | 대표 타입·함수 | 계약 절 |
|---|---|---|---|
| `lib.rs` | 모듈 선언과 재수출. 기록 깊이 상한이 실행이 여는 범위의 깊이보다 깊은지 컴파일 때 단언한다 | | 2 |
| `engine.rs` | 엔진: 한 실행을 상태 기계로. 짓기, 입력 하나에 효과 목록, 벤치 세션과 벤치 실행 고르기, 무장 미리보기, 디버그 설정 | `Engine`(`new`, `bench_session`, `handle`, `select_bench_run`, `bench_arm_preview`, `inspection`, `is_finished`), `EngineError`, `UnsupportedCause`, `roles_to_open` | 2, 3, 4 |
| `port.rs` | 엔진과 호스트의 경계: 호스트가 알리는 것과 엔진이 시키는 것. 장비 포트는 `Effect::Call`과 `Input::Reply`의 짝이고, 시각은 입력의 `now`와 `at`뿐이다 | `Input`, `Effect`, `CallReply`, `ExchangeOutcome`, `UnknownCause`, `OpenedRole`, `StreamBatch`, `Observed`, `RunEnd`, `PersonRequest` | 4, 5, 7 |
| `target.rs` | 실행이 모는 대상과 설정. 대상과 무장 여부가 원천과 시계 이름을 정한다(시뮬레이션은 `virtual`, 벤치와 무장 세션은 `engine`) | `RunTarget`, `RunConfig`, `SessionShape` | 4.2, 17.1 |
| `fit.rs` | 돌 수 있는 계획을 엔진이 받은 선언(레지스트리, DUT 프로필)에 맞추고, 실행이 여는 역할을 정한다. 실행 묶음의 범위가 돌면 그 준비와 정리의 줄도 맞추고 그 역할을 연다 | (내부) `fit`, `Fitted`, `RoleFit` | 3, 16.9, 16.11 |
| `guard.rs` | 가드: 엔진이 하려는 호출을 `CheckedCall`로 바꾸는 유일한 모듈. 효과 등급, 그룹, 한계, `requires_fresh`, 영역을 레지스트리·DUT 프로필·열린 접속점의 보고에서 읽고, 계획 노드에서 읽지 않는다 | `CheckedCall`, `RecoverySession`, `RecoveryConfirmation`, (내부) `admit`, `Refusal` | 6, 16.11 |
| `call.rs` | 가드가 통과시킨 호출 하나의 내용(인코딩할 평범한 데이터) | `CallParts`, `CallKind`, `CallCause`, `CallSerial` | 4.3 |
| `run.rs` | `Engine::handle` 뒤의 실행: 실행이 선 자리, 걸린 교환, 단계마다의 기록 줄. 열린 역할의 안전 계획을 저장하고 범위를 걸은 뒤 안전화하고 끝낸다. 실행 묶음의 중단 정책을 위해 실행이 쓴 줄을 테스트 하나씩 접는다(`suite_fold`, `suite_verdict`, `fold_answer`). 접기의 결함은 실행의 오류로 끝내 안전 순서가 돈다(`suite_fault`) | (내부) `Run`, `Context`, `Stage`, `Pending` | 4, 5, 16 |
| `walk.rs` | 계획의 파일 범위 걷기(파일 `setup`, 고른 테스트, 파일 `teardown`, 해제). 노드 목록마다 프레임 하나, 폴링하는 줄. 실행 묶음은 그 바깥에 묶음 범위(준비, 정리, 해제)와 중단 정책(`suite_begin`, `suite_end`, `suite_policy`)을 둔다. 슬롯 step의 걷기는 `walk/slots.rs`다. 이 계층에서 가장 큰 파일(6,800줄쯤) | (내부) `Walk`, `step`, `leave_all`, `release_scope` | 5.2~5.6, 16.6~16.11 |
| `walk/slots.rs` | step의 슬롯을 걷는다(꾸러미 SLOT-N2, ADR 0067): 슬롯의 상태(`SlotRun`)와 단계(관측자 준비, 줄, 끝: 다음 슬롯의 준비, E까지의 유지, 끝 읽기), 슬롯 줄의 판정을 끝까지 잡아 두기, 넘김의 표지, `slot` 줄, 정지·일시 정지·실행의 끝이 열린 슬롯에 하는 일, 격자의 사슬(`Chain`). 회차 3(판정 J192): 슬롯 줄의 오류는 곧 멈춤(`erred`, `top_erred`), 슬롯 끝의 멈춤은 `slot` 줄을 `leave` 바로 앞에(`SlotPhase::Judged`), 유지·끝 읽기 중의 멈춤 자리는 `slot` 줄(`standing`), 앞 슬롯의 유지 중에 채워질 값의 줄은 들어갈 때 다시 만듦(`SlotRun::ready`), 슬롯 사이의 일시 정지(`pause_chain`) | (내부) `SlotRun`, `SlotPhase`, `SlotLine`, `Chain`, `begin`, `ending`, `cut`, `pause`, `erred`, `standing` | 「SLOT-C」 |
| `judge.rs` | 판정: 조건 대 값, 창 밖 `expect`의 한 번 읽기, 폴링 줄의 표본, 채널의 끝 상태. 표본의 구간은 그 읽기의 교환 구간(호스트가 준 시각)이고, 어댑터가 값과 함께 보고한 시각은 기록만 한다 | (내부) `holds`, `check`, `end_state` | 5.3, 5.4, 5.7, 16.5, 16.7, 16.8, 16.12 |
| `stream.rs` | 사건 관찰자: 구독의 연속성과 워터마크, 사건 읽기를 보는 줄의 판정. 줄은 장벽으로 무장한다. 순서 기대는 사건 줄 하나(`EventKind::Ordered`)이고, 슬롯이 열리기 전에 받은 항목은 상한 `MAX_HELD_ITEMS`까지 잡아 두었다가 다시 본다(SLOT-N2). 관측이 끊기면 순서 기대는 그 앞에 받은 사건의 자리만 판정한다(`keyed_before_break`, 회차 3) | (내부) `Subscription`, `EventLine` | 16.3, 16.4, 16.7, 16.8, 16.13 |
| `value.rs` | 줄이 돌 때 푸는 계획 값, `let`과 반복 변수의 칸, 안전 상태 확인 조건의 값을 선언된 타입에 묶기. 계산 값의 근원(`inputs_of`)과 근원 원소의 약함(`weak_input`: 약한 출처나 「모름」 낱말, 꾸러미 CALC-N1) | (내부) `resolve`, `Slots`, `bind`, `inputs_of`, `weak_input` | 16.11 |
| `control.rs` | 명령 경계에서의 명시적 제어: 사람의 정지, 실행의 끝, 끝 뒤에 받은 끝. 호스트 타이머 혼자 권한을 주지 않는다 | (내부) `Control`, `say_end` | 17.12.1~17.12.3, [FX-STOP](../../interfaces/hbs_engine.md#fx-stop-사람의-정지와-기록-fr-판정-96-d-1) |
| `command.rs` | 엔진 안의 걸린 외부 코드 명령 하나. 어댑터는 형식 역할에 대고, 호스트가 연결의 요청 id를 엔진의 호출에 잇는다. 계산 명령(꾸러미 CALC-N1)은 근원을 지니고 콜백을 거부하며, 출력은 그 호출의 타입으로 대조한다 | `command::Invocation`, `command::Launch`, `command::Callback`, `command::Input`, `command::Effect`, `command::prepare`, `command::place_in_call`, `command::unit_in_call` | [5단계 계약 39 · 코드 명령](../../interfaces/hbs_engine.md#5단계-계약-39--코드-명령) |
| `manual.rs` | 수동 조작: 살아 있는 세션과 같은 일회용 `CheckedCall`을 쓴다 | `manual::Request` | [계약 39의 디버그·수동·코드 명령 제어](../../interfaces/hbs_engine.md#계약-39의-디버그수동코드-명령-제어-판정-80) |
| `debug.rs` | 실행 중 디버거 결정. 다음 호출을 보낼 실행의 몫이다 | `DebugAction`, `DebugPhase`, `DebugPosition` | [계약 39의 디버그·수동·코드 명령 제어](../../interfaces/hbs_engine.md#계약-39의-디버그수동코드-명령-제어-판정-80) |
| `inspect.rs` | 디버그 멈춤이 보이는 것: 범위가 쥔 것, 디버거 대상의 상태, 무장한 관찰자. 멈춘 자리의 이름과 멈춘 까닭의 판정(`VerdictLedger`, 꾸러미 UXR-W3J)도 여기다. 엔진이 이미 가진 것만이고 호출을 하지 않는다 | `Inspection`, `HeldEntry`, `TargetEntry`, `ObserverEntry`, `Bounded`, `INSPECTION_ENTRIES_MAX` | [FX-LIVE](../../interfaces/hbs_engine.md#fx-live-멈춤의-들여다보기-fr-gap-5-fr-uxb-1-설계-8장-실시간-들여다보기) |
| `safety.rs` | 계약 32a의 주소 없는 값과 상한. IO 쪽이 결과를 이 값으로 바꿔 넣는다. 어느 값도 무장 토큰이나 가드를 건너는 허가가 아니다 | `SafetyInput`, `SafetyEffect`, `SessionDescription`, `SessionPermit`, `ArmRequest`, `ConnectionFailure`, `MAX_CONNECTIONS`, `IDLE_LIMIT_MS` | 17.1, 17.2, 17.8 |
| `session.rs` | 세션의 비공개 사실과 권한. 주소, IO, 벽시계, 공개 무장 토큰이 없다. 장비 상태와 안전화 예산 | (내부) `Session`, `DeviceState` | 17.2, 17.9 |
| `session_run.rs` | 시각 찍힌 호스트 사실로 세션 전이를 몬다 | (`Run`의 메서드) | 17.3 |
| `arming.rs` | 선언된 보호 검사와, 일부만 들어간 뒤의 한도 있는 되돌리기 | (내부) `Arming`, `Check` | 17.5, 17.15.1 |
| `journal.rs` | 통전 기록부의 의도: 가드 호출보다 먼저 남긴다. 확인은 RPC id와 무관하다 | (내부) `Journal`, `Authorization` | 17.10 |
| `ladder.rs` | 연결마다 한도 있는 안전 순서(사다리). 모든 전이가 호스트 사실 하나를 소비한다. 종료·재시작 걸음의 기한 뒤에 빚진 답(늦은 결과)을 기다려 받는다(`Phase::Late`, `Phase::Closing`). 어댑터를 끝내고 다시 열지 못한 접속점은 뒤 회차에 보내지 않고 닫는다(`close_gone_lanes`, 장비의 `adapter_gone`) | (내부) `Safety` | 17.9, 17.9.1 |
| `sim_safety.rs` | 시뮬레이터 세션에서 동적 해제가 같은 저장 계획 경계를 쓴다 | (내부) `StoredPlan`, `Deferred` | 17.9 |
| `slot.rs` | 슬롯의 시간 규칙(계약 변경 SLOT-C, ADR 0067): 기준점(격자), 넘김과 늦은 것, 순서 기대의 자리 대기. 순수 함수 셋이고 걷기(`walk/slots.rs`)와 사건 줄(`stream.rs`)이 부른다(꾸러미 SLOT-N2) | `slot::slot_start`, `slot::slot_overrun`, `slot::place_ordered`, `slot::PreviousSlot`, `slot::SlotFacts`, `slot::Placement` | 「SLOT-C」 |
| `safe_order.rs` | 연결마다 끝 교환 하나로 역할 순서가 서는지. 시뮬레이션 호스트는 첫 계획을 저장하기 전에 부른다 | `validate_safe_order`, `validate_session_order`, `SafeOrderBinding` | 17.9, [FX-ENG1](../../interfaces/hbs_engine.md#fx-eng1-정지제어-상실끝-안전화-fr-판정-96) |
| `fixtures/`: `mod.rs`, `command_callbacks.rs`, `kick_lane.rs` | 개발 전용 연습 세션의 입구(기능 `fixtures`). `command_callbacks.rs`와 `kick_lane.rs`는 `#[cfg(test)]` 단위 시험이다 | `rehearsal_config` | 12, 17.1 |

### 입구

- [`hbs_cli`](io.md#hbs_cli)가 `Engine::new`(또는 `Engine::bench_session`)로 짓고, `Engine::handle`에 `Input`을 하나씩 넣고, 돌아온 `Effect`를 차례대로 한다.
- [`hbs_link`](io.md#hbs_link)가 `CheckedCall`을 받는다(`CheckedCall::into_parts`). 안전 사실은 `SafetyInput`으로 넣고 `SafetyEffect`로 받는다. 코드 명령은 `command::Invocation`, `command::Launch`로 잇는다.
- 설정: `RunConfig`(`RunTarget::Simulated` 또는 `RunTarget::Bench`, `SessionShape`, 호출 기한).

### 주의

- 상한(`safety.rs`): `MAX_CONNECTIONS`(16), `MAX_KICK_DEVICES_PER_CONNECTION`(8), `IDLE_LIMIT_MS`(300,000), `PAUSE_LIMIT_MS`(60,000), `T1_MS`(1,000), `T2_MS`(5,000), `TEARDOWN_LIMIT_MS`(10,000), `KICK_PERIOD_MS`(250), `WATCHDOG_PERIOD`(2 s), `WATCHDOG_MIN_PERIOD`(1 s). 그 밖에 `INSPECTION_ENTRIES_MAX`(64).
- 가드만 `CheckedCall`을 만들고, 거부된 호출은 아무것도 만들지 않는다(I12, 품질 규칙 HB-11). 가드는 계획 노드가 아니라 선언과 열린 접속점의 보고를 읽는다. 한계를 넘는 호출은 거부하고 깎지 않는다.
- 시각은 입력으로만 온다. 엔진은 시계를 읽지 않는다. 판정은 호스트가 준 시각으로 하고, 어댑터가 값과 함께 보고한 시각은 기록만 한다. 기록의 시계 이름은 `RunConfig::clock`이 정한다: 시뮬레이션은 `virtual`, 벤치와 무장 세션은 `engine`(I5).
- 호출은 한 번만 보낸다. 응답을 잃은 호출은 `UnknownCause`가 붙은 "알 수 없음"이다(I7, `port.rs`).
- 연습 세션(`SessionShape`의 `REHEARSAL`)은 기능 `fixtures`가 켜진 빌드에서만 지어진다. 제품 코드는 짓지 못한다.
- 엔진은 쌍둥이를 모른다. `hbs_sim`은 dev 의존이고 일반 의존이 될 수 없다(`Cargo.toml`의 주석, 계약 머리).
- gate: 모델 크레이트는 `hbs_engine`에 [`hbs_engine_client`](io.md#hbs_engine_client)를 거쳐서만 닿는다(`layers.json`의 `reach` 규칙, DR-4).
- 코드와 시험 주석의 "gate item I3" 같은 번호는 안전 관문의 항목이다(이 파일 머리의 "읽는 법").
- `walk.rs`(6,828줄, SLOT-N2 뒤), `run.rs`(1,999줄), `ladder.rs`(1,731줄), `guard.rs`(1,396줄)가 크다. 고칠 자리를 찾을 때는 계약 절에서 시작한다.

### 시험

| 무리 | 보는 것 |
|---|---|
| `surface/`, `inputs/`, `replies/`, `fitting/` | 경계의 작은 전체 함수, 받지 않는 입력, 응답 종류마다의 사례, `Engine::new`의 맞춤 |
| `slots/` | 슬롯(SLOT-N2): `fixtures/s13/slot/engine/cases.timeline`의 사례 열둘을 주입한 시계의 포트로 돌려 기대 줄과 견줌, 판 6 접기, 넘김만 있는 통과, 끝 읽기 뒤, 격자의 준비, 창의 순서 기대, 슬롯 안 일시 정지 |
| `guard/`, `windows/`, `compare/`, `context/`, `safing/`, `lost/`, `live/`, `debug/` | 가드, 창과 판정, 값과 시험의 비교, 줄의 문맥, 안전 계획과 끝 안전화, 포트 상실, 멈춤의 들여다보기, 디버그 |
| `scenarios/`, `replay/`, `steps/`(파일 둘), `lines/` | 시뮬레이터 시나리오(쌍둥이 포트), 재생 상대 시나리오, 두 손 꼴의 대조, 손으로 쓴 기대 |
| `stage_two/`(파일 열넷) | 계약 29d: 선언, 폼, 가드, 범위, 칸, 스트림, 시나리오 |
| `stage_three/`(파일 스물여섯) | 계약 32a의 세션: 무장, 제어, 일지, 결함 위치, 해제, 이미지, 사다리 위치와 각 FX 꾸러미의 행 |
| `gate_inputs/`(파일 둘) | 손 입력의 모양. 안전 관문을 통과했다고 주장하지 않는다 |
| `properties/` | 무작위 응답 위의 엔진 성질 |
| `harness/`, `support/` | 실행이 끝날 때까지 포트의 답을 넣는 손 하네스와 도우미 |

- fixture 폴더: `fixtures/s3/gate/`, `fixtures/s3/adapter/`. 그 밖에는 상류 크레이트의 fixture(`hbs_catalog`, `hbs_schema`, `hbs_bench`, `hbs_record`, `hbs_plan`, `hbs_script`)와 dev 의존 `hbs_sim`의 세계를 쓴다.
- 돌릴 명령: `.\tools\cargo.ps1 test -p hbs_engine --all-features`
- 하류: [`hbs_cli`](io.md#hbs_cli), [`hbs_link`](io.md#hbs_link). 이 둘의 시험은 실행 파일을 띄운다(`layers.json`의 `testBins`).

## hbs_record

### 한 줄 표

| 경로 | 계층 | 실행 파일 | 계약 | 책임(설계 11장) | `src` |
|---|---|---|---|---|---|
| `crates/hbs_record` | 순수, 다섯째 층 | 없음 | [hbs_record.md](../../interfaces/hbs_record.md)(계약 19의 순수 몫, 29c, 53) | 사건 모델, 판정 접기, 내보내기 | 31개, 15,964줄(꾸러미 P3-N1에서 다시 셈) |

### 의존

- 쓰는 것: `hbs_text`, `hbs_schema`, `hbs_script`. 기능 `fixtures`가 켤 때만 선택 의존 `hbs_catalog`, `hbs_bench`. 외부는 dev 의존 `proptest`. `hbs_plan`에 의존하지 않는다: 단계 참조는 `hbs_schema`의 이름이라 기록은 계획 없이 읽고 접는다.
- 쓰는 쪽(일반 의존 7개): 순수 `hbs_engine`. IO와 실행 파일 [`hbs_wire`](io.md#hbs_wire), [`hbs_run_store`](io.md#hbs_run_store), [`hbs_link`](io.md#hbs_link), [`hbs_cli`](io.md#hbs_cli). 모델과 UI [`hbs_runs`](app.md#hbs_runs), [`hbs_view_results`](app.md#hbs_view_results). dev 의존만: [`hbs_control_mcp`](io.md#hbs_control_mcp), [`hbs_files`](io.md#hbs_files).

### 모듈

| 파일 | 하는 일 | 대표 타입·함수 | 계약 절 |
|---|---|---|---|
| `lib.rs` | 모듈 선언과 재수출. 기록이 실행의 원천이고 결과와 종료 코드는 줄에서 접는다는 크레이트 문서 | | 2, 3 |
| `event.rs` | 기록 줄: 줄 종류마다 구조체 하나와 그것에 번호를 붙이는 사건. 줄의 필드 이름은 [`hbs_wire`](io.md#hbs_wire)에 있고 여기는 타입 있는 필드뿐이다 | `Event`, `EventBody`, `Header`, `Enter`, `Leave`, `ActionEvent`, `VerdictEvent`, `LetEvent`, `FaultEvent`, `EndStateEvent`, `Refused`, `RECORD_VERSION`, `RECORD_VERSIONS_READ` | 4.1, 4.2, 4.4, 4.6 |
| `value.rs` | 기록 줄이 쥔 값. 그 기록 머리의 단위 표로 읽고, 표에 없는 단위는 쓴 그대로 `UnknownUnit`으로 둔다 | `LineValue`, `LineQuantity`, `LineLimitNote`, `UnknownUnit` | 4.5 |
| `spelling.rs` | 기록 핵심의 닫힌 라벨 철자 표(매크로) | (내부) `spellings` | 4.3 |
| `stage_three.rs` | 계약 53의 기록 데이터와 철자: 무장, 신원, 연결, 사다리, 정지, 일시 정지, 제어 상실, 돌지 않음. 이 값은 무장 허가를 주지 않는다 | `ArmEvent`, `ArmState`, `BenchHeader`, `DeviceIdentity`, `LadderEvent`, `NotRunReason`, `RunEndEvent`, `VerificationLevel`, `MAX_RECORD_LINES`, `MAX_RECORD_LINE_BYTES` | 20 |
| `person.rs` | 기록 판 4의 사람의 줄: `ask`가 묻고 `operator`가 알린 것과 답. 답은 장비 읽기가 아니라 `Origin`이 없다 | `PersonEvent`, `PersonCut`, `OperatorAnswer` | [기록 판 4: 사람의 줄](../../interfaces/hbs_record.md#기록-판-4-사람의-줄-fx-ask1-gen-r-21-adr-0043) |
| `started_by.rs` | 실행을 시작한 쪽: `run.start`의 선택 멤버 `requested_by`와 머리의 선택 멤버 `started_by`. AI 조작이 시작한 실행에만 있다. 사람이 읽는 글(`text_in`)과 경고 여부(`warns`)도 여기 하나이고, 결과 보기, 실행 패널의 행, `hbs export`의 알림 줄이 부른다(꾸러미 FU-GB, main `af19d08`) | `started_by::StartedBy`, `started_by::StartedByRecord`, `started_by::AgentName`, `started_by::AgentApproval`, `StartedBy::text_in`, `StartedByRecord::text_in`, `StartedBy::warns` | [시작한 쪽](../../interfaces/hbs_record.md#시작한-쪽-계약-59-adr-0045) |
| `version5.rs` | 기록 판 5의 새 값(계약 변경 P2-C, ADR 0057~0059): 머리 장비의 값마다의 층, 머리의 묶음, 묶음 중단의 줄, 계산 값의 근원 하나. 판은 한 번 올랐고 세 꾸러미의 멤버가 함께 판 5다. 계산 값의 근원을 담는 멤버(`CommandValue::from`, `LetEvent::computed_from`, `VerdictEvent::computed_from`)는 CALC-N1이, 벤치 층의 멤버(`InputKind::Bench`·`BenchLocal`, `DeviceIdentity::layer`, 판 5 앞 머리의 `Misplaced`)는 LB-N이, 묶음의 멤버(`Header::suite`, `EventBody::SuiteStop`, 철자 `suite`·`suite_scope`·`suite_setup`·`suite_teardown`·`suite_setup_failed`·`suite_stopped`, `RunResult::suite_stop`·`suite_setup_failed`·`suite_scope`, `TestResult::suite_setup_failed`)는 SUITE-N1이 넣었다(`event.rs`, `stage_three.rs`, `fold.rs`, `streaming.rs`) | `version5::DeviceLayers`, `version5::SuiteHeader`, `version5::SuiteStopEvent`, `version5::ComputedInput` | [hbs_record.md](../../interfaces/hbs_record.md)의 「기록 판 5」 |
| `version6.rs` | 기록 판 6의 새 줄과 라벨(계약 변경 SLOT-C, ADR 0067): `slot` 줄, 기준점, 넘김과 그 늦은 것, 앞 판 라벨에 더한 철자 둘(`Mode::ExpectAtEnd`, `VerdictNote::SlotOverrun`). 판 6의 접기는 `fold.rs`, 내보내기는 `export.rs`·`lines.rs`(꾸러미 SLOT-N2) | `version6::SlotEvent`, `SlotAnchor`, `Overrun`, `OverrunCause` | 「기록 판 6」 |
| `fold.rs` | 기록을 판정과 종료 코드로 접는다. 결과는 기록에 저장하지 않고 늘 줄에서 다시 접는다. 판 5의 규칙 4(계산 값의 근원은 출처 `computed`의 줄에만)는 `computed_fits`다. 규칙 1~3(묶음 중단의 줄, 묶음 범위의 자리, 묶음 준비 실패)은 `suite_stopped`, `enter`, `suite_left`이고, 묶음 중단의 `not_run`은 종료 2를 주지 않는다. 판 6의 규칙 1~4(`slot` 줄의 자리, `held_to`와 `overrun`, 결과의 `slot_overruns`·`notes`, `ordinal`·`read_late`의 자리)는 `slot`, `slot_members`, `SLOT_SINCE`다(SLOT-N2). 파일 범위의 넘김은 `FileResult::slot_overruns`, 판 6 `mark`의 다음 슬롯 자리는 `Open::next_sibling_step`이다(회차 3) | `fold`, `exit_code`, `RunResult`, `TestResult`, `ScopeResult`, `LineResult`, `ExitCode`, `FoldError`, `MAX_SCOPE_DEPTH` | 6, 7 |
| `streaming.rs` | 흐르며 읽는 쪽과 조각을 읽는 쪽이 함께 쓰는 한도 있는 접기. 열린 범위와 쌓인 결과만 쥐고 사건 목록을 쥐지 않는다. `TestFold`(SUITE-N1)는 테스트 하나씩의 접기로, 엔진의 중단 정책이 테스트의 판정을 기록의 접기 그대로 읽는다 | `RecordFold`, `TestFold` | 20.3, 「기록 판 5」 |
| `export.rs` | 접은 실행의 보고서 투영(JUnit, CSV). 실행이 품은 테스트 파일 사본에서 테스트 id를 읽는다. 판 3의 경고(CSV `warnings`, JUnit `warning` 속성)는 `slot_warning`이다(SLOT-N2). 테스트 밖 슬롯의 경고는 CSV `[run]` 행과 JUnit 묶음의 속성이다(회차 3) | `export`, `ExportFormat`, `ExportSource`, `ExportError`, `test_ids`, `EXPORT_VERSION` | [내보내기 판 2](../../interfaces/hbs_record.md#내보내기-판-2-fx-eng1-fr-ver-13gen-x-08gen-r-18), [AI 조작: 테스트 id의 읽기](../../interfaces/hbs_record.md#ai-조작-테스트-id의-읽기-계약-59-꾸러미-aic-f-수정-회차-2) |
| `lines.rs` | 기록의 줄 보고서: 판정 줄과 측정 줄마다 CSV 한 행, 판 2에서 `slot` 줄마다 한 행과 열 `notes`(SLOT-N2). 기록에 없는 값은 빈 칸이고 0이나 기본값이 아니다 | `export_lines`, `export_report`, `RecordLines`, `ExportKind`, `LINE_EXPORT_VERSION` | [줄 단위 내보내기 판 1](../../interfaces/hbs_record.md#줄-단위-내보내기-판-1-fx-meas-판정-99의-gen-r-17) |
| `fixtures/`: `mod.rs`, `arming.rs`, `build.rs`, `build_b.rs`, `builders.rs`, `files.rs`, `group_evidence.rs`, `guard.rs`, `lines.rs`, `ports.rs`, `records_b.rs`, `results.rs`, `results_b.rs`, `scenarios.rs`, `stage2.rs`, `stage3.rs`, `variants.rs`, `versions.rs` | 손 fixture(기능 `fixtures`). 기준 기록(`run.jsonl`)을 싣고, 그 타입 있는 꼴을 줄마다 손으로 쓰고, fold 규칙을 손으로 적용한 결과와 종료 코드, 내보내기의 기대 바이트. `versions.rs`는 판 2(줄 단위 판 1)의 손 보고서에 판 3(판 2)이 더하는 것만 더한다(`export_v3_of_v2`, `line_export_v2_of_v1`, SLOT-N2) | `events_pass`, `result_pass`, `exit_pass`, `events_s1_boot`, `line_variants`, `TEXT_RUN_PASS`, `LINES_SUITE`, `header`, `fault_event` | 11.2, 16.5, 20.4 |

### 입구

- 엔진이 `EventBody`를 내고, [`hbs_wire`](io.md#hbs_wire)의 `encode_line`과 `decode_line`이 줄의 바이트로 바꾼다. 기록 폴더는 [`hbs_run_store`](io.md#hbs_run_store)다.
- 결과: `fold`(기록 전체)와 `RecordFold`(흐르며), `exit_code`. 화면([`hbs_runs`](app.md#hbs_runs), [`hbs_view_results`](app.md#hbs_view_results))과 [`hbs_cli`](io.md#hbs_cli)가 부른다.
- 내보내기: `export`, `export_lines`, `export_report`. `hbs export`([`hbs_cli`](io.md#hbs_cli))와 [`hbs_runs`](app.md#hbs_runs)가 `export_report`를 부른다.
- 가장 많이 쓰이는 타입은 `EventBody`, `NotRunReason`, `Header`, `ExitCode`, `EndState`, `started_by::StartedByRecord`, `StreamRef`, `ManualEvent`, `Event`다.

### 주의

- 판: `RECORD_VERSION`(7), 읽는 판 `RECORD_VERSIONS_READ`(1, 2, 3, 4, 5, 6, 7), `EXPORT_VERSION`(3), `LINE_EXPORT_VERSION`(2). 동결한 묶음이 자라는 규칙은 멤버와 줄을 더할 뿐 판을 올리지 않는다([interfaces.md](../interfaces.md#5-프로토콜-묶음과-동결-시점) 5절). 기준 기록을 다시 만드는 것은 계약 변경 꾸러미뿐이다(TS-15).
- 상한: `MAX_RECORD_LINES`(1,000,000), `MAX_RECORD_LINE_BYTES`(4 MiB), `MAX_SCOPE_DEPTH`(64). `hbs_engine`의 `lib.rs`가 `MAX_SCOPE_DEPTH`를 컴파일 때 단언한다.
- 없는 값은 없다고 보인다. 표에 없는 단위는 `UnknownUnit`, 기록에 없는 값은 빈 칸이다(I4, 정직성 규칙 6).
- 머리의 `target`(`Source`)이 실행이 몬 대상이고, 기록의 모든 줄이 그것을 원천으로 진다(`Header`의 문서, I13). 판정은 기록에서만 접는다.
- `hbs_script`는 일반 의존이다. `export.rs`와 `lines.rs`가 실행 폴더에 저장한 입력 사본의 테스트를 `hbs_script::parse`로 읽는다. 계약 문서 머리([hbs_record.md](../../interfaces/hbs_record.md))도 그렇게 적는다.
- 공통 규칙 말고 이 크레이트에만 걸리는 gate 규칙은 없다.

### 시험

| 무리 | 보는 것 |
|---|---|
| `spelling/`, `line_values/`, `record_answers/`, `stage_three/`(파일 둘), `stage_three_fixtures/` | 닫힌 철자 표, 계약 29c와 53이 더한 줄의 꼴과 철자 |
| `files/`, `steps/`, `results/`, `builders/` | 기준 기록 파일의 바이트, 사건과 테스트 파일의 단계 참조, 결과 fixture, 빌더 |
| `fold/`, `verdicts/`, `exit/`, `part_b/`(파일 둘), `incremental/`(파일 둘), `properties/` | `fold`와 손 결과, 테스트의 판정, 종료 코드 표, 부분 B의 fold 규칙, 흐르는 접기, 무작위 기록의 성질 |
| `stage_two_records/`, `stage_two_runs/` | 2단계 기준 기록과 그 결과 |
| `stop/`, `ends/`, `run_end/`, `cut_lines/` | 사람의 정지, 끝마다의 `not_run`, 끝 자체의 줄, 끝이 끊은 판정 줄 |
| `export/`, `lines/`, `group_evidence/` | 보고서, 줄 보고서, 그룹 파일 안의 결정 줄 |
| `slots/` | 기록 판 6(SLOT-N2): 접기 규칙 1~4, 판 1~5 기록 속 판 6 줄, `record-version.cases`, 경고가 든 내보내기 판 3과 줄 단위 판 2를 `fixtures/s13/slot/export/headers.txt`와 견줌 |
| `support/`(파일 둘) | 도우미 |

- fixture 폴더: `fixtures/s1/runs/`, `fixtures/s1/project/`, `fixtures/s1/digests/`, `fixtures/s2/runs/`, `fixtures/s2/example/`, `fixtures/s2/demo/`, `fixtures/s2/digests/`, `fixtures/s3/runs/`, `fixtures/s7/export/`, `fixtures/s7/ports/`, `fixtures/s9/measurements/`, `fixtures/s13/slot/`.
- 돌릴 명령: `.\tools\cargo.ps1 test -p hbs_record --all-features`
- 하류: `hbs_engine`, [`hbs_wire`](io.md#hbs_wire), [`hbs_run_store`](io.md#hbs_run_store), [`hbs_cli`](io.md#hbs_cli), [`hbs_runs`](app.md#hbs_runs). 줄의 모양을 바꾸면 [`hbs_wire`](io.md#hbs_wire)의 기록 코덱과 그 기준 대화록도 본다.

## hbs_sim

### 한 줄 표

| 경로 | 계층 | 실행 파일 | 계약 | 책임(설계 11장) | `src` |
|---|---|---|---|---|---|
| `crates/hbs_sim` | 순수, 다섯째 층 | 없음(`hbs-sim.exe`는 [`hbs_simhost`](io.md#hbs_simhost)) | [hbs_sim.md](../../interfaces/hbs_sim.md)(계약 44, 24의 순수 몫: 1~16절, 28절) | 쌍둥이 해석기, DUT 규칙, 가상 시간 | 18개, 5,175줄(꾸러미 P3-N2K에서 다시 셈) |

### 의존

- 쓰는 것: `hbs_text`, `hbs_schema`, `hbs_script`, `hbs_catalog`, `hbs_bench`. 허가된 예외는 없다. 외부는 dev 의존 `proptest`. 시험은 dev 의존으로 `hbs_schema`, `hbs_catalog`, `hbs_bench`의 `fixtures`를 켠다.
- 쓰는 쪽: [`hbs_simhost`](io.md#hbs_simhost)(일반 의존). dev 의존만: `hbs_engine`.

### 모듈

| 파일 | 하는 일 | 대표 타입·함수 | 계약 절 |
|---|---|---|---|
| `lib.rs` | 모듈 선언과 재수출. 쌍둥이는 타입 파일과 DUT 모델이 말한 것만 하고, 시뮬레이션 통과는 드라이버를 증명하지 않는다는 크레이트 문서 | | 2 |
| `world.rs` | 세계: 역할마다 쌍둥이 하나, DUT 모델의 규칙과 쌍둥이 규칙, 가상 시계 | `World`(`new`, `with_faults`, `invoke`, `advance`, `next_event_time`, `take_events`, `pending_events`, `opened`, `fault_ahead`, `now`), `SimRole`, `MAX_ACTIVATIONS` | 2, 3, 6.3, 6.4 |
| `world/faults.rs` | 검사한 결함 값과 역할·멤버마다의 호출 수. 살아 있는 모델과 따로 센다 | (내부) `Faults`, `CheckedFault` | 28.7 |
| `setup.rs` | 세계를 짓는 재료를 `World::new`가 한 번 검사한다: 쌍둥이와 모델 규칙의 모든 이름과 값을 타입에 대 본다. 지은 뒤에는 바뀌지 않는다 | (내부) `Setup`, `build` | 4, 4.6 |
| `run.rs` | 호출과 시계가 세계에서 바꾸는 것: 변수와 식의 값, 읽기, 동작, 규칙의 상태, 시각 정하기, 블록, 다음 바뀜 시각. 실패한 호출은 세계를 그대로 둔다 | (내부) `Live`, `RoleState`, `Block` | 3, 5.3~5.5, 6.1~6.4, 8 |
| `session.rs` | 쌍둥이의 세션과 집계 원시(계약 변경 P3-C1, ADR 0061): 답의 자료와 이력의 상한 | `session::SessionHandle`, `TwinSessionReply`, `TwinBasis`, `TwinAggregateReply`, `SessionError`, `MAX_AGGREGATE_ITEMS` | 「P3-C1」 |
| `session/check.rs` | 쌍둥이 세션과 집계 원시를 `World::new`가 타입에 대 본다 | (내부) `SessionSetup`, `AggregateSetup` | 「P3-C1」 |
| `session/live.rs` | 도는 세션: 핸들과 상태, 틱, 스스로 끝남, 필드의 값 | (내부) `Sessions`, `Running` | 「P3-C1」 |
| `session/aggregate.rs` | 사건의 한도 있는 이력과 집계 원시 넷 | (내부) `History` | 「P3-C1」 |
| `world/sessions.rs` | `World`의 세션과 집계 호출 | `World::session_start`, `session_update`, `session_read`, `session_stop`, `aggregate` | 「P3-C1」 |
| `answer.rs` | 모델의 응답 규칙: 쌍둥이가 한 호출이 잡아 두는 답, 답의 시각에 적용하기, 세계가 바뀌어 버리는 기다리는 답 | (내부) `MAX_PENDING_ANSWERS` | 6.5 |
| `arguments.rs` | 호출의 인자가 멤버의 선언에 맞는지, 세션과 집계의 인자가 선언된 범위 안인지, 동작의 인자가 쌍둥이 정격 안인지. 맞지 않으면 거부하고 기본값으로 채우지 않는다 | (내부) `refusal`, `range_refusal`, `rating_refusal` | 5.2, 5.5 |
| `condition.rs` | 쌍둥이 읽기, 쌍둥이 규칙, 모델 규칙의 조건: 왼쪽이 받는 시험과 값의 통과 | (내부) `Kind`, `Test`, `written` | 7.1~7.3 |
| `expr.rs` | 쌍둥이의 식: 읽는 이름을 먼저 풀고 자리에 맞는지 본다 | (내부) `Expr`, `resolve`, `fits` | 4.2, 4.6 |
| `event.rs` | 호출의 답 밖에 세계가 주는 것: 쌍둥이가 낸 사건, 시뮬레이션의 역할 열기가 보고하는 것 | `TwinEvent`, `TwinOpened`, (내부) `MAX_PENDING_EVENTS` | 2.1, 3.1 |
| `reply.rs` | 호출 하나에 대한 쌍둥이의 답 | `TwinReply`, `TwinValue` | 5, 13.4 |
| `fault.rs` | 세계의 결함 계획: 역할 멤버의 몇 번째 호출에 어떤 결함. 둘은 쌍둥이의 것, 셋은 호스트의 것이다 | `FaultPlan`, `Fault`, `FaultAt`, `FaultKind` | 28.2, 28.4 |
| `error.rs` | 세계를 지을 수 없거나 이어 갈 수 없는 이유 | `SimError` | 8 |

### 입구

- [`hbs_simhost`](io.md#hbs_simhost)가 `World::new`로 짓고(결함 시뮬레이터는 `World::with_faults`), 장비 프로토콜의 요청마다 `World::invoke`, 시각마다 `World::advance`를 부르고, `World::take_events`로 사건을 넘긴다.
- 시험에서는 `hbs_engine`의 시나리오가 같은 세계를 쌍둥이 포트로 쓴다.

### 주의

- 상한: `MAX_ACTIVATIONS`(10,000, 한 번의 `advance`가 지나는 바뀜 시각. 닿으면 `SimError::TooManyActivations`), `MAX_PENDING_EVENTS`(65,536, 더 남길 호출은 거부된다), `MAX_PENDING_ANSWERS`(4096), `run.rs`의 `MAX_CHANGING_ROUNDS`(1024).
- 쌍둥이 쪽은 기술 파일을 해석하지 않는다(DR-6). `layers.json`의 `api` 규칙 `twins-no-descriptor-parsing`이 이 크레이트(시험 포함)에서 `hbs_bench::descriptor`, `hbs_bench::template`, 기술 파일 fixture, `hbs_files::LoadedDescriptor`, `hbs_files::load_registry`를 막는다. `reach` 규칙이 드라이버 크레이트에 닿지 못하게 한다.
- 이름이나 열거 낱말에서 뜻을 읽지 않는다. 벽시계와 난수가 없다(결정성은 계약 28.9절).
- 시뮬레이션 통과는 시험, 계획, 엔진을 증명하고 드라이버를 증명하지 않는다(I13, TS-10).
- `World::new`로 지은 세계에는 결함 계획이 없다. 결함은 `World::with_faults`로만 들어온다.
- 이 크레이트에는 기능 `fixtures`가 없다.

### 시험

| 무리 | 보는 것 |
|---|---|
| `surface/`, `s2_surface/` | 계약이 적은 trait, 공개 필드, 오류 목록 |
| `start/`, `timing/`, `answers/`, `refusals/`, `hand_built/`, `premises/`, `scenarios/` | 13절 기준 표(시작, 규칙의 시간, `Done`이 아닌 답, 거부와 고를 수 없는 시각), 기준 표가 보이지 않는 동작, fixture의 전제, 1단계 시나리오의 호출 |
| `world_e/`, `premises_s2/`, `twin_calls/`, `twin_forms/`, `conditions_s2/`, `model_texts/`, `events/`, `pulse/`, `ratings/`, `rating_reply/`, `tables/`, `next_change/` | 계약 24의 세계 `E`와 한 역할 세계: 호출, 쌍둥이 꼴, 조건, 모델 글, 사건, 블록, 정격, 표, 다음 바뀜 시각 |
| `answer_rules/`, `reading_cases/`, `demo_twin/`, `shipped_supply/` | 응답 규칙, 읽기의 더한 갈래, `demo` 쌍둥이 표, 이 빌드가 싣는 std supply |
| `sessions/` | 쌍둥이의 세션과 집계(꾸러미 P3-N2T): 손 시간선 `fixtures/s15/session/twin/session.timeline`, 세션과 집계의 문장, `World::new`의 거부, 성질 |
| `faults/` | 결함 계획의 검사, 정확한 호출 수, 호스트와 무관한 결함 |
| `activations/`, `settling/`, `properties/`(파일 둘) | 한 번의 `advance`와 한 시각의 정하기의 상한, 세계의 성질 |
| `support/`, `support_s2/` | 기준 표의 세계와 도우미 |

- fixture 폴더: 직접 읽는 파일은 없다. 상류 크레이트의 fixture(`hbs_catalog::fixtures`, `hbs_bench::fixtures`, `hbs_schema::fixtures`)를 쓴다.
- 돌릴 명령: `.\tools\cargo.ps1 test -p hbs_sim --all-features`
- 하류: [`hbs_simhost`](io.md#hbs_simhost), 그리고 시나리오 시험 때문에 `hbs_engine`.

## hbs_debug

### 한 줄 표

| 경로 | 계층 | 실행 파일 | 계약 | 책임(설계 11장) | `src` |
|---|---|---|---|---|---|
| `crates/hbs_debug` | 순수, 다섯째 층 | 없음 | [hbs_debug.md](../../interfaces/hbs_debug.md)(계약 54) | 중단점, 조작, 재생 표, 실행 중 위치의 거울 | 10개, 2,047줄 |

### 의존

- 쓰는 것: `hbs_text`, `hbs_schema`, `hbs_plan`. 같은 층의 `hbs_engine`, `hbs_record`, `hbs_sim`에 의존하지 않는다. 외부는 dev 의존 `proptest`. 시험은 dev 의존으로 상류의 `fixtures`를 켠다.
- 쓰는 쪽: [`hbs_runs`](app.md#hbs_runs), [`hbs_workspace`](app.md#hbs_workspace)(일반 의존). dev 의존만: [`hbs_cli`](io.md#hbs_cli).

### 모듈

| 파일 | 하는 일 | 대표 타입·함수 | 계약 절 |
|---|---|---|---|
| `lib.rs` | 모듈 선언과 재수출, 코드 철자 열거를 선언하는 매크로 `spelled!`(값의 차례, `ALL`, `as_str`) | | 2 |
| `breakpoint.rs` | 부르는 쪽이 쥐는 중단점 모음(걸린 `Set`, 꺼 둔 `Off`, 위치를 잃은 것), 계획에 대어 풀기, 문서를 다시 읽은 뒤 다시 붙이기 | `Breakpoints`, `Breakpoint`, `resolve_breakpoints`, `Resolution`, `NotSettable`, `reattach`, `LineMapping`, `DebugDocument`, `BlockHead` | 3 |
| `position.rs` | 원천 넷의 위치 모델 하나와 신선도를 정하는 바탕 | `Position`, `PositionSource`, `PositionClock`, `Location`, `Freshness`, `Basis`, `BasisChange` | 4 |
| `operation.rs` | 조작 여섯과 조작을 할 수 없는 이유. 이유는 코드 철자이고 화면 낱말이 아니다 | `Operation`, `Unavailable` | 5.1, 5.2 |
| `table.rs` | 두 표: 재생 표와 실행 중 조작 표. 표마다 행과 조작의 모든 짝이 한 번씩 있다 | `REPLAY_TABLE`, `LIVE_TABLE`, `replay_cell`, `live_cell`, `ReplayRow`, `LiveState`, `ReplayCell`, `LiveCell`, `Arrival`, `Request` | 5.4, 5.5 |
| `replay.rs` | 계획의 재생: 장비 없이 계획 차례의 위치를 재생 표대로 조작 여섯으로 걷는다 | `Replay`(`start`, `start_at_nodes`, `execute`, `availability`), `ReplayOutcome` | 4.2, 4.4, 5.3, 5.4 |
| `live.rs` | 실행의 거울: 실행이 마지막으로 보고한 상태, 가드 토큰, 위치. 실행 중 조작 표가 요청을 정한다 | `Live`(`start`, `observe`, `request`), `LiveInput`, `RunState`, `StateReport`, `GuardToken`, `ControlRequest` | 5.5, 6 |
| `index.rs` | 계획 노드의 정적 색인. 반복은 본문 하나만 두고 회차마다 두지 않는다 | (내부) `Index`, `Entry` | |
| `walk.rs` | 접은 계획 찾기. 반복은 지금 본문과 다음 본문 하나까지만 본다 | (내부) `Cursor` | |
| `error.rs` | 이 크레이트의 오류 하나 | `DebugError` | 2.1 |

### 입구

- [`hbs_workspace`](app.md#hbs_workspace): `Breakpoints`, `reattach`, `NotSettable`, `DebugDocument`, `BlockHead`.
- [`hbs_runs`](app.md#hbs_runs): `Replay`, `Position`, `Basis`, `Freshness`, `Operation`, `Unavailable`, `live_cell`, `LiveState`.
- 엔진의 사건은 부르는 쪽이 이 크레이트의 입력 낱말(`LiveInput`)로 옮겨 넣는다.

### 주의

- 표의 크기는 행 × 조작이다: `REPLAY_TABLE`은 30칸(재생 행 5 × 조작 6), `LIVE_TABLE`은 48칸(상태 8 × 조작 6). 표의 자리는 `spelled!`가 정한 값의 차례(`ALL`)다. 열거에 값을 더하거나 차례를 바꾸면 표의 배치가 바뀐다.
- 시험 `tests/document/`가 `docs/interfaces/hbs_debug.md`를 읽어 철자와 표의 칸을 코드와 견준다. 계약 문서의 표를 고치면 이 시험이 돈다.
- 파일, 시계, 엔진, 기록을 읽지 않는다. 낡은 위치를 지금 것처럼 보이지 않는다(I3, `Freshness`).
- 이 크레이트에는 기능 `fixtures`가 없다(다른 크레이트의 시험이 이 크레이트의 fixture를 쓰지 않는다).
- 공통 규칙 말고 이 크레이트에만 걸리는 gate 규칙은 없다.

### 시험

| 무리 | 보는 것 |
|---|---|
| `surface/`, `spelling/` | 계약이 적은 trait, 호출의 시그니처, 각 열거의 `ALL`과 철자 |
| `breakpoints/`, `resolution/` | 중단점 모음의 차례와 지우기, 계획에 대어 풀기 |
| `tables/`, `document/` | 두 표의 데이터, 계약 문서와 같은 철자와 칸 |
| `behavior/` | 재생과 거울의 동작 |
| `support/` | 계약 문서의 표 읽기, 줄 id와 판, 계획 |

- fixture 폴더: `fixtures/s2/example/`. 상류의 `hbs_plan::fixtures`(돌 수 있는 계획)와 `hbs_text::fixtures`도 쓴다.
- 돌릴 명령: `.\tools\cargo.ps1 test -p hbs_debug --all-features`
- 하류: [`hbs_runs`](app.md#hbs_runs), [`hbs_workspace`](app.md#hbs_workspace).
