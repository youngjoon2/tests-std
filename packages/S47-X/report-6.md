# S47-X 6단계 보고

- rev: 15 | package: S47-X | status: blocked
- branch: pkg/S47-X | commit: ff64aed5b66b8f02bbcb8331872bca5e3c1410df | gate: FAIL (단계 미마감) | 마지막 커밋의 핵심 gate: PASS

## 변경 요약

S6-D1에서 AST와 수용 기준의 관계, Claude와 Copilot 실행 파일의 대상, Codex 전용 로그인 안내를 정리했다. 사용량이 없을 때의 문구를 판정 64절 K22와 ux 8.1절에 맞췄다.

- **C1 고침.** 실행 확인 단추, 모니터의 수동 폼, 기록 삭제 거부가 원인을 한 번만 감싼다. disconnected_bench_keeps_one_unavailable_reason_on_confirmation, typed_verb_uses_the_current_revision_and_an_old_button_cannot_send, clicking_the_visible_history_row_while_its_replacement_is_being_built_opens_its_folder가 두 번 감싸는 변이를 검출한다.
- **C2 판정 요청.** 계약 30·38의 현재 송신 경로는 declared와 self_simulated만 낸다. 실장비 두 수준의 화면 어휘는 확정되어 있고 두 전송 철자가 필요하다. 실장비 검증 증거를 생성하는 흐름은 별도다.
- **C3 고침.** 팩의 미지 철자는 원문 앞 공백 하나로, 확인된 내용 허용은 명시 허용으로 그린다. known_grant_and_unknown_pack_state_have_separate_labels가 두 경우의 오표시를 검출한다.
- **C4 고침.** 벤치 패널에서 통전 기록부를 읽어 남은 채널과 역할을 표시한다. 다시 읽기와 읽기 실패 이유도 표시한다. ledger_lists_saved_channel_names_without_connecting_and_keeps_read_failures_visible가 연결 전 채널 누락과 손상된 파일을 빈 장부로 보이는 경우를 검출한다. 기계 저장소 시험에서 남은 이미지 의도를 채널로 세지 않는지도 확인한다.
- **C5 고침.** 오른쪽 DUT·벤치·대상 고르기 세 단추는 세션이 선택을 막는 이유를 각각 표시한다. status_pickers_inspect_saved_inputs_and_changing_live_wiring_requires_a_human이 표시 글과 활성 여부를 확인한다.
- **C6 계약 확인.** 벤치 근거 응답은 시계 이름만 담고 개별 값을 읽은 시각이 없다. 세션의 유휴 기한은 개별 값의 측정 시각이 아니다. 채널 행에는 시계도 없다. hbs_view_bench.md에 이 제약을 기록했고, rendered_connection_device_and_unwired_channel_keep_their_origin_and_authority가 엔진 시계 이름만으로 나이를 계산하는 변이를 검출한다. 모니터의 시각 있는 표본은 별도 경로에서 나이를 계산한다.

2절의 실행·디버그 패널명, 여덟 명령의 이름공간, 두 양식의 Escape와 상태 표시줄의 오른쪽 배치를 수정했다. 나머지 행의 판단과 요청은 아래에 있다.

계약 41에서 지식 통로를 제품 작업공간으로 가져왔다. 서버의 줄 읽기·종료·초기화·식별자 보존을 건지고, 카탈로그 판 1의 도구를 판 2의 고정된 입력과 쪽 조회로 교체했다. check와 plan의 계산은 S6-N4에 남는다.

계약 42에서 hbs_agent를 옮기고 ACP의 턴·취소·권한 사건, 띄우기 경로와 인수, 프로세스 소유를 이어받았다. 사본의 Windows 핸들 기능은 아래 의존성 요청에 남겼다. 계약 13·23·25는 원래 판을 요구하는 편집 묶음, 변경 전후의 DUT 키 경로와 보호 분류, 전개된 계획에 귀속할 영향과 미해석 위치를 정의했다.

계약 42·49·36에서 옛 대화 패널을 옮겼고, 대화·검토가 읽는 공유 모델과 검토 뷰를 작업공간에 넣었다. 띄우기 확인은 그 창에서 본 프로그램·인수·격리 옵션이 든 실행 줄 하나에 묶인다. 계약 49의 조립 입력은 설치한 엔진 옆의 지식 실행 파일과 Local AppData의 대화 상위 폴더를 정한다. 계약 36은 사람이 수락한 위험 줄과 실행 입력의 파일·다이제스트 대조를 제공한다.

## 수용 기준별 근거

