# S47-X 검토 (5단계, 렌즈 F 파일·팩·기록)
- reviewed_commit: 33a9282beae0c903487d70138ee6edab1db4b9d5 | base: 68246e70850c2c8b4bf8505e8f5c47a7b4d2d830 | verdict: 수정 필요

## 수행한 검증

- 읽은 문서: `AGENTS.md`, `brief.md`, `scope.txt`, `review-brief-5.md`(렌즈 F), `plan-5.md`, `report-5.md`, `report.md`의 진행 표, `fix-4b.md`, `fix-merge-4.md`, 판정 64·73~79절, 설계 16장 5절(5.1~5.9). 이 범위의 계약 문서 diff: `hbs_run_store.md`, `hbs_files.md`, `hbs_cli.md`, `hbs_bench.md`, `hbs_machine_store.md`, `hbs_view_packs.md`, `hbs_view_results.md`, `hbs_catalog.md`의 5단계 절. `docs/spec/ux.md` 3절의 팩 낱말과 494행.
- 읽은 코드(`68246e70...33a9282b`):
  - `hbs_run_store`: `cleanup.rs`, `cleanup/windows.rs`, `stage_three.rs`, `lib.rs`, `tests/cleanup`. M1 커밋 `e8d0a0cb`의 diff.
  - `hbs_files`: `rename.rs`, `executable_pack.rs`, `executable_pack/install.rs`, `install/windows.rs`, `tests/install`.
  - `hbs_cli`: `packs/management.rs`와 그 시험, `packs/command.rs`(`launch_trust`), `packs/command_test.rs`(`pinned_for_test`), `packs/trust.rs`·`testing.rs`의 diff, `probe_report.rs`, `bench/mod.rs`와 `stage_three.rs`의 probe, `main.rs`의 앞쪽 오류 출력. 시험은 `tests/bench_run/commands.rs`(가린 탐침, 네이티브 탐침), `interactive/packs.rs`, `interactive/opening.rs`(버스 열기 기록).
  - `hbs_machine_store`: `codec`, `read`, `write`, `records`의 diff와 `tests/storage`.
  - `hbs_runs`: `removal.rs`, `load.rs`(이력).
  - `hbs_view_results`: `view/remove.rs`, `view.rs`의 `RemovalFinished` 처리.
  - `hbs_view_packs`: `lib.rs`, `manager.rs`, `manager/tests.rs`.
  - `hbstudio`: `tests/run/stage_five.rs`의 기록 삭제 시험. `hbs_catalog`: `build.rs`의 코드 명령 등록.
- 새 시험마다 그 시험이 잡는 변이를 코드에 대어 보았다(F2, F3).
- private 값: 이 범위 diff에 더해진 줄과 `report-5.md`, `report.md`, `plan-5.md`에서 사용자 경로와 이름, 실제 포트·주소·시리얼을 찾았다. 없다(`sub/COM1`은 거부 시험에 쓴 이름이다).
- cargo와 gate는 돌리지 않았고, 어떤 파일도 고치지 않았다.

## 수용 기준 대조

