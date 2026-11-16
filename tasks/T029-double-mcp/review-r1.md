# T029 r1 리뷰
- task: T029-double-mcp | round: 1 | reviewed_commit: c8209374edeb055be03442c7eb545860c67629ca
- main_at_review: 13a1b6bc8251deb20e240cb6374b87b33cccc4a8 | merge_tree: e83119f7711b618f37d08907fb056666a430d70f | conflict: 없음
- gate_on_merge: PASS | verdict: PASS (경미 2)
- reviewer: reviewer-hbstudio-2 (review worktree `D:\hbstudio-wt\review-2`)

대역 자신의 시험이다. 실제 hilbench로 확인한 것이 아니다(연동 미검증, TS-10).

## 수행한 검증

1. **3절 절차** (`$wt = D:\hbstudio-wt\review-2`)
   - 0단계: `status --porcelain` → 비어 있음.
   - 1단계: main = `13a1b6bc8251deb20e240cb6374b87b33cccc4a8`(매니저가 알린 값과 같다). 브랜치의 기준은 `0b18d61`이고 커밋은 하나다.
   - 2~4단계: `switch --detach 13a1b6b` → `merge --no-ff --no-edit c820937` 충돌 없음. 시험 병합 커밋은 `92601bb313ae84408cd7ced4411bbefcaf9271ff`, `HEAD^{tree}`는 `e83119f7711b618f37d08907fb056666a430d70f`다.
   - 5단계: 같은 PowerShell 호출 안에서 `D:\hbstudio\ops\env.ps1`(→ `hbstudio env OK: release: 1.98.1, host: x86_64-pc-windows-msvc, cwd=D:\hbstudio-wt\review-2`)을 돌린 뒤, main의 `tools\gate.ps1 -Tree $wt -Brief …\T029-double-mcp\brief.md -ChangeBase 13a1b6b…`를 돌렸다. 시작 전 여유 commit은 12.4 GiB였다.
     - 결과: PASS, exit 0. 통과한 시험은 317개다.
     - gate 전체는 131초였다.
     - 대역 패키지의 libtest 시간: 단위 0.00초(2개), `cli.rs` 35.71초(10개), `contract.rs` 18.40초(4개), `mcp.rs` 13.22초(5개). 합계 67.3초. 개발자 실행에서는 82.22초였다.
   - gate 뒤 남은 것
     - 이름이 `hbs_hilbench_double%`인 프로세스는 0개다. 프로세스의 이름과 실행 경로만 읽었고, 창은 읽지 않았다.
     - `target\`의 `MCP 대역 시험*` 폴더도 0개다. 시험의 `Drop`이 자기 폴더만 지운다(`tests/mcp.rs` 173~187행).
   - 6단계: `git diff --stat 13a1b6b...c820937` → 6개 파일이다.
     - 대역의 `Cargo.toml`: `[dependencies] serde_json = "=1.0.154"` 한 줄(과 머리 줄)
     - `README.md`, `src/main.rs`
     - 새 파일 `src/mcp.rs`, `src/mcp_responses.rs`, `tests/mcp.rs`
     - 모두 수정 가능 경로와 허용된 보호 경로 안이다. `Cargo.lock`은 바뀌지 않았다. gate도 `Paths: 6 changed paths authorized`다.
   - 바뀐 파일은 모두 LF다(`git ls-files --eol`).
   - `cargo tree --locked -p hbs_hilbench_double -e normal`은 보고서에 붙은 출력과 같다(`serde_json v1.0.154` 아래 itoa, memchr, serde_core, zmij). build 의존은 없다.

2. **구현을 읽기 전에 가정 행과 규격에서 정한 기대값**
   - 근거: HC-005·085·163·192·193·196·200·207~212와 `notes\mcp-spec-excerpts.md` 1.1~1.6.

   | 대상 | 기대 | 근거 |
   |---|---|---|
   | 서버를 띄우는 argv | 정확히 `mcp serve --workspace <dir>` | HC-005, 수용 기준 1 |
   | `initialize` 결과 | `protocolVersion` `2025-11-25`, `capabilities.tools`, `serverInfo`의 `name`·`version`(필수) | HC-163, 결정 1, schema.ts의 InitializeResult·Implementation |
   | 초기화 전의 서버 요청 | ping 밖의 요청은 `initialized` 뒤에만 | 발췌 1.2 "SHOULD NOT send requests other than pings and logging before receiving the `initialized` notification" |
   | `tools/list` | 도구 하나. `name` `hilbench_inspect_script`, `inputSchema` `type:"object"`·`properties.path`(문자열)·`required:["path"]`. `nextCursor` 없음 | HC-209, 결정 2, 발췌 1.5·1.6 |
   | 정상 `tools/call` 결과 | `content`에 `type:"text"` 원소 하나, 그 `text`가 envelope 하나. `isError`는 없거나 거짓 | HC-207 |
   | envelope | `schema_version` 정수 1, `ok:true`, `data`. `error` 없음 | HC-208·HC-200 |
   | `data` | `errors`(필수 배열: 문자열 하나, 위치 객체 하나. 위치 객체는 `message` 문자열, `line` 정수, `tc`·`sequence` 정수 또는 문자열, `command` 문자열), `command_samples`(원문), `truncated:false` | HC-211, 수용 기준 7 |
   | ping | 요청 `{"id":X,"method":"ping"}`, 답 `{"id":X,"result":{}}` | 발췌 1.4 |
   | JSON-RPC 오류 | 정수 `code`와 문자열 `message`. 파싱 오류 -32700과 `id:null`, 모르는 메서드 -32601 | 발췌 1.1, JSON-RPC 2.0 §5 |
   | 줄 | UTF-8, 메시지 하나가 LF로 끝나는 한 줄. stdout에는 메시지만 | HC-192, 문서 04 §1 L20, 발췌 1.3 |

   - 구현(`src/mcp_responses.rs`, `src/mcp.rs`)과 시험의 기대값이 위 표와 모두 맞는다.
   - 위치 객체의 `tc`는 문자열 `"007"`, `sequence`는 정수 `3`이다. 두 타입을 모두 쓴다.

3. **시나리오 표 대조**
   - 지시서 수용 기준 8의 표 22줄을 `src/mcp_responses.rs`의 분기와 한 줄씩 대조했다. 모두 있다.
   - 보고서의 27개는 지시서의 둘씩 묶인 줄을 나눈 수다(도구 실패 → `mcp-tool-error`·`mcp-tool-error-text`, `ok:false` → `mcp-busy`·`mcp-unknown-error`, 잘림 → `mcp-truncated`·`mcp-no-truncated`, 겹친 키 둘 → 넷).
   - 겹친 키 시나리오의 실제 출력(코드에서 읽은 모양)
     - `mcp-duplicate-envelope`: `text` 안 envelope이 `{"schema_version":1,"ok":false,"ok":true,"data":…}`. 마지막 값을 고르는 해석기는 성공으로 본다.
     - `mcp-duplicate-data`: `data`가 `{"errors":[…두 개…],"command_samples":…,"truncated":false,"errors":[]}`. 마지막 값을 고르면 "오류 없음"으로 보인다.
     - `mcp-duplicate-result`: 결과가 `{"content":[…],"isError":true,"isError":false}`. 마지막 값을 고르면 성공으로 보인다.
     - `mcp-duplicate-content`: 원소가 `{"type":"text","text":X,"text":X}`. 두 값은 같다.
   - 조회(CLI) 응답 표(`src/responses.rs`)의 시나리오 조건은 모두 이름 전체의 비교(`==`, `matches!`)다. 그래서 MCP 이름이 CLI 주입에 걸리지 않는다. 시험이 MCP 이름 하나(`mcp-silent`)로만 다섯 조회를 비교하는 것은 이것으로 충분하다.

4. **변이 시험**
   - 방법: 원문에 한 번만 나오는 자리를 바꾼 뒤 `cargo test -j 4 --locked -p hbs_hilbench_double --bins --test mcp`를 돌렸다. 변이마다 원래대로 되돌렸고, cargo는 한 번에 하나만 돌렸다.
   - 살아남은 넷은 컴파일되었고 단위 2개와 MCP 5개가 모두 통과했다(로그에서 확인).

   | # | 변이 | 결과 |
   |---|---|---|
   | M1 | `mcp-duplicate-content`의 둘째 `text`를 둘째 `content` 원소로 옮김: `[{"type":"text","text":X},{"text":X}]` | **살아남음** (F1) |
   | M2 | `mcp-duplicate-result`의 `isError:true`를 `content` 원소 안으로 옮김: `{"content":[{…,"isError":true}],"isError":false}` | **살아남음** (F1) |
   | M3 | `mcp-duplicate-envelope`의 둘째 `ok`를 `data` 안으로 옮김 | **살아남음** (F1) |
   | M4 | ping을 기다리는 중의 둘째 검사 호출이 오류 대신 보류된 호출을 덮어씀 | **살아남음** (F2) |
   | M5 | EOF 때 보류된 검사 결과를 내보냄 | 잡힘(`each_injection…`) |
   | M6 | `initialize` 응답 뒤, 알림 전에도 도구 요청을 받음 | 잡힘(`normal_session…`, `notifications…`) |
   | M7 | 겹친 키가 있는 응답을 ping 응답으로 처리함 | 잡힘(`each_injection…`) |
   | M8 | 받은 줄의 겹친 키를 escape를 풀지 않은 원문으로 비교함 | 잡힘(단위 시험) |
   | M10 | `mcp-silent`가 호출에 답함 | 잡힘 |
   | M11 | 비어 있지 않은 ping 결과도 호출을 풂 | 잡힘 |
   | M12 | envelope을 `Value`로 다시 직렬화함(겹친 키가 사라짐) | 잡힘 |
   | M13 | 겹친 키가 있는 알림을 처리함(준비 상태가 됨) | 잡힘(`notifications…`) |
   | M14 | 성공한 뒤의 둘째 `initialize`를 받음 | 잡힘(`normal_session…`) |

   - 잡힌 것의 요지: 순서(M6, M14), ping 장벽(M7, M11), EOF(M5, M10), 원문의 겹침이 없어지는 변경(M12), 대역 자신의 겹친 키 거절(M8, M13)은 시험이 잡는다.

5. **외부 입력과 panic(ER-5). 코드 읽기로 확인했다**
   - `read_line`: `line.len()`은 늘 `MAX_LINE` 이하다. `MAX_LINE - line.len()`은 아래로 넘치지 않는다. `count - 1`은 줄바꿈이 있을 때만 쓴다(그때 `count ≥ 1`).
   - `unique_keys`: serde_json이 문서 전체를 검증한 뒤에만 돈다. 인덱스는 길이를 확인한 뒤 쓰고, 조각은 `get`으로 얻는다. 문자열 안의 `{`·`}`·`:`는 문자열 분기가 건너뛴다.
   - ping ID는 `checked_add`로 만든다. 시험 밖에 `unwrap`·`expect`가 없다(gate의 clippy가 확인).
   - 받은 줄은 다음 줄에서 비운다. `mcp-silent`는 호출을 쌓지 않는다. 보류하는 ping은 하나다.

6. **복사 흔적**
   - `src/`와 `tests/mcp.rs`는 `serde_json`과 자기 모듈만 쓴다. `hbs_rpc`, `hbs_hilbench`의 이름이 없다.
   - 대역에만 있는 문자열을 `crates/hbs_rpc`, `crates/hbs_hilbench`, `D:\hbstudio-wt\dev-a\crates`(T027 작업 중)에서 찾았다. 하나도 없다.
     - 찾은 문자열: `unique_keys`, `Server is not initialized`, `placeholder-ping`, `Initialize already attempted`, `Expected string path argument`, `placeholder-location-error`, `placeholder-hbstudio-surrogate`, `Duplicate object keys`, `placeholder-string-error`
   - 응답 묶음마다 HC 또는 규격의 주석이 있다(`mcp_responses.rs` 1~4, 38, 42, 50~51, 60~61, 76~77, 87~88, 104~105, 116, 149, 156, 159, 170, 186, 205행).

7. **규격 원문 확인**(오늘 공식 페이지의 Markdown을 받아 읽었다. 이 작업과 무관한 정보는 보내지 않았다)
   - `https://modelcontextprotocol.io/specification/2025-11-25/server/tools.md` "Error Handling"
     - "Protocol Errors: Standard JSON-RPC errors for issues like: Unknown tools / Malformed requests (requests that fail to satisfy CallToolRequest schema) / Server errors"
     - "Tool Execution Errors: Reported in tool results with `isError: true`: API failures / Input validation errors (e.g., date in wrong format, value out of range) / Business logic errors"
     - 지시서의 문제 1에 쓴다.
   - `https://modelcontextprotocol.io/specification/2025-11-25/server/resources.md` L388: "Resource not found: `-32002`". 관찰 2에 쓴다.

