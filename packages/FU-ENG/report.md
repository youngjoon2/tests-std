# FU-ENG 보고
- rev: 19 | package: FU-ENG | status: done
- branch: pkg/FU-ENG | commit: c72a8cc8d16ec94de1601fe317f57375dfdb5bfc | gate: PASS

(하위 에이전트가 조율 폴더에 쓰지 못해 주도 세션이 에이전트의 마지막 메시지에 든 보고 본문을 옮겼다.)

(실행 환경이 조율 폴더의 `report.md` 쓰기를 막아 보고 본문을 여기 싣는다.)

## 변경 요약

1. **적합성 글의 두 언어.** `crates/hbs_link/src/conformance.rs`에 모듈 안의 매크로 `human!(영어, 한국어, 값…)`을 두었다. 노트가 이미 쓰던 `hbs_schema::human_format!(crate::text::language(), …)`를 그대로 감싼 것이라 새 길이 아니다(`hbs_cli`의 `console_format!`과 같은 꼴). 이 매크로로 `conformance/` 아래에서 사람이 읽는 글을 모두 지었다.
   - 단계 실패 글: `runner.rs`, `runner/{calls,opening,safety,streams}.rs`, `connection.rs`, `observations.rs`
   - 바이트 상대의 거부 글: `peer.rs`, `peer_frame.rs`, `peer_register.rs`, `peer_text.rs`, `reports.rs`
   - 선택의 오류: `declarations.rs`
   - 실행 준비·판정·벡터 자료의 거부: `preparation.rs`, `judgment.rs`, `vectors.rs`의 `LinkError.detail`(종류 `InvalidVector`)

   영어 틀은 바이트 그대로 두었다. 영어만이던 노트 `L-CONF-EOF-REPLY: …`도 두 언어다. 노트의 선택 출처는 `source_words`가 고른 언어로 보이고, `Selection::source`는 제품의 영어 철자 그대로다.
2. **`state_result`.** `crates/hbs_driver_t32/src/lib.rs`에서 거뒀다. `tests/states.rs`의 첫 시험은 제품 코드(`operations.rs`)가 쓰는 `DebuggerState::from`을 본다.
3. **`Link::launch` 주석.** `crates/hbs_link/src/session.rs`의 "cooperative termination"을 `Termination::SafeOnEof`로 고쳤다. 연결을 놓으면 stdin EOF만 간다(`hbs_link.md` 2절).
4. **`templates.digests` 판 4.** `fixtures/s4/transport/templates.digests`를 `hbs-conformance-digests 4`로 올렸다. 정렬 자리(common 다음)에 `file|conformance/debugger@1.vectors|sha256:11ceb10222026bdd4860020efe4aa77e870788daaadb622e687ebc212b731697`을 넣었다(파일 28, 팩 8). `crates/hbs_cli/tests/conformance_data/mod.rs`는 판 4와 28줄을 보고, 저장소 `conformance/` 폴더의 파일마다 줄이 있는지(그 반대도) 본다.
5. **문서.** 절 제목은 바꾸지 않았다.
   - `docs/interfaces/conformance.md`: 2절(실패·거부 글의 언어, 바뀌지 않는 기계 낱말, PC 저장소에 쓰지 않음, 시험), 5절(Modbus TCP 실패 글 셋과 장비 거부 글의 한국어 짝), 6절(판 4)
   - `docs/interfaces/hbs_link.md`: 상대의 트랜잭션 거부 글, 실패 글 넷의 짝, FX-CLI 「글의 언어」에 덧붙임
   - `docs/interfaces/hbs_cli.md` 22.6과 22.6.1: 원인 글의 언어, 판 4, 새 시험
   - `docs/interfaces/hbs_view_packs.md`: 새 절 「FU-ENG · 적합성 결과의 언어」
   - `docs/manual/README.md`: 「지금의 한계」의 그 줄
   - `fixtures/README.md`: templates 절, s4/transport 표, s9 절의 판 3 문장에 「뒤에 바뀜」

새 시험과 바꾼 시험, 각각이 잡는 변이:

| 시험 | 잡는 변이 |
|---|---|
| `hbs_link` `conformance::runner::tests::the_failure_of_a_wrong_byte_peer_state_reads_in_korean_when_korean_is_selected`(새, 감독 작업자가 한국어를 고름) | 한국어를 골랐는데 단계 실패 글이 영어로 남거나 두 언어가 섞임 |
| 같은 곳 `a_well_formed_wrong_byte_peer_state_fails_the_independent_twin_comparison`(바꿈, 고른 언어 없는 작업자) | 고른 언어가 없을 때(영어) 실패 글이 한국어이거나 섞임. 기존의 송수신 바이트 검사는 그대로 |
| `hbs_link` `conformance::peer_tests::modbus::the_causes_of_refused_requests_read_in_english_when_no_language_is_selected`(새, 감독 작업자) | 영어 자리에서 상대의 거부 원인이 한국어이거나 다른 언어 |
| 같은 곳 `every_wrong_request_header_or_number_is_refused_with_its_cause`(바꿈, 한국어) | 거부 원인 열둘 가운데 하나가 이름 붙지 않음, 한국어 틀이 영어를 그대로 베낌(다른 언어의 낱말이 없음도 봄) |
| `hbs_link` `conformance_peer`의 나머지 여섯(`channel_state…`, `captures_and_reply_cases…`, `request_captures…`, `mbap_frames…`, 레지스터 둘)(바꿈) | 원래의 변이 그대로. 한국어를 먼저 골라 한국어 원인을 본다(설계 결정 2) |
| `hbs_cli` `fx_conf::modbus_tcp_copies_with_wrong_answers_fail_and_name_the_cause`(바꿈, 한국어) | 예외 답·틀린 값·짧은 답의 실패 줄 원인이 한국어가 아님, 다른 언어 낱말이 섞임, 짧은 답에서 드라이버의 원문이 빠짐 |
| `hbs_cli` `fx_conf::the_failures_of_the_modbus_tcp_copies_read_in_english_when_english_is_selected`(새, 감독 작업자가 영어를 고름) | `--lang en` 자리에서 `hbs pack test`의 실패 줄 원인이 한국어이거나 섞임, 수준 낱말이 `Declared`가 아님 |
| `hbs_cli` `conformance_data::exact_files_and_pack_digests_cover_the_whole_shipped_collection`(바꿈) | 실리는 벡터 파일에 다이제스트 줄이 없음(판 3의 결함), 실리지 않는 파일의 줄이 있음 |
| `hbs_driver_t32` `each_reported_state_integer_is_its_state_and_another_keeps_its_value`(바꿈) | bootstall이 halted로 읽힘, 두 상태가 자리를 바꿈, 모르는 정수가 아는 상태가 되거나 값을 잃음 |
| `hbs_view_packs` `manager::tests::the_conformance_levels_of_an_inspected_pack_read_in_the_window_language`(새) | 팩 관리자의 능력별 수준이 창의 언어와 상관없이 한 언어임, 두 수준의 낱말이 바뀜, 드라이버·능력이 빠짐 |

## 수용 기준별 근거

1. **실패마다 두 언어가 있고, 명령줄과 앱의 길에 두 언어의 시험이 있다.** 실패·거부 글을 짓는 자리는 모두 `human!`의 두 틀이다. 확인한 방법은 `crates/hbs_link/src/conformance/` 아래 `.rs`에서 `ok_or("`, `Err("`, `map_err(|_| "`, 영어 글자로 시작하는 `format!("`를 찾는 것이다. 남는 것은 기계 철자 넷(`"t{id:03X}"`, `"T{id:08X}"`, `"c{}"`, `"sim:{}"`)과 어댑터 진단의 꼴(`safety.rs`의 `"{device} empty plan"`, `"… commanded"`)뿐이다.
   - 명령줄: `fx_conf`의 한국어 시험과 영어 시험(위 표). `hbs_link` 수준에도 한국어와 영어의 감독 시험이 각각 있다.
   - 앱: 앱에는 적합성 실패 글이 가는 길이 없다. 팩 관리자의 작업(Inspect, Install, Enable, Disable, Develop)은 어느 것도 적합성을 돌리지 않는다. 앱이 보이는 적합성의 결과는 PC 저장소에 든 능력별 수준(`PackInspection.verification`)뿐이다.
     - 그 수준의 두 언어는 새 시험 `the_conformance_levels_of_an_inspected_pack_read_in_the_window_language`가 본다.
     - 결과 뷰의 수준은 이미 `hbs_view_results`의 `tests/results/presentation.rs`가 두 언어로 본다.
     - 그래서 앱의 실패 글 시험은 없다(「계약과 다른 점」 1).
