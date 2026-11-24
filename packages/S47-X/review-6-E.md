# S47-X 검토 (6단계, 렌즈 E 계약과 범위)
- reviewed_commit: 6d48d88de32ced0732d5c2db74c4c1759ead17cb | base: ed4d3360181a265e3e1293c4e2dab4e354cfe306 | verdict: 수정 필요

렌즈 E다. 범위의 S7-CX(8208bbab)는 판정 85절의 4와 `review-brief-6.md`대로 렌즈 C와 함께 본다. cargo와 gate는 돌리지 않았고 파일은 이 검토 파일 말고 고치지 않았다. 등급은 AGENTS 9절 기준이다.

## 수행한 검증

- 읽은 문서: `AGENTS.md`, `brief.md`, `scope.txt`, `review-brief-6.md`, `plan-6.md`, `report-6.md`, `report-7.md`, `plan-7.md`, 판정 64·73~76·80~85절, ADR 0037(main의 원본), 설계 9장, 7장 113행, 16장 F7.3·F7.4, `requirements.md`의 AST-1~9·ACC-6.x·UI-14·UI-15·ACC-7.5·7.6, `ux.md` 3절·5.1절·8.1절·11절, `quality-rules.md` 2장, `dependencies.md` 1·2장, `tools/README.md`의 API 규칙·선택·testBins 절, `tools/policy/names.json`, `legacy/README.md`.
- 차이: `git diff ed4d3360...6d48d88d`의 288개 파일 가운데 문서 전부(`docs/interfaces/` 24개, `quality-rules.md`, `requirements.md`, `ux.md`, `zed-reference.md`), 매니페스트 전부, `Cargo.lock`, `tools/policy/layers.json`, 새 fixture 전부, 그리고 계약 문장을 대조하려고 `hbs_knowledge_mcp` 전부, `hbs_wire::knowledge`·`acp`, `hbs_agent`의 `conversation.rs`·`launch_line.rs`·`acp/wire.rs`·`filesystem/places.rs`, `hbs_assist`의 `peer.rs`·`display.rs`·`proposal/tests.rs`, `hbs_bench::profile_edit`, `hbs_plan::impact`과 그 시험, `hbs_text`의 `apply_at`·`review.rs`, `hbs_runs::reviewed_input`, `hbs_schema::language`와 그 시험, `hbs_workspace`의 `settings.rs`·`fixtures/settings.rs`·`form/author.rs` 일부, `hbs_view_settings/src/items.rs`, `hbs_view_command/src/author.rs` 일부, `hbstudio`의 `inputs.rs`·`assembly_assist.rs` 일부·`tests/stage6/mod.rs`, S7-CX의 `export.rs`와 `fixtures/s7/export/` 다섯.
- 보고와 계획의 시험 이름: `report-6.md`에 적힌 시험 이름 50개를 모두 트리에서 찾았다(모두 있고 시험 모듈에 등록되어 있다). 새 시험 함수 50개 가운데 보고가 잡는 변이를 적지 않은 것을 셌다(F17).
- fixture: `fixtures/s6/`, `fixtures/s7/`의 새 파일마다 그것을 읽는 시험을 찾았다(F1, F6, F9).
- 의존성: 다섯 새 크레이트와 바뀐 매니페스트(`hbs_wire`, `hbs_workspace`, `hbstudio`, legacy 셋 삭제)를 읽었다. `hbs_agent`의 windows 기능은 판정 83절의 2의 일곱과 같다(`Wdk_Foundation`, `Wdk_Storage_FileSystem`, `Win32_Foundation`, `Win32_Security`, `Win32_Storage_FileSystem`, `Win32_System_IO`, `Win32_Globalization`, `=0.62.2`, Windows 대상). 새 크레이트와 `hbstudio`에 `extern` 블록, `#[link]`, `#[link_name]`, `extern crate`가 없다. `Cargo.lock`에 더해진 패키지는 작업공간의 다섯(`hbs_agent`, `hbs_assist`, `hbs_knowledge_mcp`, `hbs_view_conversation`, `hbs_view_review`)뿐이다. 새 크레이트의 의존은 `layers.json`의 deps 표 안이다.
- `layers.json`: 바뀐 것은 `hbs_knowledge_mcp` 행의 `hbs_files`와 API 규칙 `knowledge-files-digest` 하나다. 규칙의 `paths` 102개를 이 커밋의 `hbs_files/src/lib.rs` 뿌리 표면(`pub use`, `pub mod`, cfg 붙은 `rename_handle_no_replace`, `fixtures` 포함)과 기계로 견주었다: 빠진 뿌리 항목은 `digest` 하나이고 목록에만 있는 이름은 없다. `appliesTo`는 `hbs_knowledge_mcp`, `about`에 판정 85절과 "뿌리 표면이 늘면 목록을 늘린다"가 있다. 기존 `knowledge` 규칙과 reach 규칙은 그대로다.
- 판정 74절의 7: 옮긴 세 크레이트에 `hbs_doc`, `hbs_project`, 카탈로그 판 1 스냅샷, `prompt`·`unknown` 모듈이 없다. `names.json`의 낱말은 gate가 본다. 남은 옛 근거 표기는 F12.
- `NotInThisStage`: `legacy`·`tools` 밖의 `.rs`에 없다. `NotSupportedYet`은 `crates/`에 하나도 없다.
- 범위: 바뀐 경로는 모두 `scope.txt`의 `path` 줄이나 `protected` 줄에 맞는다. 고친 보호 경로는 뿌리 `Cargo.toml`, `Cargo.lock`, `layers.json`, 적힌 크레이트 매니페스트와 legacy 매니페스트 셋뿐이다. `quality-rules.md`는 판정 84절의 2가 허용한 자리(설정 수, 표의 10행과 키 행, ST-4)만 바뀌었다. `docs/design/`, `docs/adr/`, `docs/process/`, `tools/`의 나머지, `ops/`는 바뀌지 않았다.
- private 값: 더한 줄에서 사용자 경로·이름, 실제 포트, 문서용 범위 밖 IP를 훑었다. 없다(예시는 `192.0.2.42`, `EXAMPLE0001`, `example-host.invalid`, `C:\EXAMPLE\…`).
- 다른 점: `hbs_knowledge_mcp`의 예상 원문 다이제스트 `sha256:c7bbef82…`를 별도 도구로 다시 계산해 손 값과 같음을 확인했다.