- a_replaced_dismissed_or_consumed_launch_ticket_cannot_open_a_session은 변경·취소·재사용한 확인으로 실행 줄을 얻는 변이와 확인 뒤 실행 줄을 다시 조립하는 변이를 잡는다.
- changed_or_contradictory_bytes_cannot_reuse_the_review_of_an_imported_file은 가져온 파일을 목록에서 빼거나 같은 경로의 충돌하는 다이제스트 가운데 첫 값만 비교하는 변이를 잡는다.
- the_knowledge_server_follows_the_installed_engine_and_copies_follow_local_app_data는 엔진과 다른 곳에서 지식 실행 파일을 찾거나 대화 사본을 Roaming에 두는 변이를 잡는다. 설치 위치 누락, Local AppData 조회 실패와 상대 경로도 각각 확인한다.

hand_turn_retains_speaker_content_and_rejects_execute_even_with_a_permission_card는 ACP 발화자와 내용 누락, 권한 카드로 실행 요청을 허용하는 변이를 검출한다. profile_edits_check_both_paths_even_for_renames_and_mixed_selections는 변수 이름 변경·테이블 이동·보호 한계의 삭제와 다중 행 features 변경을 실제 TOML에서 검사한다. 바뀐 값만 보고 삭제된 보호 키를 놓치거나 주석의 글을 설정으로 잘못 읽으면 실패한다.

tools_require_initialization_and_only_reveal_the_requested_declarations는 악수 전 도구 수락, 쪽 위치 무시, execute 추가를 검출한다. malformed_snapshot_refuses_the_handshake_and_keeps_the_cause는 읽기 실패 때 악수가 성공하거나 원인이 사라지는 변이를 검출한다. 6단계 자동 수용은 아직 열려 있다. 시험 위치와 변이의 계획은 plan-6.md에 있다.

## 설계 결정과 이유

판정 82절을 따른다. carry-5.md 2절의 배치·흐름 열 행 가운데 상태 표시줄의 선택기 위치와 두 양식의 Escape는 구현 대상으로 잡았다. 나머지는 아래와 같이 주도 세션에 UX 정정을 요청한다.

## gate 출력

```text
[gate] PASS (core: inputs, toolchain, paths, format, layers, scans, dependencies, clippy, tests)
```

S6-D1, S6-F5 C1 C3 C4 C5 C6, S6-C 41, S6-C 42, S6-C 13·23·25, S6-CG 42·49·36의 핵심 gate가 위 마지막 줄로 끝났다.

## 계약과 다른 점, 남은 것

판정 82절이 S6-F5 C1~C6 수정을 물결 1보다 앞에 두었으므로 C2의 전송 계약 판정에서 멈췄다. 물결 1 앞의 독립 계약 행까지 커밋했다. 6단계의 물결 1~4와 단계 끝, 7단계 계획·구현·마감이 남았다. 실제 에이전트 연동·로그인·MCP 상속은 소유자 확인 필요다. Windows 화면과 한글 IME는 소유자 확인 필요, 실제 벤치는 실장비 미검증이다.

## 의존성과 lock 변경

계약 41은 기존 hbs_wire·hbs_rpc와 작업공간의 serde_json을 쓴다. hbs_wire의 기존 serde에서 derive 기능을 쓴다. Cargo.lock에 복귀한 hbs_knowledge_mcp 작업공간 패키지가 추가되었다. 외부 패키지 판은 바뀌지 않았다. 계약 42는 복귀한 hbs_agent를 작업공간에 더하고 이미 고정된 hbs_rpc·hbs_wire와 serde_json을 사용한다.

복귀한 대화 뷰와 새 검토 뷰는 기존 gpui와 hbs_ui 및 공유 모델을 쓴다. 새 hbs_assist는 gpui와 hbs_agent를 쓴다. 가져온 세 크레이트의 원천은 같은 저장소의 legacy/crates와 pre-pivot 이력이다. 이 계약들에서 외부 구현을 새로 복사하지 않았다.

## 리드에게 요청

- C2의 벤치·모니터 입력은 엔진이 능력별 기록의 VerificationLevel::as_str()에서 만드는 관찰값이다(hbs_cli의 bench/observation.rs). hbs_record.md의 RoleRef.verification과 VerificationLevel 표와 hbs_wire.md 26절의 기록 철자 표에는 declared, self_simulated만 있다. 팩 관리의 self_simulation은 별도 계약이다. 현 생산자가 보낼 수 없는 두 수준을 C2에서 처리할 전송 철자와 적용 통로를 정하거나 현 계약에 대한 이의를 판정해 주기를 요청한다.

