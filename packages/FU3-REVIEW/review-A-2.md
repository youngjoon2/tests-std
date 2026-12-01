# FU3-FIX-A 검토 (렌즈 A 재검토, 수정 회차)
- reviewed_commit: 12780d2ab1728d8aea81f53ef5904d6bbb2e2c9b | base: baf777ae1c651f362e49959613a56c718b08ebd2 | verdict: 수정 필요

> 주도 세션이 옮김: 렌즈 A 검토 에이전트의 마지막 메시지 본문(요지 그대로)이다.

## 수행한 검증
- 읽은 문서: `packages/FU3-FIX-A/`의 `brief.md`, `fix-2.md`(J89 N1~N3), `report.md`(1회차), `scope.txt`, `packages/FU3-REVIEW/judgment.md`(J84, J85, 나눔), 띄우는 글의 2회차 요지.
- 읽은 차이: `g1`에서 `git diff baf777ae..12780d2a` 51개 파일. 커밋 다섯(`4a5b092f`, `78149408`, `a8323348`, `48042a4b`, `12780d2a`). 메시지는 영어, 귀속 줄 없음. 바뀐 경로는 모두 범위 안이고, 보호 경로는 허락된 `crates/hbstudio/Cargo.toml`뿐이다. 시험 값은 `EXAMPLE`과 192.0.2.1이다.
- A-F1의 길을 코드로 따라갔다: `assembly_operate_look.rs`(`record_unread`, `history_failed`, `record_facts`, `run_state`), `assembly_operate_act.rs`(`file_error`, `export_failure`, `export_record_for`, 문서 조작의 실패), `assembly_operate_check.rs`(`layer_line`), `assembly_operate_run.rs`(엔진 거부, `replay_plan`, `bench_discover`), `assembly_operate.rs`(`station_words`, `finish_refusal`), `assembly_bench.rs`(`InspectRead`), `hbs_view_run`의 `launch.rs`, `hbs_runs`·`hbs_workspace`·`hbs_station`·`hbs_rpc`의 `*_with_paths`.
- 엔진이 실어 보내는 글을 따라갔다: `hbs_cli/src/engine_control.rs`의 `refusal`, `refusal_words`, `not_started`, `finish_run`, `packs/trust.rs`의 `apply_trust`, `hbs_workspace/src/registry.rs`의 `trust_problem`.
- 새 시험의 단언을 읽었다. 렌즈 C의 줄(C-F18~F21, C-F25, `SelectedBaseline`)도 차이만 확인했다.
- cargo, gate, 시험은 돌리지 않았다.

## 수용 기준 대조
1. 결함마다 고침과 시험: A-F2~F5와 N1~N3는 충족. A-F1은 리뷰가 든 길에서 충족이고, 같은 꼴 하나가 남았다(R-F1, R-F2).
2. 글을 짓는 곳의 목록: 보고의 표가 있다. 「엔진 거부」 줄의 「안 / 실행 입력」은 사실과 다르다. 그 길은 엔진이 쓴 글을 그대로 덧붙이고, 그 글에 절대 경로가 있다.
3. 계약 문서의 골격과 표면: 대조한 범위에서 코드와 같다. 계약 59 §7에 새로 든 한 줄이 판정과 부딪힌다(「계약의 문제」).
4. 핵심 gate: 보고에 PASS가 있다.

## 결함

