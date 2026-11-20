# fixtures

시험에만 쓰는 데이터를 둔다. 1단계 계약에서 정한 규칙이다. 제품이 싣는 데이터(`packs/std/`)는 여기에 두지 않지만, 기준으로 쓰이므로 아래 표와 규칙이 함께 다룬다.

## 파일과 주인

| 파일 | 주인(계약) | 판 필드 | 비교하는 방법 | 읽는 크레이트 |
|---|---|---|---|---|
| `packs/std/types/supply.type.toml`(제품 데이터) | 17 | `type = "supply@1"`의 major | 복호한 값이 `hbs_catalog::fixtures::supply_v1()`과 같다 | `hbs_catalog`, `hbs_files`, `hbs_sim`, `hbs_simhost`, `hbs_cli` |
| `fixtures/s1/project/tests/*.hbt` | 15 | `hbt 1`(줄이 없어도 1이다. 설계 6.2) | 해석한 값이 `script_<id>()`와 같다 | `hbs_script`, `hbs_plan`, `hbs_cli` |
| `fixtures/s1/script/lossless/*.hbt` | 15 | 없음(바이트 사례) | 계약 15의 덮음과 범위 성질. 파일마다 그 바이트 성질을 확인하는 시험이 있다 | `hbs_script` |
| `fixtures/s1/script/diag/*.hbt`, `*.diag` | 15 | 첫 줄 `hbs-diag 1` | `.hbt`의 진단이 `.diag`의 줄과 정확히 같다(위치, 심각도, 층, 종류, 범위) | `hbs_script` |
| `fixtures/s1/project/duts/*.toml` | 16 | `schema = 1`(프로필) | 해석한 트리가 트리 fixture와 같고, 복호한 값이 모델 fixture와 같다 | `hbs_files`, `hbs_bench`, `hbs_simhost`, `hbs_cli` |
| `fixtures/s1/digests/*.txt` | 15, 16, 17, 19 | 첫 줄 `hbs-digests 1` | 파일 바이트의 `hbs_files::digest`가 적힌 값, 그리고 주인의 Rust 다이제스트 fixture와 같다. 계산한 레지스트리 다이제스트와 실행 입력 다이제스트가 `runs.txt`와 같다 | `hbs_files` |
| `fixtures/s1/runs/*.run.jsonl` | 19 | 머리 줄의 `record` | 줄 수가 같다. 1번 줄은 `hbs_wire::record::mask_header`를 거친 뒤 같다. 나머지 줄은 바이트가 같다 | `hbs_wire`, `hbs_run_store`, `hbs_cli` |
| `fixtures/s1/runs/variants.lines` | 19 | 첫 줄 `hbs-lines 1 record` | 줄마다 `line_variants()`의 같은 자리 원소로 복호되고, 다시 같은 바이트로 부호화된다 | `hbs_wire` |
| `fixtures/s1/transcripts/*.transcript` | 18 | 첫 줄 `hbs-transcript 1 bundle A` | 줄마다 `mask_transcript_line`을 거친 뒤 바이트가 같다 | `hbs_wire`, `hbs_simhost`, `hbs_cli`(재생 상대의 각본으로도 쓴다) |
| `fixtures/s1/transcripts/variants.lines` | 18 | 첫 줄 `hbs-lines 1 bundle A` | 줄마다 복호되고, 다시 같은 바이트로 부호화된다. 예외는 모르는 멤버가 든 네 줄(파일의 4, 17, 18, 26줄)이다: 읽으면 그 이름이 `unknown_fields`에 오고, 모르는 멤버는 값에 들지 않으므로 다시 쓴 바이트는 원래 줄이 아니다(`hbs_wire.md` 9.2절) | `hbs_wire`, `hbs_cli`(응답 대응표) |
| Rust fixture, `crates/<crate>/src/fixtures/**` | 그 크레이트의 계약 | 없음(코드) | `==`로 비교한다 | 하류 크레이트의 시험 |

## 규칙