## 수용 기준 대조

| 기준 | 판정 | 근거 |
|---|---|---|
| 1 argv | 충족 | `main.rs` 69~81행의 정확한 네 항목 비교. `argv_shape_is_exact_while_workspace_is_opaque`: 빈 workspace는 서버로 동작한다. 빠짐·순서 바뀜·더해짐 셋은 exit 64이고, stderr에 `unknown arguments`와 각 인자가 있다. `Peer::new`의 workspace는 `FAKE-ONLY 작업 폴더`(한글·공백)이고 실행 파일 경로도 한글·공백이다. 서버는 그 값을 쓰지 않는다 |
| 2 EOF | 충족 | `Peer::finish`가 stdin을 닫고, stdout 끊김과 종료 코드를 확인한다. 열린 요청이 있는 EOF: `mcp-silent`와 `mcp-ping`의 둘째 호출. 종료 코드는 README(0, 17)에 있다. M5·M10이 잡힌다 |
| 3 줄 규칙 | 충족 | `Peer::line`: 끝이 LF이고 CR이 없다. UTF-8이고 JSON 하나이며 `jsonrpc:"2.0"`이다. 정상 시나리오의 stderr가 비어 있는지 `finish().is_empty()`로 본다 |
| 4 초기화 | 충족 | 초기화 전과, 응답 뒤 알림 전의 `tools/list`·`tools/call`이 -32002다. 둘째 `initialize`는 -32600이다. 첫 초기화의 인자가 틀린 경우는 단위 시험이 본다. M6·M14가 잡힌다 |
| 5 도구 목록 | 충족 | `assert_tool`, `check_list`. `nextCursor` 없음 |
| 6 대역 자신의 오류 | 충족 | 모르는 메서드 -32601. JSON 아님과 UTF-8 아님은 -32700과 `id:null`. ID 없는 `tools/list`는 -32600. 모르는 도구와 path 없음·false는 -32602. 그 뒤의 정상 호출이 성공한다. 응답할 수 없는 줄의 처리(stderr)는 README에 있고 `notifications_and_unmatched…`가 본다. 분류가 규격과 다른 점은 지시서의 문제 1 |
| 7 검사 결과 | 충족 | `assert_normal`: 원소 하나, 정수 1, `ok`, `error` 없음, `errors` 두 원소와 아는 키 다섯의 타입, `command_samples`, `truncated:false`. path 값 셋의 결과가 같다. 필수 키를 빼면 `expect`나 비교에서 실패한다 |
| 8 시나리오 | 충족(경미 F1) | 27개를 각각 한 프로세스로 돈다. 같은 프로세스 안의 둘째 호출과 바이트가 같다(id만 다르다). 겹친 키 넷은 원문에서 두 번 센다. 다만 같은 객체 안인지는 확인하지 않는다(F1) |
| 9 검사 중 ping | 충족 | 결과 전에 ping이 오고, 클라이언트 ping과 틀린 ID, 빈 결과 아님, 겹친 결과 키는 호출을 풀지 않는다(다음 요청이 장벽이다). 맞는 `{}` 뒤에야 id 3의 결과가 온다. 둘째 호출은 ping 답 없이 EOF에서 끝난다. M7·M11이 잡힌다 |
| 10 조회 쪽 | 충족 | `tests/cli.rs`, `tests/contract.rs`는 바뀌지 않았고 통과한다. MCP 이름의 다섯 조회가 정상과 같고, capabilities는 `scenario`만 다르다. CLI 이름(`empty-output`)의 `mcp serve`는 정상 MCP다. 기존 단정의 처리는 "매니저가 물은 것" 6 |
| 11 의존 | 충족 | 일반 의존은 `serde_json` 하나, build 의존은 없다. dev 의존은 그대로다. gate의 Architecture·Licenses PASS. `cargo tree` 출력은 위와 같다 |
| 12 출처 | 충족 | 응답 묶음의 주석, README "MCP 응답의 출처" 표, 보고서의 `truncated` 변경 예 |
| 13 README | 충족 | 메서드, 초기화 결과, 시나리오 표(받는 층 포함), 대역 자신의 오류와 종료, 지원 범위, "대역 통과는 연동 완료가 아니다"가 있다 |
| 14 프로세스 수 | 충족 | 코드에서 센 값이 43개다. 주입 27, 정상 1, 알림 1, argv 4, CLI 비교 10. 시나리오 하나에 프로세스 하나다. CLI 비교가 조회마다 둘인 이유(응답 뒤 끝난다)가 보고서에 있다 |

