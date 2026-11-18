# T109 r1 보고
- Instruction-Rev: 13
- task: T109-conversation-display | round: 1 | status: done
- branch: task/T109-conversation-display | commit: 59b2d45f52b8a0bc4192145ede7ff1fab2767baf | gate: PASS

## 변경 요약

- `hbs_agent::acp`에 원문 Event를 함께 보유하는 표시 해석 타입을 추가했다. 글·생각·도구·plan·usage·notice를 읽으며, 미지 갈래와 알려진 갈래의 형태 오류를 구분한다. 원래 Event와 권한·취소 계약은 유지했다.
- `hbs_project::conversation`에서 뷰에 필요한 원래 타입을 다시 내보낸다. snapshot.display에 턴별 사용자 글·첨부, 합친 텍스트, 갱신된 도구 카드와 권한 결과, plan·notice·원문·턴 결과를 제공한다.
- 백그라운드에서 JSON 해석·증분 합치기·한도 처리를 수행한다. 원문 사건 128개와 별도로 표시 기록을 보관하며 잘림을 명시한다.
- 실제 프로세스 없이 원시 ACP JSON으로 열기·사건·권한·완료·끊김을 구동하는 ScriptBackend와 공유 fixture를 추가했다. 두 접점 문서에 새 절을 추가했다.

## 수용 기준별 근거

1. **경계**: 최종 gate paths PASS. 지시서 기준 커밋에서 브랜치를 만들었으며 허용 경로만 바꿨다. Cargo.toml 전부·Cargo.lock·hbs_project/src/lib.rs는 기준과 같다. hbs_project 접점 문서는 17.8절 추가만이며 기존 절 전체가 바이트 비교에서 유지됐다. hbs_agent 문서는 14절과 기존 원문 보존 절의 참조 한 줄만 추가했다.
2. **모델 이름만으로 사용**: `tests/conversation_display.rs::model_names_cover_launch_confirmation_capture_queue_controls_and_close`. LaunchService statuses/prepare, 확인 없는 open의 거절과 확인한 open, 전체/슬롯 capture, send, 대기열 edit/delete/send_now, allow_once·reject_once 결정, 항상·미지 선택지의 거절, cancel, close, 스냅샷 전체 필드 이름과 공개 결과를 확인한다. 새 시험 및 두 대화 fixture의 `hbs_agent|hbs_rpc` 검색 결과는 0건이다.
3. **해석**: `hbs_agent/tests/display.rs`의 다섯 시험. 14종 알려진 갈래(6종은 의도적으로 Raw(Known)), 미지 갈래, 텍스트/비텍스트, 도구 kind 10종·status 4종·미지 값, content/diff/terminal/미지 content, oldText null/빈 문자열, 패치의 생략/null/빈 목록, plan, usage 부재·원래 금액 토큰, notice 심각도, 필수 필드 누락·잘못된 타입·겹친 키와 경로를 확인한다. 각 입력의 원래 JSON-RPC 바이트도 대조한다.
4. **턴별 기록**: `streaming_merges_messages_tool_patches_permissions_and_last_plan`, `transcript_survives_raw_eviction_and_has_independent_visible_limits`. 세 조각의 순서, messageId 변경, 갱신 두 번 뒤 한 카드와 앞 필드 유지, 권한 자리, plan 마지막 값, 140조각 뒤 원문 12개가 밀려도 전체 글 유지, 바이트·항목 한도 잘림, 완료 8턴 및 forget 수명을 확인한다. `script_exposes_all_variants_invalid_usage_auth_stop_reasons_and_disconnect`는 다섯 정지 사유·미지 값, 취소 요청/완료와 응답 없는 끊김을 구분한다. `appending_shares_full_pages_and_unicode_trimming_preserves_valid_suffix`는 Arc 페이지 공유와 UTF-8 경계 잘림을 검증한다. `local_turn_failure_and_late_receipt_remain_on_the_completed_record`는 로컬 TurnFailure 및 늦은 결정이 원래 완료 턴에 남는 것을 검증한다.
5. **대본**: `fixtures/conversation_display.rs`의 Scene, UPDATES, INITIALIZATION/SESSION/AUTH_REQUIRED와 finish/permission/disconnect. 실제와 같은 wire 판독기를 지나 해석하며 대본 입력은 JSON이다. 새 시험은 프로세스·실제 위치·로그인 파일·장비·화면·sleep을 쓰지 않는다. 기존 Harness가 만든 target 아래 시험 자리만 쓰고 성공 후 기존 Drop으로 정리한다.
6. **기존 기능**: 기존 hbs_agent 시험과 hbs_project의 conversation 단위 시험, tests/conversation.rs·tests/agent_launch.rs를 수정하지 않았다. 공유 기존 fixture의 타입 이름과 begin_turn 연결만 맞췄다. 전체 gate에서 기존 시험이 통과한다. EVENT_LIMIT/TURN_LIMIT/ATTACHMENT_LIMIT 및 기존 취소 확인 판정은 바꾸지 않았다.
7. **문서·보고**: hbs_agent 14절 및 hbs_project 17.8절. 아래에 설계·한도·소비 순서·시험 수/시간·gate 출력을 남긴다.

