# S3-X-E 검토 (렌즈 E: 계층·품질 규칙·범위·단계 끝 표지)
- reviewed_commit: 049ca48246511d3a2173a1f2e31beed73af690a7 | base: b0ba87854ef6f0a20b41498067fd3f1070df40d3 | verdict: 수정 필요

## 수행한 검증
`D:\hbstudio-wt\g1`에서 읽기 전용. cargo와 gate는 돌리지 않았다.
- 범위: `git log b0ba878..049ca48`(61커밋), `git diff --name-only b0ba878...049ca48`(888파일)을 scope.txt의 path 줄과 보호 경로 목록에 대조. `git log --format=%h -- tools/`, `git show --stat 3ebc667e`. AGENTS.md는 base, head, main이 같다.
- 단계 표지: `git grep NotInThisStage 049ca48 -- . ':!legacy'`(파일별 수와 `*.rs`만), `git grep NotSupportedYet`, `not-in-this-stage`·`이 단계에 없음`·`SafetyGate` 철자 훑기(crates, fixtures, packs, templates, conformance, docs/interfaces). docs/interfaces에서 현재 시제의 표지·단계 문장.
- 금지 사항: 더해진 줄 97,055줄(.rs)과 102,596줄(전체)에서 tokio, `env::var`/`vars`/`var_os`/`args`/`current_dir`, `.cmd`/`.bat`/`cmd`/`powershell`/`ShellExecute`, PATH 탐색, `Command::new`, `unwrap`/`expect`/`todo!`/`dbg!`/`panic!`/`unreachable!`(시험 밖인지 `#[cfg(test)]`과 `mod … ;`로 가림), `#[ignore]`, `allow(`/`expect(` 속성(새로 든 것은 이유가 붙은 하나뿐), `sleep`, `recv_timeout`/`Instant::now`/`elapsed`, `let _ =`, `.ok();`, `Err(_) =>`, `unwrap_or*`, retry·fallback 낱말, Cargo.lock과 매니페스트 변화.
- 계층: `std::net`/`TcpListener`는 transport와 testkit 밖에 없다. 프로세스 띄우기는 rpc와 testkit 밖에 없다. sim과 simhost는 `hbs_bench::descriptor`/`template`와 그 fixture를 부르지 않는다. workspace와 GUI 크레이트는 `hbs_machine_store`의 `read`만. 창·콘솔 API 없음. `json!` 키는 wire와 rpc 밖에서는 machine_store codec에만. 새 전송 이름(wire 25.5, 26절, 판정 39·40·44)이 hbs_wire 밖의 .rs에 리터럴로 있는지.
- private 값: 192.0.2.x, 127.0.0.1, COM3·COM12·COM99(base에도 있는 관례), EXAMPLE 꼴뿐. 바뀐 파일에 CR과 BOM 없음.
- 시험 표본: 새 `#[test]` 527개 중 15개의 변이 이름과 단언 대조, ACC 표의 대표 시험 21개 존재 확인, 기존 시험의 큰 삭제(rpc transport, debug·plan skeleton) 추적.
- 판정 대조: 24절 13, 53(3), 56(3ebc667만 tools/, d1의 거부 증거가 보고에 있음). ux.md를 고친 커밋 넷(a1, g, b1, c2)은 각 지시와 G 계획 OD-30·판정 51로 허락되어 있다.