## 수용 기준 대조

| 기준 | 닫는 시험(확인한 자리) | 판단 |
|---|---|---|
| ACC-6.1 | `hbstudio/tests/stage6/mod.rs`의 `a_scripted_copy_passes_review_and_only_the_user_starts_the_simulation`(각본 ACP, 사본에만 변경, 일반 수락·위험 개별 수락의 손 바이트, 원본 저장 전후, 사용자 실행, 폴더 정리), `hbs_agent/tests/session/mod.rs`의 `scripted_session_reviews_only_the_copy_refuses_execute_and_cancels_once` | 있음. 계획이 대화록에 넣는다고 한 인증·EOF는 없다(F3) |
| ACC-6.2 | `hbs_knowledge_mcp/tests/queries/project.rs`의 `only_public_role_facts_leave_the_profile_and_bindings_stay_three_valued`(인코딩 바이트에 표지 넷 없음), `hbs_wire/tests/knowledge/mod.rs`의 `structural_private_fields_a_duplicate_or_an_unknown_version_are_refused` | 있음 |
| ACC-6.3 | `child_serves_the_immutable_page_and_refuses_an_execution_tool`(실제 stdio 자식, 미등록 도구 -32601), `hand_turn_retains_speaker_content_and_rejects_execute_even_with_a_permission_card`, 위 ACC-6.1 시나리오의 사용자 실행 전 `station` 세대 0과 빈 `runs`, 계층(`hbs_agent`·`hbs_assist`·`hbs_knowledge_mcp`의 deps 표에 `hbs_engine_client`·`hbs_link`·`hbs_machine_store`·`hbs_transport`가 없고 knowledge reach 규칙) | 있음 |
| ACC-6.4 | `hbs_assist/src/proposal/tests.rs`의 `protected_toml_keeps_its_bytes_when_adjacent_variables_are_accepted_and_undone`, `hbs_files/tests/review_profile/mod.rs`의 `profile_edits_check_both_paths_even_for_renames_and_mixed_selections` | 있음. 손 사례 파일은 읽히지 않고 일부 보호 키는 시험이 없다(F9) |
| ACC-6.5 | `hbs_plan/tests/impact/mod.rs`의 넷 | 벤더 몫이 없다(F1) |
| ACC-6.6 | 소유자 확인 필요 | 해당 없음 |

