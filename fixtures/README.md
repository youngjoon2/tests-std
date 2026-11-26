# fixtures

시험에만 쓰는 데이터를 둔다. 1단계 계약에서 정한 규칙이다. 제품이 싣는 데이터(`packs/std/`)는 여기에 두지 않지만, 기준으로 쓰이므로 아래 표와 규칙이 함께 다룬다.

## 파일과 주인

| 파일 | 주인(계약) | 판 필드 | 비교하는 방법 | 읽는 크레이트 |
|---|---|---|---|---|
| `fixtures/s1/types/supply.type.toml`(1단계에 제품 데이터 `packs/std/types/supply.type.toml`이던 바이트의 얼린 사본. 아래 2단계 절의 덧붙임 1) | 17 | `type = "supply@1"`의 major | 복호한 값이 `hbs_catalog::fixtures::supply_v1()`과 같다 | `hbs_catalog`, `hbs_files`, `hbs_simhost`, `hbs_record`(그 다이제스트 `digest_supply_v1()`). `hbs_sim`은 이 파일을 읽지 않고 손으로 만든 값 `supply_v1()`만 쓴다. S2-N16b부터 `hbs_cli`는 읽지 않는다 |
| `fixtures/s1/project/tests/*.hbt` | 15 | `hbt 1`(줄이 없어도 1이다. 설계 6.2) | 해석한 값이 `script_<id>()`와 같다 | `hbs_script`, `hbs_plan`, `hbs_cli` |
| `fixtures/s1/script/lossless/*.hbt` | 15 | 없음(바이트 사례) | 계약 15의 덮음과 범위 성질. 파일마다 그 바이트 성질을 확인하는 시험이 있다 | `hbs_script` |
| `fixtures/s1/script/diag/*.hbt`, `*.diag` | 15 | 첫 줄 `hbs-diag 1` | 계약 15의 `parse`에서 `.hbt`의 진단이 `.diag`의 줄과 정확히 같았다(위치, 심각도, 층, 종류, 범위). 2단계의 `parse`는 다른 진단을 내므로 얼린 1단계 기준이고, `hbs_script`의 `tests/diag`가 그 꼴과 위치를 데이터로 본다(2단계 절의 덧붙임 5) | `hbs_script` |
| `fixtures/s1/project/duts/*.toml` | 16 | `schema = 1`(프로필) | 해석한 트리가 트리 fixture와 같고, 복호한 값이 모델 fixture와 같다 | `hbs_files`, `hbs_bench`, `hbs_simhost`, `hbs_cli` |
| `fixtures/s1/digests/*.txt` | 15, 16, 17, 19 | 첫 줄 `hbs-digests 1` | 파일 바이트의 `hbs_files::digest`가 적힌 값, 그리고 주인의 Rust 다이제스트 fixture와 같다. 계산한 레지스트리 다이제스트와 실행 입력 다이제스트가 `runs.txt`와 같다 | `hbs_files` |
| `fixtures/s1/runs/*.run.jsonl` | 19 | 머리 줄의 `record` | 줄 수가 같다. 1번 줄은 `hbs_wire::record::mask_header`를 거친 뒤 같다. 나머지 줄은 바이트가 같다 | `hbs_wire`, `hbs_run_store`, `hbs_cli` |
| `fixtures/s1/runs/variants.lines` | 19 | 첫 줄 `hbs-lines 1 record` | 줄마다 `line_variants()`의 같은 자리 원소로 복호되고, 다시 같은 바이트로 부호화된다 | `hbs_wire` |
| `fixtures/s1/transcripts/*.transcript` | 18 | 첫 줄 `hbs-transcript 1 bundle A` | 줄마다 `mask_transcript_line`을 거친 뒤 바이트가 같다 | `hbs_wire`, `hbs_simhost`, `hbs_cli`(재생 상대의 각본으로도 쓴다) |
| `fixtures/s1/transcripts/variants.lines` | 18 | 첫 줄 `hbs-lines 1 bundle A` | 줄마다 복호되고, 다시 같은 바이트로 부호화된다. 예외는 모르는 멤버가 든 네 줄(파일의 4, 17, 18, 26줄)이다: 읽으면 그 이름이 `unknown_fields`에 오고, 모르는 멤버는 값에 들지 않으므로 다시 쓴 바이트는 원래 줄이 아니다(`hbs_wire.md` 9.2절) | `hbs_wire`, `hbs_cli`(응답 대응표) |
| Rust fixture, `crates/<crate>/src/fixtures/**` | 그 크레이트의 계약 | 없음(코드) | `==`로 비교한다 | 하류 크레이트의 시험 |

## 규칙

