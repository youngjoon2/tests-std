# T118 r1 리뷰
- task: T118-conversation-panel-2 | round: 1 | reviewed_commit: 4f501d88566761c720f80427f46ccfd6ca6f0caa
- main_at_review: df3617b47ff7b6c6d345bbf080c4439e8e3b51b8 | merge_tree: e6c576e4948e3c2b3d694a15e5bed1fef3951f43
- gate_on_merge: PASS | verdict: PASS

리뷰어: reviewer-hbstudio-1. 리뷰 깊이: 전체(`brief.md`). 지시서 초안은 reviewer-hbstudio-3이 썼다.

요청을 받은 때 main은 4cc279b였다. 그 위에서 시험 병합(트리 6ed17df, 충돌 없음)하고 gate를 돌리던 중에, 매니저가 T117을 병합해 main이 df3617b로 옮겨졌다고 알렸다(MAIN-MOVED). 그래서 그 gate는 끝나기 전에 멈췄다. 남은 cargo 프로세스가 없음을 확인한 뒤, df3617b 위에서 시험 병합과 gate를 다시 했다. 판정은 df3617b 위의 결과다. 변이도 이 병합 트리에서 했다.

## 수행한 검증

| 단계 | 결과 |
|---|---|
| 0 | review worktree 깨끗함. 여유 commit 45.3 GiB |
| 1~2 | main = df3617b47ff7b6c6d345bbf080c4439e8e3b51b8(T117 병합). 보고된 커밋 4f501d8의 부모는 7d7214a다(지시서의 기준). 매니저가 요청 때 dev-a의 HEAD=보고 커밋, 트리 깨끗함을 확인했다. 리뷰하는 지금 dev-a는 이미 다음 작업(T120 브랜치)에 있다. 리뷰 대상은 보고된 커밋 해시다 |
| 3 | `git merge --no-ff --no-edit 4f501d8` 충돌 없음(`Cargo.lock`, 접점 문서는 자동 병합) |
| 4 | merge_tree e6c576e4948e3c2b3d694a15e5bed1fef3951f43 |
| 5 | main의 gate 사본, `-ChangeBase df3617b…`. `hbstudio env OK`, 통과(384초). 시험 결과 묶음 148개, 통과 1,582, 실패 0, 무시 0. PowerShell 도구에서 직접 돌렸다 |
| 6 | `git diff df3617b...4f501d8`(4cc279b 기준과 같은 15개 경로)를 처음부터 끝까지 읽었다. 바뀐 파일은 병합된 상태로도 읽었다 |
| 7 | 변이 열일곱(아래). 변이 전마다 다른 cargo 빌드가 하나 이하이고 여유 commit이 8 GiB 이상인지 확인했다. 처음 시작하려 할 때 dev-a·dev-b의 gate 둘이 돌고 있어 기다렸다 |

- 바뀐 경로 15개는 모두 수정 가능 경로 안이다.
  - `crates/hbs_view_conversation/**`: 매니페스트, README, 견본, `fixtures/scenes.rs`, `src/{attachments,details,detail_tests,lib,panel,presentation,tests}.rs`
  - `crates/hbs_project/src/conversation/types.rs`, `crates/hbs_project/tests/conversation_display.rs`, `Cargo.lock`, `docs/interfaces/hbs_project.md`
  - `conversation/mod.rs`·`text.rs`는 바뀌지 않았다(문구를 `types.rs`에 두었다).
- 보호 경로
  - 매니페스트: dev 의존에 `hbs_doc.workspace = true` 한 줄. 시험의 `SlotKey`·`Edit`과 견본이 쓴다.
  - `Cargo.lock`: `hbs_view_conversation` 항목의 의존 목록에 `hbs_doc` 한 줄. 새 패키지·외부 패키지 없음.
  - 접점 문서: 17.8절 첫 문단 한 줄만 바뀌었다. T116의 20·22절은 그대로다.