1. **위치.** 제품 데이터는 제품이 싣는 곳(`packs/std/`)에 있다. 시험에만 있는 것은 `fixtures/s1/` 아래에 있다. Rust fixture 코드는 그 타입을 가진 크레이트의 `src/fixtures/`에 있다. 크레이트끼리 소스 파일을 나누지 않는다(`tools/README.md`의 정책 결정 23). 데이터는 `include_str!`과 `include_bytes!`로 나눈다. 순수 크레이트는 파일을 읽을 수 없으므로(시험에서도 `std::fs`와 `std::path`가 금지다) 상대 경로 리터럴로 데이터를 박아 넣는다. 그 경로는 크레이트 디렉터리를 벗어나도 되지만 `legacy/`로 들어가지 않는다.
2. **손으로 만든다.** 기준 파일은 계약 문서와 설계에서 쓰고, 시험 대상 코드가 낸 것을 옮기지 않는다(`docs/architecture/quality-rules.md`의 TS-5, TS-16, FX-3). 다이제스트는 독립된 도구(`Get-FileHash -Algorithm SHA256`)로 계산한다. 레지스트리 다이제스트와 실행 입력 다이제스트는 그 입력 글을 임시 파일에 써서 계산하고, `runs.txt`가 그 글을 보인다. 계약 꾸러미의 보고서가 쓴 명령을 적는다.
3. **구현 꾸러미에게는 읽기 전용이다(gate가 확인한다).** 구현 꾸러미의 범위에는 `fixtures/`, `packs/`, `docs/interfaces/`, 크레이트의 `src/fixtures/`가 없다. 그래서 그 편집은 gate의 `paths` 단계가 거절한다. 틀려 보이는 기준은 고치지 않고 보고서의 "리드에게 요청"에 적는다.
4. **다시 만들기.** 기준 파일과 fixture 모듈을 바꾸는 것은 계약 변경 꾸러미뿐이다. 형식이 바뀌면 그 파일의 판 필드를 올린다. 내용만 바뀌면(fixture 시험을 고친 경우) 올리지 않는다. 기록과 대화록이 다이제스트를 인용하므로, 인용된 입력을 고치면 다이제스트 파일, 기록, 대화록이 같은 꾸러미에서 함께 바뀐다.
5. **바이트.** fixture 파일은 모두 LF이고 BOM이 없다. 예외는 `fixtures/s1/script/lossless/*`뿐이다. `.toml` 파일은 언제나 LF다(gate의 `format` 단계). CRLF, BOM, 겹친 키가 든 TOML 입력은 시험 코드에서 바이트 리터럴로 만든다. git은 아무것도 변환하지 않는다(`* -text`). gate의 글 훑기 때문에 여기의 파일은 올바른 UTF-8(BOM과 줄 끝은 자유)이거나 NUL 바이트를 담는다. UTF-8이 아닌 바이트가 필요한 사례는 파일이 아니라 시험 코드의 바이트 리터럴로 쓴다.
6. **값.** 값은 모두 지어낸 자리표시 값이다(`docs/architecture/quality-rules.md`의 FX-2). 이름은 `board_a`, `vbat`, `main` 같은 것이다. 주소는 문서용 주소(192.0.2.0/24)와 시뮬레이터의 주소 꼴(`sim:<역할>`)만 나오고, 장치의 식별자는 눈에 띄는 가짜(모델 `EXAMPLE`, 시리얼 `EXAMPLE0001`)만 나온다: `fixtures/s1/transcripts/variants.lines`의 `device.open` 줄 둘과 그 답이다(`hbs_wire.md` 9.2절). 실제 포트, 실제 주소와 시리얼, 사용자 경로는 나오지 않는다. 기록의 경로 자리(`inputs[].path`)는 가린 `*`다(규칙 7).
7. **가림.** 가림은 `hbs_wire`에 있는 이름 있는 목록 하나와 함수 하나다(`MASKED_HEADER_FIELDS`와 `mask_header`, `MASKED_TRANSCRIPT_FIELDS`와 `mask_transcript_line`). 기준 파일은 가린 자리에 `*`를 둔다. 비교는 그 밖의 차이를 봐주지 않는다. 다른 필드를 가려야 하는 시험은 계약 요청이다.
8. **같은 것을 손으로 쓴 두 모양은 일찍 견준다.** 시나리오의 기록은 타입 있는 사건과 바이트로 둘 다 있고, 그 단계는 계획 fixture와 사건에 둘 다 있다. 엔진 계약은 `events_<id>()`의 단계 참조가 모두 `runnable_<id>()`의 노드를 가리킨다는 자기 시험을 가진다. `hbs_wire`의 구현 꾸러미는 엔진보다 먼저 타입 있는 사건과 바이트를 견준다.

## Rust fixture