## 결함

F1 [주요] ACC-6.5와 계약 25(`hbs_plan.md` "제안에서 달라진 계획" 표의 다섯째 행 "unguarded·벤더 동작"). `crates/hbs_plan/src/impact.rs` 569~575행의 벤더 호출 갈래를 지나는 시험이 없고, 계약이 "다섯 갈래의 손 사례"라 가리키는 `fixtures/s6/review/impact.cases`는 어느 시험도 읽지 않는다.
   실패 방식: 앞 계획에 없던 벤더 동작(`Invoke`의 `vendor`가 있는 호출)을 뒤 계획에 넣고 비교하면 `UnguardedOrVendor`가 나와야 한다. 569~575행을 지우거나 다른 종류로 바꿔도 시험은 모두 지난다. 유일한 `UnguardedOrVendor` 단언(`an_unreleased_stream_and_a_new_unguarded_call_are_detected_independently`)은 `raw link`의 unguarded `link.send`다. `impact.cases`의 행을 바꿔도 아무것도 실패하지 않는다. 보고의 "다섯 위험별 앞뒤 fixture" 근거가 벤더 몫에는 없다.

F2 [주요] 설계 11장 규칙 5(AGENTS 5절 5), 판정 74절의 8. ACP 전송 필드 이름이 `hbs_wire` 밖인 `crates/hbs_agent/src/acp/wire.rs`에 문자열로 있다: `cwd`·`mcpServers`(87~94행), `protocolVersion`·`agentCapabilities`(122~141행), `sessionId`(158, 210, 224행), `prompt`(210~212행), `stopReason`(180행), `sessionUpdate`(232행), `toolCall`·`options`·`optionId`(278~305행). 같은 대화의 쓰는 쪽 일부(`initialize`, `server`, `permission_reply`, `cancel`)만 `hbs_wire::acp`에 있다. `report-6.md`의 "리드에게 요청"에는 ACP·MCP 이름의 전송 이름 정책 등록 요청이 없다.
   실패 방식: ACP 필드 이름 하나(예: `stopReason`)가 바뀌면 고칠 곳이 `hbs_wire`와 `hbs_agent` 두 크레이트이고, gate의 전송 필드 훑기는 이 이름들을 모르므로 `hbs_wire` 밖의 리터럴을 잡지 못한다. 기대: 전송 필드 이름은 `hbs_wire`에만 있고, 정책 파일이 모르는 새 이름은 단계 보고의 요청으로 드러난다.