- 수용 기준 1의 grep: 뷰의 `src`·`examples`·`fixtures`에 `hbs_agent`·`hbs_rpc` 글자, `{:?}`, 시험 밖 `unwrap`/`expect`가 없다. 견본의 `unwrap`은 견본 안의 시험 모듈(`#[allow(clippy::unwrap_used, …)]`)에 있다.
- 새 모델 문구(`types.rs`)에 Debug 글자가 없다. `Rejection`·`PromptError`·`TurnStartError`·`WorkspaceErrorKind`·`ResyncErrorKind`·`rpc::ErrorKind`·`acp::ErrorKind`·`InvalidKind`의 match는 와일드카드 없이 모든 갈래를 적는다. 그래서 갈래가 늘면 컴파일이 실패한다.
- 프로세스: 새 시험과 견본은 `ScriptBackend`와, 그것을 감싸 결과를 명시적으로 넣는 `ScriptResults`, 메모리 지식만 쓴다. 실제 에이전트·지식 통로·hilbench를 띄우지 않는다. 제품 코드의 파일 IO가 바뀌지 않아 백업 권한 맥락의 재실행은 하지 않았다(WU-10).

### 구현을 읽기 전에 정한 기대값(지시서 결정과 접점 2 문서 17절에서)

| 입력·상태 | 기대 | 근거 |
|---|---|---|
| 공유 선택이 TC·슬롯, 그 문서가 지금 프로젝트의 열린 CSV, 선택 stamp = 문서의 지금 stamp, Present | 그 범위로 capture한 칩 | 결정 2 |
| 행 선택, Checking, Missing, 다른 revision, 형식 문서·생성 CSV | 칩 없음, 이유. 행을 슬롯·TC로 바꾸지 않음 | 결정 2, 추측 금지 |
| 같은 문서에 범위 더하기·빼기 | 칩 하나를 새 항목 목록으로 다시 capture(그때의 revision). 같은 항목 두 번 없음. TC와 그 안의 슬롯의 겹침은 이유와 함께 | 결정 2 |
| 서로 다른 문서 | 8개까지. 넘으면 AttachmentLimit, 같은 문서는 DuplicateDocument. 칩마다 사용자 문서 이름·경로, 첨부 이름, revision, 범위, 떼기 | 결정 2 |
| 도구 상세 | 글(조각, 합치지 않음)·Other·diff(이전 글 또는 "새 파일", 새 글, "에이전트 보고 · 변경 제안 아님 · Studio가 적용하지 않음", Studio가 차이를 계산하지 않음)·Terminal("터미널 출력 제공 안 됨")·모르는 갈래("이 버전이 모르는 값")·locations(줄 없음은 "줄 제공 안 됨"). 필드마다 출처 사건. 없는 필드는 "제공 안 됨" | 결정 3, 17.8절 |
| 원문 보기 | 받은 글자 그대로(조각을 이으면 원문). 전송 사건은 원문 없음. 나누기는 render 밖 | 결정 4 |
| 사람 문구 | Rejection 모든 갈래의 Display, 설명 함수(턴 실패·준비·문서별 준비·수집·턴 응답). 원래 Display(TurnFailure 포함)는 그대로 | 결정 5 |
| 지식 상세 | 실행 파일, root, 기본 위치 여부, 프로필 description, 명령 수, 대역 또는 "제공 안 됨", 계약 ID, "연동 미검증". 지식이 바뀌면 그 사실 | 결정 6 |
| 키 | 새 앱 키 없음. `create`·`install_keymap` 꼴 그대로 | 결정 1·8 |

구현과 시험은 위와 맞는다. 다른 점은 "결함"과 관찰에 적는다.

### 읽은 것

