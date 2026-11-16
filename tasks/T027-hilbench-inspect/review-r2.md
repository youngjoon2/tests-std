# T027 r2 리뷰
- task: T027-hilbench-inspect | round: 2 | reviewed_commit: 7f31bc575546572bde6f6ae2101a6415e8b05b93
- main_at_review: c6626237fe69034ef0be94d1be99ceb3410e123a | merge_tree: feba7618cf944a988d5893c548aa0dfbcca48752 | conflict: 없음
- gate_on_merge: PASS | verdict: PASS (경미 3)
- reviewer: reviewer-hbstudio-2 (review worktree `D:\hbstudio-wt\review-2`)
- 대상: 기준 13a1b6b부터 7f31bc5까지의 전체다(커밋 5811680, 7f31bc5). r1은 막힘으로 끝나 리뷰하지 않았다. 수정 전달(`fix-r2.md`)은 시험용 `futures` 승인 하나다.

연동 미검증. 실제 hilbench로 확인한 것이 아니다(TS-10).

## 수행한 검증

1. **3절 절차** (`$wt = D:\hbstudio-wt\review-2`)
   - 0단계: `status --porcelain` → 비어 있음.
   - 1단계: main = `c6626237fe69034ef0be94d1be99ceb3410e123a`(매니저가 알린 값과 같다).
   - 2~4단계: `switch --detach c662623` → `merge --no-ff --no-edit 7f31bc5` 충돌 없음. 시험 병합 커밋은 `e1f93e0b917992509ed86e50151a0c5c63b98470`, `HEAD^{tree}`는 `feba7618cf944a988d5893c548aa0dfbcca48752`다.
   - 5단계: 같은 PowerShell 호출 안에서 `D:\hbstudio\ops\env.ps1`(→ `hbstudio env OK: release: 1.98.1, host: x86_64-pc-windows-msvc, cwd=D:\hbstudio-wt\review-2`)을 돌린 뒤, main의 `tools\gate.ps1 -Tree $wt -Brief …\T027-hilbench-inspect\brief.md -ChangeBase c662623…`를 돌렸다. 시작 전 여유 commit은 12.8 GiB였다.
     - 결과: PASS, exit 0. 통과한 시험은 333개다. gate 전체는 145초였다.
     - `hbs_hilbench`의 새 시험: lib 8개(연결·가짜 서버) 1.74초, `inspect_decode.rs` 8개 0.21초. 기존 `queries.rs` 14개, `duplicates.rs` 7개, `properties.rs` 2개는 그대로 통과했다.
   - 6단계: `git diff --stat c662623...7f31bc5` → 15개 경로, +1961 −8이다. 모두 수정 가능 경로와 허용된 보호 경로 안이다(gate `Paths: 15 changed paths authorized`).
     - `Cargo.toml`: 일반 의존의 `serde` 줄이 빠지고, dev 의존에 `futures = "=0.3.31"`(기본 기능 없이 `std`·`async-await`·`executor`)가 더해졌다. 결정 1의 문장과 같다.
     - `Cargo.lock`: `hbs_hilbench` 항목에서 `futures`가 더해지고 `serde`가 빠진 두 줄뿐이다. 새 외부 패키지는 없다.
   - gate 뒤 남은 것: 이 worktree의 `target\` 아래 실행 파일로 도는 프로세스는 없었다. `target\inspect-tests`는 관찰 1.

2. **구현을 읽기 전에 정한 기대값**(HC-005·085·207~212, 문서 04 §1 L15·§6 L84~L85, Windows 경로 규칙)
   - 실행: argv `mcp`, `serve`, `--workspace`, `<작업 폴더>`. 부모 환경 + `HILBENCH_BUSY_POLICY=fail`. 강제 종료하지 않는 종료 정책. 구현이 같다(`wire.rs` `inspect_launch`).
   - 도구: 이름이 정확히 `hilbench_inspect_script`, `inputSchema.properties`에 `path`, `required`에 그 밖의 키 없음. 구현이 같다(`inspect_tool`. 같은 이름 둘은 모호로 거절한다).
   - 결과의 자리와 규칙은 T029 리뷰 수행한 검증 2의 표와 같다(content의 text 원소 하나, envelope 정수 1·`ok`·`data`/`error`, data의 `errors` 필수, 위치 객체의 아는 키 다섯과 타입, `truncated` 선택 참/거짓, `null`은 오류). 구현이 같다. `command_samples: null`도 형태 오류다(`optional`이 `null`을 거절한다).
   - 경로(작업 폴더 `C:\FAKE-ONLY\w`)

     | 입력 | 기대 | 구현(탐침으로 확인) |
     |---|---|---|
     | `C:\FAKE-ONLY\w2\a.csv`, `w\..\a.csv`, `D:\FAKE-ONLY\w\a.csv` | 밖 | 밖 |
     | `w\sub\..\..\w2\a.csv` | 밖 | 밖 |
     | `C:a.csv`, `\a.csv`, `\??\C:\…` | 상대(오류) | `Relative` |
     | `\\?\C:\…`, `\\.\C:\…` | 장치 접두사(오류) | `DevicePath` |
     | `\\S\SH\w\..\..\x.csv` | Win32는 `\\S\SH\x.csv`로 멈춘다 | `EscapesRoot`(보수적 거절) |
     | `w\.. \x.csv`, `w\sub \a.csv`, `w\sub.\a.csv` | Win32는 `.. `를 부모로 바꾸지 않고 `sub.`는 `sub`로 바꾼다 | 셋 다 `AmbiguousComponent`(보수적 거절) |
     | `C:\FAKE-ONLY\W\A.CSV`, `C:/FAKE-ONLY\w/a.csv` | 안 | 안 |
     | `w\NUL`, `w\sub\nul` | Win32는 `\\.\NUL`(장치)로 연다 | **안(`Ok`)**. F2 |

     - Win32의 해석은 이 PC(Windows 10.0.26200)에서 `GetFullPathNameW`로 확인했다. 파일은 만들거나 열지 않았다.
     - 같은 확인에서 `COM1`, `CON`, `AUX`, `LPT1`, `CONIN$`, `COM1.csv`, `NUL.csv`는 그대로 남았다. 바뀌는 것은 `NUL`뿐이다.

3. **변이 시험**
   - 방법: 원문에 한 번만 나오는 자리를 바꾼 뒤 `cargo test -j 4 --locked --no-fail-fast -p hbs_hilbench --lib --test inspect_decode`를 돌렸다. 변이마다 원래대로 되돌렸고, cargo는 한 번에 하나만 돌렸다.
   - 살아남은 둘은 컴파일되었고 시험 16개가 모두 통과했다(로그에서 확인).

   | # | 변이 | 결과 |
   |---|---|---|
   | P1 | `..`를 `.`처럼 버림 | 잡힘 |
   | P2 | 드라이브·공유 루트 비교를 뺌 | 잡힘 |
   | P4 | 끝 점 거절을 뺌(끝 공백만 거절) | 잡힘 |
   | P5 | UNC server/share를 대소문자 그대로 비교 | 잡힘 |
   | D1 | `truncated`가 없으면 "잘리지 않음" | 잡힘 |
   | D2 | `isError`를 무시 | 잡힘 |
   | D3 | `content` 원소가 여럿이면 첫 원소를 씀 | **살아남음** (F1) |
   | D4 | `line`에 문자열을 허용 | 잡힘 |
   | D5 | 문자열도 객체도 아닌 오류 원소를 문자열 오류로 받음 | 잡힘 |
   | D6 | `command_samples: null`을 받음 | 잡힘 |
   | D7 | 오류 원소의 형태 종류 `ExpectedStringOrObject`를 `ExpectedObject`로 바꿈 | **살아남음** (F3) |
   | S1 | 준비를 다시 시작할 수 있게 함 | 잡힘 |
   | S2 | 경로 판정 결과를 무시하고 보냄 | 잡힘(`bad_paths_never_reach_server`) |
   | S3 | 검사 실행의 환경을 `ExplicitOnly`로 | 잡힘 |
   | T1 | `required`의 모르는 키를 무시 | 잡힘 |
   | T2 | 같은 이름의 도구가 여럿이면 하나를 고름 | 잡힘 |

4. **사건 구동과 ping(매니저가 물은 1)**: 코드와 시험을 읽었다.
   - 가짜 서버(`inspect_tests.rs` `peer_entry`)는 `initialize`와 `tools/call`의 응답 전에 각각 `{"id":"server-ping","method":"ping"}`을 보낸다(75~84행).
   - 그 자리에서 다음 줄을 읽어 `{"jsonrpc":"2.0","id":"server-ping","result":{}}`와 같은지 단정한다. 같을 때만 실제 응답을 보낸다. 답이 다르면 가짜 서버가 비정상 종료한다. 그러면 시험의 `Inspection` 기대가 깨진다.
   - 시험은 공개 표면대로 `drive`(사건 스트림과 응답 future를 함께 poll)로 구동한다.
   - 수신 기록에서 ping 답 둘을 센다(354~356행). 사건 목록에 `ServerRequest { reply: Ok(()) }`가 있다.
   - T020의 ping 시험이나 `hbs_rpc`의 가짜 서버를 쓰지 않는다. 가짜 서버는 이 크레이트의 시험 실행 파일을 libtest 인자로 다시 띄운 것이다.

5. **한 번만 보낸다(매니저가 물은 2)**
   - 실패 일곱 갈래(거절, 종료, 결과 객체 겹친 키, content 겹친 키, envelope 오류, 도구 실패, data 형태 오류)에서 수신 기록의 `tools/call`·`initialize`·`tools/list`가 각각 한 번이다(`call_failures…` 616~619행).
   - 무응답: stdin 닫기 뒤 `NoResponse`이고 `tools/call`이 한 번이다. 검사 future를 버린 경우 수신 줄이 정확히 넷(initialize, initialized, list, call)이라 취소 알림이 없다. 준비 중 버린 경우 수신이 `initialize` 한 줄이고, 다시 준비하면 `PreparationAlreadyStarted`다.
   - 초기화 실패 다섯은 `initialize` 한 번, `tools/list` 0번이다.
   - 제품 소스(`inspect.rs`, `inspect_path.rs`, `wire.rs`)에 `Duration`, `Instant`, `sleep`, `terminate(`, `kill`, `OwnedTree`, `thread::spawn`이 없다. 종료 정책은 `Cooperative`이고 닫기는 stdin 닫기와 대기뿐이다.
   - S1이 잡힌다.

6. **결과를 판정으로 만들지 않는다(매니저가 물은 4)**
   - `Inspection`에 PASS·실행 가능·완전함 필드가 없다. 늘 `scope: LimitedStatic`, `build: NotProvided`, `limitation()`(HC-086 문장과 문서 04 §3 L45)을 갖는다.
   - 빈 `errors`는 그대로 빈 목록이고, `truncated`가 없으면 `Unknown`이다(`empty_errors…`).
   - 문자열 오류는 글자 그대로(줄바꿈 포함), 위치 객체는 원소 전체 원문과 아는 값이다. 큰 정수, `-0`, `" 002 "`, `"0001"`이 글자 그대로 `row_reference()`로 나온다. `message` 없는 객체와 `{}`도 위치 오류로 남는다.
   - 출처는 `hilbench 검사(inspect)`다.
   - D1·D5·D6이 잡힌다.

7. **연동 문자열(매니저가 물은 6)**
   - 제품 소스에서 다음을 찾았다: `hilbench_inspect_script`, `HILBENCH_BUSY_POLICY`, `"mcp"`, `"serve"`, `--workspace`, `inputSchema`, `isError`, `"content"`, `"truncated"`, `command_samples`, `"errors"`, `"path"`, `"tc"`, `"sequence"`, `"line"`, `"text"`, `structuredContent`.
   - 문자열로는 모두 `wire.rs`에만 있다.
   - `inspect.rs`에 걸린 둘은 문자열이 아니다. 주석의 `isError`와 공개 필드 이름 `command_samples`다.
   - 상수마다 HC 주석이 있다(62~85행).

8. **ShapeProblem에 더한 넷(매니저가 물은 5)**
   - 더한 것: `ExpectedInteger`, `ExpectedStringOrInteger`, `ExpectedStringOrObject`, `ExpectedSingleText`.
   - 쓰는 곳은 검사 해석의 함수뿐이다(`wire.rs` 707·715·780·782·797행). 조회 코드는 이 넷을 내지 않는다.
   - 조회 시험 23개는 바뀌지 않았고 통과한다. 그래서 조회의 동작은 그대로다.
   - 접점 문서 쪽은 F3.

## 수용 기준 대조

| 기준 | 판정 | 근거 |
|---|---|---|
| 1 실행 요청 | 충족 | `launch_spec_and_lexical_paths…`: 한글·공백 실행 파일과 작업 폴더, 네 argv, CWD, 상속+덮어쓰기, `Cooperative`. 프로세스 없이 확인한다. S3가 잡힌다 |
| 2 초기화와 도구 확인 | 충족 | 목록 한 번(`list_changed` 알림 뒤에도), 이름·`path`·`required`, 이름이 비슷한 도구는 없음으로 본다, 모호, 목록 원문. 접점 10의 겹친 키(`InvalidResult`)와 `properties` 안 겹친 키(이 모듈의 Shape)가 구분된다. 초기화 실패 다섯은 원래 `McpError`다. T1·T2가 잡힌다 |
| 3 세션 소유와 닫기 | 충족 | 호출자가 `InspectSession`과 `McpEvents`를 쥔다. 닫기는 stdin 닫기와 대기뿐이다. 서버 종료 뒤 `NoResponse`, 다시 띄우지 않는다 |
| 4 인자와 경로 | 충족(경미 F2) | 역슬래시만 바꾼 원래 글자, `{"path":…}` 하나. 빈 경로·상대·밖·형제·`..` 탈출·다른 드라이브·다른 공유·장치 접두사·폴더 자체를 보내기 전에 거절한다. 실제 세션에서 거절된 다섯이 `tools/call` 0번이다. `NUL` 구성요소는 F2 |
| 5 한 번만 | 충족 | 수행한 검증 5 |
| 6 결과의 구분 | 충족(경미 F1) | 다섯 갈래(`Inspection`, `Envelope`, `ToolFailure`, `Invalid`, `Mcp`)가 구분되고 원문이 붙는다. `isError`가 우선하고 안의 envelope을 보존한다. `structuredContent`로 대신 읽지 않는다. "원소 둘 이상"을 고정하는 시험이 없다(F1) |
| 7 data | 충족 | 순서, 문자열/위치, 원문, 아는 키의 타입, 원소 index와 원소 발췌, 세 잘림 상태, samples 원문(안의 겹친 키 보존) |
| 8 성격 | 충족 | 수행한 검증 6 |
| 9 위치 값 | 충족 | `row_reference()`가 원래 글자를 준다. `line`은 토큰으로만 보존하고 이동에 쓰라고 하지 않는다 |
| 10 요청의 기록 | 충족 | 원래 경로, 송신 경로, 작업 폴더, 개정, 도구 객체 원문, 응답 원문 |
| 11 근거 | 충족 | 26개 행. 모든 표면과 결과 종류에 붙고 모두 미검증이다 |
| 12 ping | 충족 | 수행한 검증 4 |
| 13 연동 문자열 | 충족 | 수행한 검증 7 |
| 14 panic 없음과 결정성 | 충족 | 작은 임의 결과 1,024개와 fixture 셋의 모든 접두사·글자 손상. 입력이 작다 |
| 15 조회 불변 | 충족 | 기존 조회 시험 23개가 바뀌지 않았고 gate가 통과했다 |
| 16 접점 문서 | 충족(경미 F3) | 9.1~9.6. 지시서가 든 "가정하면 안 되는 것" 일곱이 모두 있다 |

## 결함

F1 [경미] `crates/hbs_hilbench/tests/inspect_decode.rs` 165행(`strict_carrier_envelope_and_known_field_types`의 `{"content":[{},{}]}`)
- 어긴 요구: 수용 기준 6의 "envelope이 정해진 자리에 없음(원소 없음, **둘 이상**, text가 아님)", HC-207 "원소가 둘 이상이거나 … 형태 오류다", TS-1.
- 실패 방식
  - "둘 이상"을 시험하는 입력은 `[{},{}]` 하나다. 그 원소에는 `type`이 없어서, 원소 수와 관계없이 형태 오류가 된다.
  - 그래서 `wire.rs` 704행의 `let [item] = content.as_slice() else {…}`를 첫 원소를 쓰게 바꾼 변이 D3에서 시험 16개가 모두 통과한다.
  - 그 상태에서는 `{"content":[{"type":"text","text":<ok:true, errors:[]>},{"type":"text","text":<다른 것>}]}`가 성공한 검사 보고(`Inspection`)로 나온다. 둘째 원소는 조용히 버려진다.
  - 지금의 코드는 바르다. 코드를 읽어 확인했다.
- 경미로 본 이유
  - 지금 동작에는 결함이 없다.
  - 병합된 대역(T029)의 `mcp-two-content`(같은 text 원소 둘)가 T030의 계약 시험에서 이 경로를 실제로 지난다.
  - 시험만 빠진 경우를 T023 F1·T029 F1에서도 경미로 매겼다. `reviewer.md` 6절의 "동작을 잡지 못하는 테스트"로 읽으면 주요일 수 있으니 매니저가 다르게 보면 그에 따른다.

F2 [경미] `crates/hbs_hilbench/src/inspect_path.rs` 19~30행(`ordinary`)과 `docs/interfaces/hbs_hilbench.md` 9.2절의 "Win32에서 다르게 정리될 수 있는 … 구성요소는 거절한다"
- 어긴 요구
  - HC-210 "검사할 파일은 … 작업 폴더 안에 있어야 하고, 밖의 경로 … 는 서버에 보내지 않는다"
  - 수용 기준 4(작업 폴더 밖의 경로는 보내기 전의 오류)
  - 접점 문서 9.2의 위 약속
- 실패 방식
  - 작업 폴더 `C:\FAKE-ONLY\w`에 대해 `C:\FAKE-ONLY\w\NUL`과 `C:\FAKE-ONLY\w\sub\nul`을 판정기가 "안"(`Ok(())`)으로 받는다(탐침).
  - 이 PC의 Win32(`GetFullPathNameW`, Windows 10.0.26200)는 둘을 `\\.\NUL`, 즉 작업 폴더 밖의 장치로 바꾼다.
  - 그래서 그 경로는 `{"path":"C:/FAKE-ONLY/w/NUL"}`로 서버에 간다.
  - 재현: 작업 폴더 `C:\FAKE-ONLY\w`로 준비된 세션에 `inspect(r"C:\FAKE-ONLY\w\NUL".into())`. 프로세스 없이는 `inspect_path::contained(Path::new(r"C:\FAKE-ONLY\w"), Path::new(r"C:\FAKE-ONLY\w\NUL"))`가 `Ok(())`다.
- 경미로 본 이유
  - 호출자는 저장된 TC 파일의 경로를 준다. `NUL`이라는 이름의 파일은 보통의 Win32 API로 만들 수 없다.
  - `NUL` 장치는 빈 입력이다. 이 PC에서 같은 확인을 한 `COM1`·`CON`·`AUX`·`LPT1`·`COM1.csv`·`NUL.csv`는 장치로 바뀌지 않았다. 다른 Windows 판의 동작은 확인하지 않았다.
  - 문서가 이미 "물리적 경계의 보안 보장이 아니다"라고 적는다. 다만 Win32 재해석을 거절한다는 문장은 이 경우와 맞지 않는다.

F3 [경미] `docs/interfaces/hbs_hilbench.md` 4절의 오류 종류 표 `Shape` 줄(91행)과 9.3절, 그리고 `crates/hbs_hilbench/src/error.rs` 41~44행
- 어긴 요구: 수용 기준 16(오류 종류를 설명 문서에 적는다), TS-1.
- 실패 방식
  - 공개 열거형 `ShapeProblem`에 넷(`ExpectedInteger`, `ExpectedStringOrInteger`, `ExpectedStringOrObject`, `ExpectedSingleText`)이 더해졌다.
  - 그런데 접점 문서 4절의 `Shape` 줄은 예전 여덟 종류만 들고, 9.3절은 종류를 들지 않는다. 호출자는 문서만으로는 검사 결과의 형태 오류에 어떤 종류가 오는지 모른다.
  - 시험도 이 넷을 단정하지 않는다. 오류 원소의 종류를 `ExpectedObject`로 바꾼 변이 D7에서 시험이 모두 통과한다.
  - `ShapeProblem`은 `#[non_exhaustive]`가 아니라서, 확정된 접점 7의 열거형에 갈래를 더한 것은 그것을 빠짐없이 match하는 호출자에게 컴파일 오류가 된다. 지금 워크스페이스에는 그런 호출자가 없다.
- 경미로 본 이유
  - 조회 쪽은 이 넷을 내지 않는다. 그래서 조회의 동작과 4절 표의 조회에 대한 뜻은 그대로다.
  - 형태 오류의 경로와 발췌는 시험이 고정한다.

## 매니저가 물은 것

1. **사건 구동과 ping 시험**: 호출자 구동이고, 시험은 이 작업의 가짜 서버가 초기화와 검사 응답 앞에 ping을 보내고 실제 답을 단정한 뒤에만 결과를 준다. T020의 시험에 기대지 않는다(수행한 검증 4).
2. **한 번만 보낸다**: 거절, 종료, 형태 오류(접점 10과 이 모듈 둘 다), 무응답, future 포기 모두에서 재전송과 취소가 없다. 타이머와 강제 종료가 없다(수행한 검증 5).
3. **경로 판정**
   - 부모 참조, 다른 드라이브, 다른 UNC 공유, 장치 접두사(`\\?\`, `\\.\`)는 밖이나 오류다. `\??\`도 상대로 거절된다.
   - Win32가 바꾸는 끝 점, 공유 루트 위의 `..`는 보수적으로 거절한다.
   - 밖을 안으로 보는 경우는 `NUL` 구성요소 하나를 찾았다(F2).
   - 거절된 경로는 서버에 가지 않는다(S2가 잡힌다).
4. **판정으로 만들지 않음**: 그렇다(수행한 검증 6).
5. **ShapeProblem 넷**: 조회의 동작은 그대로다. 접점 문서와 시험이 그 넷을 다루지 않는다(F3).
6. **연동 문자열**: 17개 문자열 모두 `wire.rs`에만 있다(수행한 검증 7).
7. **`target\inspect-tests`**: 관찰 1.
8. **접점 7 문서 9절이 T030과 T036의 발판으로 충분한가**: 관찰 2.

## 관찰(결함 아님)

1. `target\inspect-tests`
   - 시험의 `Fixture`는 세션을 닫지만 자기 폴더를 지우지 않는다. lib 시험이 한 번 돌 때마다 `<pid>-<n>` 폴더 28개(각각 `received.jsonl` 하나)가 남는다.
   - 이 리뷰의 gate 한 번 뒤에는 28개, 9,396바이트였다. 변이까지 lib 시험을 17번 돌린 뒤에는 436개, 147,282바이트다. dev-a에는 인수 때 53개, 17,735바이트였다.
   - `hbs_rpc`의 `target\mcp-tests`(실행마다 51개)와 같은 종류다. `target\` 아래라 규칙 위반은 아니다.
   - 이 리뷰가 review-2에 남긴 `target\inspect-tests`는 지웠다.
2. **9절이 다음 작업의 발판으로 충분한가**
   - **T030**: 충분하다. 실행 요청, 연결, 사건 구동, 준비, 검사, 닫기의 순서와 결과의 다섯 갈래, 근거, 대역에 줄 argv(`mcp serve --workspace <dir>`)가 다 있다. 다만 `cwd`가 작업 폴더 자체라 T030의 시험은 그 폴더를 만들어 두어야 한다(접점 10이 실행 전에 확인한다).
   - **T036**: 그대로는 부족하다.
     - 결정 2의 근거가 "M6의 job 조회도 같은 연결을 쓴다"인데, 세션 타입이 검사 전용이다.
     - `InspectSession`은 `McpClient`를 비공개로 쥔다. `prepare()`는 검사 도구가 없으면 실패하며 stdin을 닫는다.
     - 그래서 검사 도구가 없고 실행 도구만 있는 서버는 같은 세션으로 job을 다룰 길이 없다. 도구 확인도 검사 도구 하나에 묶여 있다.
     - T036은 세션의 범위와 준비(기능별 도구 확인, 한 기능이 쓸 수 없을 때 다른 기능의 처리)를 접점 변경으로 다뤄야 한다. 그 지시서가 이 점을 문제로 적기를 권한다.
3. 탐침 결과 가운데 결함이 아닌 것은 수행한 검증 2의 표에 있다. Windows의 대소문자 구분 폴더(폴더별 case-sensitive 속성), symlink·junction, 8.3 이름은 문서 9.2가 보장하지 않는다고 적은 범위라 결함으로 세지 않았다.

## 지시서의 문제

없음. r1의 막힘(시험에 필요한 `futures`)은 수정 전달이 풀었다.

## 확인하지 못한 것과 이유

- 실제 hilbench가 필요한 것 전부다(개정, 서버 요청, envelope 자리, 위치 키, 경로 수용, 환경 변수의 효과). 이 PC에 설치본이 없다. 대역 통과는 연동 완료가 아니다(TS-10).
- 실제 argv로 대역을 띄우는 끝에서 끝까지의 확인. T030의 범위다.
- 다른 Windows 판에서 예약 장치 이름의 해석(F2). 이 PC 하나에서만 확인했다.
- 모델 계층의 쓰임(저장 여부, revision 연결, 행 찾기). 이 작업의 범위 밖이다.

## gate 출력

시험 병합 트리에서 main 사본으로 돌린 실행이다. 단계 줄, `hbs_hilbench` 부분, 끝부분을 원문에서 옮긴다. 실행한 명령 줄(`>`로 시작)과 다른 패키지의 시험 줄은 줄였다(모두 ok, 합계 333개). 전체 출력은 `C:\Users\venbo\AppData\Local\Temp\claude\4f60777b415b3086\b3278223-b180-4103-aeb6-207616dfc8ff\scratchpad\t027r2_gate.txt`에 있다.

```text
hbstudio env OK: release: 1.98.1, host: x86_64-pc-windows-msvc, cwd=D:\hbstudio-wt\review-2
[gate] START inputs
[gate] Brief=D:\hbstudio-wt\coord\tasks\T027-hilbench-inspect\brief.md; change-base=c6626237fe69034ef0be94d1be99ceb3410e123a
[gate] START toolchain
[gate] Rust 1.98.1 / x86_64-pc-windows-msvc; tree=D:\hbstudio-wt\review-2
[gate] START format
[gate] START clippy
[gate] START tests
…
     Running unittests src\lib.rs (target\debug\deps\hbs_hilbench-0ad26cfec43d2678.exe)

running 8 tests
test inspect_tests::peer_entry ... ok
test inspect_tests::launch_spec_and_lexical_paths_are_exact_without_process_or_file_reads ... ok
test inspect_tests::bad_paths_never_reach_server ... ok
test inspect_tests::prepare_once_and_inspect_drive_ping_and_retain_request_and_raw_response ... ok
test inspect_tests::silence_remains_pending_until_close_or_caller_abandonment_without_retry ... ok
test inspect_tests::initialization_failures_remain_unavailable_with_original_mcp_reason ... ok
test inspect_tests::call_failures_preserve_original_mcp_results_and_never_resend ... ok
test inspect_tests::tool_checks_preserve_list_and_distinguish_rpc_from_domain_duplicates ... ok

test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.74s

     Running tests\duplicates.rs (target\debug\deps\duplicates-5289294b6be86bf5.exe)
…
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s

     Running tests\inspect_decode.rs (target\debug\deps\inspect_decode-1da1529a978d4eeb.exe)

running 8 tests
test inspect_fixture_bytes_are_utf8_lf_without_bom ... ok
test mixed_errors_keep_order_spelling_raw_and_limited_scope ... ok
test empty_errors_and_three_truncation_states_never_claim_pass ... ok
test duplicate_read_objects_fail_and_opaque_interiors_remain_raw ... ok
test failure_classes_are_distinct_and_tool_failure_retains_envelope_detail ... ok
test bad_element_rejects_whole_list_with_index_and_original_element ... ok
test strict_carrier_envelope_and_known_field_types ... ok
test arbitrary_small_tool_results_are_total_and_deterministic ... ok

test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.21s

     Running tests\properties.rs (target\debug\deps\properties-df415bfd21ca6711.exe)
…
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.08s

     Running tests\queries.rs (target\debug\deps\queries-daf578e016b0fa1d.exe)
…
test result: ok. 14 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
…
[gate] START dependencies
[gate] Architecture: 8 workspace modules; R1 and dependency directions PASS
[gate] Licenses: 50 external packages checked regardless of publication restrictions; workspace membership uses exact Cargo IDs
[gate] START paths
[gate] Paths: 15 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
GATE_EXIT=0
elapsed s: 145.1
```
