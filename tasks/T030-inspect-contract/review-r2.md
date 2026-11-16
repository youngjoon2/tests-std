# T030 r2 리뷰
- task: T030-inspect-contract | round: 2 | reviewed_commit: 74ca1fcdd351b9c63f9a4f0d315d4e8414e93564
- main_at_review: 7c92054636ad3c4aeb49b2d2d1d34e8a148558d8 | merge_tree: affb6531110d95f5d9d98ad9a796ce048496a047 | conflict: 없음
- gate_on_merge: PASS | verdict: 수정 필요 (주요 1)
- reviewer: reviewer-hbstudio-2 (review worktree `D:\hbstudio-wt\review-2`)
- 대상: 기준 194c6f1 위의 두 커밋 전체(2bc6965, 74ca1fc). r1(bea45d4)은 리뷰하지 않았으므로 이 작업의 첫 리뷰다. 지시서는 `brief.md`, 수정 전달은 `fix-r2.md`다.
- main은 리뷰 중에 c7044fc로 움직였다(T035 병합과 접점 7 문서 커밋. 겹치는 경로 없음). 시험 병합과 gate는 이미 7c92054 위에서 했으므로 매니저의 안내대로 그 위에서 판정한다.

대역 상대 계약 시험이다. 실제 hilbench로 확인한 것이 아니다(연동 미검증, TS-10).

## 수행한 검증

1. **시험 병합과 gate**
   - review worktree는 깨끗했다. 시작 전 여유 commit은 11.3 GiB였다.
   - `switch --detach 7c92054`, `merge --no-ff --no-edit 74ca1fc`를 했다. 충돌은 없다. 시험 병합 커밋은 `71c5762`, 트리는 `affb6531`이다.
   - gate는 main의 사본으로 돌렸다(`-ChangeBase 7c92054…`). 같은 PowerShell 호출 안에서 `D:\hbstudio\ops\env.ps1`을 먼저 돌렸다.
   - 실행 맥락은 PowerShell 직접 실행이다(High 무결성, 백업·복원 권한 Disabled).
   - 결과: PASS, exit 0. 통과한 시험은 378개다. 시간은 08:04:44~08:07:31(168초)이다.
   - 대역 패키지의 시험 시간: `cli` 39.66초, `contract` 25.55초, `inspect_contract` 8.58초, `mcp` 17.48초, `main` 0초. 합은 91.27초다.
   - 끝난 뒤 실행 파일이 이 worktree 아래인 프로세스는 0개였다. 이 작업의 시험 폴더(`target\검사 계약 시험 …`)도 0개였다.
2. **바뀐 경로**(`diff --stat 7c92054...74ca1fc`): 6개. `Cargo.lock`(대역 항목의 `futures` 한 줄), 대역의 `Cargo.toml`(`[dev-dependencies]`의 `futures` 한 줄), `README.md`, `src/mcp_responses.rs`, `tests/inspect_contract.rs`(새 파일), `tests/mcp.rs`. 모두 수정 가능 경로 안이다. 보호 경로 둘은 허용된 꼴 그대로다. 일반 의존과 build 의존은 바뀌지 않았다.
3. **두 커밋의 나뉨**
   - 2bc6965(rebase한 r1)의 diff와 원래 r1 bea45d4의 diff를 견줬다. 다른 것은 `Cargo.lock` 조각의 index와 줄 위치뿐이다. "r1을 그대로 옮겼다"는 보고가 맞다.
   - 74ca1fc 혼자 바꾼 것은 `tests/inspect_contract.rs` 하나다(169줄 더함, 93줄 뺌). 수정 전달 결정 1의 세 가지(이름, 결과가 드러나는 자리, 준비의 근거)와 결정 3(정상의 job 셋이 도구 없음)뿐이다. 검사 응답의 해석에 대한 기대는 바뀌지 않았다.