## 결함

F1 [경미] `crates/hbs_hilbench_double/tests/mcp.rs` 462~488행(`check_result`의 겹친 키 네 갈래)
- 어긴 요구: 수용 기준 8의 겹친 키 시나리오와 README 시나리오 표의 뜻, TS-1.
  - README 표의 뜻: "결과 객체의 `isError`가 … 두 번", "content 원소의 `text` 키가 두 번", "envelope 최상위의 `ok`가 두 번", "`data.errors` 키가 두 번"
  - 같은 키가 **한 객체 안에** 두 번 있어야 그 시나리오가 정해진 층(접점 10 또는 해석기)의 거절을 시험한다(interfaces.md 4.10, HC-196 ⑦, HC-207).
- 실패 방식
  - 시험은 줄의 원문이나 `text`에서 키 토큰의 개수만 센다(`count(raw, "\"isError\":") == 2` 등). 두 토큰이 같은 객체에 있는지는 보지 않는다.
  - 한쪽 키를 다른 객체로 옮긴 변이 M1~M3에서 대역의 시험 21개가 모두 통과한다.
  - 그 상태의 원문에는 어느 객체에도 겹친 키가 없다. 예를 들어 M2의 결과는 `{"content":[{"type":"text","text":X,"isError":true}],"isError":false}`다. 접점 10은 이것을 받아들이고 해석기는 성공 envelope을 본다.
  - 그러면 "접점 10이 형태 오류로 끝낸다"를 확인하려는 T030의 시험이 처음으로 어긋남을 보게 된다. 그리고 그것을 클라이언트의 결함처럼 보게 된다.
  - 재현: M2는 `src/mcp_responses.rs` 222~223행의 두 줄을 `fields.push((IS_ERROR, "false"));` 하나로 줄이고, 203행 뒤에 `if scenario == "mcp-duplicate-result" { element.push((IS_ERROR, "true")); }`를 넣는다. 그 뒤 `cargo test -p hbs_hilbench_double --test mcp`를 돌리면 통과한다.