1. **위치.** 제품 데이터는 제품이 싣는 곳(`packs/std/`)에 있다. 시험에만 있는 것은 `fixtures/s1/` 아래에 있다. Rust fixture 코드는 그 타입을 가진 크레이트의 `src/fixtures/`에 있다. 크레이트끼리 소스 파일을 나누지 않는다(`tools/README.md`의 정책 결정 23). 데이터는 `include_str!`과 `include_bytes!`로 나눈다. 순수 크레이트는 파일을 읽을 수 없으므로(시험에서도 `std::fs`와 `std::path`가 금지다) 상대 경로 리터럴로 데이터를 박아 넣는다. 그 경로는 크레이트 디렉터리를 벗어나도 되지만 훑기가 덮는 파일(저장소 안, git이 무시하지 않는 것, `target\` 밖)이어야 한다(S7-T).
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

2단계 계약 꾸러미(S2-C1~S2-C3)가 만든다. 경로와 주인은 꾸러미 S2-C 계획 1.2절이다. 위의 규칙 1~8은 `fixtures/s2/`에도 그대로이고, 다른 것은 아래 "규칙에 덧붙임"뿐이다. 계약 50은 명령줄과 적재의 계약이다(S2-C 결정 2절). 이 절은 계약 행 a1이 쓰고, 뒤의 행이 보고한 차이를 꾸러미 S2-C3 행 j3이 고쳤고, 전환 꾸러미 S2-CX가 std 팩의 자리(덧붙임 1)와 물러난 기준(덧붙임 5)을 맞췄고, 단계 끝 손질(꾸러미 S2-D3)이 얼린 사본의 행과 덧붙임 5를 결정 52절에 맞췄다. 기준 파일을 손으로 쓴 방법과 그 시험은 주인의 설명 문서가 적는다.

### 파일과 주인

| 파일 | 주인(계약) | 판 필드 | 비교하는 방법 | 읽는 크레이트 |
|---|---|---|---|---|
| `packs/std/pack.toml`(제품 데이터. S2-CX 전까지 `fixtures/s2/packs/std/`에 옮겨 두었다, 덧붙임 1) | 24 | `host_api` | 읽은 매니페스트가 std 팩의 fixture 값과 같다 | `hbs_files`, `hbs_cli` |
| `packs/std/types/{supply,relay,debugger,console,can,raw}.type.toml`(제품 데이터. S2-CX 전까지 옮겨 두었다, 덧붙임 1) | 24 | `type`의 major | 복호한 값이 그 타입의 `hbs_catalog::fixtures` 값(`std_supply_v1()` 같은 2단계 이름)과 같다 | `hbs_files`, `hbs_catalog`, `hbs_sim`, `hbs_simhost`, `hbs_cli` |
| `fixtures/s2/example/hbstudio.toml`, `duts/ecu_a.dut.toml`, `duts/ecu_b.dut.toml`(`ecu_b`는 `ecu_a`를 잇는다), `benches/desk3.bench.toml`, `.hbstudio/packs/acme.relay8/**` | 23 | 스키마에 있는 곳의 `schema = 1` | 복호한 값이 `hbs_bench::fixtures` 값과 같다. 프로젝트 폴더가 필요한 시험은 그 경로를 `hbs_files::fixtures::example_project()`에서 받고 글로 적지 않는다(데모 프로젝트는 `demo_project()`) | `hbs_files`, `hbs_bench`, `hbs_plan`, `hbs_cli`, G 차선의 시험 |
| `fixtures/s2/example/build/ecu_{a,b}/app.elf` | 23 | 없음(바이트) | 길이, magic, 다이제스트의 자기 시험. 다이제스트는 `example.txt`의 두 줄(`build/ecu_a/app.elf`, `build/ecu_b/app.elf`)이고 `hbs_files::fixtures::digest_elf_ecu_a()`, `digest_elf_ecu_b()`와 같다. 읽은 구간이 문서의 구간 표(`segments_elf_ecu()`)와 같다 | `hbs_files`, `hbs_bench`, `hbs_record`(머리의 이미지 해시) |
| `fixtures/s2/example/duts/ecu_a.sim.toml` | 24 | `schema = 1` | 복호한 값이 `hbs_bench::fixtures`의 모델 값과 같다 | `hbs_bench`, `hbs_sim`, `hbs_simhost`, `hbs_cli` |
| `fixtures/s2/example/tests/boot.hbt`, `commands/power.hbt` | 22 | `hbt 1`(줄이 없어도 1이다) | 해석한 값이 `script_<id>()`와 같다. 글이 설계 14장에 바이트 그대로 있다 | `hbs_script`, `hbs_plan`, `hbs_cli`, G 차선의 시험 |
| `fixtures/s2/example/tests/s1_boot.hbt`, `s2_flash.hbt`, `s3_cycle.hbt` | 22 | `hbt 1` | 해석한 값이 `script_<id>()`와 같다. 글이 설계 6.11절에 바이트 그대로 있다 | `hbs_script`, `hbs_plan`, `hbs_engine`, `hbs_cli`, G 차선의 시험 |
| `fixtures/s2/example/tests/suite.hbt`, `stream_faults.hbt`, `pair_a.hbt`, `pair_b.hbt` | 29(행 g가 쓰고 행 j1이 고쳤다) | `hbt 1` | 해석한 값이 `hbs_script::fixtures`의 시나리오 값과 같다. 무손실 속성의 파일 목록에 든다 | `hbs_script`, `hbs_plan`, `hbs_engine`, `hbs_cli` |
| `fixtures/s2/script/{lossless,diag,fix,fmt}/**` | 22 | `.diag`는 첫 줄 `hbs-diag 1`. 바이트 사례와 쌍은 없음 | `hbs_script.md`의 규칙(덮음과 범위 성질, 진단 줄, 고침 쌍, 정리 쌍). 진단 사례의 표는 `hbs_script::fixtures::S2_DIAG_CASES`다 | `hbs_script`, `hbs_cli`(`fmt`) |
| `fixtures/s2/errors/*.hbt` | 22 | `hbt 1` | 설계 6.9절의 진단을 내도록 쓴 오류 말뭉치다. 설계에는 이 파일의 글이 없어서 바이트로 대조하지 않는다. 6.9절 목록의 실수를 담은 줄과, `hbs_script` 층(구문과 구조)의 기대 줄(`hbs_script::fixtures`의 `ERRORS_BOOT_SCRIPT_DIAG`, `ERRORS_CYCLE_SCRIPT_DIAG`)을 시험한다. 위치는 이 파일의 것이고 6.9절의 목록이 그 위치를 적는다(OD-25 (a), `hbs_script.md` 27.4절) | `hbs_script`, `hbs_plan`, `hbs_cli` |
| `fixtures/s2/errors/boot.diag`, `cycle.diag` | 25 | 첫 줄 `hbs-diag 1` | 스크립트 층의 줄(`ERRORS_*_SCRIPT_DIAG` 그대로)과 결합 층의 줄이다. 진단이 `.diag`의 줄과 정확히 같다(`hbs_plan::fixtures::error_corpus()`, `hbs_plan.md` 4.13.3) | `hbs_plan`, `hbs_cli` |
| `fixtures/s2/errors/boot.messages` | 25 | 첫 줄 `hbs-messages 1` | 그다음 설계 6.9절의 열 줄이다. 줄 꼴은 `hbs_cli.md` 7.3절의 것이고, 경로 자리는 파일 이름, 위치는 말뭉치의 것이다(OD-25 (a)). 글이 6.9절의 글이고 그 위치와 종류가 말뭉치의 진단이다(`TEXT_ERRORS_BOOT_MESSAGES`) | `hbs_plan`, `hbs_cli` |
| `fixtures/s2/checks/<줄기>_pass.hbt`, `<줄기>_fail.hbt`, `<줄기>_fail.diag`(줄기는 검사 종류 이름의 `-`를 `_`로 바꾼 것) | 25 | `hbt 1`. `.diag`는 `hbs-diag 1` | 정적 검사 종류마다 통과 파일(진단 없음), 실패 파일(실패하는 자리 하나), 그 진단이다(`hbs_plan::fixtures::check_cases()`, `hbs_plan.md` 4.13) | `hbs_plan`, `hbs_cli` |
| `fixtures/s2/checks/duts/check_roles.dut.toml`, `check_order.dut.toml` | 25 | `schema = 1` | 프로필이 잘못을 지닌 검사 사례가 쓰는 프로필 둘이다. 키와 범위가 `hbs_plan::fixtures::dut_check_roles()`, `dut_check_order()`의 값과 같다(`TEXT_DUT_CHECK_ROLES`, `TEXT_DUT_CHECK_ORDER`) | `hbs_plan`, `hbs_cli` |
| `fixtures/s2/plans/<id>.plan`(`s1_boot`, `s2_flash`, `s3_cycle`, `suite`, `stream_faults`, `pair`, `ex_boot_ecu_a`, `ex_boot_ecu_b`, `demo_fan`, `demo_fan_limit`) | 25 | 첫 줄 `hbs-plan 1` | `render(plan_<id>())`가 파일 바이트와 같다(`TEXT_PLAN_<ID>`) | `hbs_plan`, `hbs_cli` |
| `fixtures/s2/demo/**`(`runs/`, `transcripts/` 밖: 프로젝트, 팩 `demo`, 프로필 `rig_a`, 모델, `tests/fan.hbt`, `tests/fan_limit.hbt`) | 30 | 위의 같은 종류와 같다 | 위의 같은 종류와 같다 | `hbs_files`, `hbs_catalog`, `hbs_bench`, `hbs_sim`, `hbs_plan`, `hbs_engine`, `hbs_cli` |
| `fixtures/s2/runs/{s1_boot,s2_flash,s3_cycle,suite,stream_faults,pair}.run.jsonl`, `fixtures/s2/demo/runs/{demo_fan,demo_fan_limit}.run.jsonl` | 29, 30(기준 행 j1이 썼다) | 머리 줄의 `record` | 머리 줄은 `hbs_wire::record::mask_header`를 거친 뒤 같다. 나머지 줄은 바이트가 같다. 타입 있는 꼴은 `hbs_record::fixtures::events_<id>()`, 결과는 `result_<id>()`, `exit_<id>()`다(`hbs_record.md` 16.5절) | `hbs_record`, `hbs_wire`, `hbs_engine`, `hbs_run_store`, `hbs_cli` |
| `fixtures/s2/runs/s3_cycle.trace.jsonl` | 29 | 없음(첨부. 줄마다 기록 줄의 꼴) | `s3_cycle`의 첨부 `attachments/trace.jsonl`과 바이트가 같다. 타입 있는 꼴은 `trace_s3_cycle()`다 | `hbs_record`, `hbs_wire`, `hbs_run_store`, `hbs_cli` |
| `fixtures/s2/runs/stream_faults_raw.lines` | 29 | 첫 줄 `hbs-lines 1 raw item` | `stream_faults`가 알아듣지 못한 항목 셋의 JSON 글이다. 기록과 대화록이 그 바이트를 지닌다(`TEXT_RAW_ITEMS_STREAM_FAULTS`). 전송 멤버 이름을 담으므로 Rust 글자가 아니라 데이터 파일이다(설계 11장 규칙 5) | `hbs_record`, `hbs_wire`, `hbs_cli` |
| `fixtures/s2/runs/variants.lines` | 29 | 첫 줄 `hbs-lines 1 record` | 줄마다 `hbs_record::fixtures::line_variants_b()`의 같은 자리 원소로 복호되고 다시 같은 바이트로 부호화된다(기록의 B부) | `hbs_record`, `hbs_wire` |
| `fixtures/s2/transcripts/{s1_boot,s2_flash,s3_cycle,suite,stream_faults,pair,sim_streams}.transcript`, `fixtures/s2/demo/transcripts/demo_fan.transcript` | 29, 30(기준 행 j2가 썼다) | 첫 줄 `hbs-transcript 1 bundle B` | 줄마다 `mask_transcript_line`을 거친 뒤 바이트가 같다. 예외는 `sim_streams`의 오류 `rejected` 두 줄이다: 그 `detail` 글은 계약이 아니므로(`hbs_sim.md` 22절) `code`, `message`, `data.kind`와 `detail`이 비지 않은 글인지로 견준다(`hbs_wire.md` 20.6절, 20.11절의 6). 기준 기록이 있는 것은 그 기록과 같은 이야기를 한다(`hbs_wire.md` 20절). `stream_faults`는 재생 상대의 각본, `sim_streams`는 시뮬레이터만의 시험이다 | `hbs_wire`, `hbs_simhost`, `hbs_cli`(재생 상대의 각본으로도 쓴다) |
| `fixtures/s2/transcripts/variants.lines` | 29 | 첫 줄 `hbs-lines 1 bundle B` | 줄마다 복호되고 다시 같은 바이트로 부호화된다. 예외는 모르는 멤버가 든 줄(34, 35, 41줄)이고, 5줄의 `ratings` 안의 모르는 멤버는 `ratings_from_wire`가 낸다(`hbs_wire.md` 20.7절) | `hbs_wire`, `hbs_cli` |
| `fixtures/s2/runs/a_<id>.run.jsonl`(아홉: `pass`, `fail_current`, `fail_teardown`, `limit_static`, `foreign_setpoint`, `nothing`, `no_verdict`, `peer_faults`, `sim_lost`) | 29(기준 행 j3이 썼다) | 머리 줄의 `record` | 2단계의 적재와 std 팩으로 1단계 시나리오(`fixtures/s1/project/**` 그대로)를 다시 낸 것이다. 1단계 기록에서 머리(`registry`는 `registry.txt`의 `registry std`, `input_digest`, 2단계 `supply.type.toml`, `packs`)와 `a_peer_faults`의 엔진 해제 한 줄만 다르다. 비교는 위의 기록 행과 같다(`hbs_record.md` 16.6절) | `hbs_wire`, `hbs_run_store`, `hbs_cli` |
| `fixtures/s2/transcripts/a_<id>.transcript`(여덟: 위에서 `limit_static`, `nothing`을 빼고 `sim_faults`를 더한다) | 29(기준 행 j3이 썼다) | 첫 줄 `hbs-transcript 1 bundle B` | 1단계 대화록에서 형식 줄, `initialize`의 타입 집합 다이제스트(`runs.txt`의 `types board_a`), `main`의 열기 답(2단계 쌍둥이의 그룹과 정격), `a_peer_faults`의 해제 교환 하나, `a_sim_faults`의 묶음 밖 메서드(어느 묶음도 쓰지 않는 예약한 이름 `fixture.no_such_method`)와 타입에 없는 멤버(2단계 `supply@1`이 선언하지 않는 `undeclared`. 1단계의 `trip`은 2단계 타입의 사건 읽기다)만 다르다. 비교는 위의 대화록 행과 같다(`hbs_wire.md` 21절) | `hbs_wire`, `hbs_simhost`, `hbs_cli`(재생 상대의 각본으로도 쓴다) |
| `fixtures/s2/digests/*.txt` | 쓰는 단위마다 한 파일: `tests.txt` 22, `example.txt` 23, `std.txt` 24(타입), `model.txt` 24(쌍둥이 행), `registry.txt` 26, `scenarios.txt` 29, `demo.txt` 30, `runs.txt` 29 | 첫 줄 `hbs-digests 1` | 아래 "다이제스트 파일의 두 꼴" | `hbs_files`, `hbs_catalog`, `hbs_bench`, `hbs_script`, `hbs_record`, `hbs_wire`, `hbs_simhost`, `hbs_cli` |

### 다이제스트 파일의 두 꼴

- **파일의 줄.** `sha256:<소문자 16진수 64자>`, U+0020 둘, 저장소 뿌리에서의 경로다(1단계 `tests.txt`의 꼴). 그 파일 바이트의 `hbs_files::digest`가 적힌 값과 같고, 주인의 Rust 다이제스트 fixture와 같다. `tests.txt`, `example.txt`(이미지 둘 포함), `std.txt`, `model.txt`, `scenarios.txt`의 줄과 `demo.txt`의 파일 여덟이 이 꼴이다.
- **해시한 글의 블록.** 줄 `sha256:<16진수 64자>`, U+0020 둘, **이름표**(경로가 아니다: 해시한 것이 파일이 아니다), 그 뒤에 U+0020 둘로 시작하는 해시한 글의 줄들이다. 줄마다 앞의 두 칸을 빼고 LF를 붙여 이은 바이트의 SHA-256이 블록의 값이다(`hbs_files.md` 29.4절). 1단계 `runs.txt`가 글을 `digest_texts/`의 따로 된 파일에 둔 것과 달리 글이 블록 안에 있다.
  - `registry.txt`: `pack <id> <판>`(팩 다이제스트), `registry std`, `registry example`(레지스트리 내용 다이제스트), `run sample`(실행 입력 다이제스트의 견본).
  - `demo.txt`: `pack demo 0.1.0`, `registry demo`.
  - `runs.txt`: `run <id>`(기준 실행 열일곱의 실행 입력 다이제스트: 행 j1의 여덟과 `a_<id>` 아홉. 그 기록 머리의 `input_digest`), `types ecu_a`, `types rig_a`, `types board_a`(그 프로필로 도는 실행이 시뮬레이터에 주는 타입 파일의 타입 집합 다이제스트. 대화록 `initialize`의 `manifest_sha256`). 2단계 기록 머리의 `registry`는 레지스트리 내용 다이제스트이고(`hbs_cli.md` 20.15절의 12), 타입 집합 다이제스트는 `initialize`에만 있다(1단계 머리의 `registry`와 다르다). 표와 값은 `hbs_record.md` 16.6절이다.
- 값은 해시한 글을 임시 파일에 써서 두 도구(`sha256sum`, `Get-FileHash -Algorithm SHA256`)로 따로 계산한다(규칙 2). 시험은 `hbs_files`로 다시 해시하고 인용하는 쪽과 견준다.
- **재발행(계약 변경 S3-CS 행 CS-c).** std 팩 개정 0.3.0(`std.txt`의 `pack.toml`, `supply.type.toml`, `debugger.type.toml` 줄)으로 `registry.txt`의 `pack std` 블록(이름표 `pack std 0.3.0`), `registry std`, `registry example`, `demo.txt`의 `registry demo`, `runs.txt`의 모든 `run` 블록과 `types ecu_a`, `types rig_a`, `types board_a`의 값을 제자리에서 다시 냈다. 판 줄(`hbs-digests 1`)은 그대로다. 아래 덧붙임 7.

### Rust fixture (2단계)

위의 데이터 파일과 함께 다른 크레이트가 쓰는 이름이다. 모든 이름은 그 크레이트의 설명 문서의 fixture 절에 있다.

| 크레이트 | 이름 | 무엇 |
|---|---|---|
| `hbs_files` | `product_place()`, `example_project()`, `demo_project()` | 제품 팩 자리, 곧 저장소의 `packs/`(아래 덧붙임 1), 예제 프로젝트 폴더, 데모 프로젝트 폴더. 저장소를 찾는 방법은 1단계 설치 시험과 같다 |
| | `ELF_ECU_A`, `ELF_ECU_B`, `digest_elf_ecu_a()`, `digest_elf_ecu_b()`, `segments_elf_ecu()` | 두 이미지의 바이트, 다이제스트(`example.txt`), 구간 |
| `hbs_plan` | `plan_<id>()`, `runnable_<id>()`, `TEXT_PLAN_<ID>` | 2단계 시나리오 열의 계획과 그 `.plan` 글(`demo_fan_limit`은 `runnable_`이 없다) |
| | `completion_cases()`, `plan_every_form()` | 완성 표의 경우들(`hbs_plan.md` 8절)과 계획 글의 모든 꼴을 담은 계획(`render`의 시험) |
| | `check_cases()`, `error_corpus()`, `dut_check_roles()`, `dut_check_order()` | 정적 검사의 사례, 오류 말뭉치, 검사 프로필 둘 |
| | `plan_<id>_s2()`, `runnable_<id>_s2()`(`pass`, `fail_current`, `fail_teardown`, `foreign_setpoint`, `sim_lost`) | 1단계 계획 fixture의 2단계 짝(OD-20 (b), `hbs_plan.md` 4.13.4). 나머지 넷은 2단계에도 1단계 fixture가 참이다 |
| `hbs_record` | `TEXT_RUN_<ID>`, `events_<id>()`, `result_<id>()`, `exit_<id>()`, `run_input_digest_<id>()`(`s1_boot`, `s2_flash`, `s3_cycle`, `suite`, `stream_faults`, `pair`, `demo_fan`, `demo_fan_limit`) | 행 j1의 기준 기록(`src/fixtures/records_b.rs`, `results_b.rs`, `stage2.rs`) |
| | `TEXT_TRACE_S3_CYCLE`, `trace_s3_cycle()`, `TEXT_RAW_ITEMS_STREAM_FAULTS`, `TEXT_VARIANTS_B`, `line_variants_b()` | 첨부, 알아듣지 못한 항목의 원문, 기록 B부의 변형 줄 |
| | `digest_pack_acme_relay8()`, `digest_image_ecu_a()` | 이 크레이트가 의존하지 않는 `hbs_files`의 값 둘(`registry.txt`, `example.txt`) |

`a_<id>`의 기록과 대화록에는 Rust fixture가 없다: 본문은 1단계 기록의 것이고 그 타입 있는 꼴은 1단계의 `events_<id>()`다. 시험은 파일을 직접 박아 넣는다(`hbs_wire`의 `tests/reissues/`, `hbs_simhost`의 `tests/reissues/`, `hbs_cli`의 `tests/run_digests/`).

### 규칙에 덧붙임

1. **std 팩의 자리(계획 W-5, L-8).** 2단계의 std 팩(매니페스트와 타입 파일 여섯)은 제품 자리 `packs/std/`에 있다(규칙 1). 전환 꾸러미 S2-CX까지는 `fixtures/s2/packs/std/`에 옮겨 두었고 `packs/std/types/supply.type.toml`은 1단계 바이트였다(규칙 1의 예외). 그 예외는 S2-CX가 같은 바이트로 `packs/std/`에 옮겨서 끝났다: 다이제스트는 그대로이고 `fixtures/s2/packs/`는 없다. 1단계 바이트는 얼린 사본 `fixtures/s1/types/supply.type.toml`로 남았고, 1단계 타입 fixture(`hbs_catalog::fixtures`의 `TEXT_SUPPLY_V1`, 그 위의 손으로 만든 `supply_v1()`, `registry_two_majors()`, `registry_with_destructive()`)와 `fixtures/s1/digests/types.txt`가 그 사본을 가리킨다(`types.txt`는 경로 칸만 바뀌었다). 제품 자리가 필요한 시험은 어느 차선이든 `hbs_files::fixtures::product_place()`(저장소의 `packs/`) 하나에서 받고, 제품 자리의 경로를 글로 적지 않는다. 제품 자리의 파일을 경로로 박아 넣는 것과 다이제스트 파일(`std.txt`)의 줄을 그 경로 이름표로 찾는 것도 경로를 글로 적는 것이다: 타입 파일의 바이트는 그 주인 크레이트의 fixture(`hbs_catalog::fixtures`의 `TEXT_STD_SUPPLY` 같은 것)에서 받고, 다이제스트는 그 바이트로 셈하거나 타입 id로 찾는다(`runs.txt`의 `types <프로필>` 블록). 예외는 주인의 fixture 자신과, `std.txt`의 경로 칸과 그것을 견주는 세 시험(`hbs_catalog`의 `tests/std_files`, `hbs_files`의 `tests/std_pack_files`, `tests/registry_digests`)이다: S2-CX가 그 경로만 바꿨다(S2-C 결정 24절의 3). 같은 까닭으로 S2-CX는 `types.txt`의 경로 칸과 그것을 견주는 두 시험(`hbs_catalog`의 `tests/type_file`, `hbs_files`의 `tests/fixture_files`)의 경로, `product_place()`를 보는 `hbs_files`의 `tests/product_place`를 바꿨다. 그 밖의 시험의 기대값은 바뀌지 않았다. `src/`의 단위 시험은 gate의 층 규칙(`tools/README.md`의 "Fixture paths") 때문에 주인의 fixture 모듈을 쓸 수 없다: 그때는 손으로 쓴 최소 선언을 쓰고, 바이트가 바뀔 수 있는 제품 자리의 경로(`packs/std/`)를 글로 적지 않는다(S2-C 결정 51절의 C13).
2. **예제 프로젝트는 하나다.** `fixtures/s2/example/`은 설계 14장의 예제, S1~S3, G 차선의 시험이 함께 쓰는 프로젝트 폴더다. 파일마다의 주인은 위 표다. 시험은 그 폴더를 `hbs_files::fixtures::example_project()`에서 받는다.
3. **값(규칙 6에 덧붙임).** 2단계 파일의 주소는 `192.0.2.0/24`, `localhost`, `EXAMPLE0001` 꼴뿐이다. 시뮬레이터의 주소 꼴은 1단계 그대로 `sim:<역할>`이다.
4. **다이제스트 파일은 쓰는 단위마다 하나다.** 한 단위가 다른 단위를 기다리거나 다른 단위와 파일을 나누지 않는다.
5. **물러난 1단계 기준과 얼린 기준(계획 W-5, 꾸러미 S2-C 결정 52절).** 넓힘이 거짓으로 만드는 1단계 기준은 병합된 코드가 그것으로 통과하는 동안 고치지 않는다. 계약의 행이 그 곁에 2단계 기준을 쓰고, 옛것을 거짓으로 만드는 구현 꾸러미가 같은 꾸러미에서 자기 크레이트의 시험을 새것으로 옮긴다. 거짓이 되는 것은 아래뿐이다. 그 밖의 1단계 기준은 참으로 남고 자리도 그대로다. 묶음 A와 기록 핵심은 얼려 있고 S2-N12가 바이트로 같음을 보인다.

   | 1단계 기준 | 대신하는 것 | 옮기는 꾸러미 |
   |---|---|---|
   | `fixtures/s1/script/diag/*`와 그 사례 표 `hbs_script::fixtures::DIAG_CASES` | `fixtures/s2/script/diag/**`와 `hbs_script::fixtures::S2_DIAG_CASES` | S2-N4a |
   | 팩과 함께 핸드셰이크 다이제스트나 머리 줄이 바뀌는 1단계 프로세스 기준: 대화록 여덟(`fixtures/s1/transcripts/{pass,fail_current,fail_teardown,foreign_setpoint,no_verdict,sim_faults,peer_faults,sim_lost}.transcript`), 기록 아홉(`fixtures/s1/runs/{pass,fail_current,fail_teardown,limit_static,foreign_setpoint,nothing,no_verdict,peer_faults,sim_lost}.run.jsonl`), 그 다이제스트(`fixtures/s1/digests/runs.txt`와 `fixtures/s1/runs/digest_texts/`) | `fixtures/s2/transcripts/a_<id>.transcript`, `fixtures/s2/runs/a_<id>.run.jsonl`, `fixtures/s2/digests/runs.txt`의 `run a_<id>`와 `types board_a` | `hbs_simhost`는 S2-N15, `hbs_cli`는 S2-N16b. 1단계의 변형 줄(`fixtures/s1/runs/variants.lines`, `fixtures/s1/transcripts/variants.lines`)과 `peer_faults_results.lines`는 참으로 남는다 |
   | 1단계 계획 fixture(S2-C 결정 OD-20 (b)) | 행 h2가 쓰는 2단계 짝 `plan_<id>_s2()`, `runnable_<id>_s2()` | S2-N9b |
   | `packs/std/types/supply.type.toml`의 1단계 바이트 | 2단계 `supply.type.toml`(S2-CX가 `fixtures/s2/packs/std/types/`에서 `packs/std/types/`로 옮겼다). 1단계 타입 fixture를 위해 얼린 사본이 `fixtures/s1/types/supply.type.toml`에 남는다(덧붙임 1) | S2-CX |

   전환 꾸러미 S2-CX는 이 표의 파일 가운데 어느 시험도 읽지 않는 것을 지우기로 했으나(계획 L-8), 지운 것은 없다: 모두 아직 읽힌다. 주도 세션이 정했다: 이 파일들은 얼린 1단계 기준으로 남고, 지우는 꾸러미는 없다(꾸러미 S2-C 결정 52절). 묶음 A와 기록 핵심은 얼려 있고, 그것을 읽는 시험은 아직 참인 1단계 동작을 고정한다. 지우려면 그 크레이트들의 1단계 시험을 얻는 것 없이 다시 써야 한다. 물러난 것은 위 셋째 칸의 크레이트의 시험에서다(그 시험은 둘째 칸의 2단계 기준을 읽는다). 다른 크레이트는 그 파일을 얼린 바이트 기준으로 계속 읽는다.

   | 파일 | 아직 읽는 곳(S2-CX의 base `f4f5eae`) |
   |---|---|
   | `fixtures/s1/script/diag/*`(마흔넷) | `hbs_script`의 `src/fixtures/corpus.rs`(`DIAG_CASES`, `diag_case`, `document_primary_value`)와 `tests/diag` |
   | 1단계 대화록 여덟 | `hbs_wire`의 `tests/support`(묶음 A의 바이트 기준) |
   | 1단계 기록 아홉 | `hbs_record`의 `src/fixtures/files.rs`(`TEXT_RUN_<ID>`)와 그것을 쓰는 `hbs_record`, `hbs_wire`, `hbs_run_store`의 시험. `pass.run.jsonl`은 `hbs_run_store`의 `src/units.rs`도 |
   | `fixtures/s1/digests/runs.txt`, `fixtures/s1/runs/digest_texts/*`(열) | `hbs_record`의 `src/fixtures/files.rs`(`TEXT_DIGESTS_RUNS`)와 `tests/files`. `digest_texts/registry.txt`는 `hbs_wire`의 `tests/transcripts`도 |
   | 1단계 계획 fixture | 파일이 아니라 `hbs_plan`의 `src/fixtures/`의 값이다. `hbs_plan`과 `hbs_engine`의 시험이 쓴다(`hbs_plan.md` 4.13.4) |

6. **2단계로 다시 낸 1단계 실행의 `err`.** `a_<id>`는 기록과 대화록이다. 2단계 적재로 돈 그 실행의 `err`(S2-N16b가 고정한다)에는 1단계의 기대(`hbs_cli.md` 10절)에 2단계 검사의 경고(`hbs_plan.md` 4.13.4: `needs-hold`, `energize-unset`, 그리고 2단계 std 팩의 쌍 `output` 때문에 `peer_faults` 6행 `main.on`의 `left-held`)와 레지스트리 문제의 줄(사용자 자리를 읽지 않음, `hbs_cli.md` 20.9절)이 더해졌다. 계약 변경 S3-CS 뒤로 `hbs.exe`는 사용자 자리를 읽고, 사용자 팩이 없는 PC에서는 그 줄이 없다(덧붙임 7).
판정 30.3에서 같은 std 0.3.0의 기술 바이트를 고쳐 2단계 머리 17개, 대화록 16개와 다이제스트 파일 4개를 다시 냈다. 다이제스트 블록은 들여쓰기 두 칸을 제거한 각 줄과 끝 LF를 UTF-8로 이어 SHA-256으로 센다. 제품 실행 파일을 거치지 않고 Node.js `crypto.createHash("sha256")`로 `registry.txt`, `demo.txt`, `runs.txt`의 각 블록과 대조한다.

7. **3단계 전의 재발행(계약 변경 S3-CS 행 CS-c, N 계획 T-6 (i), ADR 0032 S).** 3단계가 2단계 기준의 바이트를 바꾸는 까닭 셋(std 팩 개정 0.3.0, 제품 팩 확인으로 std의 상태가 `product`, 명령줄이 사용자 팩 자리를 읽음)을 한 꾸러미가 모아 1·2단계 기준을 제자리에서 한 번 다시 냈다. 옆에 옛 std를 얼려 두지 않았다(ADR 0032 S): 제품 길의 시험이 std 둘을 다루게 된다.
   - **다시 낸 파일 서른일곱.** 기록 열다섯(`fixtures/s2/runs/`의 `a_fail_current`, `a_fail_teardown`, `a_foreign_setpoint`, `a_limit_static`, `a_no_verdict`, `a_nothing`, `a_pass`, `a_peer_faults`, `a_sim_lost`, `pair`, `s1_boot`, `s2_flash`, `s3_cycle`, `stream_faults`, `suite`의 `.run.jsonl`), 데모 기록 둘(`fixtures/s2/demo/runs/demo_fan.run.jsonl`, `demo_fan_limit.run.jsonl`), 대화록 열다섯(`fixtures/s2/transcripts/`의 `a_fail_current`, `a_fail_teardown`, `a_foreign_setpoint`, `a_no_verdict`, `a_pass`, `a_peer_faults`, `a_sim_faults`, `a_sim_lost`, `pair`, `s1_boot`, `s2_flash`, `s3_cycle`, `sim_streams`, `stream_faults`, `suite`의 `.transcript`), 데모 대화록 하나(`fixtures/s2/demo/transcripts/demo_fan.transcript`), 다이제스트 넷(`registry.txt`, `std.txt`, `runs.txt`, `demo.txt`).
   - **바뀐 것.** 기록은 머리 줄 하나만: `registry`, `input_digest`, 타입 입력의 `in`(std `supply.type.toml`, `debugger.type.toml`), std 팩 항목(`0.3.0`, 새 팩 다이제스트, `state` `product`), 그리고 사용자 자리의 항목 `{"place":"user","state":"not_read"}`이 빠졌다(사용자 팩이 없는 PC의 답). 대화록은 `initialize` 두 줄의 `manifest_sha256`만. 다이제스트 파일은 위 "다이제스트 파일의 두 꼴"의 재발행 글머리의 블록과 `std.txt`의 세 줄만. 판 줄(`record`, `hbs-transcript 1 bundle B`, `hbs-digests 1`)은 오르지 않았다(등록부 5절: 내용만 바뀌었다). 묶음 A·B의 메시지와 기록 줄의 꼴은 그대로다.
   - **그대로인 것.** `fixtures/s1/**` 전부(1단계 기록 머리에는 `packs`가 없고, 덧붙임 1과 5의 얼린 1단계 기준이다), `fixtures/s2/plans/*.plan`, `checks/**`, `errors/**`, `script/**`, `example/**`, `digests/example.txt`, `model.txt`, `scenarios.txt`, `tests.txt`, `runs/s3_cycle.trace.jsonl`, `runs/stream_faults_raw.lines`, 두 `variants.lines`(꼴의 손 견본이라 사용자 자리의 `not_read` 항목이 그대로 남는다). std의 `relay`, `console`, `can`, `raw` 타입 파일과 `std.txt`의 그 줄도 그대로다.
   - **만든 방법.** 새 파일 다이제스트를 `sha256sum`과 `Get-FileHash -Algorithm SHA256`으로 따로 셌다. 블록마다 해시한 글을 꾸러미 worktree의 `target\` 아래 파일에 써서 `sha256sum`으로 세고, 같은 글을 PowerShell이 따로 지은 바이트로 `Get-FileHash`가 세어 스물일곱 블록이 모두 같았다. 기록과 대화록은 그 값으로 옛 값만 글로 바꾸었다(커밋하지 않은 작은 스크립트, 제품 코드를 부르지 않았다): 머리 밖의 기록 줄에 옛 값이 없음도 그 스크립트가 보았다. 시험의 기대는 다이제스트, std의 판·다이제스트·상태, 사용자 자리의 항목과 줄 밖에서 바뀌지 않았다.

## 3단계 (`fixtures/s3/`)

이 절의 "읽는 크레이트"는 파일 바이트를 직접 읽는 크레이트와 그 손 Rust fixture를 소비하는 크레이트를 함께 뜻하며, 후자는 "fixture 소비"로 구별한다.

3단계 계약 꾸러미가 만든다. 경로와 주인은 꾸러미 S3-C 계획 5.1절이다. 위의 규칙 1~8과 2단계 절의 덧붙임은 `fixtures/s3/`에도 그대로다. 3단계 손 기준은 레지스트리, 팩, 실행 입력 다이제스트를 담으면 계약 변경 S3-CS 뒤의 바이트로 쓴다(N 계획 T-6, 2단계 절의 덧붙임 7). 동결 한계 4와 8을 닫아 바뀌는 바이트는 1·2단계 파일을 고치지 않고 이 절에 옆으로 쓴다(T-6 (ii)). 제품 데이터 자리 `templates\`, `conformance\`는 규칙 1의 덧붙임이 다룬다(S3-C3b 행 e). 소절마다 그 소절을 쓰는 행이 본문을 채우고, 같은 때 여러 꾸러미가 이 파일을 고치므로 저마다 자기 소절의 자리 줄만 바꾼다(T-11).

| 손 기준 | 계약·판 | 내용·소비자 |
|---|---|---|
| `fixtures/s3/digests/run-import.txt` | S3-CX d·판정 60, 계약 23·26·50, `hbs-digests 2` | CLI와 작업공간이 실제 import를 찾아 읽은 실행 입력의 같은 손 기준. 입력 바이트와 계산은 계약 26의 39절에 있다 |
| `fixtures/s3/runs/arming_checks.lines` | S3-C1b e의 작은 계약 변경, 계약 32a·53; `hbs-lines 1 record` | 성공한 무장의 실제 검사 상세·검사 안 함·watchdog 예외를 보존하는 손 줄과 `hbs_record::fixtures::arming_checks()` / `TEXT_ARMING_CHECKS`. wire의 일반 JSON 읽기로 두 손 값을 비교한다. 제품 코덱은 아직 S3-N4w 단계 표지이며 r2의 변형 줄에도 이 규칙을 적용한다 |

판정 60의 판 2는 유효한 HBT 원문 `import 'commands.hbt'`와 마지막 LF를 포함한 UTF-8 바이트를 사용한다. Node.js의 `crypto.createHash('sha256')`와 PowerShell의 `System.Security.Cryptography.SHA256.ComputeHash`로 각각 계산했다. 테스트 세 줄과 가져온 그룹 두 줄, 예제 DUT와 sim 파일은 각자의 바이트를 해시하고 레지스트리는 기존 `registry example` 손 값을 쓴다. `test`, `dut`, `sim`, `import`, `registry` 순서로 이름·공백·다이제스트·LF를 연결한 UTF-8 바이트의 SHA-256은 `405d9eb8bbdbbf8c0e5f7e3c553ba44d0131901118c4835c42c281f23043ccc1`이다.

### control

대화록의 주인은 **계약 33e, S3-C2f 행 a4**이며 클라이언트 결함 줄은 S3-N4c의 손 시험 자료다. [hbs_wire.md](../docs/interfaces/hbs_wire.md) 25.4·25.4.1절의 손 교환이다. 파일은 UTF-8 LF, BOM·빈 줄·탭·끝 공백 없음이다. 줄 수는 판 줄을 포함한다.

| 파일 (`s3/control/` 아래) | 판 필드·줄 수 | 비교 방법 | 읽는 크레이트 |
|---|---|---|---|
| `c_handshake.transcript` | `hbs-transcript 1 control`, 5 | 악수·끝내기의 순서·봉투·몸 멤버 차례 | hbs_wire, 후속 hbs_engine_client·hbs_cli |
| `c_s1_boot.transcript` | 같은 판, 10 | s1_boot의 입력·실행 다이제스트와 첫 테스트 위치; 원시 제어 상대는 finished 뒤 credit 반환 | hbs_wire, 후속 hbs_engine_client·hbs_cli |
| `c_digest.transcript` | 같은 판, 7 | s1_boot의 테스트 기대 해시 하나만 다름, 두 값·경로·CLI 8.2절 오류 글 | hbs_wire, 후속 hbs_engine_client·hbs_cli |
| `c_refused.transcript` | 같은 판, 8 | a_limit_static의 입력, started 뒤 종료 2·완전한 기록; 진행 없음 | hbs_wire, 후속 hbs_engine_client·hbs_cli |
| `c_stop.transcript` | 같은 판, 12 | a_sim_lost 입력·첫 진행, credit, 정지 접수와 종료 2를 구별 | hbs_wire, 후속 hbs_engine_client·hbs_cli |
| `held_sim.script` | `hbs-transcript 1 bundle B`, 15 | a_sim_lost 대화록의 교환 바이트 그대로, 마지막 exit만 hold로 바뀜 | hbs_wire 자체 시험, 후속 hbs_testkit·hbs_cli |
| `c_engine_lost.script` | `hbs-transcript 1 control engine lost after progress`, 7 | s1_boot의 started·첫 진행 뒤 exit 1 | hbs_wire 자체 시험, 후속 hbs_testkit·hbs_engine_client·hbs_station |
| `c_outcome_unknown.script` | `hbs-transcript 1 control lost start answer`, 5 | s1_boot의 start를 읽고 답 없이 exit 1 | hbs_wire 자체 시험, 후속 hbs_testkit·hbs_engine_client·hbs_station |
| `c_heartbeat.script` | `hbs-transcript 1 control heartbeat aside`, 13 | 판정 26절의 aside 접두·진행 credit·Stop·끝내기; 지시 실행은 S3-F1 뒤 | hbs_wire 자체 시험, 후속 hbs_testkit·hbs_engine_client·hbs_station |
| `variants.lines` | `hbs-lines 1 control`, 30 | 25절 메시지·거부·오류 철자와 코드·몸 차례를 별도 손 표와 대조 | hbs_wire |
| `client_faults.lines` | `hbs-lines 1 control client faults`, 21 | `사례 이름 = 원문 줄`; 판·대상·미지 멤버·잘못된 실행·오류·중복 끝의 제어 경계, 비JSON 한 줄 포함 | hbs_engine_client |

변형 줄의 알 수 없는 값은 파일 줄 10(status), 11(거부 kind와 원문 data), 27(오류 kind), 29(target·프레임 kind), 30(상대 판 2·대상)이다. 모르는 멤버는 28줄의 `example_extra`다. 원문 status/kind의 payload도 그대로 남겨야 한다. frame의 test/group/step·실제 회차 목록은 15줄이다. 첫 테스트 위치는 기록의 `enter`와 견주고 제어 메시지에는 판정이 없다.

손 값은 기존 손 기록과 문서에서 옮겼다. 자기 시험은 일반 JSON 읽기로 봉투·몸·순서·가림 자리·해시·예시 신원을 확인하며 제품 코덱을 부르지 않는다. N4w가 바이트 왕복, N4c가 실제 클라이언트·재생 상대를 닫았고 N4e가 실제 엔진을 닫는다. 첫 진행을 받았다는 것만으로 `held_sim`의 current 요청까지 읽혔다고 세지 않는다. 걸린 호출 도중 Stop의 사건 장벽은 소비자 시험과 관문 몫이다. aside 대본은 F1 구현 뒤 N4c에서 실제로 실행하며 부른 횟수만큼의 심장박동과 그 밖의 대화록 줄을 비교한다. 다른 대본에는 새 지시가 없다.

### transcripts

| 파일 | 주인(계약) | 판 필드·줄 수 | 비교 방법 | 읽는 크레이트 |
|---|---|---|---|---|
| `s3/transcripts/variants.lines` | 33e, S3-C2f a4 | `hbs-lines 1 bundle C`, 23 | hbs_wire 24절의 메서드·칸·몸 순서·철자와 별도 손 표 대조. 실제 코덱 왕복은 N4w | hbs_wire, 후속 hbs_adapter |

cancel·kick은 답 없는 알림, health의 네 철자는 5~8줄, 터널 양방향·주소는 9~11줄이다. 선언 기한 둘은 12줄, 없음과 0의 구별은 16~18줄, COM 제어선은 13·23줄이다. 안전 이유 다섯과 모르는 `example_reason`은 15줄, 모르는 health 철자는 8줄이다. 모르는 멤버는 21줄의 health, 22줄의 reason, 23줄의 control_lines에 각각 있다. 이유 없는 false와 true는 19·20줄이다. 모든 바이트는 손 값이며 실제 COM·드라이버·포트를 확인한 결과가 아니다.

### runs

| 파일 (`s3/runs/` 아래) | 주인(계약) | 판 필드·줄 수 | 비교 방법 | 읽는 크레이트 |
|---|---|---|---|---|
| `variants.lines` | 53, S3-C2f r2, S3-X 판정 38~40 | `hbs-lines 1 record`, 사건 52개 | 독립 사건의 종류·자리·원천과 새 멤버·철자·필드 차례를 손 Rust 값과 대조. 판정 38은 본문·준비·정리·파일 준비 위치가 있는 ControlLost 4개를 추가한다. 판정 39는 계획·원인 위치가 있는 미평가 3개를 더한다. 판정 40의 테스트·파일 해제 2개 중 파일 해제는 기존 파일 준비와 같은 위치에서 `engine_release` 유무를 대조한다. 제품 코덱은 N4w | hbs_record, hbs_wire; 후속 hbs_run_store·hbs_runs·결과 뷰는 fixture 소비 |
| `s3_limit_static.run.jsonl` | 53, S3-C2f r2 | 머리 `record:1`, 3 | s2 a_limit_static에서 refused의 stage만 static_check로 다름. 손 사건·결과·종료 2 | hbs_record, hbs_wire; 후속 hbs_run_store·hbs_cli |
| `s3_demo_fan_limit.run.jsonl` | 53, S3-C2f r2 | 머리 `record:1`, 3 | s2 demo_fan_limit에서 같은 한 자리만 다름. 팩 단위와 모든 다이제스트 보존 | hbs_record, hbs_wire; 후속 hbs_run_store·hbs_cli |
| `arming_checks.lines` | 32a·53, S3-C1b e | `hbs-lines 1 record`, 2 | 성공한 무장의 실제 검사 상세와 검사 안 함. r2 변형의 n=4가 같은 사건 본문 | hbs_record, hbs_wire |

Rust 손 fixture는 `hbs_record::fixtures`의 `TEXT_VARIANTS_C`, `line_variants_c()`, `TEXT_RUN_S3_LIMIT_STATIC`·`TEXT_RUN_S3_DEMO_FAN_LIMIT`, `events_s3_limit_static()`·`events_s3_demo_fan_limit()`, `result_s3_limit_static()`·`result_s3_demo_fan_limit()`, `exit_s3_limit_static()`·`exit_s3_demo_fan_limit()`다. 이전 `TEXT_ARMING_CHECKS`·`arming_checks()`도 유지한다. 손 타입은 박아 둔 바이트를 읽지 않으며 코덱·엔진·fold·exit_code를 호출해 만들지 않는다. 결과의 종료 코드만 자기 시험에서 비교한다.

변형은 n=0의 벤치 머리(신원 네 상태·질의 없음/응답 없음/원문 해석 실패/필드 목록·중복/빈 값, Job의 true/false/오류, 능력별 두 검증 수준), n=1의 연습 머리, n=2의 무장 해당 없음, n=3~13 무장·해제 이유, n=14~16 일시 정지, n=17~23 사다리, n=24~27 연결, n=28~30 제어 유실, n=31 기록부 실패, n=32~34 노드 오류, n=35~36 안전 이유, n=37 메시지 미지 멤버, n=38 정적 거부, n=39~41 고장·한계 4·5의 원문이다. 각 줄은 홀로 선 변형이며 연결된 벤치 실행 기록이 아니다. 검증 수준은 declared/self_simulated 둘뿐이다. 원문 JSON의 공백·필드 순서·중복 경로는 정규화하지 않는다.

한계 8의 **얼린 기준**은 `s1/runs/limit_static.run.jsonl`, `s1/runs/variants.lines`의 해당 변형, `s2/runs/a_limit_static.run.jsonl`, `s2/demo/runs/demo_fan_limit.run.jsonl`, `s2/runs/variants.lines`의 해당 변형이다. 앞의 파일을 고쳐 새 출력에 맞추지 않는다. 실제 새 출력의 비교는 위 s3 두 실행 기록과 새 변형으로 옮긴다. 담당은 N4w(바이트), N4r(접기·저장), N6(stderr의 정적 검사 라벨)이며 엔진의 새 거부 줄은 N2가 낸다.

현재 통째 fold는 `StaticCheck`에 단계 오류를 내므로 새 두 기록의 결과 접기를 통과로 세지 않는다. 그 임시 오류를 새 기대 결과로 고정하지 않았고 N4r가 손 결과와 대조해야 한다. 바이트와 모든 타입 값의 제품 코덱 왕복은 N4w 몫이다. 한계 4의 옛 `s1/runs/sim_lost.run.jsonl`·`s2/runs/a_sim_lost.run.jsonl`은 상대 EOF라 reply_lost가 여전히 맞다. 받은 잘못된 메시지 때문에 포트를 잃는 received_message_lost의 새 온전한 기록은 만들지 않고 n=40 변형으로 고정했다.

### gate

주인은 모두 **계약 32a, S3-C1b 행 h**다. [안전 관문 목록](../docs/interfaces/safety-gate.md) 4절이 G1~G7·ACC-3.17·I 항목과 입력을 대응시킨다. 모든 파일은 손으로 쓴 LF·BOM 없는 입력이며 기준 실행 기록이 아니다. 주소는 선언 자료일 뿐 열지 않는다. `COM99`·`EXAMPLE0001`·`EXAMPLE0002`는 지은 값이다.

| 파일 (`s3/gate/` 아래) | 판 필드 | 비교 방법·근거 | 읽는 크레이트 |
|---|---|---|---|
| `power.hbt` | 언어에 판 줄 없음 | 언어 해석과 정적 계획의 실행 가능 여부; 기본 전원 순서 | hbs_engine; 후속 hbs_cli·hbs_link 관문 |
| `parallel.hbt` | 언어에 판 줄 없음 | 두 역할의 실행 가능 계획; 병렬 안전 순서 입력 | hbs_engine; 후속 hbs_cli·hbs_link 관문 |
| `limit.hbt` | 언어에 판 줄 없음 | 레일 최대 16 V에 20 V를 설정하는 정적 거부 | hbs_engine; 후속 hbs_cli·hbs_link 관문 |
| `gate.dut.toml` | `schema = 1` | 별도 손 토큰의 전체 문서 대조, 프로필 해석·두 역할·레일 | hbs_engine의 hbs_bench 호출; 후속 hbs_files |
| `gate.sim.toml` | `schema = 1` | 별도 손 토큰 대조, 모델 해석·쌍둥이 구성 | hbs_engine의 hbs_bench·hbs_sim 호출; 후속 hbs_files |
| `gate.bench.toml` | `schema = 1` | 별도 손 토큰 대조, 벤치 해석·정규 주소·unit·신원 선언 | hbs_engine의 hbs_bench 호출; 후속 hbs_files |
| `empty.faults.toml` | `schema = 1` | 판만 있는 빈 계획; 모양만 확인, 실행은 F1 | hbs_engine 자체 시험; 후속 hbs_simhost |
| `reject.faults.toml` | `schema = 1` | `on` 첫 호출의 거부·detail; 모양만 확인, 실행은 F1 | hbs_engine 자체 시험; 후속 hbs_simhost |
| `no_reply.faults.toml` | `schema = 1` | `on` 첫 호출의 무응답; 모양만 확인, 실행은 F1 | hbs_engine 자체 시험; 후속 hbs_simhost |
| `late_reply.faults.toml` | `schema = 1` | `on` 첫 호출의 늦은 답; 모양만 확인, 실행은 F1 | hbs_engine 자체 시험; 후속 hbs_simhost |
| `exit.faults.toml` | `schema = 1` | `on` 첫 호출의 종료 코드 70; 모양만 확인, 실행은 F1 | hbs_engine 자체 시험; 후속 hbs_simhost |
| `out_of_limit.faults.toml` | `schema = 1` | `voltage` 첫 읽기의 20 V; 모양만 확인, 실행은 F1 | hbs_engine 자체 시험; 후속 hbs_simhost |
| `foreign_setpoint.faults.toml` | `schema = 1` | `setpoint` 첫 읽기의 20 V; 모양만 확인, 실행은 F1 | hbs_engine 자체 시험; 후속 hbs_simhost |
| `safe_exit.faults.toml` | `schema = 1` | 본문 또는 해제에서 첫 `off`가 끝난 뒤 끝 안전의 두 번째 `off`에서 종료 71. 결함 일지의 메서드는 `device.safe` | hbs_engine 자체 시험; 후속 hbs_simhost |
| `relay_left.script`, `relay_right.script` | `hbs-transcript 1 gate relay`와 접속점 이름 | 두 릴레이에 의도를 먼저 쓰고 닫는다. 왼쪽 안전 요청은 멈추고 오른쪽은 상태 읽기를 답한다. 요청 일지 전체와 디스크의 남은 채널을 대조한다. | S3-GATE CLI 연습 세션 |
| `stalled.script` | `hbs-transcript 1 gate stalled adapter` | invoke 답 뒤 `! stall`; 판·교환·지시 위치만, 실행은 F1 | hbs_engine 자체 시험; 후속 hbs_testkit·hbs_link |
| `safe_ok.script` | `hbs-transcript 1 gate safe peer` | safe 지령 성공 답 뒤 `! hold`; 판·교환·지시 위치 | hbs_engine 자체 시험; 후속 hbs_testkit·hbs_link |
| `safe_failure.script` | `hbs-transcript 1 gate failed safety` | safe 실패 이유 뒤 `! linger`; 판·교환·지시 위치만, 실행은 F1 | hbs_engine 자체 시험; 후속 hbs_testkit·hbs_link |
| `orphan_file.script` | `hbs-transcript 1 gate orphan holding a file` | 파일 점유·health 답·`! linger`; 판·교환·지시 위치만, 실행은 F1 | hbs_engine 자체 시험; 후속 hbs_testkit·hbs_cli |
| `orphan_port.script` | `hbs-transcript 1 gate orphan holding a loopback port` | 루프백 포트 점유·health 답·`! linger`; 판·교환·지시 위치만, 실행은 F1 | hbs_engine 자체 시험; 후속 hbs_testkit·hbs_cli |

프로필·모델·벤치는 [hbs_bench.md](../docs/interfaces/hbs_bench.md) 19~21·31.2절, 언어는 [hbs_script.md](../docs/interfaces/hbs_script.md)의 문법을 따른다. 결함 계획은 [hbs_sim.md](../docs/interfaces/hbs_sim.md) 28절, 대본의 손 JSON은 [hbs_wire.md](../docs/interfaces/hbs_wire.md) 24절, 지시는 [hbs_testkit.md](../docs/interfaces/hbs_testkit.md) 6·12절에서 썼다.

다섯 대본은 완전한 인사·열기 세션이 아니라 교환 하나의 단계 조각이다. testkit은 요청 내용을 비교하지 않으므로 소비자가 별도 수신 기록을 단언한다. 현재 순수 hbs_engine 시험은 JSON 코덱을 호출하지 않는다. 제품 JSON 의미 검증은 S3-N4w, 새 지시·결함 계획의 실행과 GATE 연결은 S3-F1·S3-GATE 몫이다. 판·모양 시험 통과를 결함 실행이나 안전 관문 통과로 세지 않는다.

### descriptors

계약 35(S3-C3a d)의 손 기준이다. `s3/descriptors/corpus/`의 `.driver.toml` 12개마다 같은 이름의 `.diag`가 있다. source의 판 주석은 `# hbs-descriptor 1`, diag의 첫 줄은 `hbs-diag 1`이며 나머지는 `행:열 심각도 층 종류 시작..끝`이다. 범위는 원본 UTF-8 바이트, 행/문자 열은 1부터다. source/diag 모두 UTF-8, BOM 없음, LF, 마지막 LF다. 비교는 메시지 문장이 아닌 다섯 칸과 원문 위치로 한다.

모르는/빠진 키, 값 종류, 미지원 프레이밍, 범위, 충돌, 템플릿 문법/한도, 타입 불일치, 안전 동작 누락, safe.send 불일치, TOML 키 중복이 각각 하나다. 마지막 TOML 오류는 기존 parser가 준 범위의 첫 바이트를 유지한다. 타입/안전의 세 사례만 relay@1·acme.relay8·그룹 없음으로 호스트 타입 검사하고 나머지는 구조 복호까지만 한다. 판정 29절에 따라 safe는 바이트를 고르지 않으며 기존 s2 relay8의 open/closed 동작은 둘 다 유효하다.

읽는 쪽은 bench(복호/템플릿), files(형식/해시), plan(타입·안전)이다. `hbs_bench::fixtures::DESCRIPTOR_CORPUS`와 `descriptor_relay8()`, `tree_descriptor_relay8()`가 크레이트 사이의 손 값이다. `s3/digests/descriptors.txt`는 `hbs-digests 1` 뒤에 `sha256:<hex>  descriptors/corpus/<파일>`을 파일명 순으로 적고 두 종류 파일 24개를 빠짐없이 덮는다. 해시는 제품 코드가 아닌 Get-FileHash로 계산했다. C3a d의 자기 시험은 판·짝·범위·해시·손 relay8 값을 확인하고, 실제 해석 진단의 대조는 N5d/N9d가 닫는다. s1/s2 파일 바이트는 바꾸지 않는다.

### conformance

| 자리 | 주인 | 판 | 비교 | 읽는 쪽 |
|---|---|---|---|---|
| 제품 `conformance/common.vectors`, `conformance/supply@1.vectors`, `conformance/relay@1.vectors` | 계약 34c | `hbs-vectors 1` | 순서·값·필수 EOF·표준 근거·선언 멤버, 실제 바이트는 N6c | hbs_link, hbs_cli 시험 |
| 제품 `templates/<이름>/{pack.toml,*.driver.toml}` 네 팩(3단계. 지금은 여덟, 아래 「templates」) | 계약 34c/35 | 매니페스트 version, `# hbs-descriptor 1` | 복호·타입·digest·선언한 표준 바이트, 모두 템플릿(미검증) | 적합성/CLI, 드라이버 |
| `s3/conformance/{malformed,wrong_sim}/` | 계약 34c | 각 pack version | 문법 거부 / 독립 쌍둥이와 값 불일치 | hbs_cli 시험, N6c/N6 |
| `s3/conformance/refusals.cases` | 계약 34c | `hbs-conformance-refusals 1` | 거부 단계와 원인 | 같은 쪽 |
| `s3/digests/conformance.txt` | 계약 34c | `hbs-conformance-digests 2` | 파일 SHA-256와 정렬된 pack 내용 해시. 판 2는 Modbus 국번의 출처를 바로잡은 기술 파일과 해당 팩의 해시. 3단계 당시 네 팩의 바이트 기준으로 남았다 | 지금 읽는 시험은 없다. 지금 실리는 바이트의 기준은 아래 「templates」의 `s4/transport/templates.digests`다 |

`templates`는 설치 팩 발견 자리 밖의 제품 데이터이며 `packs/std`/레지스트리 digest에 넣지 않는다. 표준과 지은 값의 경계, 독립 상대의 한계는 `docs/interfaces/conformance.md`다. 이 행은 s2 자료를 고치지 않는다.

### adapter

계약 34r의 손 기준 `s3/adapter/`를 hbs_adapter의 저장 계획·서빙·큐·스트림 시험이 대조한다. 모두 UTF-8, LF, 마지막 LF이며 실제 주소·장비를 쓰지 않는다.

| 파일 | 판 | 비교 |
|---|---|---|
| `safe-order.cases` | `hbs-safe-order 2` | 장비 교차 거부. 판 2는 다른 접속점의 역할이 한 장비의 두 역할 사이에 낀 경우도 거부한다(FR 판정 96 D-9, FX-ENG1) |
| `safety-round.cases` | 파일 머리의 1 | 접속점별 공통 회차, N2/N5b 주입 시각 |
| `plan-validation.cases` | `hbs-adapter-plan-validation 1` | 구조·판·한도·선언 검사 실패 때 옛 판 보존, N5b의 필수 validate_safe_plan 콜백 계약 보완 |
| `stream-barrier.cases` | `hbs-adapter-stream-barrier 1` | mark의 앞/뒤, credit, 손실 없는 과부하와 로그 손실, N5b의 OutputSender 계약 보완 |
| `invalid-bodies.lines` | `hbs-adapter-invalid-bodies 1` | 같은 키 두 개의 손 원문을 실제 프로세스에 보내고 거부 뒤 다음 요청 처리 |
| `rig-journal.cases` (서빙 프로세스 시험) | `hbs-adapter-rig-cases 1` | 실제 serve를 쓰는 rig의 일지 순서·출처·오류 바이트·종료 코드 |

### catalog 벤더 색인

`s3/catalog/vendor-index.lines`는 `hbs-catalog-vendor-index 1` 뒤에 type/vendor/action/pack/driver를 한 칸씩 띄운 손 기대다. S3-N9r의 불변 레지스트리 확장 API 보완과 함께 두었다. hbs_catalog의 vendor_contract 시험은 같은 스키마의 두 드라이버와 별개 동작 하나를 역순으로 주고 정렬된 제공자 셋을 이 파일과 정확히 비교한다. 기본 타입·명령·단위·팩 상태 불변, 미선택/미선언 거부, 충돌 키 승자 없음은 별도의 손 모델 시험이다.

### 기술 파일 타입과 벤더 결합

`s3/descriptors/vendor.driver.toml`은 S3-N9d의 작은 계약 보완을 위한 손 입력이며 `# hbs-descriptor 1` 판, UTF-8, LF다. relay@1의 안전 동작 둘과 acme.blink, 명시한 settings/target, level의 범위와 기본값을 선언한다. 파일 시험이 정확한 text·digest·선언 출처를 보존해 적재하고, 선택 레지스트리의 벤더 색인 → 계획의 힌트/인자 → 폼의 제공자 출처를 확인한다. 기존 relay8과 12쌍 말뭉치의 바이트·다이제스트는 바꾸지 않았다. 그 가운데 세 binding .diag도 실제 타입 검사와 그대로 대조한다.

`hbs_plan`과 `hbs_workspace`의 F10 손 폼은 vendor_sources에 (acme.relay8, acme.relay8)을 명시한다. 일반 폼의 출처 목록은 비었다. 벤더가 선언되지 않은 기존 std 레지스트리에서 같은 줄은 계속 풀리지 않는다.

### templates

3단계에는 위 conformance 표의 네 제품 팩이었다. 설치 templates/<이름>/은 발견 자리 밖이다. 규칙 1의 제품 데이터 덧붙임은 packs/std/뿐 아니라 templates/와 conformance/에도 적용한다. std와 기존 레지스트리 다이제스트에 섞지 않으며 파일 머리와 표의 근거·지은 값·템플릿(미검증) 표시를 보존한다.

지금 실리는 기술 파일 템플릿은 여덟 팩이다: `ascii_relay`, `hex_relay`, `hid_relay`, `modbus_relay`, `modbus_tcp_supply`, `scpi_serial_supply`, `scpi_supply`, `slcan_can`. 그 파일과 팩 다이제스트의 손 기준은 `fixtures/s4/transport/templates.digests`(`hbs-conformance-digests 3`)다: `file|<경로>|sha256:<값>` 27줄(`conformance/`의 벡터 여섯, `s3/conformance/`의 다섯, 템플릿 열여섯)과 `pack|<id>|sha256:<값>` 8줄. 판 3은 FX-CONF가 여덟째 `templates/modbus_tcp_supply`(`템플릿(미검증)`, std `supply@1`, Modbus TCP)의 두 파일과 팩을 더한 판이다. `hbs_cli`의 `tests/conformance_data/`가 판, 줄 수, 파일마다의 다이제스트를 보고, `hbs_driver_std`의 `tests/runtime/`이 팩 다이제스트를 찾아 쓴다. 표준과 지은 값의 경계는 `docs/interfaces/conformance.md` 6절이다.

### demo

`s3/demo/`는 demo 0.2.0이다. 타입·명령·DUT·모델·테스트는 s2의 같은 바이트이고 프로젝트 고정은 =0.2.0이다. 기술 파일은 지은 ASCII fan 명령, serial/tcp 선언, 안전 stop, 명시 sim, 벤더 indicator와 사건 alarm 구독을 가진다. 실장비 검증은 없다. `demo-pack.md` 12절이 뜻과 한계를 정한다.

`s3/digests/demo.txt`는 hbs-digests 1의 파일 아홉·팩·레지스트리·실행 입력 블록이다. `s3/demo/store/trust.json`은 store_revision 1의 프로젝트 자리 한 건 허용이다. `runs/demo_fan.run.jsonl`은 record 1이고 머리의 새 판/해시 외 본문은 s2 그대로다. `transcripts/pack_test.transcript`는 hbs-transcript 1 bundle C의 손 세션이며 식별·설정·시작·안전 stop의 정확한 터널 바이트와 답을 적는다. C3b f는 구조/바이트/해시를, N5c/N6c/N6는 실제 실행을 확인한다.

### user

`s3/user/packs/demo/0.1.0/`은 s2 팩의 세 파일 그대로, `0.2.0/`은 s3 팩의 네 파일 그대로다. 정확한 고정이 두 판 가운데 하나를 고르고, 프로젝트와 같은 바이트는 두 자리의 하나인 팩이며, 다른 바이트는 어느 쪽도 고르지 않는 충돌이다. 사용자 자리 복사본의 존재는 신뢰 허용을 뜻하지 않는다.

## 7단계 (`fixtures/s7/`)

7단계 꾸러미가 만든 폴더(`author`, `control`, `csv`, `diagnostics`, `export`)에 수정 꾸러미(FX-*)가 더한 폴더의 손 기준이다. 7단계 꾸러미가 만든 폴더의 절은 이 파일에 아직 없다. 절은 폴더 이름의 사전 차례다.

### s7/d26 (FX-D26, 판정 99의 판단 D-26)

벤치 호스트가 보호를 그룹 이름이 아니라 타입의 선언(`protects`)으로 고르는지 부르는 자리에서 보는 손 기준이다. 모두 손으로 썼다. `hbs_cli`의 `tests/bench_run/interactive/declared_groups.rs`가 프로젝트 팩으로 복사해 허용하고, 루프백 재생 상대로 연결한다. FX-PROF부터 `hbs_cli`의 `tests/fx_prof/bench.rs`도 이 팩을 회귀 프로젝트(`s8/multi_profile`)의 사본에 더해 고정하고 `rig.dut.toml`을 `rig_a`로 복사해 `hbs check --bench`를 돌린다: 드라이버의 그룹이 `guard`이면 한계 경고가 없고, `protection`이면 `warning[software-limit-only]` 한 줄이며 종료는 둘 다 0이다.

| 파일 | 판, 꼴 | 무엇 |
|---|---|---|
| `pack.toml` | UTF-8, LF | 프로젝트 팩 `example.guarded` 0.1.0: 타입 하나와 기술 파일 드라이버 `example.guarded`(TCP, 기술 파일 `psu.driver.toml`). 드라이버의 `groups`는 `["guard"]`이고, 시험의 둘째 경우가 `["protection"]`으로 바꾼다. 기술 파일은 시험이 아래 둘 가운데 그 그룹의 것을 `psu.driver.toml`로 복사한다(드라이버가 제공하지 않는 그룹의 멤버 템플릿은 팩 검사가 거부한다) |
| `types/psu.type.toml` | 타입 파일 판 1, LF | `example.psu@1`(채널별): 안전 `off`, 레벨 `output`. 그룹 `guard`는 `protects = "hardware"`이고 `setpoint` 동작 `cap`(`confirmed_by = "guard_state"`). 그룹 `protection`은 선언이 없는 보통 그룹이고 `setpoint` 동작 `trim`(`confirmed_by = "trim_state"`). 쌍둥이는 완전성 규칙만 채운다 |
| `guard.driver.toml` | 기술 파일, LF | 지어낸 ASCII 규약: `ID?`, `OFF`, `OUT?`, `CAP`. `cap`의 확인 읽기 `guard_state`는 선언하지 않는다(그래서 선언된 보호의 되읽기가 없다) |
| `protection.driver.toml` | 기술 파일, LF | 같은 규약에서 `CAP` 대신 `TRIM`. `trim`의 확인 읽기 `trim_state`도 선언하지 않는다(이름으로 고르면 되읽기가 없는 보호가 된다) |
| `rig.dut.toml` | UTF-8, LF | 역할 `main`(`example.psu`)이 레일 `vbat`을 댄다(그래서 하드웨어 보호가 없으면 소프트웨어 한계뿐 근거가 선다) |

### s7/ends (FX-ENG4, 기록 판 2. FX-END, FX-ENG5, 기록 판 3)

정지 밖의 끝이 남긴 돌지 않은 테스트(FX-ENG4), 끝 자체를 적는 줄 `run_end`(FX-END), 끝이 끊은 판정 줄과 뒤의 끝(FX-ENG5)의 손 기준이다. 모두 손으로 썼다. 다이제스트는 제품 코드 밖에서 SHA-256으로 해시했다.

| 파일 | 판, 꼴 | 무엇 |
|---|---|---|
| `make-safe.run.jsonl` | 기록 판 3, LF | 1단계 `s1/project/tests/no_verdict.hbt`(테스트 하나)를 `board_a`로 도는 시뮬레이션 실행에서 `wait`(7행) 중 "안전 상태로"가 온 기록: `run_end`(`safety_requested`, 7행), 테스트를 `stopped_on_error`로 떠남, 끝 안전화, 확인됨. 경로는 프로젝트 상대(타입 파일은 `*`). `hbs_wire`의 `tests/run_end_lines/`가 줄마다 왕복하고 접고 내보낸다 |
| `make-safe.csv`, `make-safe.xml` | 내보내기 판 2, CSV는 CRLF | 그 기록의 내보내기: 테스트 `aborted`·`safety_requested`(검사 0), `[run]`의 `safety_requested` |
| `ecu_a.dut.toml` | UTF-8, LF | `s2/example/duts/ecu_a.dut.toml`에서 `[identify]`의 기대값만 `0xEC0A0002`로 바꾼 것(모델은 `0xEC0A0001`을 둔다). `hbs_cli`의 `tests/fx_end/`가 예제 복사본의 프로필을 이것으로 바꿔 실제 시뮬레이터로 신원 불일치를 낸다 |
| `identity-mismatch.csv`, `identity-mismatch.xml` | 내보내기 판 2, CSV는 CRLF | 그 실행(`s2_flash.hbt`)의 내보내기: `Flash and run` `aborted`·`identity_mismatch`(검사 0), `[run]`의 `identity_mismatch`. 경로는 프로젝트 상대, `dut_digest`는 이 `ecu_a.dut.toml`의 것 |
| `port-lost.script` | `hbs-transcript 1 bundle B` | `s7/stop/two.hbt`를 `board_a`로 도는 `hbs run`의 재생 상대: `s3/control/stop_safe_sim.script`의 첫 요청들(초기화, 열기, 안전 계획, `set`, `setpoint`, `on`) 뒤에 `on`에 답하지 않고 `! exit 1`로 끝난다(포트 상실) |
| `port-lost.csv`, `port-lost.xml` | 내보내기 판 2, CSV는 CRLF | 그 실행의 내보내기: 첫 테스트 `error`(이유 없음), 둘째 `not_evaluated`·`port_lost`, `[run]`의 `port_lost; main/1=unknown`. 경로를 받은 그대로인 절대 경로라 파일은 다이제스트다 |
| `cut-lines.run.jsonl` | 기록 판 3, LF | 1단계 `s1/project/tests/pass.hbt`를 `board_a`로 도는 시뮬레이션 실행에서 `wait`(11행) 중 "안전 상태로"가 온 기록: `run_end`(`safety_requested`, 11행), 그 끝이 끊은 12행의 `expect`가 `not_evaluated(safety_requested)`, 테스트를 `stopped_on_error`로 떠남, 끝 안전화, 확인됨. 머리 뒤 1~22행은 1단계 기준 기록 `s1/runs/pass.run.jsonl`의 그 줄이다. 경로는 프로젝트 상대(타입 파일은 `*`). `hbs_wire`의 `tests/cut_lines/`가 줄마다 왕복하고 접고 내보낸다 |
| `cut-lines.csv`, `cut-lines.xml` | 내보내기 판 2, CSV는 CRLF | 그 기록의 내보내기: 테스트 `aborted`·`safety_requested`(검사 2), `[run]`의 `safety_requested` |
| `stop-then-make-safe.run.jsonl` | 기록 판 3, LF | 같은 실행에서 `wait`(11행) 중 사람의 첫 정지(`stop`, 11행)와 그 정지가 끊은 12행(`not_evaluated(stopped)`), 정리의 `main.off`(14행)에 답하는 동안 온 "안전 상태로"의 `run_end`(`safety_requested`, 14행, `teardown`), 테스트를 떠남, 끝 안전화. 머리와 1~22행은 `cut-lines`와 같다 |
| `stop-then-make-safe.csv`, `stop-then-make-safe.xml` | 내보내기 판 2, CSV는 CRLF | 그 기록의 내보내기: 테스트 `aborted`·`stop`(검사 2), `[run]`의 `stop; safety_requested` |

### s7/paths (FX-CLI5, 기록 판 3)

머리 입력의 경로 종류(`path_kind`, `hbs_record.md` 「기록 판 3: 입력 경로의 종류」)의 손 기준이다. 모두 손으로 썼다.

| 파일 | 판, 꼴 | 무엇 |
|---|---|---|
| `paths.run.jsonl` | 기록 판 3, LF | 1단계 `s1/runs/nothing.run.jsonl`(머리와 꼬리)을 판 3으로 다시 쓴 것: 테스트·프로필·모델의 경로는 프로젝트 뿌리에서(`tests/nothing.hbt` 등, `from_root`), 타입 파일은 문서용 절대 경로 `C:\EXAMPLE\packs\std\types\supply.type.toml`을 받은 그대로(`as_received`). 다이제스트는 그 1단계 기록의 것이다(파일은 `s1/project`의 것). `run`과 `started_utc`는 문서용 값이다. `hbs_wire`의 `tests/path_kinds/`가 줄마다 왕복하고 접는다 |
| `path-kind.cases` | `hbs-input-path-kind 1` | 판 1 기준 기록의 가린 머리를 이 판이 쓴 가린 머리로 견줄 때(`hbs_cli`의 `support::reissued_header`) 입력마다 더하는 가린 멤버: 입력 배열의 여는 글, 닫는 글, 입력 하나의 끝(앞과 뒤) |

### s7/ports (FX-PORT, 기록 판 3)

포트 상실이 끊은 판정 줄(`not_evaluated(port_lost)`, `hbs_record.md` 「포트 상실이 끊은 판정 줄」)의 손 기준이다. 모두 손으로 썼다: 판 1 기준의 머리에서 `record`만 3으로 바꾸고, `fault` `port_lost` 줄 뒤에 끊은 줄을 넣고, 그 뒤 줄의 `n`을 다시 매겼다. 넓힌 판 1 기준은 바이트를 바꾸지 않았다. 포트 상실 실행을 기준 기록과 견주는 시험(`hbs_engine`의 `replay`, `stage_two::scenarios`, `hbs_cli`의 `scenarios::peer`, `streams`)이 이것과 견준다.

| 파일 | 판, 꼴 | 무엇 |
|---|---|---|
| `sim_lost.run.jsonl` | 기록 판 3, LF | `s1/runs/sim_lost.run.jsonl`에 창의 9행(`expect`), 10행(`always`), 그 뒤 12행(`expect`)의 `not_evaluated(port_lost)`(n 8~10) |
| `a_sim_lost.run.jsonl` | 기록 판 3, LF | `s2/runs/a_sim_lost.run.jsonl`의 머리(`record` 3) 아래 `sim_lost.run.jsonl`의 머리 뒤 줄 그대로. `hbs run`이 쓰는 기록(가린 머리) |
| `stream_faults.run.jsonl` | 기록 판 3, LF | `s2/runs/stream_faults.run.jsonl`에 일곱째 step의 44행(`expect`)의 `not_evaluated(port_lost)`(n 47) |

### s7/stop (FX-STOP, 기록 판 2)

사람의 정지의 손 기준이다. 모두 손으로 썼다.

| 파일 | 판, 꼴 | 무엇 |
|---|---|---|
| `two.hbt` | UTF-8, LF | 테스트 둘(첫째는 setup, 창, 그 뒤의 `step`, teardown). `stop_safe_sim.script`·`cancel_safe_sim.script`의 요청과 맞는다 |
| `first-stop.csv`, `first-stop.xml` | 내보내기 판 2, CSV는 CRLF | `two.hbt`를 `board_a`로, 재생 상대의 current 읽기 중 첫 정지: 첫 테스트 `aborted`·`stop`, 둘째 `not_evaluated`·`stopped`, `[run]`의 `stop`. 경로를 받은 그대로인 절대 경로라 파일은 다이제스트다 |
| `second-stop.csv`, `second-stop.xml` | 같다 | 같은 실행의 두 번째 정지: 이유 `second_stop`, `[run]`의 `stop; second_stop` |
| `debug-stop.csv`, `debug-stop.xml` | 같다 | 예제 `suite.hbt`를 `ecu_a`로, 실제 시뮬레이터의 디버그 Stop(17행 중단점): `Boot windows` `aborted`·`stop`, `Second profile only` 건너뜀 그대로, `Ignition glitch` `not_evaluated`·`stopped`. 경로는 프로젝트 상대(`tests/suite.hbt`) |
| `record-version.cases` | `hbs-record-version 1` | 판 1 기준 기록의 머리를 이 판(FX-STOP 때 2, FX-GEN2부터 3)으로 견줄 때 바꾸는 한 멤버(`record`)의 앞과 뒤 |

## 수정 꾸러미의 폴더 (`fixtures/s8/`)

단계 계약이 아니라 수정 꾸러미가 만든 폴더다(처음은 FX-GEN). 절은 폴더 이름의 사전 차례다.

### s8/multi_profile (FX-GEN, 판정 99)

범용성 검토(GEN-V, GEN-X)의 시험 프로젝트를 회귀 fixture로 둔 것이다. 모두 손으로 썼다. `hbs_cli`의 `tests/fx_gen/`이 실제 `hbs.exe`와 실제 시뮬레이터로 테스트 파일 × DUT 프로필의 표를 돌리고(`fmt --check`, `check`, `plan`, `run --simulated`, `export`) 칸마다 손으로 쓴 기대와 견준다. 같은 프로젝트를 `hbs_cli`의 `tests/fx_meas/`(FX-MEAS: 다섯 보드에서 공통 테스트가 역할이 대는 레일을 읽고 줄 단위 내보내기에 그 경계가 실린다)와 `tests/fx_prof/`(FX-PROF: 프로필 축의 실행과 `hbs check --bench`), `hbs_workspace`의 `tests/derived/multi_profile.rs`, `tests/derived/fx_gen_w2.rs`, `tests/derived/fx_ui3.rs`, `tests/project_check/`, `tests/registry/drivers.rs`, `hbstudio`의 `tests/fx_prj/`도 읽는다. 바꿔 보는 변형의 파일은 아래 `s8/multi_profile_variants`다.

| 파일 | 무엇 |
|---|---|
| `hbstudio.toml` | 프로젝트. 팩 `lab`을 `=0.1.0`으로 고정한다 |
| `duts/nova_base.dut.toml`, `nova_a.dut.toml`, `nova_b.dut.toml`, `orion.dut.toml` | 프로필 사슬(`nova_a`·`nova_b` → `nova_base`)과 다른 보드 `orion`. 층마다 `procedures`, `[var]` 상속 |
| `duts/nova.sim.toml`, `orion.sim.toml` | 두 보드의 시뮬레이션 모델 |
| `duts/*.proc.hbt`, `duts/family.hbt`, `commands/common.hbt` | 절차 파일과 그 import |
| `tests/*.hbt` | 표의 테스트 파일(목록 프로필, 보드마다의 한계, 0 아래의 값 `signed.hbt`, 모든 보드에서 일부러 실패하는 `negatives.hbt`, 코드 명령 `code.hbt`, 풀리지 않는 줄의 `broken.hbt` 등). 공통 테스트 `all_boards.hbt`의 `Soak without panic`은 보드의 레일을 `$dut.role.main.rail.min`으로 읽는다(FX-MEAS가 `nova_base`, `nova_b`, `orion`의 `var.rail_floor`를 지우고 이 참조로 바꿨다. 값은 모두 그 레일의 `min`과 같았다) |
| `.hbstudio/packs/lab/` | 프로젝트 팩 `lab`: 타입 넷, 드라이버 기술 파일 하나, 명령 파일 셋(`commands/`), `host_only` 코드 명령 `lab.sample@1`(`sample.py`). 이 PC의 저장소가 `lab`을 허용하지 않으면 그 실행은 `code-host-unavailable`로 거부된다(기계 의존, S3-CS와 같은 종류). `tests/fx_gen/`의 `code` 칸 기대(`code-host-unavailable: lab.sample@1: the selected pack is not permitted to run`)는 실제 `hbs.exe`가 읽는 이 PC의 기계 저장소가 `lab`을 허용하지 않는다는 데 기댄다. 소유자가 이 PC에서 `lab`을 허용하면 그 실행은 명령을 띄우고 그 칸의 기대가 바뀐다(판정 「FX-SIMCMD의 요청에 대한 판정」의 기계 의존) |

### s8/multi_profile_variants (FX-GEN, 판정 99)

`s8/multi_profile`을 바꿔 보는 변형의 손 기준이다. 모두 손으로 썼다. 바이트는 LF이고 ASCII다. 시험이 프로젝트 사본의 같은 자리에 복사해 쓴다. 지운 보드의 변형은 파일이 없다: `hbs_cli`의 `tests/fx_gen/`이 사본에서 `nova_b`의 프로필과 절차 파일을 지운다.

| 파일 | 판, 꼴 | 무엇 |
|---|---|---|
| `added/duts/nova_c.dut.toml` | `schema = 1`, LF | 더한 보드 `nova_c`: `nova_base`를 잇고 `features = ["can_bus"]`라 물려받은 `nova_family`를 빠뜨린다(힌트 `features-dropped`, 판단 D-27). `hbs_cli`의 `tests/fx_gen/`(공통 파일을 돌리고 계열 전용 테스트는 건너뜀), `tests/fx_meas/`(다섯째 보드), `hbs_workspace`의 `tests/derived/multi_profile.rs`, `tests/derived/fx_gen_w2.rs`가 쓴다 |
| `edited/commands/common.hbt` | UTF-8, LF | 한 번 고친 공통 그룹 `shutdown`(`wait 5 ms`를 더함). `hbs_cli`의 `tests/fx_gen/`이 모든 보드의 계획에 그 줄이 있고 모든 보드가 그대로 도는지 본다 |

### s8/procedure_layers (FX-GEN2, 기록 판 3)

판단 D-22의 기록 몫(실행에 쓰인 절차 파일을 모두 머리에 싣는다)의 손 기준이다. 모두 손으로 썼다. 다이제스트는 제품 코드 밖에서 SHA-256으로 해시했다(파일마다, 그리고 레지스트리 내용과 실행 입력의 구성 줄).

| 파일 | 판, 꼴 | 무엇 |
|---|---|---|
| `hbstudio.toml`, `duts/base.dut.toml`, `duts/leaf.dut.toml` | UTF-8, LF | 프로젝트와 사슬 `leaf` → `base`. 층마다 `procedures`를 쓴다. `base`는 역할 `main`(`supply`) 하나를 둔다(시뮬레이터는 타입 하나 이상을 받는다) |
| `duts/leaf.proc.hbt`, `duts/base.proc.hbt`, `duts/common.hbt` | UTF-8, LF | 잎의 `boot`(3 ms), 부모의 `boot`(1 ms, 잎의 것에 가려진다)와 `settle`(`pause`를 부르고 5 ms), 부모가 import한 `pause`(2 ms) |
| `tests/layers.hbt` | UTF-8, LF | `call dut.boot`, `call dut.settle` |
| `layers.run.jsonl` | 기록 판 3 | 고정 제품 자리(std 0.3.0, `product_unverified`)로 `leaf`를 도는 `hbs run --simulated`의 기록. 머리의 가릴 필드는 `*`(FX-CLI5부터 입력마다의 `path_kind`도 가린 `*`로 있다). 머리의 `procedure` 입력 셋(잎, 부모, 부모가 import한 파일)과 실행 입력 다이제스트(그 셋을 `procedure` 줄로)를 손으로 해시했다 |

## 수정 꾸러미의 폴더 (`fixtures/s9/`)

단계 계약이 아니라 수정 꾸러미가 만든 폴더다(처음은 FX-SIMCMD). 절은 폴더 이름의 사전 차례다.

### s9/bench_wizard (FX-WIZ, FX-WIZ2, 판정 96 물결 3, FR-UXB-21)

벤치 설정 마법사가 쓰는 두 파일의 손 기준이다(`hbs_view_bench.md` 38.2의 「FX-WIZ · 설정 마법사의 단계」). 모두 손으로 썼다: FX-WIZ가 기존 마법사 시험의 손 문자열을 파일로 옮겼다. 판 필드는 `schema = 1`이다. UTF-8, LF, 마지막 LF이고 ASCII다. 주소와 신원 값은 지어낸 것이다(`EXAMPLE0001`, `EXAMPLE_APPROVED`). `hbs_view_bench`의 `tests/setup/`(`wizard_saves_only_declared_limits_and_stable_wiring_after_read_only_discovery`)이 데모 팩으로 마법사의 단계를 지나 저장한 두 파일을 이것과 바이트로 견주고, 두 언어로 지은 바이트가 같은지도 본다. FX-WIZ2는 쓰기 함수(`BenchSetup::compose`)를 바꾸지 않았고, 같은 시험이 그대로 이 바이트와 견준다.

| 파일 | 판, 꼴 | 무엇 |
|---|---|---|
| `board.dut.toml` | `schema = 1`, LF | DUT 프로필 `board`: 역할 `cooler`(`demo.fan`)와 그 한계 종류 `speed`가 묶인 `[limit.speed_bound]`의 `max = "2500 rpm"` |
| `desk.bench.toml` | `schema = 1`, LF | 벤치 `desk`: 장비 `fan`(드라이버 `demo.fan_ascii`, 탐색한 주소 `serial:usb=FFFF:0001:EXAMPLE0001`, 기대 신원 `serial = "EXAMPLE_APPROVED"`)과 배선 `cooler = "fan"` |

### s9/conformance (FX-CONF, 판정 99의 GEN-R-13, FX-FMT의 요청 1)

`hbs pack test`의 적합성 상대와 러너(`hbs_link`)가 `modbus_tcp` 프레이밍과 `reg` 자리를 읽고 쓰는 손 기준이다(`docs/interfaces/hbs_link.md` 「적합성 상대의 Modbus TCP와 레지스터」, `docs/interfaces/conformance.md` 5절). 모두 손으로 썼다: MBAP 머리와 PDU는 규격(MODBUS Messaging on TCP/IP Implementation Guide V1.0b 3.1.3, MODBUS Application Protocol V1.1b3 4.1과 7)에서 옮겼고, 기능 코드와 주소는 지어낸 것이다. 모두 UTF-8, LF, 마지막 LF다. 러너는 장비를 유닛 1로 연다(메모리 시험의 대표값이며 장비 기본값이 아니다). 그래서 프레임의 유닛은 1이고, 유닛 검사를 보는 `refused` 두 줄만 `ff`와 `00`이다. 실제 Modbus TCP 장비와 게이트웨이와의 동작은 실장비 미검증이다.

| 파일 | 판, 꼴 | 무엇 |
|---|---|---|
| `peer.cases` | `hbs-conformance-modbus-peer 1` | 바이트 상대의 손 프레임: 연 장비 하나의 교환 넷(번호 1~4), 다시 연 뒤의 교환 하나(번호는 1부터 다시, 선언 상태는 남음), 넷째 교환 뒤 다섯째 요청을 거부하는 줄 열둘(트랜잭션 번호, 프로토콜, 길이, 유닛, 짧은 머리, PDU, 규칙), 러너가 붙잡은 답에서 짓는 잘못된 답 다섯(`another_transaction` 둘, `exception` 둘, `malformed` 하나). `hbs_link`의 `tests/conformance_peer/modbus.rs`와 `tests/conformance_process/mod.rs`가 읽는다 |
| `tcp-twin.transcript` | `hbs-transcript 1` | 독립 쌍둥이의 재생: 인사, 열기, `state` 읽기 하나(`open`) |
| `tcp-another.transcript`, `tcp-exception.transcript` | 같다 | 규칙을 지키는 재생 드라이버: 다른 트랜잭션의 답을 원문과 함께 `outcome_unknown`으로 내고 다음 교환을 쓰기 전에 거부함, 예외 답을 장비의 거부(`rejected`)로 내고 다음 교환이 자기 답을 읽음 |
| `tcp-another-kept.transcript`, `tcp-exception-unknown.transcript`, `tcp-exception-lost.transcript` | 같다 | 규칙을 어기는 재생 드라이버: 다른 트랜잭션의 답 뒤에도 대응을 지킴, 예외 답을 `outcome_unknown`으로 냄, 예외 답 뒤 대응을 잃음 |

대화록 여섯은 `hbs_link`의 `tests/conformance_process/mod.rs`(`the_answer_to_another_transaction_must_lose_the_association`, `an_exception_reply_must_be_the_devices_refusal_and_keep_the_association`)가 읽는다. 대화록의 요청 줄은 문서이고 일지와 견주지 않는다: 시험은 상대가 드라이버에 넣은 바이트를 손 값과 견준다. 첫 회차에 둔 `template.digests`는 수정 회차 1에서 지웠다. 새 템플릿 `templates/modbus_tcp_supply`의 다이제스트는 `fixtures/s4/transport/templates.digests` 판 3에 있다(3단계 절의 「templates」).

### s9/measurements (FX-MEAS, 판정 99의 GEN-R-17, GEN-V-09)

줄 단위 내보내기(`hbs export --format csv-lines`, `hbs_record.md` 「줄 단위 내보내기 판 1」)와 역할이 대는 레일의 참조(`$dut.role.<역할>.rail.<필드>`)의 손 기준이다. 모두 손으로 썼다. 줄 단위 보고는 CRLF라 손 바이트를 파일이 아니라 `hbs_record::fixtures`의 상수(`LINES_RAILS`)로 썼다. 아래 두 파일은 UTF-8, LF, 마지막 LF다.

| 파일 | 판, 꼴 | 무엇 |
|---|---|---|
| `rails.hbt` | UTF-8, LF | `uses supply main`, 파일 준비(`set`, `on`, 판정 줄 `expect main.output == on`)와 정리(`off`), 테스트 `Rail and measurements`(`id rails`): `let floor = main.current`, `$dut.role.main.rail.min .. $dut.role.main.rail.max`의 범위, 쓴 상한, 허용 오차(`12 V +- 5 %`), `$floor` 경계, 실패하는 범위(`1 A .. 2 A`)와 그 뒤의 미평가 줄 |
| `rails.run.jsonl` | 기록 판 3, LF | `rails.hbt`를 1단계 `board_a`(`s1/project/duts/board_a.dut.toml`, `board_a.sim.toml`)로 도는 시뮬레이션 실행의 기록. 머리의 경로는 손으로 적은 `tests/rails.hbt`, `duts/board_a.*`(타입 파일은 `*`)이고 `input_digest`는 가짜(`sha256:000…0`)다. 내보내기는 이 값들을 읽지 않는다 |

`hbs_cli`의 `tests/fx_meas/`가 실제 `hbs.exe`로 이 기록의 `export --format csv-lines`를 `LINES_RAILS`와 바이트로 견주고(`--lang` 없음, `en`, `ko`), `rails.hbt`를 `board_a`로 실제로 돌린 실행의 보고도 `LINES_RAILS`와 같음을 본다(손 기록이 엔진이 쓰는 기록이라는 확인).

### s9/new_project (FX-NEWPRJ, 판정 96 물결 3, FR-GAP-3)

새 프로젝트 마법사가 쓰는 파일의 손 기준이다(`hbs_workspace.md` 27.3.2). 모두 손으로 썼다. 경우는 수용 기준 1의 것이다: DUT 프로필 `board`, std `supply@1`의 역할 `main`과 `aux`, `main`의 한계 `voltage`를 `9 V` .. `16 V`로 친 것. `hbs_workspace`의 `tests/new_project/`와 `hbstudio`의 `tests/fx_newprj/`가 쓴 바이트를 견준다. 판 필드는 각 형식의 것이다(`schema = 1`. 테스트 파일은 `hbt` 줄이 없어 판 1).

| 파일 | 판, 꼴 | 무엇 |
|---|---|---|
| `hbstudio.toml` | UTF-8, LF | `[type]`의 `supply = 1` 하나 |
| `board.dut.toml` | UTF-8, LF | `sim = "board.sim.toml"`, 역할 둘(`main`은 `[role.main.limits]`의 `voltage = "main_voltage"`), `[limit.main_voltage]`의 `min = "9 V"`, `max = "16 V"` |
| `board.sim.toml` | UTF-8, LF | `schema = 1` 한 줄: 규칙 없는 모델 |
| `start.hbt` | UTF-8, LF | 시작 테스트 `Safe state`: 역할마다 타입의 안전 동작(`off`)과 확인 조건(`expect <역할>.output == off`) |
| `.gitignore` | UTF-8, LF | `.hbstudio/runs/` 한 줄(설계 7장, 예제와 같다). 이 폴더에 둔 이 파일이 git에 거르는 것은 없는 폴더 `.hbstudio/runs/`뿐이다 |
| `.editorconfig` | UTF-8, LF | `[*.hbt]`의 `indent_style = space`, `indent_size = 2`(설계 6.2, 6.10) |

### s9/register (FX-FMT, 판정 99의 GEN-R-13)

레지스터 형식 `reg`(`docs/interfaces/hbs_bench.md` 32.3.1)와 프레이밍 `modbus_tcp`(32.5.1)의 손 기준이다. 모두 손으로 썼다: 바이트는 규격의 머리 표와 정수의 손 계산에서 옮겼고 시험 대상 코덱이 낸 것을 쓰지 않았다. 레지스터 주소와 값은 지어낸 것이고 실장비 값은 없다. 모두 UTF-8, LF, 마지막 LF다. FX-CONF(정수 레지스터 자리, 적합성 상대의 Modbus TCP와 레지스터)가 `formats.cases`를 판 2로 올리고, `integers.cases`를 더하고, `pack/supply.driver.toml`에 적합성 상대의 `[sim]`을 더했다(`pack.digest`는 다시 셌다). 적합성 상대 자신의 손 기준은 위 `s9/conformance`다.

| 파일 | 판, 꼴 | 무엇 |
|---|---|---|
| `formats.cases` | `hbs-register-formats 2` | `ok` 줄은 받는 꼴(형, 바이트 차례, 워드 차례, 배율, 단위, 자릿수), `int` 줄은 배율 없는 정수 레지스터의 형과 두 차례, `bad` 줄은 모순이나 빠진 선언마다 하나의 진단 종류. 판 2(FX-CONF)에서 `int` 줄을 더하고 `reg(s16,msb_first)`의 key-missing 줄을 뺐다: 배율 없는 `reg`는 정수 레지스터이고, 양 자리에 쓰면 순수 층이 아니라 결합 층의 template-type이다. `hbs_bench`의 `tests/descriptors/registers.rs`가 읽는다 |
| `values.cases` | `hbs-register-values 1` | 부호 있는 16·32·64비트와 부호 없는 값, 네 바이트·워드 차례, 배율 0.01 V·0.1 A·10 mV·0.5 degC의 보내기·받기 바이트, 범위·배율·단위 밖의 거부, 폭이 다른 답. `hbs_driver_std`의 `tests/codecs/registers.rs`가 읽는다. 적합성 상대의 레지스터 철자도 이 바이트와 견준다(`hbs_link`의 `tests/conformance_peer/modbus.rs`) |
| `integers.cases` | `hbs-register-integers 1` | 정수 레지스터(배율 없는 `reg`)의 손 바이트: `both` 22줄(s8~s64의 음수와 경계, 바이트·워드 차례의 네 조합, 부호 없는 최댓값), `refuse` 10줄(형의 범위 밖, 바이트를 짓기 전에 거부), `width` 4줄(폭이 다른 답의 거부). `hbs_driver_std`의 `tests/codecs/registers.rs`와 `hbs_link`의 `tests/conformance_peer/modbus.rs`가 읽는다 |
| `mbap.cases` | `hbs-modbus-tcp-frames 1` | MBAP 머리를 붙이고 번호를 매긴 요청, 답의 본문, 예외 응답, 머리 필드마다 어긋난 답의 거부. `hbs_driver_std`의 `tests/codecs/modbus_tcp.rs`가 읽는다. 적합성 상대의 MBAP 프레임도 이것과 견준다(`hbs_link`의 `tests/conformance_peer/modbus.rs`) |
| `pack/pack.toml`, `pack/supply.driver.toml` | 매니페스트 0.1.0, `# hbs-descriptor 1` | 시험 팩 `example.register_supply`: std `supply@1`을 지어낸 레지스터 지도의 Modbus TCP 기술 파일로 구현한다(16비트 0.01 V, 워드 차례가 다른 32비트 0.1 A 둘). 신원 질의는 모델 코드 레지스터의 고정 답이다. FX-CONF가 기술 파일에 적합성 상대의 `[sim]`(쓴 레지스터 토큰을 그대로 지니고, 켜진 동안만 전압, 전류 0인 이상 무부하 모델)과 머리 주석 세 줄을 더했다. 드라이버가 보내고 받는 바이트는 그대로다. `hbs_driver_std`의 `tests/codecs/registers.rs`(기술 파일의 바이너리 템플릿에 놓인 레지스터)와 `tests/runtime/`, `hbs_cli`의 `tests/fx_conf/`(`hbs pack test`가 실제 제품 드라이버와 독립 시뮬레이터에 대어 모든 능력 `자기 시뮬레이션과 일치`로 통과. 실장비 검증이 아니다)가 쓴다 |
| `pack.digest` | `hbs-driver-digests 1` | 두 파일과 팩의 SHA-256. 파일은 `Get-FileHash`, 팩은 정렬한 `file <경로> sha256:<값>` 두 줄(끝 LF)을 메모리에서 `Get-FileHash -InputStream`과 .NET `SHA256`으로 따로 셌다. FX-CONF의 `[sim]` 뒤에 같은 방법으로 다시 셌다(판은 1 그대로). `hbs_driver_std`의 `tests/runtime/`이 읽는다 |
| `session.lines` | `hbs-register-session 1` | 그 팩을 127.0.0.1 루프백 상대에 붙인 세션: 프로토콜 글 조각과, 상대가 받을 여섯 요청과 쓸 답. 첫 요청은 열기의 신원 질의(번호 1)이고 다섯째 답은 다른 트랜잭션 번호다. `hbs_driver_std`의 `tests/runtime/modbus_tcp.rs`가 읽는다 |
| `replies.lines` | `hbs-register-replies 1` | 같은 팩의 세션 셋: 템플릿보다 짧은 9바이트 예외 응답, 그 뒤의 정상 답, 길이 필드 0·1·255인 답과 그때 받은 머리 6바이트. 같은 시험 파일이 읽는다 |

### s9/safe (FX-SAFE, 판정 96 물결 3, FR-GAP-12)

연결 없이 안전 상태로(`bench.recover`, `hbs_wire.md` 29.1)의 손 기준이다. 모두 손으로 썼다. 주소는 문서용(192.0.2.0/24), 세션은 `EXAMPLE_SESSION`과 `EXAMPLE_LATER`다. `hbs_wire`의 `tests/control/recover.rs`, `hbs_engine_client`의 `tests/bench`, `hbs_view_bench`의 `tests/panel/fx_safe.rs`(`energize.json`), `hbstudio`의 `tests/fx_safe/`가 읽는다.

| 파일 | 판, 꼴 | 무엇 |
|---|---|---|
| `recover.transcript` | `hbs-transcript 1`(heartbeat aside) | 벤치 제어 악수, `bench.recover` 하나(벤치 경로는 `*`)와 그 답: 벤치 `desk3`의 `psu1 output 1 main` 확인·정산, `2 aux` 실패. 그 뒤 shutdown |
| `recover-lost.script` | 같다 | 같은 악수와 `bench.recover` 뒤 답 없이 `! exit 1`(답을 잃음) |
| `recover-after-discover.transcript` | 같다 | 같은 악수, 먼저 보낸 `bench.discover`(`rigol.dp800`, `tcp`)와 빈 답, 그 뒤에 간 `bench.recover`와 `recover.transcript`의 답, shutdown(수정 회차 1의 F4: 다른 벤치 요청 뒤에서 기다린 복구) |
| `recovery.lines` | `hbs-lines 1 control` | 요청 하나(한글과 공백이 든 경로), 답 셋(빈 답, 안전 동작 없는 채널과 두 언어 까닭·버스 둘·장애, 지령됨·정산·어댑터 까닭과 모르는 outcome `future_outcome`), 거부되는 꼴 둘(`reason` 없는 장애, 빈 경로의 요청) |
| `energize.json` | PC 저장 판 1 | 통전 기록부: 벤치 `desk3`(예제 `s2/example/benches/desk3.bench.toml`의 이름)의 `psu1 output` 채널 1(`main`)과 2(`aux`) |
| `energize-after.json` | 같다 | 엔진이 채널 1을 확인해 지운 뒤의 기록부: 채널 2와, 그 사이 다른 세션(`EXAMPLE_LATER`)이 남긴 벤치 `lab2`의 `psu9 output` 채널 1(`main`, 192.0.2.11). 답으로 센 기록부(채널 2만)와 다르다(수정 회차 1의 F3) |

### s9/sim_command (FX-SIMCMD, 판정 96의 D-8)

시뮬레이션 실행이 `host_only` 코드 명령을 띄우는 손 기준이다. 모두 손으로 썼다. `hbs_cli`의 `tests/fx_simcmd/`가 읽는다.

| 파일 | 판, 꼴 | 무엇 |
|---|---|---|
| `hbstudio.toml`, `duts/adc_board.dut.toml` | UTF-8, LF | 프로젝트와 std `supply` 역할 `main` 하나의 프로필(모델 없음) |
| `.hbstudio/packs/acme/pack.toml` | UTF-8, LF | 프로젝트 팩 `acme`: 설계 14장 꼴의 `acme.adc_read@1`(`int` 채널, V 측정 출력, 역할 하나, `sim = "host_only"`). 프로그램 `adc.exe`는 시험이 재생 상대를 복사해 둔다 |
| `tests/adc.hbt` | UTF-8, LF | 테스트 둘: 명령의 출력을 그 자리에서 판정, 출력에 이름을 붙이고(`let s = call …`) 옮겨(`let t = $s`) 판정 |
| `transcripts/adc_read.transcript` | `hbs-transcript 1` | 명령 프로세스의 손 대화록: 팩 다이제스트(`@HASH@`)로 인사, `command.run` 둘이 한 연결에서, 각각 `host.invoke`(쌍둥이 값)와 `host.wait` |
| `transcripts/adc_stall.transcript` | 같다 | `command.run`을 받고 답하지 않는다(`! stall`): 실제 시간 한도 |

### s9/sim_monitor (FX-SIMMON, FR 판정 97)

시뮬레이션 실행의 모니터(`run.monitor`, `run.monitor_credit`, 시작의 `monitor`)의 손 기준이다. 모두 손으로 썼다. 엔진 쪽은 `hbs_cli`의 `tests/fx_simmon/`이 실제 `hbs.exe`와 `hbs-sim.exe`로 돌려 견주고, 클라이언트 쪽은 `hbs_engine_client`의 `tests/run_monitor/`가 재생 상대로 견주고, `hbs_wire`의 `tests/control/monitor.rs`가 복호하고 다시 쓴다. 벤치의 손 대화록 `fixtures/s5/control/`은 그대로다.

| 파일 | 판, 꼴 | 무엇 |
|---|---|---|
| `project/duts/board_m.dut.toml` | UTF-8, LF | std `supply` 역할 `main`(`feeds = "vbat"`)과 `console` 역할 `uart`, 모델 `board_m.sim.toml` |
| `project/duts/board_m.sim.toml` | UTF-8, LF | 출력이 켜지고 9 V 이상이면 300 ms 뒤 `uart`에 `READY`, 250 mA를 끈다 |
| `project/tests/monitor.hbt` | UTF-8, LF | 설정, 켜기와 `within 1 s expect uart.line contains "READY"`, 전류 판정, 정리의 끄기 |
| `run-monitor.transcript` | `hbs-transcript 1` | 시작(`"monitor":true`, 다이제스트 자리 `a…`·`c…`·`b…`)과 답, 배치 다섯(설정값 되읽기 12 V·2 A, 줄 `READY` 300 ms, 전류 0.25 A, 끄기의 출력 `off`, 정리가 닫은 `uart`의 상태 `closed`)과 각 크레딧. 배치는 모두 `run.finished` 전에 온다. 끝(종료 코드 0), 마지막 크레딧, 끝내기 |

### s9/twin (FX-TWIN, 판정 99의 GEN-R-10, GEN-V-11, GEN-V-12. FX-STD7)

테스트가 보낸 것에 답하는 보드 모델(응답 규칙 `on`, `hbs_bench.md` 5.5절, `hbs_sim.md` 6.5절)과 전류 제한을 읽는 전원 쌍둥이(읽기의 갈래 `case`, `hbs_catalog.md` 16.6.1절, `hbs_sim.md` 5.6절)의 손 기준이다. 모두 손으로 썼다. `hbs_cli`의 `tests/fx_twin/`이 실제 `hbs.exe`와 실제 시뮬레이터로 돌리고, `hbs_catalog`의 `tests/twin_cases/`가 팩 타입 파일을 복호한다. FX-STD7이 제품 std 0.7.0의 `supply`(`hbs_catalog.md` 17.6절)로 같은 전류 제한을 돌리는 프로필과 테스트 파일을 더했고, `hbs_cli`의 `tests/fx_std7/`이 그것과, 응답 규칙의 이름을 바꾼 `board.sim.toml`의 사본으로 `hbs check`와 사전 점검을 돌린다(`hbs_plan.md` 6.2.2.1절). 기존 파일은 바꾸지 않았다.

| 파일 | 판, 꼴 | 무엇 |
|---|---|---|
| `hbstudio.toml` | UTF-8, LF | 프로젝트: std `supply`, `console`, `can`과 팩 `rig`(`=0.1.0`)의 `rig.psu`를 고정한다 |
| `.hbstudio/packs/rig/pack.toml`, `types/psu.type.toml` | UTF-8, LF, 주석 없음(`tree_of`의 좁은 꼴) | 코드 없는 프로젝트 팩 `rig`의 전원 타입 `rig.psu@1`: std `supply`의 기본 멤버와 레벨 `mode`(`off cv cc`). 쌍둥이의 `voltage`, `current`, `mode`가 `case`로 전류 제한을 적는다: 제한을 넘으면 전류는 제한, 모드는 `cc`, 전압은 값 없음 |
| `duts/load.dut.toml`, `duts/load.sim.toml` | UTF-8, LF | 역할 `main`(`rig.psu`) 하나의 프로필과, 전원이 켜지면 150 mA를 모는 모델 |
| `tests/limit.hbt` | UTF-8, LF | 테스트 셋: 1 A 제한에서 부하와 설정 전압(통과), 100 mA 제한에서 부하를 기대함(실패: `cc`, `0.1 A`), 100 mA 제한의 전압(값 없음, 그 읽기는 결과 모름이고 줄은 오류) |
| `duts/board.dut.toml`, `duts/board.sim.toml` | UTF-8, LF | 역할 `main`(supply), `uart`(console), `bus`(can)의 프로필과 그 모델: 부팅 규칙 하나와 응답 규칙 둘(`uart.send_line text="version?"`에 20 ms 뒤 줄 `version 1.0`, `bus.send id=0x7E0`에 10 ms 뒤 프레임 `0x7E8`, 전원이 켜진 동안 요청마다) |
| `duts/mute.dut.toml`, `duts/mute.sim.toml` | UTF-8, LF | `board`를 물려받고 모델만 바꾼 프로필: 부팅하고 아무것에도 답하지 않는다 |
| `tests/ask.hbt` | UTF-8, LF | 테스트 셋: 버전을 묻고 답을 기다림, 두 번 묻고 두 번 답을 기다림, CAN 진단 요청과 응답 프레임. `board`에서 모두 통과, `mute`에서 답을 기다리는 창마다 실패 |
| `duts/std_load.dut.toml`, `duts/std_load.sim.toml` | UTF-8, LF | FX-STD7: 역할 `main`(std `supply`) 하나의 프로필과, 전원이 켜지면 150 mA를 모는 모델(조건은 출력뿐) |
| `tests/std_limit.hbt` | UTF-8, LF | FX-STD7: 테스트 셋: 1 A 제한에서 부하와 설정 전압(통과), 100 mA 제한에서 부하를 기대함(실패: 전류의 읽기 줄이 `0.1 A`), 100 mA 제한의 전압(값 없음, 그 읽기는 결과 모름이고 줄은 오류). std에는 `mode`가 없다 |