## 수용 기준 대조
1. 수용을 자동 시험으로: 보고서의 ACC 표는 3.1~3.30마다 대표 시험을 댄다(3.14, 3.15는 소유자 몫). 이름 지은 함수 21개는 049ca48에 모두 있다. 셋은 base에도 있던 시험(ACC-3.24 `stream_faults_with_the_replay_peer`는 2단계 시험이 그대로 통과하기를 요구하므로 맞다, ACC-3.29, ACC-3.30). 3.10과 3.11은 폴더를 가리킨다.
2. NotInThisStage: `.rs` 0개(legacy 밖 전체). 데이터에도 없다. docs/interfaces 19개 파일의 162줄에 남는데 대부분 "없앴다"는 기록이다. 현재 시제의 문장이 남았다(F1, F2).
3. NotSupportedYet: 17개가 모두 `crates/hbs_plan`(src kind.rs 4, observe.rs 1, preflight.rs 2, 시험 파일 8). 코드 명령 몫. hbs_cli 0개. 보고서의 수와 같다.
- 범위: 보호 경로 변경은 `tools/policy/layers.json` 하나이고 주도 세션 커밋 3ebc667e뿐이다. 다른 보호 경로의 변경 없음. 건드린 크레이트 32개는 모두 scope의 crate 줄에 있다. path 줄 밖의 변경 없음.
- 금지 사항: 모두 0건(tokio, 새 외부 크레이트, 제품 코드의 환경 변수 읽기(`env::vars`/`var`는 rpc와 link의 시험에만), 셸·PATH, rpc·testkit 밖의 `Command`, 시험 밖의 `unwrap`/`expect`, `#[ignore]`, 이유 없는 allow, sleep).
- 계층: 규칙 1~7에 맞지 않는 소스 경로 없음. 다만 `hbs_simhost → hbs_files` 간선(목록 C).

## 결함
F1 [주요] 단계 끝에 거짓이 된 계약 문장(관문 전 거부, Bench 대상, 단계 표지). 위치: `docs/interfaces/hbs_cli.md:1723-1741`(22.3: "P-1은 UsageError::SafetyGate 또는 … CliError::SafetyGate다 … 글은 언제나 `hbs: <선택>: 쓸 수 없음(안전 관문 전)`", 표의 행 `NotInThisStage { operation } | hbs: <동작>: 쓸 수 없음(이 단계에 없음), 2`), 같은 파일 1715("관문 전 bench/arm은 아래 거부"), 1784("probe는 … 관문 전에는 장비 열기를 거부한다. S3-ON이 … 더한다"), `docs/interfaces/hbs_engine.md:1075`("이것은 계약 골격이며 … 본문은 S3-N2가 채운다"), 1083(세션 표 "벤치 | **S3-ON이 더한다**"), 1085("`RunTarget`은 `Simulated` 하나이며 `Bench` 골격도 없다"), 1342("`RunTarget::Bench` … 안전 관문 뒤 S3-ON만 더한다"), `docs/interfaces/safety-gate.md:3`("아직 관문 통과 기록이 아니다. S3-GATE가 … 칸만 채운다"). 판정 15절의 1, AGENTS 10, 지시의 목표 3, 정직성 1.
   실패 방식: 049ca48에는 `SafetyGate`와 `CliError::NotInThisStage`가 없고(873658c2와 a62bc3c5에서 없어짐) `crates/hbs_engine/src/target.rs:22`에 `RunTarget::Bench`가 있으며 `run … --bench --arm`이 실제 벤치 실행을 연다. 그런데 단계 끝에 고정될 계약 문서는 정반대로 읽힌다(4단계 꾸러미도, HB-22의 켜기 전 우회로 대조를 하는 주도 세션도).

F2 [경미] 그 밖의 낡은 담당·단계 문장: `docs/interfaces/hbs_link.md:3`("적합성 본문은 S3-N6c의 몫이다"), `:85`("적합성 표지는 N6c까지 남는다"), `docs/interfaces/hbs_cli.md:1762`(engine.initialize "지원 대상은 관문 전 simulated 하나". 까닭은 관문이 아니라 ADR 0032 I.4: 벤치 제어는 4단계).

F3 [경미] `crates/hbs_transport/tests/contract/mod.rs:208,214,221,254`. AGENTS 3절, TS-6.
   실패 방식: 진짜 `open`에 `Serial { com: 99 }`과 `Tcp 192.0.2.1:1234`를 주고 OS를 열기 전에 거부되는 것에만 기댄다. 설정 검사·주소 불일치·기한 검사가 OS 열기 뒤로 옮겨지는 변이에서 실제로 `COM99`에 CreateFile을 하고 192.0.2.1:1234에 연결을 시도한다.

F4 [경미] `crates/hbs_adapter/tests/serving/mod.rs:465-468`(`assert!(started.elapsed() < Duration::from_secs(10))`). TS-14.
   실패 방식: 취소할 수 없는 10000 ms 호출을 기다리지 않았다는 사실을 벽시계 시간으로 판정한다. 부하에서 올바른 구현도 실패할 수 있고 결과 차이가 10 s 안이면 변이를 놓친다.