- 경미로 본 이유
  - 지금의 fixture는 네 경우 모두 같은 객체 안에 두 키를 쓴다. 코드를 읽어 확인했다(수행한 검증 3).
  - 지시서의 문장("원문에 실제로 두 번 있음")은 시험이 지킨다.
  - 일어나기 쉬운 회귀는 시험이 잡는다. `Value`로 다시 직렬화해 겹침이 사라지는 것이다(M12).

F2 [경미] `crates/hbs_hilbench_double/src/mcp.rs` 225~226행과 README "대역 자신의 오류와 종료" 표의 "ping을 기다리는 중 추가 검사 호출 | 해당 ID, `-32002` 대역 상태 오류"
- 어긴 요구: 수용 기준 13(README가 대역 자신의 오류를 적는다)과 TS-1. README에 계약으로 적힌 동작인데 시험이 없다.
- 실패 방식
  - `mcp-ping`에서 ping 답을 기다리는 동안 둘째 `tools/call`이 오면 README는 -32002를 약속한다.
  - 이 분기를 지우고 둘째 호출이 보류를 덮어쓰게 한 변이 M4에서 시험이 모두 통과한다. 그러면 첫 호출(id 3)에는 영영 답이 오지 않는다.
  - 시험의 `mcp-ping` 흐름은 보류 중에 클라이언트 ping만 보내고, 둘째 검사 호출은 첫 호출이 풀린 뒤에 보낸다(`tests/mcp.rs` 574~595행).