- 다른 크레이트가 쓰는 타입을 가진 크레이트는 cargo 기능 `fixtures` 뒤에 `pub mod fixtures`를 둔다. 모듈은 디렉터리 `crates/<crate>/src/fixtures/`(`mod.rs`와 파일들)다.
- 기능 전달: 크레이트의 `fixtures` 기능은 자기 fixture 코드가 부르는 상류 크레이트의 `fixtures` 기능을 켠다. fixture가 있는 `hbs_` 크레이트에 대한 dev 의존은 `features = ["fixtures"]`를 적는다.
- fixture는 손으로 만든 값이다: 구조체 리터럴, `from_parts` 생성자, 박아 넣은 원문에서 줄 번호와 토큰 글로 바이트 범위를 찾는 작은 빌더. 해석기, 복호기, 계획기, 가드, 판정 접기, 코덱을 부르지 않는다. fixture는 계약 커밋에서 이미 컴파일되고 실제 값을 돌려준다.
- fixture 코드는 라이브러리 코드다. `unwrap`과 `expect`를 쓰지 않는다. 찾으라는 것을 찾지 못한 빌더는 fixture 이름과 빠진 것을 적은 `panic!`으로 알린다. 가진 크레이트는 실패하지 않는 도우미(`name("main")`, `volts(12, 0)` 같은 것)를 주어, 하류 fixture 코드가 실패할 수 있는 호출을 할 일이 없게 한다.
- gate는 모든 cargo 단계를 `--all-features`로 돌린다. 그래서 gate가 만든 실행 파일에는 fixture 코드가 링크된다. 제품 경로는 fixture를 부르지 않는다. 손으로 돌리는 `.\tools\cargo.ps1 test -p <크레이트>`에도 `--all-features`가 필요하다.

## 2단계 (`fixtures/s2/`)

2단계 계약 꾸러미(S2-C1~S2-C3)가 만든다. 경로와 주인은 꾸러미 S2-C 계획 1.2절이다. 위의 규칙 1~8은 `fixtures/s2/`에도 그대로이고, 다른 것은 아래 "규칙에 덧붙임"뿐이다. 계약 50은 명령줄과 적재의 계약이다(S2-C 결정 2절). 이 절은 계약 행 a1이 한 번 쓰고, 뒤의 행이 보고한 차이는 행 j3이 고친다.

### 파일과 주인