F3 [주요] `plan-6.md` 계약 표의 S6-C 42 행("손 ACP 대화록에 인증, 한 차례 허용·거절, 실행 거부, 취소 응답·늦은 응답·EOF를 포함한다"), 열린 결정 15, `hbs_agent.md`("시작 실패, 닫기, 취소와 EOF는 각 단계의 결과를 보존한다", "Codex의 인증 필요 응답은 … 벤더 로그인을 안내한다"). 손 대화록(`fixtures/s6/acp/turn-v1.jsonl`, `supervised-turn.script`, `config.script`, `fixtures/s6/scenario/review.script`)에 인증 필요 응답(-32000)과 상대 EOF가 없고, 그 길을 지나는 시험이 없다(`TransportEvent::Ended`를 받는 시험 없음, 대화록은 모두 `! hold`로 끝난다).
   실패 방식: `acp/wire.rs` 99~106행의 `authentication_required` 판정을 늘 거짓으로 바꾸거나 `hbs_assist/src/peer.rs` 117~135행의 로그인 안내를 지워도 시험이 모두 지난다. 턴 도중 상대가 stdout을 닫을 때의 턴 결과, 사건, 사본 정리를 단언하는 시험이 없다. 기대: 계획이 대화록에 넣는다고 한 인증과 EOF가 손 기준과 시험으로 닫힌다.

F4 [주요] `report-6.md` "계약 42의 승인된 Windows 기능"의 "시험의 재분석 지점 제어도 Win32_System_IO를 사용한다"와 계획 열린 결정 2("안전한 사본 수집 … 유효한 동작을 건지고"). 가져온 사본 코드는 재분석 지점·junction을 따라가지 않는 방어를 그대로 지닌다(`crates/hbs_agent/src/filesystem.rs`의 `is_link` 40~51행과 그 호출 97·214·498·530·600·722행, `filesystem/resync.rs` 77·101행, `filesystem/snapshot.rs` 53·75행). 그런데 트리에 재분석 지점을 만드는 시험이 없다(`DeviceIoControl`, `FSCTL_*`, `symlink_dir`을 쓰는 곳 없음). legacy의 사본 시험(`attack_tests.rs` 11, `resync_tests.rs` 14, `snapshot.rs` 8, `workspace_safety.rs` 13, `workspace_contract.rs` 14 등)은 대신하는 것 없이 빠졌고, `hbs_agent`의 시험은 13개다.
   실패 방식: `is_link`가 늘 `false`를 돌리게 바꾸면 사본 폴더나 그 조상이 junction으로 바뀐 경우 수집·재동기·정리가 그 대상(사본 밖의 사용자 파일)을 따라가지 않고 거부해야 하는데, 지금의 시험은 모두 지난다. 보고가 기능 승인의 근거로 든 재분석 지점 시험은 없다.

F5 [주요] 판정 84절의 1·3("새 대화·검토 화면은 처음부터 두 언어다", "화면의 다른 글은 화면의 글 목록에 두 언어로"), `plan-6.md` 판정 84절 반영("일반 화면 문구도 양쪽 문자열을 요구하는 자료형으로 작성한다 … 두 언어의 치환 인자 불일치는 목록 시험에서 실패한다"), `hbs_view_command.md` 계약 56 확장("거부 이유를 두 언어로 보이며"), ux 8.1("인증이 필요하면 `쓸 수 없음(벤더 CLI에서 로그인 필요)`"). 6단계의 새 표면에 한 언어만 있는 호스트 글이 닿는다.
   - `crates/hbs_assist/src/peer.rs` 97, 130, 134행의 `process reclamation unconfirmed`, `vendor CLI login required`, `login required`와 `crates/hbstudio/src/assembly_assist.rs` 569행의 `Agent output ended`는 영어 한 벌이고, 알림과 `Phase::Unavailable`의 이유가 된다. 대화 패널(`hbs_view_conversation/src/lib.rs` 205~207행)은 그 이유를 고정 낱말 없이 그대로 그린다.
   - 작성 후보와 폼의 거부 이유(`crates/hbs_workspace/src/form/author.rs` 84~127행의 `required`, `one line required`, `unknown choice`, `invalid identifier`, `{e:?}`, 504행 `Unresolved · …`, 513행 `Missing capability · …`)는 영어 한 벌이다. `hbs_view_command/src/author.rs` 151~159행은 영어 글 셋만 글자 맞춤으로 옮기고 나머지는 그대로 보인다.
   - 계획이 말한 치환 인자 대조 시험은 없다(`hbs_schema/tests/language/mod.rs`는 ux 3절 쌍만 본다).
   실패 방식: 언어를 `ko`로 두고 Codex 대화가 인증 필요로 열리지 않거나, 작성 메뉴에서 쓸 수 없는 후보를 보면 한국어 화면에 `vendor CLI login required`, `Unresolved · …`, Rust `Debug` 꼴이 나온다. 기대: 두 언어로 준비된 글과 ux 3절 고정 낱말.