- 경미로 본 이유
  - 지시서의 수용 기준 6이 시험을 요구한 목록에 이 경우는 없다.
  - T027의 해석기는 호출을 하나씩 보내므로 T030이 이 경로에 기대지 않는다.

## 매니저가 물은 것

1. **응답을 가정 행과 규격에서 손으로 옮겼는가**
   - 그렇다.
   - 출력의 키와 값이 HC-207~HC-211과 규격 필드에 맞는다(수행한 검증 2·3).
   - 대역의 소스와 시험은 `hbs_rpc`, `hbs_hilbench`의 코드·타입·fixture를 쓰지 않는다. 대역에만 있는 문자열이 두 크레이트와 dev-a의 작업 트리(T027)에 없다(수행한 검증 6).
   - dev 의존의 `hbs_hilbench`·`hbs_catalog`는 T024의 `contract.rs`만 쓴다.
2. **겹친 키 네 시나리오가 두 층으로 나뉘는가, 원문에 두 번 있는가**
   - 그렇다.
   - `mcp-duplicate-envelope`·`mcp-duplicate-data`의 겹침은 `text` 문자열 안(escape된 JSON)에 있다. 접점 10은 `content` 원소 안의 값을 원문으로 넘긴다(`docs\interfaces\hbs_rpc.md` 231행, `interfaces.md` 152행). 그래서 해석기가 거절해야 하는 것이다.
   - `mcp-duplicate-result`·`mcp-duplicate-content`의 겹침은 접점 10이 키를 읽는 객체(`tools/call` 결과와 `content`의 객체 원소, `hbs_rpc.md` 229행)에 있다.
   - 원문의 두 번은 시험이 센다. 같은 객체 안인지는 시험이 고정하지 않는다(F1).