## 설계 결정과 이유

### 타입 다시 내보내기

원래 타입의 정체성과 enum 경로를 유지하고 서로 같은 이름의 오류 타입 충돌을 피하려고 모듈 단위와 개별 이름을 함께 썼다. 새 wrapper는 없다.

- 모듈: `acp`, `agent`(원래 대화 모듈), `launch_line`, `rpc`.
- 직접 이름: `Attachment`, `AttachmentId`, `AttachmentScope`, `PromptScope`, `ScopeItem`, `PromptError`, `Proposal`, `ApplyError`, `ProposalFreshness`(원래 Freshness), `UnknownMarker`, `UnknownReason`, `IoFailure`, `WorkspaceError`, `WorkspaceErrorKind`, `CleanupError`, `Collection`, `CollectedDocument`, `DocumentResult`, `EntryKind`, `ExtraEntry`, `ExtraListing`, `Resync`, `ResyncError`, `ResyncErrorKind`, `ResyncedDocument`, `RetiredAttachment`. 열기 오류 안의 원래 지식 통로 타입 `SnapshotError`, `SnapshotErrorKind`, `LaunchArgsError`도 함께 내보낸다.
- 기존 `launch::Agent/LaunchDetails/LoginContext` 경로도 유지한다. acp 아래의 LaunchConfirmation/PermissionToken/Decision/Event/StopReason/Resolution 등, agent 아래 TurnReport/CloseReport/OpenError/Step 등, rpc 아래 Message/RawValue/EndReason 등은 원래 공개 타입이다.

### 표시 해석

기존 Event를 바꾸지 않고 `DisplayEvent { event: Arc<Event>, content: DisplayContent }`를 추가했다. content는 Chunk/ToolCall/Plan/Usage/Notice/Raw/Malformed/Event다. Malformed는 기존 Invalid의 필드 경로·원인과 원문을 함께 보유한다. 모르는 값은 Unknown 또는 원문이고 부재를 임의의 종류·상태·0으로 채우지 않는다. 사용량 금액은 원래 JSON 숫자 토큰으로 남긴다.

| 표시 타입 | 제공 값과 부재·오류 처리 |
|---|---|
| `MessageChunk` / `ContentBlock` | User/Agent/Thought, 선택적 message_id, Text 또는 Other(kind, raw) |
| `ToolCall` | 필수 id, is_update, 선택적 title/kind/status/content/locations. 패치에서 생략/null은 None, 빈 목록은 Some(empty) |
| `ToolKind` / `ToolStatus` | 알려진 10종/4종 및 Unknown(원문 글) |
| `ToolContent` / `OldText` | Content, Diff(path, old_text, new_text), Terminal(id), Unknown. oldText null은 NewFile |
| `ToolLocation` | path와 선택적 line |
| `PlanEntry` | content/priority/status의 원문 글 |
| `Usage` / `Cost` | 필수 used/size, 선택적 cost. 금액은 RawValue 숫자 토큰과 currency |
| `Notice` / `Severity` | 필수 title/severity, 선택적 description. Info/Warning/Error/Unknown |
| `DisplayContent::Raw` | 해석하지 않은 알려진 갈래 또는 미래 갈래와 원문 |
| `DisplayContent::Malformed` | 필수 필드 누락·타입·겹친 키 등의 Invalid 경로/원인과 원문 |
| `DisplayContent::Event` | 기존 비-update 사건의 타입과 원문 |

ACP 필드명과 JSON 판독은 wire 하위에 집중했다. 기존 Events와 ReplayDecoder가 update_event를 공유하고, 원래 initialization/session/turn/permission 판독기를 재사용한다. 명령 선택·모드·설정·세션 정보·compaction의 여섯 갈래는 현재 뷰 범위가 아니므로 Raw(Known)이며 내부 의미를 추정하지 않는다.