- **범위 첨부**(`attachments.rs`)
  - `selected()`: 공유 선택의 문서 ID로 지금 프로젝트의 열린 CSV를 찾는다. 없고 형식 문서이면 FormatUndecided이고, 그 밖은 "현재 프로젝트의 열린 CSV가 아닙니다"다. 찾은 문서의 stamp에 `source_revision`이 있어도 FormatUndecided다.
  - `selected_item()`: 선택 stamp ≠ 문서 stamp, Checking, Missing, Row를 각각 이유와 함께 거절한다. TC·Slot의 값을 그대로 `ScopeItem`에 넣는다.
  - 같은 문서의 범위 추가·제거는 항목 목록을 만들어 `capture(OpenedSource::Csv, PromptScope::Selected(items))`로 칩을 바꾼다. 중복·TC/슬롯 겹침은 기존 칩을 두고 거절한다. 문서 전체 칩이 있으면 떼라고 안내한다. 마지막 범위를 빼면 칩을 없앤다. 새 첨부만 DuplicateDocument·한도를 검사한다.
  - 사용자 파일 이름·경로는 `AttachmentId`에 묶은 뷰 자료다. 에이전트의 첨부 이름(`document-N.csv`)과 모델은 그대로다. 보낸 글의 기록도 이 자료로 이름을 보인다. 찾지 못하면 "사용자 문서 경로 제공 안 됨"이다.
- **상세**(`details.rs`, `presentation.rs`)
  - 도구 카드에 "펼치기/접기" 행이 있고, 펼치면 같은 가상 목록에 상세 행이 붙는다. title·kind·status·content·locations마다 "출처 사건 · 원문 보기"이고, 필드가 없으면 "제공 안 됨 · 출처 사건 제공 안 됨"이다.
  - 원문 보기와 지식 상세는 목록 전체를 상세 행으로 바꾼다. "대화 기록으로"로 돌아가면 원래 단추에 포커스가 돌아간다. 행 준비(`prepare_view`)는 `background_spawn`이다.
  - `fragments`는 LF(포함) 또는 80 scalar마다 원문을 잘라 조각을 만든다. 조각을 이으면 원문과 같다(CR·탭·앞뒤 공백 보존).
- **턴 결과 행**: 턴 실패는 `TurnFailure::description`이다. 준비 실패·수집 실패는 `workspace_error_description`, 문서별 준비와 이전 첨부 정리는 `resync_error_description`, 턴 응답 오류는 `acp_error_description`이다.
- **모델 문구**(`types.rs`)
  - `Rejection`의 22갈래 Display가 모두 사람 문구다. Knowledge는 상태 문구와 `failure.description`이다.
  - 설명 함수는 첨부 번호·이름·TC·Sequence·size/limit·경로·OS 오류 번호·응답 원문(`message.raw()`)·회수 결과를 보존한다. 불투명한 RowId(`MissingRow`)는 글로 풀지 않고 "문서 색인에 해당하는 행"으로 설명한다.
  - `TurnFailure`·`PromptError` 등의 원래 Display는 바뀌지 않았다.
- **T113 경미 두 결함**: 시험이 `Row.choice.selectable`(단추의 disabled에 쓰는 값)과 "권한 · 확인 대기/과거 기록"을 단정한다.

### 변이 (df3617b 병합 트리에서 하나씩 적용하고 `cargo test --locked -j 2 -p hbs_view_conversation --lib`를, M8은 `-p hbs_project --test conversation_display`도 돌린 뒤 되돌렸다)