3. **대역이 받은 요청의 겹친 키를 거절하는 것이 대역 자신의 계약으로 적혀 있는가**
   - 그렇다.
   - README의 표 머리에 "다음 오류 코드·메시지와 종료 코드는 대역의 계약이다. 실제 hilbench의 오류나 종료 의미가 아니다"가 있다. 표에 "수신 객체의 겹친 키" 줄이 있다.
   - 근거로는 FB-9만 든다. `src/mcp.rs` 76행의 주석도 "This is an input error of the double, not a hilbench behavior"다.
   - 시험은 M8·M13을 잡는다.
4. **프로세스 수와 시간**
   - 받아들일 만하다.
   - 코드에서 센 값이 43개로 보고서와 같고, 시나리오 하나에 프로세스 하나다.
   - 내 gate 실행에서 `mcp.rs`는 13.22초, 대역 패키지 전체는 67.3초였다. T024 때 내 실행이 49.1초였으니 이번 작업으로 약 13초가 늘었다. gate 전체는 131초다.
   - 다음 대역 작업(T030)에서는 시험 시간이 이 패키지 쪽으로 더 쌓이므로, 그 지시서의 예산 문장을 유지하기를 권한다.
5. **초기화 전 도구 요청, 둘째 initialize, 검사 중 ping, 답하지 않음, 호출 중 종료, EOF**
   - 모두 지시서대로다. 결정 4와 수용 기준 4·9, 표의 마지막 넷이다.
   - 시험이 잡는 변이: M5, M6, M7, M10, M11, M14.
   - 호출 중 종료는 exit 17이다. 다른 모든 경우 EOF에서 곧 0으로 끝난다. 시험은 stdin을 닫은 뒤 10초 안에 stdout이 끊기는지 본다. 이 상한은 sleep이 아니라 사건을 기다리는 시간의 한도다. T023의 `cli.rs` 115행에도 같은 방식이 있다.
   - 다만 ping 보류 중의 둘째 호출만 시험이 없다(F2).
6. **수용 기준 10의 기존 단정을 그대로 둔 처리**
   - 맞다.
   - `tests/cli.rs` 349행의 `["mcp", "serve"]`는 이번 수용 기준 1에서도 "빠짐"이다. 그래서 exit 64여야 하고, 기대값을 바꿀 이유가 없다.
   - 완전한 argv의 성공은 모든 `Peer::new` 세션과 `empty-output` 시험이 확인한다. 틀린 argv의 거절은 세 경우로 확인한다.
   - 변경 전에 완전한 argv가 exit 64였다는 것은 이전 README의 "MCP(`mcp serve` 포함) … 지원하지 않는다"와 맞는다.