4. **구현을 읽기 전에 문서에서 계산한 기대값**
   - 근거는 가정 행 HC-196·HC-200·HC-207~HC-212·HC-216, 접점 7 문서 4절·9.1~9.6절·10.1절·10.6절(T036 병합본), 대역 README "MCP 검사 서버", 접점 10 문서의 T026 조사표(C2, C4)다.
   - 준비의 근거: 9.5절 목록(문서 명시 12, 가정 14)과 10.6절 목록(문서 명시 18, 가정 25)의 합집합을 직접 셌다. 문서 명시 23과 가정 28로 51개다. 문서 명시의 HC 번호가 모두 가정보다 작으므로 HC ID 순서는 두 목록을 이은 순서와 같다. 시험의 `SESSION_DOCUMENTED`·`SESSION_ASSUMED`와 하나씩 같다.
   - 검사 응답과 검사 호출의 `Unavailable` 근거는 9.5절 목록 26개 그대로다.
   - 시나리오마다 계산한 기대는 아래 "수용 기준 대조" 4번의 표와 같다. 시험의 기대와 모두 맞는다.
5. **ping의 두 호출이 결정적인지**(수용 기준 9)
   - 접점 10에서 요청(`request`)과 답(`respond`)은 같은 `Writer`의 `push`로 나간다(`crates/hbs_rpc/src/rpc.rs` 311·348행). 쓰기 큐는 하나다.
   - 서버의 ping에 대한 답은 `McpEvents`를 poll할 때 만들어진다(`crates/hbs_rpc/src/mcp/mod.rs` 392행의 `server_reply`).
   - 시험은 사건을 poll하기 전에 `inspect`를 두 번 부른다. 그래서 두 `tools/call`은 ping 답보다 먼저 큐에 들어간다. 스레드 순서와 무관하다.
6. **사건의 Debug 글자로 거르는 자리**
   - 시험은 공개 Debug의 접두사로 stderr(`Transport(Stderr(`)와 stdout 메시지(`Transport(Message(`)를 거른다. 지금 접점 10의 `McpEvent::Transport(Event)`, `Event::{Message, Stderr, Fault, Ended}`와 맞다.
   - stderr 추출이 헛돌지 않는다는 것은 `mcp-unknown-scenario`의 진단 확인이 매번 보인다(추출이 틀리면 그 행이 실패한다).
7. **변이**: 아래 "변이" 절. 한 번에 cargo 하나, 계약 시험만 돌렸다. 실행기는 시간 상한 240초를 두고, 넘으면 자기가 띄운 cargo의 트리만 PID로 끝낸다.
8. **실행 맥락 둘(WU-10)**
   - 시험 코드가 파일을 복사하고 쓰고 지운다. 그래서 백업 권한이 켜진 맥락에서도 대역 패키지의 두 시험(`inspect_contract`, `mcp`)을 한 번 더 돌렸다.
   - 그 맥락은 Git Bash를 거쳐 띄운 PowerShell이다. `whoami /priv`에서 SeBackupPrivilege와 SeRestorePrivilege가 "사용"이었다.
   - 결과는 PowerShell 직접 실행과 같다: `inspect_contract` 2개 통과(5.38초), `mcp` 6개 통과(5.50초).
   - 판정은 PowerShell 직접 실행의 gate로 한다.
9. **의존 트리**(수용 기준 14)
   - `cargo tree --locked -p hbs_hilbench_double -e normal`: `serde_json v1.0.154` 하나와 그 아래(`itoa`, `memchr`, `serde_core`, `zmij`)뿐이다.
   - `-e dev --depth 1`: `futures v0.3.31`, `hbs_catalog`, `hbs_hilbench`, `serde_json`.
   - `-e build --depth 1`: 없음.
   - 보고서의 출력과 같다.
10. **gate 로그의 한 줄**: 아래 출력의 clippy 단계에 있는 `powershell : Checking hbs_hilbench_double …`과 `NativeCommandError`는 이 리뷰의 실행 방식에서 생긴 것이다. 이 리뷰가 cargo의 stderr를 `*>`로 파일에 모았고, PowerShell 5.1이 그 줄을 오류 기록으로 감쌌다. gate의 실패가 아니다(그 단계 뒤에 `Finished`, 마지막에 `PASS`와 exit 0).

## 변이

대상 시험은 `cargo test -p hbs_hilbench_double --test inspect_contract`다(D10만 `--test mcp`). 대역 쪽(D)은 "대역이 행과 다르게 옮김", 해석기 쪽(I)은 "해석기가 행과 다르게 읽음"이다. 이 작업의 목적(두 사람이 따로 옮긴 결과의 어긋남을 찾는 것)이 시험으로 서는지를 본다.