F6 [경미] S7-CX 계약과 코드(판정 85절의 4로 6단계 병합에 들어간다). `hbs_record.md` "내보내기 판 1"은 `export(&Header, &RunResult, ExportFormat)`이 있다고 현재 시제로 적지만 `crates/hbs_record/src/export.rs`에는 `EXPORT_VERSION`과 `ExportFormat`뿐이고 둘을 쓰는 곳이 없다. `fixtures/s7/export/`의 다섯 파일은 어느 시험도 읽지 않고, `no-verdict.xml`·`no-verdict.csv`의 `*` 자리 표시는 계약에 뜻이 적혀 있지 않다. `hbs_cli.md`의 "사람용 출력 언어"와 "기록 내보내기", `quality-rules.md` ST-4는 `--lang`과 `hbs export`를 현재 시제로 적지만 이 커밋의 `crates/hbs_cli`에는 둘 다 없다.
   실패 방식: 이 커밋의 `hbs.exe`에 `--lang ko check a.hbt`나 `export <폴더> --format csv`를 주면 사용법 오류(코드 2)인데 문서는 받는다고 적는다. 손 기준의 바이트를 바꿔도 실패하는 시험이 없다. 기대: 계약 문서의 현재 시제 문장이 그 커밋의 코드와 맞는다(판정 64 K36). 판정 84절의 2(ST-4)와 85절의 4가 이 차이를 만든 몫은 "계약의 문제" 1에 적었다.

F7 [경미] 설정 10을 더한 뒤 현재 시제로 거짓인 계약 글(판정 64 K36, 판정 84절의 2).
   - `hbs_workspace.md` 478~502행의 표면: `SettingKey`에 `Language`가 없고, `SETTING_KEYS`와 `SettingsSnapshot`의 세 배열이 `; 8`이며, `SettingValue`에 `Language`, `SettingFault`에 `UnknownLanguage`가 없다. 27.7의 7번 표에 언어 행이 없고 8번(609행)은 "여덟 밖의 뿌리 키"를 모르는 키라 한다. 682행 fixture 설명은 "키 여덟 모두(`all_keys`)"인데 코드의 `SETTINGS_ALL_KEYS`는 `language = "ko"`를 담는다.
   - `hbs_view_settings.md` 17행 "설정 여덟", 42행 `SettingsControl { Mode, FontSize, Path }`(코드에 `Language`가 있다), 45행 `SETTINGS_ITEMS: [SettingsItem; 8]`, `SettingsItem`에 `label_in`·`note_in`이 없다.
   - `zed-reference.md` 25·495·903행 "설정은 여덟".
   실패 방식: 계약대로 `SettingsSnapshot.values`를 `[SettingState; 8]`로 다루는 호출자는 컴파일되지 않고, 27.7의 8번을 따르면 `language` 키를 "이 버전이 모르는 설정"으로 본다.