| # | 변이 | 결과 |
|---|---|---|
| M1 | `selected_item`의 stamp 비교를 지운다(다른 revision 허용) | 잡힘: `invalid_selection_states_never_become_a_scope` |
| M2 | TC와 그 안 슬롯의 겹침 검사를 끈다 | 잡힘: `selected_ranges_merge_recapture_remove_and_keep_names_in_sent_history` |
| M3 | 같은 문서의 다시 캡처가 칩을 바꾸지 않고 더한다 | 잡힘: 같은 시험 |
| M4 | 뷰의 첨부 한도 검사를 끈다 | 잡힘: `each_document_has_its_own_chip_and_limit_is_visible` |
| M5 | `fragments`가 마지막 조각을 버린다 | 잡힘: 9개(원문·도구·결과·권한 시험) |
| M6 | status의 출처 사건을 kind의 것으로 바꾼다 | 잡힘: `tool_details_preserve_contents_locations_and_each_fields_original_event` |
| M7 | 지식 상세에서 "지금 불러온 지식과 다름"을 늘 뺀다 | 잡힘: `knowledge_detail_uses_opening_snapshot_and_remembered_options_are_disabled` |
| M8 | `Rejection::QueueFull`의 Display를 Debug로 되돌린다 | 잡힘: 뷰 `enter_ime_queue_edit_delete_and_send_now_use_the_service`, 모델 `conversation_rejections_use_human_words_for_every_variant` |
| M9 | 보낸 글 기록의 범위를 늘 "문서 전체"로 | 잡힘: `selected_ranges_merge_…` |
| M10 | 사용자 문서 이름 자료를 모두 버린다 | 잡힘: 2개(`selected_ranges_merge_…`, `each_document_…`) |
| M11 | Checking 선택을 받아들인다 | 잡힘: `invalid_selection_states_…` |
| M12 | 입력란의 "범위는 안내입니다. 파일 전체가 붙으며…" 줄을 비운다 | **살아남음**(24개 통과). 관찰 1 |
| M13 | diff 머리에서 "변경 제안 아님 · Studio가 적용하지 않음"을 뺀다 | 잡힘: 2개 |
| M14 | 항상·미지 선택지를 고를 수 있게(T113 F1) | 잡힘: 2개 |
| M15 | 과거 권한 카드를 "확인 대기"로(T113 F2) | 잡힘: `permission_keys_target_first_pending_and_disable_remembered_unknown_choices` |
| M16 | 같은 범위 중복 검사를 끈다 | 잡힘: `selected_ranges_merge_…` |
| M17 | 입력란의 칩 라벨을 빈 글로 그린다(칩 자료는 그대로) | **살아남음**(24개 통과). F1 |

모두 컴파일되었고, 잡힌 것은 시험의 단정에서 실패했다. 각 변이 뒤 파일을 되돌렸다. 끝난 뒤 `git status --porcelain`이 비었고 트리 해시가 e6c576e 그대로다.

## 수용 기준 대조