| # | 쪽 | 바꾼 것 | 결과 | 실패한 행 |
|---|---|---|---|---|
| D1 | 대역 | 위치 객체의 `tc`를 문자열 `"007"`에서 정수 `7`로 | 잡힘 | `normal` 외 6개 |
| D2 | 대역 | `mcp-no-truncated`에도 `truncated:false`를 냄 | 잡힘 | `mcp-no-truncated` |
| D3 | 대역 | `mcp-duplicate-properties`의 `path`를 한 번만 씀 | 잡힘 | `mcp-duplicate-properties` |
| D4 | 대역 | `mcp-tool-error`에서 `isError:true`를 뺌 | 잡힘 | `mcp-tool-error` |
| D5 | 대역 | 초기화 거절의 code `-32602`를 `-32600`으로 | 잡힘 | `mcp-init-error` |
| D6 | 대역 | ping 보류 중의 둘째 호출을 거절하지 않고 보류한 호출을 덮어씀 | 잡힘(7초) | `mcp-ping` |
| D7 | 대역 | ping 답을 받은 뒤에도 보류한 결과를 내지 않음 | **끝나지 않음**(240초에 끊음) | 관찰 1 |
| D8 | 대역 | `mcp-exit`의 종료 코드 17을 0으로 | 잡힘 | `mcp-exit` |
| D9 | 대역 | `command_samples`의 값 | 잡힘 | `normal` 외 7개 |
| D10 | 대역 | `mcp-duplicate-envelope`의 둘째 `ok`를 안쪽 객체로 옮김(`"ok":` 글자 수는 그대로 둘) | 잡힘(`--test mcp`) | `each_injection_uses_one_process_with_its_own_ordered_session` |
| I1 | 해석기 | `isError:true`와 유효한 `ok:false`를 `Envelope`로 읽음 | 잡힘 | `mcp-tool-error` |
| I2 | 해석기 | `truncated`가 없을 때 `NotTruncated` | 잡힘 | `mcp-no-truncated` |
| I3 | 해석기 | 송신 경로에서 역슬래시를 그대로 둠 | 잡힘 | 검사를 보내는 24개 행 |
| I4 | 해석기 | 준비의 근거를 검사 목록만으로 | 잡힘 | 30개 행 모두와 실행 파일 거절 시험 |
| I5 | 해석기 | 목록의 첫 도구를 이름과 무관하게 후보로 | 잡힘 | `normal`, `mcp-extra-tool` |
| I6 | 해석기 | 모르는 `required` 키를 무시 | 잡힘 | `mcp-extra-required` |
| I7 | 해석기 | 문자열 `tc`의 인용을 풀지 않음 | 잡힘 | `normal` 외 6개 |
| I8 | 해석기 | 네 기능이 모두 사용 불가면 준비 도중 stdin을 닫음(준비 상태는 둠) | **살아남음**(통과, 23초) | F1 |

18개 가운데 16개가 실패로 잡혔다. D7은 끝나지 않았고(관찰 1), I8은 통과했다(F1). 모든 변이 뒤에 원래 파일로 되돌렸고, worktree는 깨끗하다. D7을 끊은 뒤 남은 그 시나리오의 시험 폴더 하나는 지웠다. 그 밖에 남은 프로세스와 폴더는 0개다.

탐침 P1(F1의 확인): I8을 건 상태에서 시험을 임시로 고쳐, `mcp-no-tools`에서 명시적 닫기 전에 사건 스트림을 끝까지 읽게 했다. 스트림은 `Transport(Ended(StdoutClosed))` 하나로 끝났다. 그때 `ready()`는 있었고 `end_reason()`은 `Some(StdoutClosed)`였다. 탐침 뒤 시험 파일과 변이를 되돌렸다.

## 수용 기준 대조