F8 [경미] 그 밖에 거짓이 된 문장과 계약 문서에 없는 새 공개 표면.
   - `hbs_wire.md` 5행은 `hbs_text`, `hbs_schema`, `hbs_record`에만 의존하고 외부 크레이트는 `serde`·`serde_json`(기능 `preserve_order`, `raw_value`)이라 적는다. 이 범위가 `hbs_plan`, `hbs_script`, `hbs_catalog`, `hbs_bench`와 serde의 `derive`를 더했다(`crates/hbs_wire/Cargo.toml`). 지식 투영(`knowledge::project`, `static_input`, `calculation`의 계획 렌더)은 "하는 일"에 없다.
   - `hbs_record.md` 1098행의 이름 붙은 한계 문단이 철자 표 가운데에 들어가 1099행 `| FaultKind의 추가 | journal_write_failed |`가 표에서 떨어졌다.
   - 문서에 없는 새 공개 표면: `hbs_catalog::Registry::from_static_declarations`(`hbs_catalog.md`는 바뀌지 않았다), `hbs_text::changed_lines`·`ChangedLines`(`hbs_text.md` 6단계 절은 `apply_at`만), `hbs_runs`의 `ReviewedRunInput`·`ReviewedLine`·`RunImpact`·`InputMatch`·`RunReview`(`hbs_runs.md` 6단계 절은 글만).
   - `legacy/README.md`는 세 크레이트가 아직 legacy에 남아 있다고 적는다.
   실패 방식: 계약 문서로 표면과 의존을 확인하는 호출자와 검토가 코드와 다른 그림을 얻는다.

F9 [경미] 계약이 가리키는 손 기준 가운데 시험이 읽지 않는 것: `fixtures/s6/review/profile.cases`(`hbs_bench.md` "판정 82절의 표와 손 사례"), `fixtures/s6/author/interaction.tsv`. `profile.cases`의 거부 행 가운데 `role.supply.type` 이름 바꾸기, `image.app` 삭제, `allow_unguarded` 추가, `pause_limit` 편집은 `profile_edits_check_both_paths_even_for_renames_and_mixed_selections`에도 없다.
   실패 방식: `hbs_bench/src/profile_edit.rs`의 허용 판정에 예를 들어 `[key] if key == "allow_unguarded" => true`를 더해도 시험이 지난다. 두 손 기준 파일의 행을 바꿔도 아무것도 실패하지 않는다.

F10 [경미] `tools/policy/layers.json`의 `testBins`. `hbs_agent`의 시험(`tests/session/mod.rs` 49~56, 174~180행)은 빌드 폴더의 `hbs-peer.exe`(`hbs_testkit`)를, `hbstudio`의 `tests/stage6/mod.rs` 32~40행은 `hbs_knowledge_mcp.exe`를 복사해 쓰는데, 맵에 `hbs_agent` 행이 없고 `hbstudio` 행에 `hbs_knowledge_mcp`가 없다.
   실패 방식: 핵심 gate가 `hbs_agent`나 `hbstudio`만 고르는 변경에서는 그 exe가 시험 전에 빌드되지 않는다. 깨끗한 target에서는 `fs::copy`가 실패하고, 남은 target에서는 지난 빌드의 exe로 시험이 돈다. 이 꾸러미에서는 base 뒤의 모든 크레이트가 함께 골라져 드러나지 않았다.

F11 [경미] 의존성 절차(`dependencies.md` 2장, 머리말 "매니페스트가 이 대장과 다르면 결함이다"). `crates/hbs_wire/Cargo.toml`이 serde에 `derive` 기능을 더했다. 판정 82~85절에 승인이 없고 `report-6.md`의 "리드에게 요청"에도 없다(의존성 절에 서술만 있다). 대장의 serde 행은 `derive`를 `hbs_machine_store`에만 적는다.
   실패 방식: 대장과 매니페스트가 다르고, 기능 추가가 요청·판정 없이 들어왔다.

F12 [경미] 판정 74절의 7(옛 어휘를 남기지 않음). 옮긴 크레이트의 주석이 피벗 전 꾸러미와 ADR을 근거로 든다: `T032`(`acp/policy.rs` 17·81행, `acp/wire.rs` 53행), `T033`(`filesystem.rs` 80·154·826행, `filesystem/windows.rs` 541·574행, 시험 폴더 이름 `t033-pin-`), `T046`(`acp/events.rs` 111행, `conversation.rs` 568·619행), `T047`(`filesystem/resync.rs` 1행), `T097`·`ADR 0015`(`launch_line.rs` 15행), `ADR 0012`(`acp/types.rs` 14행). 이 근거들은 `legacy/docs/`에만 있고 7단계가 지운다.
   실패 방식: 근거를 따라가면 7단계 뒤에는 저장소에 없는 문서를, 지금은 `legacy/` 안을 가리킨다(`legacy/README.md`: "nothing outside this folder may refer into it").

