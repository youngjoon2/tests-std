# T043 r1 리뷰
- task: T043-knowledge-channel | round: 1 | reviewed_commit: 011fc90f522b56e3498d186306416071693b4916
- main_at_review: acf1357d7cd2922adf6bfa401e2512f2f92e7a65 | merge_tree: ee618e54b08b569136e4773ec0b29eaee7b41afb
- gate_on_merge: PASS | verdict: PASS
- reviewer: reviewer-hbstudio-1 (review worktree `D:\hbstudio-wt\review`)

## 수행한 검증

### 시험 병합과 gate

- main acf1357에 detached로 서서 011fc90을 `--no-ff`로 시험 병합했다. 충돌은 없었고, 병합 트리는 ee618e54b08b569136e4773ec0b29eaee7b41afb다.
- main의 gate 사본을 PowerShell 도구에서 직접 돌렸다(13:57:10~13:59:22). PASS다. 시험 결과 줄 553개가 모두 ok, 합계 553 passed, FAILED 0이다. 구조 검사는 11개 모듈이다.
- 판정 전에 main이 616233b(T054)로 움직였다. 매니저의 안내대로 acf1357 위의 결과로 판정한다. 재게이트는 따로 한다.
- **바뀐 경로.** 15개이고 모두 수정 가능 경로 안이다.
  - 루트 `Cargo.toml`: members 한 줄
  - `Cargo.lock`: 새 로컬 패키지 항목 10줄. 의존은 `futures`, `hbs_catalog`, `hbs_rpc`, `serde_json`이고, 새 외부 패키지와 판 변경은 없다
  - 새 매니페스트, `src` 다섯, 시험 넷과 support 둘, fixture 하나, 설명 문서
- **매니페스트.** 일반 의존은 `hbs_catalog`, `hbs_rpc`(워크스페이스), `serde_json =1.0.154`(`preserve_order`, `raw_value`)다. dev 의존은 `futures =0.3.34`(기본 feature 없음, `std`·`async-await`·`executor`)다. 지시서의 "승인된 의존성 변경"과 같다.
- **의존 트리.** `cargo tree --locked -p hbs_knowledge_mcp -e normal`에 든 워크스페이스 패키지는 자기 자신과 `hbs_catalog`, `hbs_rpc`뿐이다. `hbs_hilbench`, `hbs_agent`, `hbs_project`가 없다.
- **두 번째 맥락.** Git Bash → `powershell.exe -NoProfile`(`whoami /priv`에서 백업·복원 권한 "사용")에서 `cargo test --locked -j 4 --no-fail-fast -p hbs_knowledge_mcp`를 돌렸다. 14개가 통과해 직접 실행과 같다. 스냅샷 파일을 열어 읽는 코드가 있어서 돌렸다.

### 규칙 7(지식 통로의 실행 파일)

merged 트리의 `crates/hbs_knowledge_mcp/src`를 직접 검색했다.

- **프로세스·네트워크·파일 쓰기·환경 변수:** `Command`, `std::process`, `std::net`, `TcpStream`/`UdpSocket`, `File::create`, `OpenOptions`, `fs::write`, `fs::` 쓰기·지우기·이름 바꾸기, `std::env`, `env!`, `option_env!`, `var_os`, `set_var`, `hilbench`를 찾았다.
  - `main.rs`의 `std::env::args_os().skip(1)`(argv 읽기)와 `process::ExitCode`(종료 값)만 나온다.
  - `codec.rs`의 `Command`는 `hbs_catalog::Command` 타입이다.
- **파일 IO:** `snapshot.rs`의 `File::open`, `metadata`, `take(MAX+1)`, `read_to_end`뿐이다. 받은 경로 하나를 한 번 읽는다.
- **`hbs_rpc`에서 쓰는 것:** `RawValue`, `object_fields`, `ErrorKind`, `Id`, `Message`, `MessageKind`, `MAX_LINE_BYTES`뿐이다. `connect`나 `run` 같은 프로세스 표면은 부르지 않는다.
- **출력:** stdout에는 `serve`가 응답 줄만 쓴다. 진단은 stderr writer로만 간다.
- **인자:** argv의 꼴은 `--snapshot <경로>` 하나다. 다른 꼴이면 종료 코드 2와 stderr의 원인으로 끝난다(`parse_server_args`).
- **도구:** `studio_knowledge_search`, `studio_knowledge_command`, `studio_knowledge_versions` 셋이고, 모두 메모리 조회다. `hilbench_` 접두사가 없다. `tools/call`은 이 세 이름 밖이면 `-32012`이다.

### 구현을 읽기 전에 지시서에서 센 기대(TS-5)