2. **`state_result`를 거둔 근거.**
   - 제품 코드에서 부르는 곳이 없었다. 부르는 것은 `tests/states.rs`뿐이다.
   - 계약 40(`hbs_driver_t32.md` 「ABI와 끝 상태」)은 "T32_GetState의 반환이 0일 때만 상태 정수를 소비한다"만 요구하고 함수 이름은 요구하지 않는다. 제품은 이것을 `hbs_transport::t32::RemoteApi::state`로 한다: 상태 코드가 0이 아니면 out 인자를 읽기 전에 `ApiError::Status`로 끝난다.

   시험이 보던 두 몫은 이렇게 옮겼다.
   - 정수에서 상태로의 대응은 `DebuggerState::from`(`operations.rs`가 쓴다)을 보는 새 시험이 본다.
   - 실패한 질의가 상태가 되지 않는다는 몫은 이미 제품 길에 시험이 있다. `native::selected_dll_errors_preserve_the_status_and_no_operation_is_retried`의 `state` 사례에서 대역 DLL의 `T32_GetState`는 -23을 돌려주고, 시험은 상태 값이 아니라 `-23`이 든 답을 요구한다.

   `hbs_driver_t32`의 시험 8개가 통과한다.
3. **`templates.digests`의 새 판.** 판 4(`hbs-conformance-digests 4`), `file|` 28줄, `pack|` 8줄이다.
   - 더한 줄의 값은 시험 대상 코드(`hbs_files::digest`)가 아닌 두 도구로 따로 계산했다: `Get-FileHash -Algorithm SHA256 -LiteralPath conformance\debugger@1.vectors`와 `certutil -hashfile conformance\debugger@1.vectors SHA256`.
   - 결과는 둘 다 `11ceb10222026bdd4860020efe4aa77e870788daaadb622e687ebc212b731697`이다. 그 파일은 181바이트, CR 없음, 끝 LF다.
   - 다른 줄은 그대로다. `hbs_driver_std`의 `tests/runtime`은 `pack|` 줄만 찾는다.
4. **핵심 gate.** PASS(아래).

## 설계 결정과 이유

1. **언어를 고르는 길.** 노트와 같은 길을 따랐다: 프로세스의 콘솔 언어 `hbs_link::text::language()`이고, `hbs.exe`에서는 `--lang`이 고른다.
   - 글을 `LocalizedText`로 끝까지 실어 나르는 길도 있었다. 그 길은 열여섯 파일의 `Result<_, String>` 형과 `StepFailure`·`Detail`의 꼴을 바꾸고, `&str`이 `LocalizedText::same`으로 말없이 바뀌어 번역이 빠져도 컴파일러가 잡지 못한다.
   - 고른 길에서는 `StepFailure`, `Detail`, `ConformanceReport`, `LinkError`의 꼴과 필드가 그대로다.
2. **시험 프로세스의 언어.**
   - `hbs_link`의 라이브러리 시험 실행 파일에서는 `why::tests`와 `session::waiting`이 프로세스 전체의 언어를 한국어로 고른다. 그래서 감독 없이 그 프로세스에서 적합성 글을 읽는 시험은 먼저 한국어를 고르고 한국어를 본다. 그러지 않으면 시험을 돌리는 차례에 따라 결과가 달라진다.
   - 영어는 감독 시험의 작업자에서 본다. 작업자는 그 시험 하나만 도는 새 프로세스이고 고른 언어가 없다.
   - `hbs_cli` 시험 실행 파일은 원래 한국어다(`support::supervised`). 영어 시험은 `hbs_testkit::supervise`를 바로 부르는 작업자가 영어를 고른다.
   - 통합 시험 실행 파일(`tests/hbs_link.rs`)에서는 아무도 언어를 고르지 않아 영어이고, 기존 단언(`"line "`, `"duplicate"`)은 그대로다.
3. **판단 1(기록과 파일의 바이트).** 적합성의 글은 기록이나 파일에 가지 않는다.
   - `hbs pack test`는 표준 출력·오류에 쓴다. PC 저장소에는 `ConformanceResult { key, capabilities }`(능력별 수준, `crates/hbs_machine_store/src/records.rs`)만 쓴다. `run.jsonl`은 없다.
   - 그래서 판을 바꿔야 할 파일이 없었고 멈추지 않았다. 바꾼 판은 손 기준 `templates.digests` 하나다(목표 4).
4. **바뀌지 않는 것.**
   - 원인의 종류(`conformance_failed`, `not_executed`)
   - 전송 낱말(`outcome_unknown`, `rejected`, 오류 종류)
   - 줄의 꼴(`step`, `sent=`, `received=`)
   - 드라이버·시뮬레이터가 답에 실은 원문(정직성 규칙 2)
   - `Selection::source`의 철자: `hbs_cli`의 `pack_projection`(범위 밖)과 `hbs_link`의 `conformance_judgment`가 그 철자를 본다.