F5 [경미] 사용자에게 보이는 글의 Debug 출력과 고정 어휘 밖 낱말: `crates/hbs_cli/src/bench/mod.rs:90`(`{label} 신원 차이: {gaps:?}`), `:141`(`탐침: 쓸 수 없음({e:?})`), `crates/hbs_cli/src/bench/execute.rs:216-218`(`장비 열기: 쓸 수 없음({reason})`, reason은 `format!("{e:?}")`), `crates/hbs_cli/src/bench/recovery.rs:110-115`(`확인 읽기 실패({e:?})`), `:136`, `crates/hbs_view_run/src/panel.rs:272`(`진행 중인 실행 없음`), `crates/hbs_view_results/src/words.rs:128`(측정 하한이 없을 때 `모름`). `hbs_cli.md` 첫머리("그 밖의 어디도 오류 값을 사용자에게 출력하지 않는다"), ER-2, NM-3, AGENTS 2절의 고정 어휘.

F6 [경미] 보고서에 잡는 변이가 없는 새 시험: `crates/hbs_cli/src/output.rs:420` `bench_end_states_follow_the_tests_and_model_status_belongs_to_simulation`(S3-ON), `crates/hbs_cli/tests/link/replies.rs:457` `every_reply_of_the_variants_maps_as_the_table_says`(N4l), N6c의 process 시험 넷은 묶음으로만. 단언 자체는 동작을 잡는다(보고의 빈칸).

F7 [경미] 커밋 규율: 4dff90f0("S3-GATE 인계 … 중간 저장")은 핵심 gate FAIL(clippy)인 채로 커밋되었다(보고서 3374행에 기록됨). S3-GATE가 커밋 셋(7bb330b3, 4dff90f0, 8421b605), S3-G3이 둘(89d4c2df, b33cabad). 8421b605의 첫 줄 "S3-X: close S3-GATE with …"는 꼴을 따르지 않는다. 소유자의 세션 교체 요청에 따른 것이라 보고되어 있으니 판단은 주도 세션.

## 계약의 문제
1. 보고서가 wire-fields.txt(특유 이름)에 넣으라고 한 이름 일부는 이 트리에서 특유하지 않아 그대로 등록하면 지금 통과하는 리터럴이 거부된다(목록 A). 특히 `control_lines`는 기술 파일의 `open_effects` 낱말이고 std 팩의 그룹 이름이다. `breakaway`와 `rehearsal`은 보통 낱말이다.
2. 지시는 "작업공간 어디에도 NotInThisStage가 없다"인데 `-StageEnd`는 `.rs`만 본다. docs/interfaces의 162줄 역사 기록을 허용하는지 정해야 한다(이 검토는 기록은 허용, 현재 시제 문장만 F1·F2).
3. hbs_cli에는 `NotSupportedYet`이 남지 않았다. `stageEndCrates`에서 뺄지 주도 세션이 정한다.
4. `hbs_machine_store/src/codec.rs`의 저장 키(`start_delay_millis`, `grace_millis`, `eof_bound_millis`, `identity_variant`, `conformance_level` 등)는 전송 키 훑기를 피하려고 이름을 바꾼 것이다(`hbs_machine_store.md` 108행). 저장 형식을 규칙 5의 "전송 필드"로 볼지가 정책에 적혀 있지 않다.

## 확인하지 못한 것
- cargo, clippy, gate를 돌리지 않았다(layers의 api 규칙, 이름 훑기, 단계 표식, 시험 밖 `unwrap` 금지는 보고서의 gate PASS 원문에 기댔다).
- 크레이트마다의 뜻(render 안의 일, 스냅샷 비용, FB-5의 기본값 하나하나), HB-22, 결함 장치 대조는 다른 렌즈의 몫. 보이는 `unwrap_or` 몇 곳(recovery `"확인됨"`, adapter·engine의 `unwrap_or(0)`)은 자리만 봤다.
- fixture가 손으로 쓴 것인지(TS-5, FX-3), GPL 소스를 열지 않았는지(LC-2, LC-6)는 기계로 볼 수 없다.
- docs/interfaces의 낡은 문장은 grep으로만. 시험 변이 이름은 527개 중 15개만.