F13 [경미] ST-7 세부("값마다 출처와 확인한 버전을 붙여 한 곳에 둔다", "실행으로 확인하지 않은 값은 그렇다고 적고"). 에이전트에 넘기는 고정 값 `--acp`, `strictMcpConfig` 메타, `CODEX_PATH`, `CODEX_HOME`(`crates/hbs_agent/src/launch_line.rs` 12~16행, 78~118행)에 출처와 확인한 판이 없다(`HOME_PARTS`에만 옛 근거). 지식 서버 인자 `--snapshot`은 `hbs_agent/src/conversation.rs` 172~175행과 `hbs_knowledge_mcp::server_args`에 따로 있다. `LaunchDetails::cli_rule`(한국어 한 벌 문장)은 어디서도 읽지 않는다(AGENTS 10절, 쓰지 않는 코드).
   실패 방식: 고정 값 하나가 벤더 판에서 바뀌어도 코드에서 확인한 판을 알 수 없고, `--snapshot` 철자는 두 크레이트에서 따로 바뀔 수 있다.

F14 [경미] 판정 83절의 3("팩 상태 `허용 기록` 대신 `명시 허용`")과 80절의 16(같은 것은 화면마다 한 이름). 팩 관리자(`hbs_view_packs/src/lib.rs` 37행)만 `명시 허용`이 되었고, `hbs.exe`의 팩 목록(`crates/hbs_cli/src/packs/trust.rs` 253행)은 같은 `PackState::Enabled`를 `허용 기록`으로 찍는다.
   실패 방식: 같은 팩을 명령줄과 팩 관리자에서 보면 상태 이름이 다르다.

F15 [경미] 판정 82절의 3("대화 폴더를 언제 지우는지는 계약에 적는다. 쓰지 않는 사본을 남기면 이름 붙인 한계로"). `hbs_agent.md`와 `hbs_assist.md`는 회수 뒤 지움과 지우기 실패의 표시만 적는다. 앱이 대화를 닫지 못하고 끝나면(강제 종료) `Local\hbstudio\conversations\session-*`의 가린 스냅샷과 사본이 남고, 다음 시작이 그것을 정리하는 길(`SessionPlaces`)도 없는데, 이것이 한계로 적혀 있지 않다.
   실패 방식: 대화 중 앱이 끝나면 사본과 스냅샷이 Local AppData에 남고, 계약은 그 상태를 말하지 않는다.

F16 [경미] 계약 41(`hbs_knowledge_mcp.md`)의 문장 가운데 시험이 없는 것: 응답의 `unavailable`(보호된 기본값·표현할 수 없는 안전 조건의 이름과 이유. 손 기준 `static-v2.json`의 `unavailable`은 빈 배열이고 단언하는 시험이 없다), 원문 2,097,152바이트 한도(`calculate.rs` 14~16행. 시험은 줄 한도만 본다), 스냅샷 16 MiB 한도.
   실패 방식: `unavailable`을 늘 비우거나 원문 한도 검사를 지워도 시험이 지난다.