5. **상태 낱말.** 실패 글은 원인을 말하는 문장으로 썼고, `ux.md` 3절에 없는 상태 낱말을 만들지 않았다. 노트의 「쓸 수 없다」는 상태 낱말 「쓸 수 없음」과 겹쳐 보여 「확인할 수 없다」로 썼다.
6. **고치지 않은 것: 코드 명령의 메모리 적합성.** `crates/hbs_cli/src/packs/command_test.rs`의 `… failed · <이유>`에서 이유는 그대로 영어다.
   - 그 이유의 대부분은 실행 호스트와 함께 쓰는 `packs/command/values.rs`와 `hbs_link::command`에서 온다.
   - 실행 호스트에서는 그 글이 `CallReply`의 `detail`로 엔진과 기록에 간다. 언어에 따라 바꾸면 기록의 바이트가 바뀌므로(판단 1) 이 꾸러미에서 하지 않았다.
   - 설명서의 한계 줄이 이 사실을 적는다.

## gate 출력

```
[gate] START tests
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

요약 앞의 줄:

```
[gate] Paths: 33 changed path(s) authorized (committed since base, index, working tree, untracked)
[gate] Selection: owners of changed files [hbs_cli, hbs_driver_t32, hbs_link, hbs_view_packs]; crate entries []; readers of changed files [hbs_cli (fixtures/s4/transport/templates.digests), hbs_driver_std (fixtures/s4/transport/templates.digests)]; unresolved readers [hbs_bench]
```

## 계약과 다른 점, 남은 것

1. **앱의 실패 글.** 지시는 "앱(팩 관리자, 결과)이 같은 글을 보인다"고 하고 수용 기준 1은 "앱의 길"을 요구한다. 그런데 앱에 실패 글이 가는 길이 코드에 없다. 앱이 보이는 적합성의 결과는 능력별 수준뿐이다. 앱에서 적합성을 돌리거나 실패 글을 보이는 것은 설계에 없는 새 기능이라 만들지 않았다.
2. **코드 명령의 메모리 적합성 이유는 영어.** 설계 결정 6.
3. **다른 크레이트의 글.** 실패 글 안에 값으로 들어가는 다른 크레이트의 글은 그 크레이트의 것 그대로다: `hbs_rpc` 오류의 `to_string()`, 전송 복호 오류의 `{:?}`, `Run::shown`의 `WireError` 글.
4. **범위 밖 문서(FU-DOC 몫, 고치지 않음).**
   - `docs/architecture/code-map/io.md` 969행의 `lib.rs` 줄(`state_result`), 975행의 「입구」 문장(`state_result`를 부르는 곳은 시험뿐), 1063행(`templates.digests` 판 3), 1094행(「`debugger@1.vectors`를 뺀 여섯」)
   - `docs/design/16-stages-3-to-7.md` 752행(판 3, 보호 경로)
   - `docs/process/handover.md` 3.4절의 「적합성 실패 글의 두 언어」 행과 「그 밖의 경미」 행(`state_result`, debugger 손 다이제스트, `Link::launch`의 "cooperative", 보호 경로)
5. **「뒤에 바뀜」의 커밋.** 공통 규칙 4는 「뒤에 바뀜: …(main 커밋)」을 요구하지만 main 커밋은 병합 전에 알 수 없다. 그래서 꾸러미 id(FU-ENG)를 적었다: `fixtures/README.md`, `conformance.md`, `hbs_link.md`, `hbs_cli.md`.
6. **링크 확인.** 고친 Markdown 여섯(`conformance.md`, `hbs_link.md`, `hbs_cli.md`, `hbs_view_packs.md`, `docs/manual/README.md`, `fixtures/README.md`)의 상대 링크 642개를 스크립트 `<세션 scratchpad>\FU-ENG\links.ps1`로 검사했다. 대상 파일이 있는지와, `#앵커`가 대상 제목의 GitHub식 슬러그에 있는지를 봤다. 깨진 링크는 0개다. 새로 넣은 링크는 없다.

## 의존성과 lock 변경

없음.

## 리드에게 요청

1. 「계약과 다른 점」 4의 범위 밖 문서를 FU-DOC에서 맞춰 주기 바란다.
2. 병합 뒤 「뒤에 바뀜(FU-ENG)」 자리에 main 커밋을 붙일지 정해 주기 바란다.
3. 수용 기준 1의 앱 몫은, 앱에 실패 글의 길이 없어 수준 낱말의 두 언어 시험으로 대신했다. 이것으로 충분한지 판정해 주기 바란다.

REPORT FU-ENG c72a8cc8d16ec94de1601fe317f57375dfdb5bfc gate=PASS