## 관찰(결함 아님)

1. 대역은 받은 요청의 어디에든 겹친 키가 있으면 `id:null`로 -32600을 답한다. 겹친 곳이 `params` 안이라 id를 알 수 있어도 그렇다.
   - 접점 10은 요청 `params`의 안쪽을 원문 그대로 보낸다(`hbs_rpc.md` 231행). 그래서 그런 요청을 보낸 호출자는 짝이 맞는 답을 받지 못하고 계속 기다린다(I7로 타임아웃이 없다).
   - T027의 해석기는 인자를 스스로 만들므로 해당하지 않는다. README는 이 동작을 적었다.
2. 대역 자신의 상태 오류 코드 -32002는 MCP 2025-11-25 resources 절에서 "Resource not found"의 코드다(resources.md L388).
   - 대역은 resources를 구현하지 않고, README는 이 코드를 대역의 상태 오류라고 적었다. T030의 기대값이 이 코드에 뜻을 두지 않으면 된다.
3. 이 작업과 무관하지만 gate 중에 본 것이다. `hbs_rpc`의 시험(`crates/hbs_rpc/tests/mcp.rs` 35행)은 실행마다 `target\mcp-tests\<pid>-<n>` 폴더 51개를 남긴다. 각 폴더에는 `received.jsonl`이 있다. 이 worktree에는 11번의 실행분 587개가 쌓였다. `target\` 아래라 규칙 위반은 아니다.

## 지시서의 문제

1. **인자 오류의 분류.** 수용 기준 6은 "`path`가 없거나 문자열이 아닌 인자"에 JSON-RPC 오류로 답하라고 한다. MCP 2025-11-25 tools 절의 Error Handling은 다르게 나눈다.
   - 프로토콜 오류: "Unknown tools", "Malformed requests (requests that fail to satisfy CallToolRequest schema)"
   - 도구 실행 오류(`isError: true`로 보고): "Input validation errors"
   - `CallToolRequest`의 `arguments`는 열린 객체다. 그래서 `path`가 빠지거나 타입이 다른 것은 이 분류로는 도구 실행 오류에 가깝다.
   - 개발자는 지시서대로 했고(-32602), README가 그것을 대역의 계약으로 적었으므로 결함으로 세지 않았다.
   - T027과 T030에는 영향이 없다. 해석기가 `path`를 스스로 확인해 보내기 때문이다. 다만 이 대역을 규격의 예로 읽는 사람이 있으면 어긋난다.
2. **수용 기준 10의 전제.** 매니저가 적은 대로 기존 시험에 완전한 argv의 단정은 없었다. 처리가 맞다는 판단은 "매니저가 물은 것" 6.

## 확인하지 못한 것과 이유

- 실제 hilbench가 필요한 것 전부. 대상은 개정(Q-08), 서버 요청(Q-47), 검사 결과의 키·줄 번호 기준(Q-15·Q-16), 경로 처리(Q-13), 같은 키를 두 번 내는지(HC-196·HC-207의 미정)다. 이 PC에 설치본이 없다. 대역 통과는 연동 완료가 아니다(TS-10).
- 해석기(T027)로 이 대역을 띄우는 끝에서 끝까지의 확인. 그것은 T030의 범위이고, T027은 아직 병합 전이다.
- 대역에 임의의 바이트를 넣는 퍼징. ER-5는 코드 읽기로만 확인했다(수행한 검증 5).
- 다른 부하에서의 시험 시간. 측정한 것은 내 gate 실행 한 번과 보고서의 값뿐이다.
- 창이 관련된 것은 없다. 콘솔 서버이고 시험은 `CREATE_NO_WINDOW`로 띄운다.

## gate 출력

시험 병합 트리에서 main 사본으로 돌린 실행이다. 앞부분, 대역 패키지 부분, 끝부분을 원문 그대로 옮긴다. 다른 패키지의 시험 줄은 줄였다(모두 ok, 합계 317개). 전체 출력은 `C:\Users\venbo\AppData\Local\Temp\claude\4f60777b415b3086\b3278223-b180-4103-aeb6-207616dfc8ff\scratchpad\t029r1_gate.txt`에 있다.

```text
hbstudio env OK: release: 1.98.1, host: x86_64-pc-windows-msvc, cwd=D:\hbstudio-wt\review-2
[gate] START inputs
> git merge-base --is-ancestor 0b18d61de6f3f49f7772103644c75cf0b7f5c20b HEAD
> git merge-base --is-ancestor 13a1b6bc8251deb20e240cb6374b87b33cccc4a8 HEAD
[gate] Brief=D:\hbstudio-wt\coord\tasks\T029-double-mcp\brief.md; change-base=13a1b6bc8251deb20e240cb6374b87b33cccc4a8
[gate] START toolchain
> rustc -vV
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc; tree=D:\hbstudio-wt\review-2
[gate] START format
> git ls-files -z --cached --others --exclude-standard; check LF and ASCII PowerShell sources
> cargo fmt --all -- --check
[gate] START clippy
> cargo clippy --workspace --all-targets --all-features --locked --target-dir D:\hbstudio-wt\review-2\target -- -D warnings -D clippy::unwrap_used -D clippy::expect_used -D clippy::dbg_macro -D clippy::todo
[gate] START tests
> cargo test --workspace --all-features --locked --target-dir D:\hbstudio-wt\review-2\target
   Compiling hbs_hilbench_double v0.1.0 (D:\hbstudio-wt\review-2\crates\hbs_hilbench_double)