- **스냅샷.** 세 구분과 근거(HC 순서·중복), alias 중복·빈 문자열, KB 바이트, 버전 셋, `Declared`/`NotDeclared`가 되돌려 읽어도 같다. 문제 여섯 갈래는 각각 구분되고 빈 카탈로그로 대신하지 않는다.
- **개정.** MCP lifecycle의 버전 협상: 서버가 지원하는 개정이면 같은 개정, 아니면 지원하는 다른 개정이다. 최신을 권한다.
- **결과.** 도구의 모든 답에 대역 표시가 있다. 선언 없음을 실제 hilbench로 적지 않는다.
- **오류.** 초기화 전의 도구 요청, 모르는 메서드, 잘못된 JSON, 겹친 키, 모르는 도구, 잘못된 인자, 줄 한도는 각각 구분되는 JSON-RPC 오류이고, 그 뒤에도 연결이 이어진다. ping은 빈 결과이고, EOF에서 종료 코드 0이다.

### 코드와 문서의 대조

- **개정.** `REVISIONS = ["2025-11-25", "2025-06-18", "2024-11-05"]`다. 요청이 셋 가운데 하나면 그대로, 아니면 `2025-11-25`다. lifecycle 규칙과 문서 3.1절과 같다.
- **초기화.** 초기화 응답의 `capabilities`는 `{"tools":{}}`뿐이다. `initialized` 알림 전의 `tools/*`는 `-32010`이다.
- **스냅샷 문제.** 스냅샷을 쓸 수 없으면 `initialize`가 `-32020`과 `detail`(종류, 상세, 발췌)을 준다. 세션을 Ready로 만들지 않는다. 대역 표시는 `NotDeclared`가 아니라 `unavailable`이다(문서 2.3절, 3.2절).
- **params.** `tools/list`·`tools/call`·`ping`의 params는 명시한 키와 객체 `_meta`만 받는다(`only`). 그래서 MCP가 허용하는 `_meta`를 거절하지 않는다. 도구 arguments는 schema와 정확히 같아야 한다.
- **ID.** 문자열과 정수 토큰만 받고, 원문 그대로 돌려준다. null·소수 ID는 `-32600`이다.
- **한도.** stdin 한 줄 65,536바이트(+CR 한 바이트 보관), 스냅샷 65,536바이트, 검색 32건이고 모두 코드 상수다. 응답은 접점 10의 262,144바이트를 넘으면 `-32014`다. 넘은 것은 오류나 `truncated`로 보이고 조용히 자르지 않는다.
- **보장하지 않는 것.** 문서 5절에 지시서 수용 기준 15의 다섯이 모두 있다. 다섯째는 ADR 0012를 함께 가리킨다.

### 변이

하나씩 걸고 `cargo test --locked -j 4 --no-fail-fast -p hbs_knowledge_mcp`를 돌렸다. PowerShell에서 직접 돌렸고, 끝날 때마다 원래 바이트로 되돌렸다. 모두 끝난 뒤 `git status --porcelain`은 비어 있고, 실행 기록(`target\zz-t043-*.log`)은 지웠다.

| # | 변이 | 결과 |
|---|---|---|
| K1 | 미검증 값을 `known`으로 냄 | 잡힘(6개) |
| K2 | 근거 HC ID를 정렬함(순서·중복을 잃음) | 잡힘(5개) |
| K3 | `NotDeclared`를 빈 시나리오의 `declared`로 냄 | 잡힘(3개) |
| K4 | 스냅샷 문제를 `initialize`에서 알리지 않음 | 잡힘(1개): `native_server_exposes_each_snapshot_problem_and_rejects_bad_argv` |
| K5 | 모르는 개정을 그대로 되돌림 | 잡힘(2개) |
| K6 | 검색의 `truncated`를 늘 거짓으로 냄 | 잡힘(1개): `missing_ambiguous_not_declared_and_search_limit_are_explicit` |
| K8 | 도구 결과에서 대역 표시를 뺌 | 잡힘(5개) |

## 수용 기준 대조