| 항목 | 근거(시험) | 판단 |
|---|---|---|
| UC-5.6 기록 정리(ACC 없음): 고른 폴더만 지우고 이웃 실행과 공유 입력의 바이트를 지키며, 쓰는 중인 기록은 거부 | `only_the_confirmed_closed_folder_is_removed_and_input_and_neighbor_remain_byte_exact`, `removal_requires_the_current_history_confirmation_and_keeps_the_neighbor`, `deleting_the_selected_record_requires_the_second_choice_and_preserves_other_bytes` | 닫힘 |
| 경로 바꿔치기와 알 수 없는 항목의 거부, 격리 대상 충돌 | `replacement_or_unknown_contents_refuse_before_deleting_any_member`, `occupied_removal_destination_preserves_the_record_attachment_and_existing_marker` | 닫힘 |
| 재분석 지점과 잘못된 소유권의 거부(판정 76이 받은 계획 5.8 #12·14) | 없음 | F2 |
| 정리 중 오류 뒤 같은 선택으로 이어서 정리(계약 5단계 절, report-5) | 없음 | F1 |
| M1의 원인과 결정적 재현 | `rename_buffer_owns_its_utf16_terminator_at_every_alignment`(106~109단위), `pack_publication_preserves_each_aligned_unicode_destination_and_refuses_collisions`(실제 파일 시스템에서 네 정렬) | 닫힘. 늘 지우지 않는 쪽으로 실패하는지는 F1 |
| UC-5.8 설치: 파일 수와 크기의 상한을 본문보다 먼저 | `install_rejects_count_and_size_before_reading_the_member_bodies` | 수는 닫힘. 크기가 "본문 전"인지는 F3 |
| 폴더 밖으로 나가는 경로, Windows 별칭, 대소문자만 다른 경로 | `install_refuses_windows_aliases_and_directory_traversal_before_opening_the_member` | 닫힘 |
| 같은 판 덮어쓰기 거부, 나열한 파일만 게시 | `installed_version_contains_only_pinned_files_and_explicit_permission_survives_only_its_content`, `pack_publication_preserves_each_aligned_unicode_destination_and_refuses_collisions` | 닫힘 |
| 압축 입력 거부(판정 76.3) | 같은 시험의 `input.zip` | 닫힘 |
| 명시 허용은 내용이 바뀌면 무효 | 같은 시험(`changed`), `native_probe_requires_current_pack_trust_and_opens_the_peer_in_safe_only_mode`(바뀐 exe 거부), `launch_trust`의 해시 대조 | 닫힘 |
| 개발 중 허용은 그 프로젝트 경로에서만 | `development_only_projects_its_exact_project_path_after_payload_edits`, `development_spelling_is_optional_in_existing_records_and_cannot_escape_the_project`, `project_development_admission_crosses_resident_control_and_never_applies_a_stale_pin` | 닫힘 |
| 허용 확인 흐름(검사한 폴더, 정확한 id, 지금의 확인) | `authorization_requires_the_reviewed_folder_exact_id_and_a_current_confirmation` | 닫힘. 확인 글의 내용은 F7 |
| UC-5.13·FX-7 가린 탐침 | `redacted_probe_keeps_results_and_removes_identifiers_from_every_output`, `unreadable_raw_text_and_identity_fields_cannot_enter_the_report`, `native_probe_requires_current_pack_trust_and_opens_the_peer_in_safe_only_mode` | 닫힘 |
| ACC-5.6 중 기록 삭제의 자동 몫(둘째 선택, 기본 취소) | `deleting_the_selected_record_requires_the_second_choice_and_preserves_other_bytes` | 닫힘 |
| 버스 열기 의도의 저장(S4-RF2 B-N4, machine_store) | `bus_on_is_recorded_before_the_byte_reply_and_only_an_independent_off_read_clears_it`, `accepted_bus_open_stays_recorded_until_the_live_bus_off_readback` | 동작은 닫힘. 저장 꼴의 손 기준은 F8 |

## 결함

F1 [주요] `crates/hbs_run_store/src/cleanup/windows.rs` 133~186행(격리한 뒤의 삭제)과 `crates/hbs_runs/src/removal.rs` 94~134행(`confirm_removal`). 어긴 요구는 넷이다. `hbs_run_store.md` 5단계 절의 "정리 중 오류는 실제 경로로 돌아오고 같은 선택으로 남은 파일을 다시 정리할 수 있다", report-5 변경 요약의 같은 주장, UC-5.6 결과 "고른 실행만 사라지고 나머지는 그대로다", `fix-merge-4.md`가 보고하라고 한 "실패가 언제나 지우지 않는 쪽인가".
   실패 방식: 고른 폴더를 `<out>\.hbs-removed\`로 옮긴 뒤 구성원을 DELETE로 열거나 삭제로 표시하는 데 실패하는 경우다. 예로는 그 사이 다른 핸들이 구성원을 열어 둔 경우, 또는 다른 핸들 때문에 삭제 대기인 이름이 남아 `attachments` 폴더의 삭제가 "비어 있지 않음"으로 실패하는 경우가 있다. 이때 `delete_selected`는 `Access`나 `IdentityChanged`를 돌려주고, 폴더는 `.hbs-removed` 아래에 남으며, `list_runs`는 그 이름을 건너뛴다. 제품에서는 `confirm_removal`이 `SelectedRemoval`을 백그라운드 작업으로 넘겨 버리고, 결과가 오류이면 이력을 다시 읽지 않는다. 관찰되는 것: 이력에 원래 경로를 가리키는 옛 행이 남는다. 그 행을 다시 고르면 `목록을 읽은 뒤 실행 기록이 바뀜`이 나온다. 남은 바이트나 빈 폴더를 보여 주거나 마저 정리할 길이 제품에 없다. 기대: 계약과 보고가 말한 대로 같은 선택으로 남은 것을 마저 정리할 수 있거나, 그 실패가 보이는 상태로 남는다. 저장소 수준에서도 `NotFound` 가지(이어서 정리)를 지나는 시험이 없다. 그 가지의 정체 대조나 부분 집합 대조를 지워도 실패하는 시험이 없다.

F2 [주요] 해당 위치는 셋이다. `crates/hbs_run_store/src/cleanup/windows.rs` 39~80행(`opened`의 `FILE_FLAG_OPEN_REPARSE_POINT`와 재분석 속성 검사). `crates/hbs_run_store/src/cleanup.rs` 79~83행과 `windows.rs` 124행(`check_header`). `crates/hbs_files/src/executable_pack.rs` 198~217행(`pin`의 재분석 거부). 어긴 요구는 판정 76이 받은 계획 5.8 #12·14의 "경로 바꿔치기·재분석 지점·잘못된 소유권에서는 삭제를 거부한다", `hbs_run_store.md` 5단계 절의 "재분석 지점 ... 포함된 폴더는 거부", `hbs_files.md` 5단계 설치의 "재분석 지점 ... 거부", AGENTS 9절의 시험의 질이다.
   실패 방식: 이 거부들을 단언하는 시험이 없다.
   (1) `opened`에서 `FILE_FLAG_OPEN_REPARSE_POINT`를 빼고, 고른 실행의 `attachments`가 이웃 실행의 `attachments`를 가리키는 연결 지점이라고 하자. 열기는 대상 폴더로 따라가 평범한 디렉터리로 보인다. `read_dir`은 이웃의 첨부를 나열하고, 그 이름들은 `attachment_path` 대조를 지난다. 삭제 단계는 같은 경로로 연 그 파일들의 정체 대조를 지나 이웃의 첨부를 지운다. 기대는 거부와 이웃 바이트의 보존이다. 지금의 정리 시험 셋은 이 변이에서도 모두 지난다.
   (2) `inspect`에서 `check_header` 호출을 지우면, 폴더 이름과 다른 run이나 started_utc를 머리에 적은 `run.jsonl`도 선택된다. 시험은 모두 머리가 맞는 기록만 쓰므로(바꿔치기 시험도 같은 id로 다시 만든다) 실패하지 않는다.
   (3) 설치할 입력 폴더나 그 하위 폴더가 연결 지점일 때의 거부도 시험이 없다.
   report-5는 이 셋을 남은 미검증으로 적지 않았다.

F3 [경미] `crates/hbs_files/tests/install/mod.rs` 16~49행. 어긴 요구는 보고서가 이 시험이 잡는다고 적은 변이("파일 수·크기 한도를 본문을 모두 읽은 다음에만 적용")와 `hbs_files.md` 5단계 설치 절이다.
   실패 방식: 크기를 보는 부분에서 네 파일은 저마다 파일당 한도(64 MiB)와 정확히 같은 크기라서 본문 읽기가 성공한다. `read_inner`의 합계 검사를 `read_pack_files` 뒤로 옮겨도 같은 `전체 바이트 상한` 오류가 나서 시험이 지난다. 따라서 "본문보다 먼저"라는 차례는 관찰되지 않는다. 파일 수를 보는 부분은 구성원 파일이 없어서 차례가 관찰된다.

F4 [경미] `crates/hbs_run_store/src/cleanup/windows.rs` 81~94행과 142행, `crates/hbs_files/src/executable_pack.rs` 2행과 198~217행, `crates/hbs_files/src/executable_pack/install/windows.rs` 85~102행, `crates/hbs_files/src/rename.rs` 45행. 어긴 요구는 주석이 말하는 고정("Anchor every directory", "All path components are held without share-delete", "guards deny replacement", "pins the destination's parents")과 계약의 두 문장이다. `hbs_run_store.md`의 "출력 뿌리 안의 .hbs-removed로 옮기면", `hbs_files.md`의 "사용자 팩 자리의 새 id/판 폴더에 ... 게시".
   실패 방식: 디렉터리를 고정하는 핸들은 `FILE_READ_ATTRIBUTES`(0x80)만 요청한다. Windows의 공유 검사는 데이터 읽기·쓰기나 DELETE 접근이 없는 열기의 공유 모드를 기록하지 않는다. 그래서 이 핸들이 열려 있어도 다른 프로세스가 그 디렉터리를 DELETE로 열어 이름을 바꾸거나 지울 수 있다. 하위에 열린 파일이 없는 `<out>\.hbs-removed`(`_bin`)와, 게시 직전의 `<사용자 팩 자리>\<id>`가 문제다. 이 둘이 검사와 `rename_handle_no_replace` 사이에 같은 볼륨의 연결 지점으로 바뀔 수 있다(이 함수는 대상을 다시 경로로 푼다). 그러면 고른 실행 폴더나 새 팩 판이 출력 뿌리나 사용자 팩 자리 밖에 놓인다. 삭제는 핸들마다 정체를 대조하므로 다른 데이터가 지워지지는 않는다. 기대: 고정한다고 적은 경로는 검사와 사용 사이에 바뀌지 않는다. 그렇지 않다면 주석과 계약이 실제로 보장하는 것만 적는다.

F5 [경미] `docs/interfaces/hbs_run_store.md` 17행(표의 "실행 폴더를 다시 쓰거나 지우지 않는다")과 116행(8절 보장 2의 "저장소는 실행 폴더를 다시 쓰거나 지우지 않고"), `crates/hbs_run_store/src/lib.rs` 18~19행("never rewrites or deletes a run folder"). 어긴 요구는 지시의 "뒤 커밋은 거짓이 된 문장만 고친다"와 AGENTS 9절의 계약 문서·코드 일치다.
   실패 방식: 같은 크레이트가 `delete_selected`로 고른 실행 폴더를 지운다. 그런데 계약의 앞 절과 크레이트 머리 주석은 여전히 지우지 않는다고 말하고, 5단계 절만 정리를 적는다. 한 문서 안에서 서로 어긋난다.

F6 [경미] `crates/hbs_run_store/src/cleanup.rs` 79~83행, `crates/hbs_runs/src/removal.rs` 34~38행. 어긴 요구는 AGENTS 4절(실패는 원인이 보이는 오류), 2절(정직성), 판정 78.4(Debug 꼴이 화면에 없음), 계획 표의 손 입력 "절단 기록"이다.
   실패 방식: `run.jsonl`이 비었거나(첫 줄이 없음) 첫 줄이 LF 없이 끊긴 실행은 이력에 읽을 수 없는 행으로 보인다. 그 행의 삭제를 고르면 빈 기록에는 `삭제 대상을 고른 뒤 바뀜 · <경로>`가 보이고(아무것도 바뀌지 않았다), 끊긴 기록에는 `기록 확인 오류 · <StoreError의 Debug>`가 보인다. 둘 다 정리할 수 없다. 기대: 거부한다면 실제 이유(머리 없음, 끊긴 머리)가 고정 꼴로 보인다. 머리가 없거나 끊긴 기록의 정리를 단언하는 시험도 없다.

F7 [경미] `crates/hbs_view_packs/src/manager.rs` 207~229행(확인 글), 215행, 333행, 365행, `crates/hbs_cli/src/packs/management.rs` 249행. 어긴 요구는 `hbs_view_packs.md`의 "확인 화면에는 실행 argv, 명시한 인터프리터, 나열한 파일, ...을 보인다"와 판정 78.4(불리언과 Rust `Debug` 꼴은 화면에 나오지 않는다)다.
   실패 방식: 허용, 개발 중 지정, 설치의 확인 대화상자 글에 나열한 파일 목록이 없다(패널의 상세에만 있다). 실행 argv는 `실행 argv · ["C:/example/runtime.exe", ...]`처럼 Rust `Debug` 꼴(따옴표, 역슬래시 이스케이프)로 보인다. 실패는 `팩 작업 실패 · <Debug>`로, 충돌은 엔진이 지은 `팩 충돌 · <RegistryProblem의 Debug>`로 보인다. `authorization_requires_the_reviewed_folder_exact_id_and_a_current_confirmation`이 찾는 `entry.py`는 argv 안에 있어서, 파일 목록이 빠진 것을 잡지 못한다. 화면 낱말 쪽은 렌즈 D와 겹친다.

F8 [경미] `crates/hbs_machine_store/src/codec.rs` 192~203행과 496~543행(`bus_opens`), `crates/hbs_machine_store/tests/storage`. 어긴 요구는 AGENTS 12절(fixture는 손으로 만든 값이고, 시험 대상이 만든 것을 기준으로 쓰지 않는다)과 `hbs_machine_store.md`의 "판 1의 선택 배열 `bus_opens`"다.
   실패 방식: 새 저장 멤버 `bus_opens`와 항목의 키(`lock_address`, `bus_unit`, `open_digest`, `expected_clues`, `bound_positions` 등)를 손으로 쓴 바이트로 읽거나 쓰는 시험이 없다. 제품 시험은 같은 코덱이 쓴 것을 같은 코덱으로 다시 읽어 견줄 뿐이다. 그래서 쓰기와 읽기에서 키 하나를 함께 바꾸거나, 빈 `bus_opens`를 생략하는 규칙을 바꿔도 시험이 지난다. 같은 (주소, unit)의 두 항목이나 잘못된 항목이 `Format`이 되는 것도 시험이 없다.

## 계약의 문제

1. **같은 id의 둘째 판 설치.** `management.rs` 272~279행은 레지스트리 어디에든 같은 id의 다른 내용이 있으면 설치를 거부한다. 그래서 사용자 자리에 `1.0.0`이 있으면 `1.1.0`을 설치할 수 없다. 그러나 사용자 자리의 배치 `<id>\<판>`과 레지스트리의 `PackPinAmbiguous`는 여러 판이 함께 있는 것을 전제한다. `hbs_files.md`도 "새 id/판 폴더에 ... 게시하며 기존 판과 충돌하면"이라고 적는다. 어느 쪽이 뜻한 것인지 정해야 한다. 지금은 어느 쪽도 시험이 없다.
2. **신뢰 키에 프로젝트 경로가 없다.** 키는 (pack, version, place)뿐이다. 그래서 프로젝트 B에서 개발 중으로 지정하면, 같은 id·판에 대한 프로젝트 A의 명시 허용이나 개발 중 허용이 알림 없이 교체되고 A의 팩은 `허용 안 됨`이 된다. 또 개발 중 허용은 경로에 묶여 있어서, 나중에 그 경로에 놓인 다른 프로젝트의 같은 id·판 팩이 내용 확인 없이 개발 중으로 실행된다. 계약은 "그 폴더·팩 id·판에서만"이라고만 적는다.
3. **허용 해제의 전제.** `pack.manage`의 모든 작업(inspect, disable, develop 포함)이 설치용 읽기 `Files::for_install`을 거친다(`management.rs` 158행). 그래서 이미 허용했거나 개발 중으로 지정한 팩의 매니페스트가 지금 해석되지 않거나, 나열한 바이트가 256 MiB를 넘으면 팩 관리자에서 그 허용을 해제할 수 없다. `hbs pack`에는 해제 명령이 없다. 개발 중 허용은 내용이 바뀌어도 유효하므로, 매니페스트를 고치고 나면 해제하려던 허용으로 그대로 실행된다. 해제를 팩 파일의 지금 상태와 떼어 놓을지 정해야 한다.
4. **ux의 거짓이 된 요구.** `docs/spec/ux.md` 494행은 "코드가 있는 팩은 아무것도 주지 않고 이유가 붙은 레지스트리 문제 하나다"라고 적는다. 그러나 `hbs_catalog.md` 5단계 계약 40은 "2단계의 코드 팩 제외와 `PackHasCode` 진단은 이 단계에서 끝난다"고 적고, 실제로 `build.rs` 199~215행은 선택된 팩이면 허용 상태와 상관없이 코드 명령 선언을 등록한다. 허용되지 않은 코드 명령 선언을 보이는 곳의 표시 규칙을 새로 정할지는 주도 세션이 판단한다.
5. **공유되지 않는 입력.** 정리는 `inputs`를 어떤 선택에서도 지우지 않는다. 그래서 어느 실행도 쓰지 않는 입력도 남아 계속 쌓이고, 화면에 보이는 크기에서도 빠진다. UC-5.6의 4는 "다른 실행이 쓰는 입력"만 열린 문제로 두었다.

## 확인하지 못한 것

- cargo와 gate는 돌리지 않았다. Windows의 세 동작은 API 규칙으로 추론했고 실행해 보지 않았다. 셋은 FILE_READ_ATTRIBUTES만 가진 핸들의 공유 모드가 기록되지 않는 것, 하위에 공유 삭제 없이 열린 파일이 있을 때 디렉터리 이름 바꾸기가 거부되는지, `FileDispositionInfo`가 남기는 삭제 대기 이름이다. F1의 계기와 F4의 바꿔치기는 이 추론에 기댄다.
- 정리 시험이 간헐로 실패할 가능성. 기록을 닫은 직후 백신이나 색인기가 공유 삭제를 허용한 채 파일을 열면, `FileDispositionInfo`로 지운 이름이 남아 `attachments`나 실행 폴더의 삭제가 "비어 있지 않음"으로 실패할 수 있다. M1과 같은 시험이다. 재현해 보지 않았다.
- 이 렌즈 밖의 diff(엔진, 링크, 드라이버, wire, 화면의 대부분)는 읽지 않았다. 586개 파일의 diff 전체를 끝까지 읽지는 않았다.
- 확인 대화상자의 실제 배치와 기본 취소의 모양은 소유자 확인 필요다. 실제 Python, 실장비, 벤더 DLL은 쓰지 않았다.

REVIEW S47-X 33a9282beae0c903487d70138ee6edab1db4b9d5 verdict=수정 필요