| 파일 | 주인(계약) | 판 필드 | 비교하는 방법 | 읽는 크레이트 |
|---|---|---|---|---|
| `fixtures/s2/packs/std/pack.toml`(옮겨 둔 제품 데이터) | 24 | `host_api` | 읽은 매니페스트가 std 팩의 fixture 값과 같다 | `hbs_files`, `hbs_cli` |
| `fixtures/s2/packs/std/types/{supply,relay,debugger,console,can,raw}.type.toml`(옮겨 둔 제품 데이터) | 24 | `type`의 major | 복호한 값이 그 타입의 `hbs_catalog::fixtures` 값(`std_supply_v1()` 같은 2단계 이름)과 같다 | `hbs_files`, `hbs_catalog`, `hbs_sim`, `hbs_simhost`, `hbs_cli` |
| `fixtures/s2/example/hbstudio.toml`, `duts/ecu_a.dut.toml`, `duts/ecu_b.dut.toml`(`ecu_b`는 `ecu_a`를 잇는다), `benches/desk3.bench.toml`, `.hbstudio/packs/acme.relay8/**` | 23 | 스키마에 있는 곳의 `schema = 1` | 복호한 값이 `hbs_bench::fixtures` 값과 같다 | `hbs_files`, `hbs_bench`, `hbs_plan`, `hbs_cli` |
| `fixtures/s2/example/build/ecu_{a,b}/app.elf` | 23 | 없음(바이트) | 길이, magic, 다이제스트의 자기 시험. 읽은 구간이 문서의 구간 표와 같다 | `hbs_files` |
| `fixtures/s2/example/duts/ecu_a.sim.toml` | 24 | `schema = 1` | 복호한 값이 `hbs_bench::fixtures`의 모델 값과 같다 | `hbs_bench`, `hbs_sim`, `hbs_simhost`, `hbs_cli` |
| `fixtures/s2/example/tests/boot.hbt`, `commands/power.hbt` | 22 | `hbt 1`(줄이 없어도 1이다) | 해석한 값이 `script_<id>()`와 같다. 글이 설계 14장에 바이트 그대로 있다 | `hbs_script`, `hbs_plan`, `hbs_cli`, G 차선의 시험 |
| `fixtures/s2/example/tests/s1_boot.hbt`, `s2_flash.hbt`, `s3_cycle.hbt` | 22 | `hbt 1` | 해석한 값이 `script_<id>()`와 같다. 글이 설계 6.11절에 바이트 그대로 있다 | `hbs_script`, `hbs_plan`, `hbs_engine`, `hbs_cli`, G 차선의 시험 |
| `fixtures/s2/example/tests/suite.hbt`, `stream_faults.hbt`, `pair_a.hbt`, `pair_b.hbt` | 29(행 g가 쓰고 행 j1이 고칠 수 있다) | `hbt 1` | 해석한 값이 `hbs_script::fixtures`의 시나리오 값과 같다. 무손실 속성의 파일 목록에 든다 | `hbs_script`, `hbs_plan`, `hbs_engine`, `hbs_cli` |
| `fixtures/s2/script/{lossless,diag,fix,fmt}/**` | 22 | `.diag`는 첫 줄 `hbs-diag 1`. 바이트 사례와 쌍은 없음 | `hbs_script.md`의 규칙(덮음과 범위 성질, 진단 줄, 고침 쌍, 정리 쌍) | `hbs_script`, `hbs_cli`(`fmt`) |
| `fixtures/s2/errors/*.hbt` | 22 | `hbt 1` | 설계 6.9절의 진단을 내도록 쓴 오류 말뭉치다. 설계에는 이 파일의 글이 없어서 바이트로 대조하지 않는다. 6.9절 목록의 실수를 담은 줄과, `hbs_script` 층(구문과 구조)의 기대 줄(`hbs_script::fixtures`의 `ERRORS_BOOT_SCRIPT_DIAG`, `ERRORS_CYCLE_SCRIPT_DIAG`)을 시험한다. 위치는 이 파일의 것이고 6.9절의 위치를 따르지 않는다(OD-25 (a), `hbs_script.md` 27.4절) | `hbs_script`, `hbs_plan`, `hbs_cli` |
| `fixtures/s2/errors/*.diag`(결합 층의 줄), `boot.messages` | 25 | `hbs-diag 1`. `boot.messages`는 첫 줄 `hbs-messages 1` | 진단이 `.diag`의 줄과 정확히 같다. 설계 6.9절의 열 줄은 문구까지 같다 | `hbs_plan`, `hbs_cli` |
| `fixtures/s2/checks/**` | 25 | `hbs-diag 1` | 정적 검사마다 통과 파일, 실패 파일, 진단 | `hbs_plan`, `hbs_cli` |
| `fixtures/s2/plans/*.plan` | 25 | 첫 줄 `hbs-plan 1` | `render(plan_<id>())`가 파일 바이트와 같다 | `hbs_plan`, `hbs_cli` |
| `fixtures/s2/demo/**`(`runs/`, `transcripts/` 밖: 프로젝트, 팩 `demo`, 프로필 `rig_a`, 모델, `tests/fan.hbt`, `tests/fan_limit.hbt`) | 30 | 위의 같은 종류와 같다 | 위의 같은 종류와 같다 | `hbs_files`, `hbs_catalog`, `hbs_bench`, `hbs_sim`, `hbs_plan`, `hbs_engine`, `hbs_cli` |
| `fixtures/s2/demo/runs/*.run.jsonl`, `transcripts/*.transcript` | 30(기준 행이 쓴다) | 머리 줄의 `record`. 대화록의 첫 줄 | 1단계의 같은 종류의 행과 같다 | `hbs_wire`, `hbs_run_store`, `hbs_simhost`, `hbs_cli` |
| `fixtures/s2/runs/*.run.jsonl`, `s3_cycle.trace.jsonl` | 29 | 머리 줄의 `record` | 머리 줄은 `hbs_wire::record::mask_header`를 거친 뒤 같다. 나머지 줄은 바이트가 같다 | `hbs_wire`, `hbs_run_store`, `hbs_cli` |
| `fixtures/s2/runs/variants.lines` | 29 | 첫 줄 `hbs-lines 1 record` | 줄마다 복호되고 다시 같은 바이트로 부호화된다(기록의 B부) | `hbs_wire` |
| `fixtures/s2/transcripts/*.transcript` | 29 | 첫 줄 `hbs-transcript 1 bundle B` | 줄마다 `mask_transcript_line`을 거친 뒤 바이트가 같다 | `hbs_wire`, `hbs_simhost`, `hbs_cli`(재생 상대의 각본으로도 쓴다) |
| `fixtures/s2/transcripts/variants.lines` | 29 | 첫 줄 `hbs-lines 1 bundle B` | 줄마다 복호되고 다시 같은 바이트로 부호화된다 | `hbs_wire`, `hbs_cli` |
| `fixtures/s2/runs/a_<id>.run.jsonl`, `fixtures/s2/transcripts/a_<id>.transcript`(1단계 시나리오 아홉) | 29(행 j3) | 위의 같은 종류와 같다 | 위의 같은 종류와 같다. 2단계의 적재와 팩으로 1단계 시나리오를 다시 낸 것이다 | `hbs_wire`, `hbs_simhost`, `hbs_cli` |
| `fixtures/s2/digests/*.txt` | 쓰는 단위마다 한 파일: `tests.txt` 22, `example.txt` 23, `std.txt` 24(타입), `model.txt` 24(쌍둥이 행), `registry.txt` 26, `scenarios.txt` 29, `demo.txt` 30, `runs.txt` 29 | 첫 줄 `hbs-digests 1` | 파일 바이트의 `hbs_files::digest`가 적힌 값과 같다. 팩 다이제스트, 레지스트리 내용 다이제스트, 실행 입력 다이제스트는 해시한 글과 함께 적는다(`registry.txt`, `runs.txt`) | `hbs_files`, `hbs_cli` |