### 이전 결함의 상태
- **A-F1 [차단] 해결(리뷰가 든 길). 같은 꼴은 남음(R-F1, R-F2).** `relative_in`은 대소문자를 무시하고 `\\?\` 접두어를 견주며 `..`를 밖으로 친다. 판정이 틀리면 역할 이름이 되므로 경로가 새지 않는 쪽이다. 열린 폴더가 프로젝트의 하위 폴더인 경우를 실제 조작 서버로 보는 시험이 있다.
- **A-F2 [주요] 해결(J85).**
- **A-F3 [주요] 해결.**
- **A-F4 [경미] 해결.**
- **A-F5 [경미] 해결.**
- **N1 해결.** AI가 시작한 실행에서 저장 안 된 입력이 있으면 저장하지 않고 `Unavailable(저장 안 된 편집 {자리})`로 끝낸다. 사람의 시작은 앞처럼 저장한다.
- **N2 해결.** `engine_named`는 저장소에 없다.
- **N3 해결.**

### 새 결함

**R-F1 [주요] AI가 시작한 실행이 다이제스트 불일치로 거부되면, 이유의 한국어 쪽에 고른 파일의 최종 이름(`\\?\…`)이 실린다**
- 위치:
  - `crates/hbs_runs/src/lib.rs` `RunOutcome::message_with_paths`의 `EndCause::Refused` 갈래: 한국어는 `words`가 없으면 `reason.message`를 `엔진 원문 · …`으로 덧붙인다.
  - `crates/hbstudio/src/assembly_operate_run.rs`의 `run.phase == Ended` 갈래와 `assembly_operate_look.rs`의 `run_state`: 그 글을 그대로 쓴다.
  - 글의 출처: `crates/hbs_cli/src/engine_control.rs`의 `refusal_words`가 `hbs: {path}: 다이제스트가 다르다: …`를 짓고, `finish_run`이 `message`로 싣는다. `not_started`는 `DigestMismatch`에 `words`를 붙이지 않는다.
- 어긴 요구: 계약 59 §7 「글의 자리」(고른 파일은 받은 인자, 핸들의 최종 이름은 싣지 않음, 프로젝트 안은 상대 경로). brief A-F1의 「AI 조작이 짓는 모든 글」.
- 실패 방식:
  - 상황: 에이전트가 `tests/a.hbt`를 고쳐 쓴 직후 `start_simulation {"file":"tests/a.hbt"}`. 분석이 앞의 바이트로 다이제스트를 지어 엔진이 불일치로 거부한다(J70의 길).
  - 관찰: `could_not_perform`의 `ko`가 `… 엔진 원문 · hbs: \\?\<드라이브>:\…\tests\a.hbt: 다이제스트가 다르다: …`다. 최종 이름에는 사용자 폴더 이름이 든다. 같은 글이 `get_run`·`get_state`에 남는다. `en`에는 엔진 글이 붙지 않는다.
  - 기대: 그 파일은 인자나 상대 경로로 말해지고, 최종 이름은 어느 언어에도 없다.
  - 시험: `export_failures_and_run_ends_name_their_files_by_the_callers_words`는 거부의 `message`를 `"EXAMPLE"`로 둬서 이 덧붙임을 잡지 못한다.

**R-F2 [차단] 엔진의 적재 거부 글이 그대로 실려, 열린 프로젝트 밖의 호스트 절대 경로(이 PC 저장소의 사용자 폴더)를 에이전트에게 준다**
- 위치:
  - `crates/hbs_runs/src/lib.rs` `RunOutcome::message_with_paths`: `Usage { detail } | Load { detail, .. }`를 `엔진 세부 원문 · {detail}`로 싣고, 엔진의 두 언어 글을 `엔진 원문 · {text}`로 덧붙인다.
  - `crates/hbs_cli/src/engine_control.rs` `refusal`의 마지막 갈래: `_ => Load { path: None, detail: format!("{error:?}") }`. `not_started`는 `Load`에 `wire_words(refusal_words(error))`를 싣는다.
  - `crates/hbs_cli/src/packs/trust.rs` `apply_trust`(`map_err(machine)`), `hbs_cli/src/text.rs` `machine_error_in`: `{file}: {operation}: {detail}`.
- 어긴 요구: 계약 59 §7(앱이 지은 글에 프로젝트 밖의 절대 경로를 싣지 않는다), J68(호스트가 만든 글도 든다. `hbs.exe`는 제품이다), FN-F1·A-F1과 같은 꼴의 private 값.
- 실패 방식:
  - 상황: 이 PC 저장소의 신뢰 기록 파일이 깨졌거나 읽히지 않는다. 앱의 레지스트리는 그것을 `trust_problem`으로 지닐 뿐 실패하지 않아 `start_simulation`이 엔진까지 간다. 엔진의 적재가 `apply_trust`에서 `CliError::Machine`으로 실패하고 실행 폴더 전에 거부한다.
  - 관찰(코드로 추론): `could_not_perform` 이유의 두 언어에 `엔진 세부 원문 · Machine(… file: "<사용자 앱 자료 폴더>\…" …)`과 `엔진 원문 · hbs: PC store: Unavailable (<사용자 앱 자료 폴더>\…: …)`가 든다. 같은 글이 `get_run`·`get_state`에도 나온다.
  - 같은 꼴: `Load`의 `InputError::Read`/`Limit` 거부도 `words`에 그 파일의 절대 경로를 싣는다.
  - 기대: 엔진 글이 지닌 호스트 자리가 역할 이름으로 말해지거나 실리지 않는다. 시스템 원인은 그대로다.
  - 보고는 이 길을 「엔진이 쓴 글은 그대로다」로 적었고 계약 59 §7에도 같은 뜻의 줄을 더했다.
  - 확인하지 못한 것: 앱 쪽 다른 판단이 엔진보다 먼저 시작을 막는지. 막지 않는다면 차단이다.

## 계약의 문제
- **엔진이 쓴 글의 지위.** 이 꾸러미가 계약 59 §7에 넣은 「시스템의 글(운영체제의 글, 엔진이 쓴 글)은 그대로다」는 J68, 같은 절의 「핸들의 최종 이름은 싣지 않는다」, FX-CLI3(엔진의 두 언어 글을 그대로 지님)과 부딪힌다. 엔진이 쓴 거부 글을 운영체제의 글로 볼지 호스트가 지은 글로 볼지 판정이 필요하다.

## 확인하지 못한 것
- cargo, gate, 시험을 돌리지 않았다. R-F1과 R-F2는 코드를 읽어 추론했다.
- R-F2의 도달 여부.
- `RunInputsReason::Unsaved`로 끝나는 AI 시작이 `Failed`로 끝나는지 `Unavailable`로 끝나는지.
- `StageFailure`의 `Inputs` 밖 갈래가 경로를 싣는지.
- `hbs_engine_client`의 `EngineEnd::Remote`가 경로를 싣는 경우.
- 재분석 지점의 실물.

REVIEW FU3-FIX-A 12780d2ab1728d8aea81f53ef5904d6bbb2e2c9b verdict=수정 필요