| 기준 | 판정 | 근거 |
|---|---|---|
| 1 띄우기 | 충족 | `Double::new`: `target\검사 계약 시험 <pid> <n>\` 아래 시나리오 이름의 사본, 작업 폴더 `작업 폴더 w`, 검사 파일 `가짜 검사 파일.csv`. `request()`가 네 argv, CWD, `Cooperative`를 단정한다 |
| 2 정상 | 충족 | 개정 `2025-11-25`, 도구 원문(이름과 `inputSchema`), 오류 둘의 순서·위치·원문, `row_reference()`의 `"007"`·`"3"`, `NotTruncated`, `command_samples` 원문, `LimitedStatic`·`NotProvided`, 송신 경로(역슬래시만 슬래시), 근거 26·51, stderr 비어 있음, 같은 사본의 capabilities `scenario: "normal"`. 변이 D1·D9·I3·I4·I7이 잡힌다 |
| 3 닫기 | 충족 | `close()` 뒤 exit 0(모든 정상 종료 행), 사건을 EOF까지 비운 뒤 stderr 확인. 강제 종료 없음 |
| 4 시나리오별 기대 | 충족 | 아래 표 |
| 5 겹친 키의 두 층 | 충족 | 결과 객체·content 원소는 `Mcp(InvalidResult { kind: DuplicateKey { key }, field })`(`result`, `result.content[0]`. 접점 10 문서 C2·C4), envelope·data는 `Invalid(Shape { DuplicateKey })`(`$`, `$.data`), properties는 준비 뒤 검사만 `Unavailable(Shape(DuplicateKey path))`. 세 꼴을 서로 다른 갈래로 단정한다. 변이 D3이 잡힌다 |
| 6 경로 거절 | 충족 | 상대, `..`, 접두사만 같은 형제(`작업 폴더 w2`), 다른 드라이브가 각각 `File(Relative)`·`File(OutsideWorkspace)`. 근거 26, `requested_path`. 이어서 같은 세션의 정상 검사가 `Inspection` |
| 7 실행 파일 | 충족 | `None`과 빈 경로는 `SessionRequest::new`의 `MissingExecutable`. 상대, 없는 파일, `.cmd`는 `connect`의 `Execution`(`RelativeExecutable`·`MissingExecutable`·`ScriptShim`)과 원래 경로. `.cmd`는 쓰기만 하고 실행되지 않는다 |
| 8 모르는 이름 | 충족 | 준비 `Unavailable(Mcp(NoResponse))`, stdout 메시지 사건 없음, stderr에 실행 파일의 debug 표기, exit 64 |
| 9 ping 중 둘째 호출 | 충족 | 둘째 `Rejected { operation: CallTool }`와 원문 `"code":-32002`, 첫째 `Inspection`, 서버 ping 사건 하나와 `reply: Ok(())`. 결정성은 "수행한 검증" 5. 변이 D6이 잡힌다 |
| 10 같은 객체 | 충족 | `tests/mcp.rs`의 `raw_field_values`: 문법을 검증한 뒤 문자열·중첩을 가려 직접 멤버만 나눈다. 다섯 시나리오 모두 같은 객체의 직접 멤버로 확인한다. 순수 시험 `raw_member_checks_distinguish_nested_objects_and_array_elements`가 다른 객체·다른 원소·escape를 고정한다. 변이 D10 |
| 11 어긋남 표 | 충족 | "없음". 이 리뷰도 30개 행에서 해석기와 대역의 어긋남을 찾지 못했다(문서에서 계산한 기대와 둘 다 맞다) |
| 12 남은 것과 시간 | 충족 | 보고서의 프로세스 수(계약 시험 31개 = MCP 30 + CLI 1, `mcp.rs` 44개)는 코드와 맞다. 이 리뷰의 gate 뒤 남은 프로세스와 시험 폴더는 0개 |
| 13 머리 문장 | 충족 | 보고서 8행, `inspect_contract.rs` 1행, `tests/mcp.rs` 1행 |
| 14 의존 | 충족 | gate의 개발 전용 검사 PASS. 의존 트리는 "수행한 검증" 9 |
| 수정 전달 결정 1 | 충족 | 이름, 결과가 드러나는 자리, 준비의 근거만 옮겼다("수행한 검증" 3) |
| 수정 전달 결정 2 | **미충족(F1)** | "준비는 성공하고 검사만 사용 불가"와 "검사 호출이 나가지 않음"은 충족한다. "도구가 하나도 없는 시나리오에서 대역이 끝나는 것은 세션을 닫은 뒤"의 확인이 그 회귀를 잡지 못한다 |
| 수정 전달 결정 3 | 충족 | `normal`에서 시작·조회·취소가 각각 `Err(ToolAbsent)` |
| 수정 전달 결정 4 | 충족 | r2 커밋은 대역의 `src`와 README를 바꾸지 않았다 |

수용 기준 4의 표(문서에서 계산한 기대 = 시험의 기대)

| 시나리오 | 준비 | 검사 | 근거 |
|---|---|---|---|
| `normal` | `SessionReady`, 검사 도구 원문, 시작·조회·취소 `ToolAbsent` | `Inspection`(기준 2) | HC-209·211·216, 9.2·9.3, README, 수정 전달 결정 3 |
| `mcp-no-tools` | `SessionReady`, `inspect: Err(ToolAbsent)` | 보내기 전 `Unavailable(ToolAbsent)`, 빈 목록 원문. 닫기 전에는 끝나지 않음, 닫은 뒤 exit 0 | HC-209, 9.2, 10.1, 결정 2 |
| `mcp-no-path` | 같음, `ArgumentAbsent("path")` | 같은 이유의 `Unavailable` | HC-209, 10.1 |
| `mcp-extra-required` | 같음, `UnsupportedRequired(["placeholder-required"])` | 같은 이유의 `Unavailable` | HC-209, Q-53, 10.1 |
| `mcp-duplicate-properties` | 같음, `Shape(DuplicateKey path)` | 같은 이유의 `Unavailable`, 발췌는 properties 원문 | 9.2, 10.1, FB-9 |
| `mcp-extra-tool` | `SessionReady`, 목록 둘 | 정상과 같은 `Inspection` | HC-209 |
| `mcp-non-text`, `mcp-two-content` | `SessionReady` | `Invalid(Shape(ExpectedSingleText))` | HC-207, 9.3 |
| `mcp-tool-error` | `SessionReady` | `ToolFailure { Err(Envelope { code, message }) }`, 원문과 같은 값 | HC-207, 9.3 |
| `mcp-tool-error-text` | `SessionReady` | `ToolFailure { Err(InvalidJson) }`, `Invalid`가 아님 | HC-207, 9.3 |
| `mcp-busy`, `mcp-unknown-error` | `SessionReady` | `Envelope { code, message }`, `busy`와 모르는 code 원문 | HC-208·200·103·107 |
| `mcp-schema-2` | `SessionReady` | `Invalid(UnknownSchema)`, 발췌 `2` | HC-208·200, 4절 |
| `mcp-duplicate-envelope`, `mcp-duplicate-data` | `SessionReady` | `Invalid(Shape(DuplicateKey ok / errors))`, 경로 `$` / `$.data` | HC-208, HC-196 ⑦, 9.3 |
| `mcp-duplicate-result`, `mcp-duplicate-content` | `SessionReady` | `Mcp(InvalidResult(DuplicateKey isError / text))` | `interfaces.md` 4.10, HC-207, 접점 10 C2·C4 |
| `mcp-null` | `SessionReady` | `Invalid(Shape(Null))`, `$.data.truncated` | HC-196 ④ |
| `mcp-extra-keys` | `SessionReady` | `Inspection` | HC-196 ⑤ |
| `mcp-no-message` | `SessionReady` | `Inspection`, `message` 없는 Location과 원문 | HC-211, 9.3 |
| `mcp-location-type` | `SessionReady` | `Invalid(Shape(ExpectedStringOrInteger))`, `$.data.errors[1].tc`, 원소 앞 512바이트 | HC-211, HC-196 ④, 9.3 |
| `mcp-truncated` / `mcp-no-truncated` | `SessionReady` | `Truncated` / `Unknown` | HC-211, 9.3 |
| `mcp-empty-errors` | `SessionReady` | 빈 목록의 `Inspection`, 성격은 그대로 | HC-211, HC-086, 9.6 |
| `mcp-ping` | `SessionReady` | `Inspection`(기준 9) | HC-193, 9.1 |
| `mcp-silent` | `SessionReady` | stdin을 닫으면 `Mcp(NoResponse)`, exit 0 | 9.1, README |
| `mcp-exit` | `SessionReady` | `Mcp(NoResponse)`, exit 17 | 9.1, README |
| `mcp-rpc-error` | `SessionReady` | `Mcp(Rejected { CallTool })`, 원문 `-32000` | 9.3, 접점 10 |
| `mcp-init-error` | `Unavailable(Mcp(Rejected { Initialize }))`, 원문 `-32602`, 목록 없음, 근거 51 | 부르지 않음 | HC-163, 9.2 |
| `mcp-unknown-scenario` | `Unavailable(Mcp(NoResponse))`, 근거 51 | 부르지 않음 | 기준 8, README |

매니저가 물은 것

1. **기대값의 원천(TS-5).** 시험의 기대는 위 표와 같고, 문서와 README에서 나온다. 해석기의 wire 모듈, fixture, 내부 타입을 쓰지 않는다(공개 표면과 대역 실행 파일만). 값이 README에 없는 것(도구 실패와 busy의 message, 모르는 code)은 "받은 원문과 같다"는 문서의 성질로 단정한다. 해석기의 출력을 기대값으로 옮겨 적은 자리는 찾지 못했다. 예외 하나는 관찰 2다(오류 경로의 철자).
2. **어긋날 자리 넷**
   - 도구 쪽 넷: 준비 성공, `ready.inspect`의 `Err`, 검사 호출의 보내기 전 `Unavailable`(근거 26, 요청 경로, 목록 전체)은 반영됐다. 하지만 "대역이 끝나는 것은 닫은 뒤"의 확인은 실제 회귀를 잡지 못한다(F1).
   - 준비 단계의 근거: 합집합 51개(위 4번). 준비 성공(`SessionReady`), 준비 실패(`mcp-init-error`, `mcp-unknown-scenario`), 요청과 실행 전 거절에 모두 적용된다.
   - 정상의 시작·조회·취소: 각각 `Err(ToolAbsent)`.
   - 나머지 시나리오: 이름만 바뀌었다. 74ca1fc가 `assert_inspection`과 `assert_outcome`을 바꾸지 않았다.
3. **겹친 키의 두 층**: 기준 5. 새 시나리오 `mcp-duplicate-properties`는 README 표와 `SCENARIOS`(대역), `tests/mcp.rs`의 목록 검사, 계약 시험에 함께 더해졌다. 응답은 `Value`로 직렬화하지 않고 손으로 쓴 글자다(직렬화하면 키 하나가 사라진다).
4. **T029 r1의 경미 둘**: 둘 다 풀렸다. 같은 객체의 직접 멤버 확인은 기준 10, ping 중 둘째 호출의 `-32002`는 기준 9다.
5. **남는 것과 대기 상한**: 남은 프로세스와 폴더는 0개다. 시나리오마다 MCP 프로세스는 하나다(정상만 CLI 하나를 더 띄운다. 결정 4). 시험 쪽 대기 상한은 없다. 관찰 1에 변이로 확인한 결과를 적었다.
6. **"어긋남 없음"**: 맞다고 본다. 30개 행 모두 해석기의 결과가 문서에서 계산한 기대와 같고, 대역의 출력도 README 표와 같다. 한쪽만 행과 다르게 바꾼 변이 16개는 그 행에서 실패했다. 예외는 둘이다: D7은 실패하지 않고 끝나지 않았고(관찰 1), I8은 통과했다(F1).

## 결함

F1 [주요] `crates/hbs_hilbench_double/tests/inspect_contract.rs` 697~700행(`ready_before_close`, `ended_before_close`의 기록)과 762~764행(그 두 단정)
- 어긴 요구
  - 수정 전달 결정 2: "도구가 하나도 없는 시나리오에서 대역이 끝나는 것은 세션을 닫은 뒤임을 확인한다."
  - `AGENTS.md` 9절: 테스트는 동작이 깨지면 실패해야 한다.
  - 확인할 동작의 근거는 접점 7 문서 9.1·10.1이다: "네 도구 모두 사용 불가인 목록도 준비가 완료된 세션으로 남으며 stdin을 닫지 않는다."
- 실패 방식
  - 변이 I8: `crates/hbs_hilbench/src/session.rs`의 준비 성공 갈래(166행)에서, 네 기능이 모두 사용 불가면 `self.client.close_stdin()`을 부른다. 준비 상태(`ready`)는 그대로 둔다. T036 r2 리뷰의 변이 M12와 같은 꼴이다. T036의 시험은 그 변이를 잡았다.
  - 이 변이에서 계약 시험이 모두 통과한다(exit 0, 23초). 이 대역은 검사 도구 하나만 알리므로 `mcp-no-tools`, `mcp-no-path`, `mcp-extra-required`, `mcp-duplicate-properties` 넷 모두 네 기능이 사용 불가다. 넷 모두 이 갈래를 탄다.
  - 탐침 P1: 같은 변이에서 `mcp-no-tools`는 명시적 닫기 전에 이미 끝났다. 사건 스트림이 `Transport(Ended(StdoutClosed))`로 끝나고, `ready()`는 있고, `end_reason()`은 `Some(StdoutClosed)`다.
  - 시험이 이것을 놓치는 까닭: `ended_before_close`는 준비가 끝난 직후에 `end_reason()`을 한 번 읽는다. 그 값은 읽기 스레드가 stdout EOF를 본 뒤에야 생긴다(`crates/hbs_rpc/src/rpc.rs` 280행). 그런데 시험의 그 읽기는 stdin이 닫히고 대역이 끝나 EOF가 보이는 것보다 먼저 일어난다. 그래서 `None`이 나오고 단정이 통과한다. `ready_before_close`는 해석기가 준비 상태를 그대로 두면 참이다. 닫은 뒤의 exit 0은 대역이 EOF에서 0으로 끝나므로(README "대역 자신의 오류와 종료") 두 경우가 같다.
  - 그래서 보고서의 근거("close 직전 ready Some·end_reason None, close 후 exit 0")는 닫기 전에 stdin이 열려 있었다는 증거가 되지 못한다.
- 재현
  - `<리뷰어 세션의 임시 폴더>\t030r2_mutate.py`의 I8을 건다.
  - `cargo test -p hbs_hilbench_double --test inspect_contract`를 돌린다. 통과한다.
  - 탐침은 같은 폴더의 `t030r2_probe.py`다.

## 관찰(결함 아님)

1. **시험 쪽 대기 상한이 없다**(매니저가 물은 5. T036 r2 관찰 2와 같은 관점)
   - 계약 시험의 `block_on(drive(…))`에는 시간 상한이 없다. 대역이 살아 있으면서 답하지 않으면 시험은 실패하지 않고 끝없이 기다린다. 무응답은 제품이 받아들이는 상태라서(9.1, 9.6) 시험만이 끊을 수 있다.
   - 변이 D7(대역이 ping 답을 받은 뒤에도 보류한 결과를 내지 않음)으로 확인했다. 정상이면 9초 안팎인 시험이 60초 경고를 넘기고, 실행기의 상한 240초에 끊길 때까지 끝나지 않았다. gate였다면 끝나지 않는다.
   - 그때 남는 것: 시험 실행 파일, 그 자식인 대역(`hbs_hilbench_double-mcp-ping.exe`), 그 시나리오의 시험 폴더(`target\검사 계약 시험 <pid> <n>\`). 이 리뷰에서는 실행기가 자기 트리를 PID로 끝냈고 남은 폴더를 지웠다.
   - 개발자는 한 가지 꼴은 막았다. ping 시나리오에서 둘째 호출이 거절되지 않으면 stdin을 닫아 첫째를 `NoResponse`로 끝낸다(변이 D6은 7초 만에 실패로 끝났다). D7 같은 다른 꼴은 막지 않는다.
   - 대역 자신의 시험(`tests/mcp.rs`)은 줄을 기다리는 데 10초 상한(`recv_timeout`)이 있다. 계약 시험에는 없다.
   - 지시서와 T029 지시서는 상한을 요구하지 않는다. 그래서 결함으로 세지 않았다. 같은 구조가 T032(리뷰가 경미로 적음), T036(관찰), 이 작업에서 세 번째다. 시험 쪽 상한을 규칙으로 둘지는 매니저가 정할 일이다(TS-6은 sleep을 금하지만 사건을 기다리는 상한은 금하지 않는다).
2. **오류 경로의 철자는 문서에 꼴이 없다**
   - 시험은 `$.data.truncated`, `$.data.errors[1].tc`, `$`, `$.data`, `$[0].inputSchema.properties`를 글자로 단정한다.
   - 접점 7 문서는 "필드 또는 객체 경로"라고만 적고 꼴을 정하지 않는다(4절, 9.3). 그래서 이 철자는 문서에서 계산한 것이 아니라 해석기의 표현이다. 같은 글자가 해석기 자신의 시험에도 있다(`crates/hbs_hilbench/src/inspect_tests.rs` 467행).
   - 어느 필드인지(truncated, errors[1]의 tc, properties)는 문서와 README에서 나온다. 철자가 바뀌면 계약이 그대로여도 이 시험이 실패한다. 반대로 계약이 깨졌는데 통과하는 길은 아니다.
   - 접점 10의 경로(`result`, `result.content[0]`)는 접점 10 문서의 조사표 C2·C4에 글자로 있다.
3. **실패할 때의 정리 순서**: 페이로드 단정은 닫기와 회수 뒤에 하므로, 계약이 어긋나도 대역이 남지 않는다(실패로 끝난 변이 16개 뒤 남은 프로세스 0개). 닫기 전에 panic하는 자리(`expect("second queued call")`, `expect("cooperative close")`)에서는 `Double::drop`이 아직 실행 중인 사본의 폴더를 지우려다 다시 panic할 수 있다(코드 읽기. 재현하지 않았다). 지금의 대역으로는 닿지 않는 경로다.
4. **시험 시간**: 계약 시험은 이 리뷰의 gate에서 8.58초였다. 대역 패키지 전체는 91.27초다(보고서 95.45초).

## 지시서의 문제

없음.

## 확인하지 못한 것과 이유

- 실제 hilbench가 필요한 것 전부다: MCP 서버의 개정, ping을 보내는지, 같은 키를 두 번 내는지, 검사 결과의 키, 경로 표기(Q-08·Q-13·Q-15·Q-16·Q-47·Q-53). 이 PC에 설치본이 없다. 대역 통과는 연동 완료가 아니다(TS-10).
- 실행 기능(시작, 조회, 취소)의 계약 시험. 수정 전달 결정 5대로 T037 뒤의 범위다.
- 오류 코드 `-32002`와 종료 코드 0·17·64는 대역의 계약이다. hilbench의 의미로 확인한 것이 아니다.
- 관찰 3의 "닫기 전 panic에서 폴더를 지우려다 다시 panic하는" 경로. 코드 읽기로만 보았다.

## gate 출력

main 사본 `D:\hbstudio\tools\gate.ps1`. 인자는 `-Tree D:\hbstudio-wt\review-2 -Brief D:\hbstudio-wt\coord\tasks\T030-inspect-contract\brief.md -ChangeBase 7c92054636ad3c4aeb49b2d2d1d34e8a148558d8`이고, 시간은 08:04:44~08:07:31(168초)이다. 시험 줄은 줄였다(모두 ok). 전체 출력은 `<리뷰어 세션의 임시 폴더>\t030r2_gate.txt`에 있다.

```text
hbstudio env OK: release: 1.98.1, host: x86_64-pc-windows-msvc, cwd=D:\hbstudio-wt\review-2
[gate] START inputs
> git merge-base --is-ancestor 7c0d3174a01c0e3790f025b2b6bba32e83ea7b2b HEAD
> git merge-base --is-ancestor 7c92054636ad3c4aeb49b2d2d1d34e8a148558d8 HEAD
[gate] Brief=D:\hbstudio-wt\coord\tasks\T030-inspect-contract\brief.md; change-base=7c92054636ad3c4aeb49b2d2d1d34e8a148558d8
[gate] START toolchain
> rustc -vV
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc; tree=D:\hbstudio-wt\review-2
[gate] START format
> git ls-files -z --cached --others --exclude-standard; check LF and ASCII PowerShell sources
> cargo fmt --all -- --check
[gate] START clippy
> cargo clippy --workspace --all-targets --all-features --locked --target-dir D:\hbstudio-wt\review-2\target -- -D warnings -D clippy::unwrap_used -D clippy::expect_used -D clippy::dbg_macro -D clippy::todo
powershell :     Checking hbs_hilbench_double v0.1.0 (D:\hbstudio-wt\review-2\crates\hbs_hilbench_double)
    + FullyQualifiedErrorId : NativeCommandError
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 1.02s
[gate] START tests
> cargo test --workspace --all-features --locked --target-dir D:\hbstudio-wt\review-2\target
…
     Running tests\inspect_contract.rs (target\debug\deps\inspect_contract-3706089b6afc623a.exe)
running 2 tests
test invalid_executables_are_rejected_before_any_mcp_process_launch ... ok
test every_mcp_scenario_obeys_the_independent_inspection_contract ... ok
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 8.58s
…
[gate] START dependencies
> cargo metadata --format-version 1 --all-features --locked
[gate] Architecture: 8 workspace modules; R1 and dependency directions PASS
[gate] Licenses: 50 external packages checked regardless of publication restrictions; workspace membership uses exact Cargo IDs
> cargo deny --manifest-path D:\hbstudio-wt\review-2\Cargo.toml --metadata-path D:\hbstudio-wt\review-2\target\gate-dependencies-ea771635c58a4f8a9453cffc05dd8005.json --workspace --all-features --locked --config D:\hbstudio\deny.toml check licenses sources
licenses ok, sources ok
[gate] START paths
[gate] Paths: 6 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
GATE_EXIT=0
```