| 기준 | 판정 | 근거 |
|---|---|---|
| 1 스냅샷 되돌려 읽기 | 확인됨 | 손으로 쓴 fixture와 생성 입력 180개의 시험. K1·K2·K3 |
| 2 스냅샷 문제 | 확인됨 | 여섯 갈래와 잠근 파일·폴더, 작은 임의 바이트. K4 |
| 3 초기화 | 확인됨 | 위 "코드와 문서의 대조"와 개정 시험. K5 |
| 4 도구 목록 | 확인됨 | 조회 셋뿐이고, 원문 목록을 문서 4절과 대조한다 |
| 5 조회 결과 | 확인됨 | 검색 순서와 한도, 명령 전체 값, "찾지 못함", 버전. K6 |
| 6 대역 표시 | 확인됨 | 정상·도메인 실패·프로토콜 오류·목록 모두. K8 |
| 7 프로토콜 오류 | 확인됨 | 구분되는 코드와, 각 오류 뒤의 ping 원문 |
| 8 ping과 EOF | 확인됨 | native 서버 시험 |
| 9 스냅샷 문제로 띄운 서버 | 확인됨 | `initialize`의 `-32020`과 종류. K4 |
| 10 결정성과 panic 없음 | 확인됨 | 임의 stdin 512개의 반복 대조 |
| 11 실행 인자 | 확인됨 | 한글·공백 경로, 다른 꼴의 argv는 종료 코드 2 |
| 12 접점 10 클라이언트와의 짝 | 확인됨 | `existing_i10_mcp_client_lists_and_calls_the_native_server` |
| 13 규칙 7 | 확인됨 | 위 검색 |
| 14 끝없이 기다리지 않음 | 확인됨(보고서와 구조) | 시험은 T040·T056 감독(`bounded.rs`) 아래에서 돈다. 개발자의 무응답 변경은 30.03초에 실패했고 프로세스 0개였다. 이 리뷰에서 다시 돌리지는 않았다 |
| 15 설명 문서 | 확인됨 | 1~6절. 4.9와의 대조, 보장하지 않는 것 |
| 16 의존과 gate | 확인됨 | 위 의존 트리, gate PASS |

## 결함

없음.

## 이전 결함의 상태

없음(1회차).

## 지시서의 문제

없음.

## 관찰(결함 아님)

1. **스냅샷 문제는 `initialize`의 오류로만 알려진다.**
   - 지시서가 허용한 자리이고(기준 9), 문서가 그렇게 적었다.
   - 실제 에이전트가 MCP 서버의 초기화 오류(`-32020`과 `data.detail`)를 사용자나 모델에게 보이는지는 연동 미검증이다. 도구 목록이 비는 것으로만 드러날 수 있다.
   - 쓰는 쪽(T046)이 띄우기 전에 무엇을 확인할지는 그 작업의 일이다.
2. **규칙 7은 코드의 호출 관계로 지켜지고, gate가 막지는 않는다.**
   - 이 패키지는 허용된 일반 의존으로 `hbs_rpc`를 쓴다. `hbs_rpc`에는 프로세스를 띄우는 `connect`·`run`이 있다.
   - 지금은 메시지 해석 타입만 부른다(위 검색). 그러나 나중에 이 패키지가 `hbs_rpc::connect`를 부르게 바뀌어도, gate의 의존 방향 검사(`hbs_hilbench`·`hbs_agent`·`hbs_project` 금지)는 그것을 잡지 않는다.
   - 리뷰의 검색이 지금의 유일한 확인이다.

## 확인하지 못한 것과 이유

- 실제 에이전트(Claude·Codex·Copilot)의 MCP 클라이언트와 맞는지: 실제 에이전트를 띄우지 않는다(ADR 0012). 연동 미검증이다.
- 기준 14의 무응답 변경: 이 리뷰에서 다시 걸지 않았다. 감독은 T056 리뷰에서 같은 방식(무응답 탐침, 30초, 남은 프로세스 0)으로 확인했다.
- 616233b(T054) 위의 시험 병합: 매니저가 재게이트를 따로 맡긴다.

## gate 출력

main의 사본(`D:\hbstudio\tools\gate.ps1`)을 PowerShell 도구에서 직접 돌렸다. 시험 병합 트리는 ee618e54, `-ChangeBase acf1357d7cd2922adf6bfa401e2512f2f92e7a65`, 13:57:10~13:59:22다. 시험 줄은 줄였다(시험 결과 줄 553개 모두 ok, 합계 553 passed, FAILED 0):

```text
[gate] START inputs
[gate] Brief=D:\hbstudio-wt\coord\tasks\T043-knowledge-channel\brief.md; change-base=acf1357d7cd2922adf6bfa401e2512f2f92e7a65
[gate] START toolchain
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc; tree=D:\hbstudio-wt\review
[gate] START format
[gate] START clippy
[gate] START tests
[gate] START dependencies
[gate] Architecture: 11 workspace modules; R1, R2, dependency directions and Zed sources PASS
[gate] Licenses and sources: target x86_64-pc-windows-msvc; normal, build and dev dependencies; all features
[gate] Metadata: 636 external packages before target filtering, not a checked-package count; publication restrictions cleared by exact Cargo IDs
[gate] START paths
[gate] Paths: 15 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
```