| 기준 | 판정 | 근거 |
|---|---|---|
| 1 경계 | 확인됨 | 바뀐 경로, 매니페스트, lock, 접점 문서 한 줄, grep(위) |
| 2 범위 첨부 | 확인됨 | `selected_ranges_merge_…`(추가·중복·겹침·편집 뒤 다시 캡처·빼기·보낸 기록), `invalid_selection_states_…`(행·Missing·Checking·다른 stamp·형식 문서), `scripted_missing_tc_…`(없는 TC 99의 사람 문구). M1·M2·M3·M9·M11·M16. 없는 TC의 턴 결과는 `ScriptResults`로 명시적으로 넣었다. 대본 backend가 실제 범위 검사를 하지 않아서이며, 보고서와 README에 그렇게 적었다 |
| 3 여러 첨부 | 확인됨(시험 공백 하나) | `each_document_…`(8개, 9번째 거절, 떼기, 보낸 기록의 이름), `selected_ranges_merge_…`. 칩의 사용자 문서 이름은 칩 자료로만 확인한다. 그려지는지는 보지 않는다(F1, M17) |
| 4 도구 상세 | 확인됨 | `tool_details_…`: 글·image(Other)·diff 이전/새 글·새 파일·터미널·미지 갈래·줄 7/줄 제공 안 됨·필드별 출처 원문·없는 필드. M6·M13 |
| 5 원문 보기 | 확인됨 | `every_event_entry_…`: 다섯 진입점의 원문(앞 공백·탭·CRLF 포함)이 받은 글과 같다. 1만 줄 원문에서 만든 행 100개 미만, 전송 사건은 원문 없음. M5 |
| 6 사람 문구 | 확인됨 | 모델 시험 넷(`conversation_rejections_…`, `prompt_and_start_…`, `workspace_and_resync_…`, `turn_response_descriptions_…`). 기존 `TurnFailure` Display 단정(505~513줄)을 고치지 않고 통과했다. 뷰는 `scripted_missing_tc_…`와 `disconnect_after_cancel_…`에서 Debug 글자가 없다. M8 |
| 7 지식 상세 | 확인됨 | `knowledge_detail_…`: 항목들과 다시 불러온 뒤의 "지금 불러온 지식과 다름". M7 |
| 8 T113 경미 | 확인됨 | M14·M15가 잡혔다 |
| 9 키·비용 | 확인됨 | 새 시험의 흐름이 단추 포커스와 Enter·Space다. `lib.rs`의 `create`·`install_keymap`이 그대로다(diff는 `mod details;` 한 줄). 큰 diff·원문은 `background_spawn`에서 행으로 준비되고, 만든 행이 100개 미만이다(`large_diff_…`, `every_event_entry_…`) |
| 10 견본 | 확인됨 | 메뉴 장면 17개(새 넷: 범위와 여러 문서, 겹침·없는 TC, 도구 상세·원문, 지식 상세). 견본 시험 2개 통과(`test = true`) |
| 11 사용자 점검표 | 확인됨 | README의 15분 점검표 |
| 12 보고 | 확인됨 | 보고서에 첨부 조건·다시 캡처 규칙, 배치와 키, 문구 표, 모델 문구 표, 바뀐 단정(넷과 둘 더)과 이유, 시험 수와 시간, gate 시간이 있다 |

## 결함

차단·주요 없음.

F1 [경미] `crates/hbs_view_conversation/src/detail_tests.rs`(칩의 단정). 어긴 요구: 수용 기준 3("칩마다 사용자 문서 이름이 보인다"), TS-1.
   실패 방식: 입력란의 칩 라벨이 그려지지 않아도 시험이 모두 통과한다.
   - 변이 M17: `panel.rs`의 render에서 칩의 `TruncatedLabel`에 넘기는 글을 빈 글로 바꿨다. 칩 자료(`Chip.text`)는 그대로다. 그러면 화면의 칩에 사용자 문서 이름·경로·첨부 이름·revision·범위가 보이지 않는데도 24개가 통과한다.
   - 시험은 `p.chips[i].text`(준비한 값)만 본다. 그려진 칩은 보지 않는다. T115 r2 리뷰 F2와 같은 종류다.
   - 지금 코드는 칩 라벨을 그린다(읽어서 확인).

## 이전 결함의 상태

첫 회차라 없음.

## 지시서의 문제

1. **바뀌는 기존 단정의 목록이 모자랐다.** 문제 4는 T113 뷰 시험의 넷만 들고, 그 밖의 제약은 "T113 뷰 시험은 문제 4의 넷 밖의 단정을 바꾸지 않는다"고 했다. 그러나 둘이 더 수용 기준과 부딪쳤다. 개발자는 둘을 고치고 보고서의 "지시서와 다른 점"에 적었다.
   - `attachment_chip_keeps_snapshot_…`의 `attachments.len() == 1`: 같은 흐름의 "하나만 지원"(문제 4에 든 475줄) 바로 뒤의 단정이다. 서로 다른 두 번째 문서가 붙어야 하는 기준 3과 부딪친다. 2로 바뀌었다.
   - `disconnect_after_cancel_…`의 `contains("NoResponse")`: 턴 결과 행에 Debug 글자가 없어야 하는 기준 6과 부딪친다. "응답 없이 연결 종료" 포함과 "NoResponse" 없음으로 바뀌었다.
   둘 다 단정의 뜻(첨부 흐름, 취소됨이 아님)은 그대로다. 개발자의 결함으로 세지 않는다.