추가 확인 근거는 ACP v1 발췌 4.1·4.2·5·5.1 및 공식 [prompt-turn](https://agentclientprotocol.com/protocol/v1/prompt-turn), [agent-plan](https://agentclientprotocol.com/protocol/v1/agent-plan), [schema](https://agentclientprotocol.com/protocol/v1/schema)다(2026-11-18). 코드를 가져오지 않고 필드와 값의 규격을 확인했다.

### 기록과 비용

원문 사건 배열에서 대화를 재구성하지 않는다. 별도 Transcript를 수신 때 한 번씩 증분 갱신한다. 텍스트는 최대 4096바이트 UTF-8 페이지로 이어 붙이고, 이미 채워진 페이지의 Arc를 공유한다. 현재 항목 및 고정 상한의 Arc 목록만 복사하므로 긴 글 전체를 매 조각마다 다시 만들지 않는다. 도구와 plan은 고정 256항목 안에서 찾아 같은 자리에 갱신한다. 사용자 글과 active 설정은 같은 잠금에서 게시하여 시작 순서를 보존한다.

도구 필드마다 value와 source를 묶어서 빠진 패치 필드는 이전 값·근거를 유지한다. 권한은 해당 카드에 원래 요청·처리·결정 쓰기·취소 응답을 둔다. 현재 조작 가능 여부는 기존 active.pending_permissions가 기준이며 과거 AwaitingDecision을 새 권한으로 취급하지 않는다. 턴 결과는 원래 보고서/오류를 공유한다. 제어 자료가 없는 결과의 cancellation은 None이다.

거절 선택지가 없어 자동 취소한 사건의 Cancellation도 모든 해당 카드에 연결한다. `automatic_cancellation_updates_every_affected_permission_card` 회귀 시험으로 앞선 카드와 새 카드에 각 cancelled 쓰기 결과가 남는 것을 확인한다. 이 보완과 열기 오류 내부 타입 재노출을 포함한 최종 트리로 gate를 다시 통과시켰다.

사건 해석·기록 갱신·완료 수명 정리·재열기의 오래된 표시 값 해제는 백그라운드다. sampler가 준비된 Arc를 복사해 전달하며 foreground는 교체·알림·요청 전송을 한다. 오래된 게시 값과 forget으로 제거한 값의 해제도 백그라운드로 보낸다.

### 한도 숫자와 근거

| 대상 | 한도 | 근거·표시 |
|---|---|---|
| 표시 기록 | 턴별 및 턴 밖 각각 데이터 항목 256개 + 잘림 안내 1개 | 원문 128개보다 긴 대화를 유지하되 UI 목록·탐색 비용을 고정 상한 안에 둠 |
| 표시 payload 계산량 | 각각 2 MiB | 기존 전송 프레임 256 KiB보다 충분히 큰 합친 글을 보관하면서 최근 8턴의 메모리 증가를 제한 |
| 텍스트 페이지 | 4096 UTF-8 바이트 | 꼬리 페이지 복사를 고정 크기로 제한. 전체 문자열을 매번 복사하지 않음 |
| 카드 권한 이력 | 최근 8개 | 기존 미결정 권한 상한과 같은 규모. 밀린 권한 수를 표시 |
| 완료 턴 | 최근 8개 | 기존 CompletedTurn 수명과 함께 정리. forget_turn도 함께 적용 |

payload 계산은 텍스트·ID·첨부 이름/선택 목록·원문 메시지 길이다. 카드 필드의 같은 원문을 각각 계산하면 보수적으로 중복 계산한다. 전송 사건은 256 KiB로 계산한다. 실제 힙 할당량의 정확한 측정치는 아니며 파싱 객체/할당 오버헤드는 별도다. Result는 기존 report/control 수명과 공유한다. 한도 초과는 앞 항목 제거 또는 UTF-8 경계의 앞 텍스트 잘림이며 `Truncated { items, bytes, permissions }`를 맨 앞에 남긴다. 조용히 자르지 않는다.

## gate 출력

```text
Running tests\display.rs (target\debug\deps\display-0141e3310d32f3ab.exe)
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s

Running unittests src\lib.rs (target\debug\deps\hbs_project-9495915fbec56280.exe)
test result: ok. 260 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 24.71s

Running tests\conversation_display.rs (target\debug\deps\conversation_display-9dbd9fc596e0ab9a.exe)
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.18s

[gate] START dependencies
> cargo metadata --format-version 1 --all-features --locked
[gate] Architecture: 22 workspace modules; R1, R2, dependency directions and Zed sources PASS
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features
[gate] Metadata: 636 external packages before target filtering, not a checked-package count; publication restrictions cleared by exact Cargo IDs
> cargo deny --manifest-path D:\hbstudio-wt\dev-a\Cargo.toml --metadata-path D:\hbstudio-wt\dev-a\target\gate-dependencies-3234c858d36c4c21b019dd80d557d903.json --workspace --all-features --locked --target x86_64-pc-windows-msvc --config D:\hbstudio-wt\dev-a\deny.toml check licenses sources
licenses ok, sources ok
[gate] START paths
[gate] Paths: 17 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
```

시험 수와 시간: 새 시험은 총 12개(표시 해석 5개, 모델 소비자 4개, 기록 단위 3개)다. hbs_project 단위 시험 260개에는 새 단위 시험 3개가 포함된다. 각 묶음의 실제 실행 시간은 위 출력에 남겼다. 아래 시간은 테스트 빌드 시간과 최종 전체 gate의 벽시계 시간(초)이다.

```text
Finished `test` profile [unoptimized + debuginfo] target(s) in 5m 36s
exit=0; seconds=758.4186038
```

중간 검증에서는 rustfmt 불일치, transcript 한도 처리의 빌림 충돌, collapsible_if 경고를 고쳤다. 중간 gate가 구 라이브러리를 빌드한 뒤 후속 API 변경이 들어간 시험을 컴파일하여 CancelState/as_ref 오류가 난 실행도 있었다. 최종 gate는 변경을 멈춘 동일 트리에서 다시 실행했다. 중간 실패의 마지막 출력은 다음과 같다.

```text
[gate] FAIL [format]: cargo failed (exit 1)
error[E0502]: cannot borrow `self.items` as immutable because it is also borrowed as mutable
[gate] FAIL [clippy]: cargo failed (exit 101)
error: this `if` statement can be collapsed
[gate] FAIL [clippy]: cargo failed (exit 101)
error[E0599]: no method named `as_ref` found for enum `hbs_project::conversation::CancelState` in the current scope
[gate] FAIL [tests]: cargo failed (exit 101)
```

## 접점

- 접점 9: hbs_agent 문서 14절, `acp::DisplayEvent`와 표시 타입·ReplayDecoder.
- 접점 2: hbs_project 문서 17.8절, 타입 재노출·snapshot.display·ScriptBackend/Control.
- UI가 재사용할 fixture: `crates/hbs_project/fixtures/conversation_display.rs`. `#[path]`로 포함할 수 있으며 IO 크레이트 직접 참조가 없다.
- AI-1c 소비 순서: 기존 LaunchService 준비 → 사용자 확인 뒤 open → 서비스 관찰과 snapshot.display의 턴·항목 표시 → 기존 Draft/capture/send·대기열 조작 → active.pending_permissions 기준으로 decide → cancel의 요청/확인 구분 → close 및 원래 CloseReport 확인. 표시 텍스트는 TextPages의 준비된 페이지를 순서대로 읽는다. 원문을 다시 해석하거나 전체 메시지를 render마다 합치지 않는다.

## 지시서와 다른 점, 남은 것

수정 범위·의존·기존 기능 계약을 바꾼 사항은 없다. 화면·입력 위젯·조립·모델 선택·변경 제안 검토는 지시서대로 범위 밖이다. 외관과 실제 키 입력은 사용자 확인 대상이며 이번 작업에서 검증하지 않았다. 대본 backend는 일회 입력 채널이므로 새 세션 장면은 새 backend/service로 만든다. 정책/전송/파일 IO를 재현하는 대역으로 사용하지 않는다.

## 의존성과 lock 변경, 가져온 코드의 출처와 라이선스

의존성과 lock 변경 없음. 외부 코드를 가져오지 않았다. 공개 ACP v1 문서에서 필드·값 규격을 확인했고 출처를 접점 문서에 남겼다. GPL 코드 열람·복사 없음.

## "연동 미검증"으로 둔 가정

실제 에이전트·MCP 상속 차단·권한 통제·로그인·실제 장비는 검증하지 않았다. 기존 연동 미검증 표시와 확인 계약을 유지한다. 모의 쓰기 성공/NotNeeded 닫기는 대본 장면이며 실제 프로세스 회수나 파일 정리의 증거가 아니다. hilbench에 관한 새로운 동작 가정이나 가정 목록 추가 제안은 없다.

## 매니저에게 요청

접점 9의 14절과 접점 2의 17.8절 및 fixture를 AI-1c의 사용 표면으로 리뷰해 확정해 주십시오. 추가 의존성·경로 확장 요청은 없다.

## 사용자 지시

> [dev-a] T109 r1: D:\hbstudio-wt\coord\tasks\T109-conversation-display\brief.md를 읽고 수행