F17 [경미] 지시 "새 시험마다 잡는 변이를 보고서가 이름 짓는다". `report-6.md`가 변이를 적지 않은 새 시험 일곱: `a_watch_that_forbids_excess_current_gets_weaker_only_as_its_threshold_increases`, `an_authored_empty_step_keeps_its_diagnostic_until_its_first_child`, `configuration_sends_only_the_current_peer_choice_and_replaces_its_list`, `duplicate_cancellation_depends_on_response_state_not_caller_polling`, `only_the_two_declared_language_codes_select_a_language`, `root_positions_and_duplication_preserve_comments_bom_endings_and_one_undo`, `unparsable_target_and_protected_table_rename_cannot_be_applied`. 이 렌즈가 읽은 범위에서는 각 시험이 잡는 변이를 댈 수 있다(예: 문턱 비교의 방향을 뒤집음, `insert_at`이 빈 블록 진단을 지움, 대소문자 무시 언어 해석, BOM을 잃는 루트 삽입). 결함은 보고서의 누락이다.
   실패 방식: 보고만으로는 이 일곱의 시험 질을 판정할 수 없다.

## 계약의 문제

1. **6단계 병합 뒤 main의 계약과 `hbs.exe`.** 판정 84절의 2는 ST-4의 `--lang`을 설정 키 계약 커밋에서 고치게 했고, 85절의 4는 S7-CX(계약 `hbs export`와 `hbs_record::export`)를 6단계 병합에 넣는다. 구현은 S7-N-LANG, S7-N1, S7-N2다. 그래서 6단계 병합부터 7단계 끝까지 main의 `quality-rules.md` ST-4, `hbs_cli.md` 두 절, `hbs_record.md` "내보내기 판 1"이 그 트리의 코드와 다르다(F6). 그 기간의 문서 상태를 어떻게 적을지는 주도 세션의 판정이 필요하다.
2. **지식 서버의 입력 한도.** 판정 85절의 1의 API 규칙은 `hbs_files::TEXT_INPUT_BYTES_MAX`·`TEXT_INPUT_LINE_MAX`도 막으므로, `hbs_knowledge_mcp/src/calculate.rs` 7~8행이 같은 2,097,152·65,536을 자기 상수로 다시 둔다. 한 한도가 두 곳에 있고 한쪽이 바뀌어도 다른 쪽은 모른다. 규칙의 허용 목록을 넓힐지, 두 값이 같음을 시험으로 묶을지는 판정 몫이다.
3. **`knowledge-files-digest`의 방식.** 규칙은 `moduleImports: resolve`다. `tools/README.md`가 glob import 거부를 적은 것은 `forbid` 방식뿐이라 `use hbs_files::*;` 뒤의 맨 이름 호출(`read_input(..)`)을 이 규칙이 거부하는지 문서로 알 수 없다. 지금 코드에는 그런 import가 없다.
4. **내보내기의 판정 낱말과 화면 언어.** 설계 16장 F7.4와 S7-CX 계약은 CSV·JUnit에 ux 3절의 한국어 고정 낱말(`통과`, `판정 없음` 등)을 싣는다. ADR 0037 A는 기본을 영어로, 파일의 철자를 언어와 무관하게 했다. 내보내기 바이트에 한국어 화면 낱말이 고정되는 것이 의도인지 7단계 검토 전에 판정이 필요하다.

## 확인하지 못한 것

- 시험이 실제로 지나는지와 gate의 동작. cargo와 gate를 돌리지 않았고 `report-6.md`의 gate 줄에 기댄다. F1, F3, F4, F9, F16의 "지난다"는 소스를 읽어 그 변이를 잡는 단언이 없음을 확인한 것이다.
- 다른 렌즈의 깊이: 사본·권한·띄우기 확인의 보안(A), ACP·MCP 바이트와 묶음 A~D 보존(B), 편집과 내보내기의 바이트(C), 화면·정직성 낱말·가상화(D). F2, F4, F5는 그 렌즈와 겹친다.
- 새 시험 50개 각각의 질은 이 렌즈가 읽은 범위(F17의 일곱과 수용 기준의 시험)에서만 보았다.
- 실제 Claude·Codex·Copilot, Windows 창과 한글 IME(소유자 확인 필요).

REVIEW S47-X 6d48d88de32ced0732d5c2db74c4c1759ead17cb verdict=수정 필요