2. **필독의 절 번호.** 필독과 접점 줄이 공유 선택을 "9절"로 가리키지만, 공유 선택은 접점 2 문서 10.5절이다(9절은 MCP mock 실행 상태). 개발자는 문서와 `selection.rs`를 대조해 썼다고 보고했다.

관찰(결함 아님)
1. 변이 M12(입력란의 "범위는 안내입니다. 파일 전체가 붙으며 범위 밖 변경도 제안에 포함됩니다"를 비움)가 살아남는다. 수용 기준의 항목은 아니고 추측 금지의 내용이다. 지금 코드는 보인다.
2. `refresh_labels`는 서비스 게시마다(포그라운드) 표시 기록의 모든 사용자 항목과 대기 글을 훑는다. 표시 기록 한도(턴별 항목 256, 완료 턴 8) 안이라 작다. 사용자 문서 이름은 첫 발견 때 한 번만 찾는다.
3. 사용자 문서 이름은 첨부를 만들 때, 또는 그 뒤 처음 볼 때 그 문서 ID의 열린 문서에서 얻는다. 그 문서가 이미 닫혔으면 "사용자 문서 경로 제공 안 됨"이다. 지어내지 않는다.
4. 범위 첨부의 겹침·중복 거절은 뷰가 먼저 하고, 모델(`PromptError`)도 턴 시작에서 다시 검사한다. 두 검사가 같은 규칙이다(TC 번호 = 슬롯의 tc).

## 확인하지 못한 것과 이유

- 실제 창에서의 칩·상세·원문의 배치, 좁은 패널, 높은 DPI, 툴팁, 한글 IME 조합: 창 없는 시험으로는 볼 수 없다. README의 15분 점검표(사용자 확인 필요)다.
- 뷰 시험은 준비한 행(`texts()`, 표시 자료)을 보며 그려진 글자 자체는 보지 않는다(T113과 같은 꼴). 칩은 F1, 안내 줄은 관찰 1이다.
- 로그인된 벤더 에이전트의 실제 ACP 왕복, 실제 범위 검사·준비·수집 실패: 대본과 명시적으로 넣은 결과로만 확인했다. 연동 미검증이다.
- 실제 hilbench가 필요한 것: 이 작업에 없다.
- 측정하지 않은 성능 목표: 1만 행의 만든 행 수만 확인했다. 시간은 재지 않았다.

## gate 출력

main df3617b의 gate 사본으로 시험 병합 트리(e6c576e)를 검사했다. 맥락: PowerShell 도구에서 직접.

```text
hbstudio env OK: release: 1.98.1, host: x86_64-pc-windows-msvc, cwd=D:\hbstudio-wt\review
[gate] Brief=D:\hbstudio-wt\coord\tasks\T118-conversation-panel-2\brief.md; change-base=df3617b47ff7b6c6d345bbf080c4439e8e3b51b8
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc; tree=D:\hbstudio-wt\review
     Running tests\conversation_display.rs
test result: ok. 12 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.19s
     Running unittests src\lib.rs (hbs_view_conversation)
test result: ok. 24 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.99s
     Running unittests examples\conversation.rs
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.23s
     Running unittests src\main.rs (hbstudio)
test result: ok. 62 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 11.94s
     Running tests\region_focus.rs
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.03s
[gate] START dependencies
> cargo metadata --format-version 1 --all-features --locked
[gate] Architecture: 25 workspace modules; R1, R2, dependency directions and Zed sources PASS
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features
[gate] Metadata: 636 external packages before target filtering, not a checked-package count; publication restrictions cleared by exact Cargo IDs
licenses ok, sources ok
[gate] START paths
[gate] Paths: 15 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
gate_exit=0 seconds=384.2182836
```

시험 결과 묶음 148개, 통과 1,582, 실패 0, 무시 0. `Running` 줄의 실행 파일 경로는 줄였다.