## 주도 세션이 병합 때 넣을 정책 등록 목록
**A. `tools/policy/wire-fields.txt`(특유 이름).** (`started_utc`는 이미 있음)
- 묶음 C와 제어: `device.cancel`, `device.kick`, `device.health`, `tunnel.write`, `tunnel.read`, `eof_deadline_ms`, `latency_bound_ms`, `control_lines`, `engine.initialize`, `run.start`, `run.stop`, `engine.heartbeat`, `run.progress`, `run.credit`, `run.finished`, `engine.shutdown`, `profile_chain`, `input_sha256`, `output_parent`, `exit_code`
- 기록(r1): `in_job`, `kill_on_close`, `breakaway`, `verification`, `unknown_fields`, `rehearsal`
- 판정 39·40·44: `unrun`, `blocked_by`, `planned_step`, `engine_release`, `received`(`step`은 이미 wire-keys에 있다)

지금 등록하면 거부될 리터럴(hbs_wire 밖):

| 이름 | 거부될 자리 |
|---|---|
| `control_lines` | `hbs_bench/src/descriptor/decode/basic.rs:337`, `hbs_bench/src/fixtures/{descriptor,demo_descriptor}.rs`, `hbs_catalog/src/fixtures/std_pack.rs:763-785`, `hbs_bench/tests/manifest_files`, `hbs_driver_std/tests/runtime:325` |
| `device.health` | `hbs_driver_std/tests/runtime/mod.rs:471` |
| `tunnel.write`, `tunnel.read` | `hbs_cli/tests/demo_v2/mod.rs:380,385` |
| `engine.initialize` | `hbs_station/tests/session/mod.rs:291` |
| `run.start` | `hbs_view_run/tests/run/mod.rs:340` |
| `run.progress` | `hbs_cli/tests/control/mod.rs:113` |
| `in_job`, `kill_on_close` | `hbs_rpc/tests/support/peer.rs:519`, `hbs_rpc/tests/transport/device.rs:485-486`(hbs_rpc는 wire-fields의 예외가 아니다) |
| `breakaway` | `hbs_testkit/tests/cases/breakaway.rs:64` |
| `rehearsal` | `hbs_record/tests/stage_three_fixtures/mod.rs:160` |

**B. `tools/policy/wire-keys.txt`(흔한 키), 아직 없는 것:** `tunnel`, `bytes`, `cts`, `dsr`, `ring`, `carrier`, `client`, `engine`, `targets`, `sha256`, `status`, `directory`, `actual`, `frames`, `iteration`, `complete`, `arming`, `bench`, `jobs`, `capability`, `reported`, `fields`, `key`, `connection`, `action`, `deadline`, `phase`, `permit`, `fingerprint`. 현재 트리에서 `"키":` 꼴로 걸리는 리터럴은 없다.

**C. `tools/policy/layers.json` api 규칙(규칙 6, ADR 0032 O).** 적용 `hbs_sim`, `hbs_simhost`(시험 포함). 금지 경로 `hbs_bench::descriptor`, `hbs_bench::template`(lib.rs가 재내보내지 않음). 금지 fixture `hbs_bench::fixtures::{descriptor_relay8, tree_descriptor_relay8, DESCRIPTOR_CORPUS, DescriptorCase, TEXT_DIGESTS_DESCRIPTORS, descriptor_demo_fan, TEXT_DESCRIPTOR_DEMO_FAN}`. 현재 sim과 simhost에 해당 사용은 없다. 주의: `hbs_simhost → hbs_files` 간선을 거치면 기술 파일 복호에 닿는다(`hbs_files::LoadedDescriptor`, `LoadedRegistry`, `load_registry`의 `driver_descriptors::finish`). 지금 simhost는 `parse_toml`, `read_input`, `digest`, `registry_digest`, `PROFILE_CHAIN_MAX`만 쓴다.

**D. HB-11 훑기.** 장비 쪽 `device.invoke`의 `CheckedCall` 생산과 소비를 `hbs_link`에 가둔다(적합성 터널 타입은 예외, 보고서 3448행).

**E. `tools/policy/names.json` `stageEndCrates`.** hbs_cli를 뺄지 판정.

REVIEW S3-X-E 049ca48 verdict=수정 필요