- **패널 이름.** 현재 실행 패널의 디버그 동작은 실행 상태에 따라 같은 자리에서 바뀐다. 실행 패널 이름은 `실행·디버그`로 맞추고, 명령 도움말·인자 폼은 같은 선택과 폼을 공유하는 오른쪽 `명령` 패널의 두 내용으로 ux 표에 적기를 제안한다.
- **벤치·DUT 편집.** 두 파일의 원문과 `설정 항목`이 같은 문서 판·저장·되돌리기를 공유한다. ux의 가운데 탭을 ‘가운데 문서 탭의 하위 보기’로 명시하고, DUT의 레일·한계·역할은 한 목록에서 구분해 보이는 형태를 허용하기를 제안한다.
- **상태 표시줄.** 대상 선택 3개를 오른쪽에 두고 꺼지는 이유를 표시하는 코드 변경 대상으로 두었다.
- **명령 팔레트.** 여덟 명령에는 소속 기능의 이름을 붙이고, 문서의 키 표시는 키맵에 실제 바인딩이 있는 명령의 현재 문맥에서 제공하도록 제안한다. 초점이나 실행 위치에 따라 효력이 다른 디버거 키를 탭 명령의 전역 단축키처럼 안내하지 않아야 한다.
- **벤치 패널과 신원.** 연결·무장·안전 명령은 세션 전체에 적용되므로 단추 줄을 유지하는 편이 적용 범위를 정확히 보인다. 마법사는 기대 신원 입력, 실제 관찰과 대조는 연결 후 근거 행에서 수행한다고 UX의 두 단계를 구분하기를 제안한다.
- **두 양식의 Escape.** 실행 설정과 벤치 설정 마법사에서 각각 기존 닫기와 취소 사건으로 보내는 코드 변경 대상으로 두었다.
- **정지 표시.** 벤치 기한이 보고된 경우만 카운트다운을 표시하고, 기한이 없는 가상 시계 정지는 시계·위치만 보이도록 ux 7.1을 명시하기를 제안한다. 원문 줄 전체의 배경은 선택·진단 배경과 혼동될 수 있으므로 현재 위치의 `▶` 표식을 기본으로 두기를 제안한다.
- **수동 개입.** 결과의 기록 행은 영속 증거이고 모니터는 마지막 요청의 결과와 사건 번호를 보인다. 모니터·실행 패널의 ‘수동 개입’은 기록 사건의 수신 이후에만 해당 상황을 가리킨다고 구분하기를 제안한다.
- **다이어그램.** 반복 회차는 계획의 반복 노드와 실제 정지·기록 프레임에서 구별해야 한다. 시작 지연을 보이는 레인의 `창 이전` 표기와 `정격 하한 미만` 진단은 실제 시간 창·하한 비교 근거가 있는 자리에 한정하도록 ux에 명시하기를 제안한다. 정격 하한을 선언했다는 사실만으로 하한 위반 상태를 표시할 수 없다.
- **팩 폴더.** 절대 경로 입력을 명시적인 폴더 선택 방법으로 문서화하기를 제안한다. 시스템 경로 창에서 안전 키를 받을 수 없는 문제와 별개로, 입력한 폴더와 다이제스트를 검사하고 다시 확인하는 기존 절차가 필요하다.
- **상태 낱말.** 팩의 현재 내용과 허용 핀이 일치하는 경우 ux 3절 ‘허용되지 않은 팩’ 문단의 `명시 허용`을 사용한다. 이를 같은 절의 팩 상태 표에도 포함하기를 제안한다. 설계 16장의 사용량 없음 표기는 판정 64절 K22에 맞게 `알 수 없음`으로 조정할 필요가 있다.

### 계약 42의 Windows 기능 요청

- 대상은 hbs_agent의 Windows 대상 의존 windows =0.62.2(MIT OR Apache-2.0)이다. 복귀한 사본 소유·정리 코드와 시험에 직접 extern/link 선언이 다섯 곳 있다. 핵심 gate가 ffi 규칙으로 이를 거부했고, 사본과 ACP의 별도 크레이트 시험 58개는 통과했다.
- Wdk_Storage_FileSystem 및 Wdk_Foundation은 부모 디렉터리의 열린 핸들에 상대적으로 NtOpenFile·NtCreateFile을 호출하는 데 필요하다. windows 크레이트의 두 함수에 Win32_Security, Win32_Storage_FileSystem, Win32_System_IO가 기능 전제로 적혀 있다. Win32_Foundation은 핸들과 NTSTATUS 변환, Win32_Globalization은 Windows 이름의 ordinal 대소문자 비교에 사용한다. 시험의 재분석 지점 제어도 Win32_System_IO를 사용한다.
- windows 크레이트의 이미 고정된 판을 쓰므로 Windows 그래프에 새 외부 패키지는 없다. 열린 객체의 신원을 고정한 채 생성·조회·정리하는 기존 보장을 지키기 위해 의존성 대장 2절에 따른 승인을 요청한다.

REPORT S47-X ff64aed5b66b8f02bbcb8331872bca5e3c1410df gate=FAIL stage=6