### 규칙에 덧붙임

1. **std 팩을 옮겨 둔 자리(규칙 1의 예외, 계획 W-5).** 2단계의 std 팩(매니페스트와 타입 파일 여섯)은 `fixtures/s2/packs/std/`에 있다. `packs/std/types/supply.type.toml`은 1단계 바이트 그대로 남는다: 1단계의 코드와 기준이 그 자리의 그 바이트를 읽기 때문이다. 이 예외는 전환 꾸러미 S2-CX가 같은 바이트로 `packs/std/`에 옮길 때 끝난다. 제품 자리가 필요한 시험은 어느 차선이든 `hbs_files::fixtures::product_place()` 하나에서 받고, 옮겨 둔 경로를 글로 적지 않는다. 그래서 전환은 어떤 시험의 기대값도 바꾸지 않는다.
2. **예제 프로젝트는 하나다.** `fixtures/s2/example/`은 설계 14장의 예제, S1~S3, G 차선의 시험이 함께 쓰는 프로젝트 폴더다. 파일마다의 주인은 위 표다.
3. **값(규칙 6에 덧붙임).** 2단계 파일의 주소는 `192.0.2.0/24`, `localhost`, `EXAMPLE0001` 꼴뿐이다.
4. **다이제스트 파일은 쓰는 단위마다 하나다.** 한 단위가 다른 단위를 기다리거나 다른 단위와 파일을 나누지 않는다.
5. **물러나는 1단계 기준(계획 W-5).** 넓힘이 거짓으로 만드는 1단계 기준은 병합된 코드가 그것으로 통과하는 동안 고치지 않는다. 계약의 행이 그 곁에 2단계 기준을 쓰고, 옛것을 거짓으로 만드는 구현 꾸러미가 같은 꾸러미에서 자기 크레이트의 시험을 새것으로 옮긴다. 거짓이 되는 것은 아래뿐이다. 그 밖의 1단계 기준은 참으로 남고 자리도 그대로다. 묶음 A와 기록 핵심은 얼려 있고 S2-N12가 바이트로 같음을 보인다.

   | 1단계 기준 | 대신하는 것 | 옮기는 꾸러미 |
   |---|---|---|
   | `fixtures/s1/script/diag/*`와 그 사례 표 `hbs_script::fixtures::DIAG_CASES` | `fixtures/s2/script/diag/**`와 `hbs_script::fixtures::S2_DIAG_CASES` | S2-N4a |
   | 팩과 함께 핸드셰이크 다이제스트나 머리 줄이 바뀌는 1단계 프로세스 기준(`fixtures/s1/transcripts/`, `fixtures/s1/runs/`의 시나리오 파일. 파일 목록은 행 j3이 이 표에 적는다) | `fixtures/s2/transcripts/a_<id>.transcript`, `fixtures/s2/runs/a_<id>.run.jsonl` | `hbs_simhost`는 S2-N15, `hbs_cli`는 S2-N16b |
   | 1단계 계획 fixture(S2-C 결정 OD-20 (b)) | 행 h2가 쓰는 2단계 쌍 | S2-N9b |
   | `packs/std/types/supply.type.toml`의 1단계 바이트 | `fixtures/s2/packs/std/types/supply.type.toml`(S2-CX가 `packs/std/`로 옮긴다). 1단계 타입 fixture를 위해 얼린 사본이 `fixtures/s1/` 아래에 남는다 | S2-CX |