…
     Running unittests src\main.rs (target\debug\deps\hbs_hilbench_double-2f4b555f54fa67c0.exe)

running 2 tests
test mcp::tests::duplicate_scan_compares_keys_within_each_object_after_json_validation ... ok
test mcp::tests::rejected_initialization_cannot_be_retried ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests\cli.rs (target\debug\deps\cli-d3125278008cb18b.exe)

running 10 tests
test normal_catalog_demonstrates_missing_empty_and_populated_optional_values ... ok
test search_rejects_type_in_the_fourth_argument_position ... ok
test executable_name_matching_is_ascii_case_insensitive ... ok
test unknown_names_include_original_name_in_the_error ... ok
test unpaired_utf16_arguments_and_file_names_never_panic ... ok
test built_name_and_normal_copy_answer_all_five_queries ... ok
test positional_values_are_opaque_including_empty_unicode_and_spaces ... ok
test unsupported_commands_missing_flags_and_reordered_arguments_are_errors ... ok
test duplicate_scenarios_preserve_the_injected_bytes_and_unaffected_queries ... ok
test all_scenarios_are_deterministic_and_only_change_the_documented_queries ... ok

test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 35.71s

     Running tests\contract.rs (target\debug\deps\contract-7632dba6c8f1090e.exe)

running 4 tests
test invalid_executables_are_rejected_before_launch_with_unavailable_diagnostics ... ok
test unknown_scenario_preserves_double_stderr_and_exit_64 ... ok
test normal_snapshot_exposes_unverified_values_absence_and_alias_collisions ... ok
test every_scenario_runs_all_five_queries_against_independent_contract_expectations ... ok

test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 18.40s

     Running tests\mcp.rs (target\debug\deps\mcp-e22bef04f7866190.exe)

running 5 tests
test normal_session_enforces_order_preserves_ids_and_reports_own_errors ... ok
test notifications_and_unmatched_responses_are_diagnostic_without_replies ... ok
test argv_shape_is_exact_while_workspace_is_opaque ... ok
test mcp_scenario_names_leave_all_five_cli_responses_normal ... ok
test each_injection_uses_one_process_with_its_own_ordered_session ... ok

test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 13.22s
…
[gate] START dependencies
> cargo metadata --format-version 1 --all-features --locked
[gate] Architecture: 8 workspace modules; R1 and dependency directions PASS
[gate] Licenses: 50 external packages checked regardless of publication restrictions; workspace membership uses exact Cargo IDs
> cargo deny --manifest-path D:\hbstudio-wt\review-2\Cargo.toml --metadata-path D:\hbstudio-wt\review-2\target\gate-dependencies-83c9b2af7caa41dda265becb615dd61b.json --workspace --all-features --locked --config D:\hbstudio\deny.toml check licenses sources
licenses ok, sources ok
[gate] START paths
[gate] Paths: 6 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
GATE_EXIT=0
elapsed s: 131.0
```
