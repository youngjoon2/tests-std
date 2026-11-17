# T048 hilbench 실행의 계약 시험: 대역의 실행 쪽을 띄워 job과 결과 요약을 끝에서 끝까지 (`hbs_hilbench_double`의 시험과 대역)
- task: T048-run-contract | assignee: dev-a | worktree: D:\hbstudio-wt\dev-a
- branch: task/T048-run-contract | base: main@__MAIN__ | Instruction-Rev: 10

> 초안(reviewer-hbstudio-1, 2026-11-17 13:0x). 리뷰는 reviewer-hbstudio-2.
> - 이름은 main b94f03a의 접점 7 문서(`docs\interfaces\hbs_hilbench.md`) 10·11절과 대조했다.
> - T041 지시서의 번호 대신 그 문서의 절을 적었다(T041 결정 C는 11.1절의 `JobNotTerminal`, 결정 A·E는 11.4절이다).
>
> **매니저가 정할 것.** 정한 뒤 "매니저 결정"으로 옮기고 이 인용 블록은 지운다.
> - 아래 "수정 가능 경로"와 "이번에 허용하는 보호 경로"는 B를 (가)로 정한 것으로 적었다.
> - B를 (나)로 정하면 두 절에서 `crates/hbs_hilbench/`와 `docs/interfaces/hbs_hilbench.md`의 줄을 지우고, 결정 8과 수용 기준 17을 지운다.
>
> | # | 무엇 | 선택지 | 권고와 이유 |
> |---|---|---|---|
> | B | **T041 r1 리뷰 F1(경미)을 이 작업에서 함께 고치는가.** 준비 결과에 실린 결과 요약의 사용 불가(`SessionReady.summary`의 `Err`)에 그 판정의 근거 행(HC-223 등)이 없다. 고치면 해석기의 제품 코드와, 공용 근거 목록을 정확히 비교하는 대역의 `tests/inspect_contract.rs`가 같은 커밋에서 바뀌어야 한다(그래서 T041의 경로 안에서는 고칠 수 없었다) | (가) 이 작업에 넣는다. 해석기의 제품 코드, 접점 7 문서 11.1·11.5절, 대역 시험의 기대가 함께 바뀐다. 결정 1의 예외로 적는다. (나) 따로 작은 작업으로 둔다. 이 작업은 해석기를 고치지 않는다 | **(가).** 정확한 비교가 든 `tests/inspect_contract.rs`는 이 작업이 어차피 고친다(TS-11·TS-12). 따로 두면 두 작업이 같은 파일을 차례로 고치고, 같은 리뷰어가 두 번 읽는다. 바뀌는 것은 근거 목록뿐이고 동작은 아니다. 담당도 T036·T041을 한 dev-a다. 결정 1의 원칙(두 읽기의 독립)은 이 한 건만 예외로 하고, 나머지 어긋남은 그대로 보고만 한다 |
> | C | **T037 r1 리뷰 관찰 1: 두 표에 없는 주입 상황 여덟 묶음을 어디까지 넣는가** | (가) 여덟 묶음 전부를 대역 시나리오로 더한다. (나) 해석기의 결과 갈래 가운데 지금 어느 시나리오로도 끝에서 끝까지 닿지 않는 것만 더한다(아래 목록, 시나리오 9개 안팎). (다) 이 작업은 있는 27개만 쓰고, 시나리오를 더하는 작업을 따로 둔다 | **(나).** 계약 시험이 따로 보여 줄 수 있는 것은 두 구현이 같은 갈래에 닿는지다. 형태 오류의 세부(조회·요약 `data`의 타입 오류, 알려진 키의 null 등)는 해석기의 해석 시험(`tests/job_decode.rs`, `tests/summary_decode.rs`)이 손으로 쓴 fixture로 이미 덮는다. 같은 것을 대역에 다시 손으로 옮기는 비용에 비해 얻는 것이 작다. (나)의 목록은 수용 기준 9에 있다. 넣지 않는 것은 보고서에 이유와 함께 적게 한다 |
> | D | **T037 r1 리뷰 관찰 2(인자 오류 다섯이 같은 글자)와 관찰 4(취소로 끝난 job도 `exit_code:0`, `run.passed:true`)를 수용 기준의 입력으로 쓰는가** | (가) 둘 다 쓴다. 관찰 2는 대역의 글자를 가르게 고친다. (나) 관찰 4는 쓰고, 관찰 2는 "해석기가 보낸 시작 인자가 대역의 인자 검사에 걸리지 않는다"는 꼴로만 쓴다. 대역의 글자는 그대로 둔다. (다) 둘 다 쓰지 않는다 | **(나).** 관찰 4는 있는 시나리오로 비용 없이 "terminal 종류, 종료 코드, 판정 원문을 섞지 않는다"(10.3·11.4절)를 본다. 관찰 2의 다섯 갈래는 해석기가 보내기 전에 거르는 것이라(10.1·10.2절) 대역이 가를 소비자가 없다. 대역이 `-32602`를 내지 않는다는 것만으로 "Studio가 mock과 알려진 키만 보낸다"는 지시서 T037 결정 3의 목적을 본다 |

## 문제

T036(해석기의 job: 시작·조회·취소와 진행), T041(해석기의 결과 요약), T037(대역의 실행 쪽)은 같은 가정 행(HC-215~HC-224)을 서로 다른 작업에서 따로 옮겼다. 그래서 두 시험의 범위가 나뉜다.
- 해석기의 시험은 크레이트 안의 가짜 서버로 한다(접점 7 문서 10.6·11.5절).
- 대역의 시험은 해석기를 쓰지 않는다(T037, `tests/job.rs`).

실제 인자로 대역을 띄워 해석기의 실행 기능을 돌린 시험이 아직 없다. TS-7은 대역을 상대로 한 계약 시험을 요구한다. 이 작업은 M6 나눔(`D:\hbstudio-wt\coord\notes\drafts\M6-run-results-split.md`)의 R7이고, 조회(T024)와 검사(T030)의 다음 차례다. 두 구현의 읽기가 어긋나면 여기서 드러나야 한다.

함께 다룰 것
- **T037 r1 리뷰**(`D:\hbstudio-wt\coord\tasks\T037-double-job\review-r1.md`)
  - F1 [경미]: 대역이 목록에 없는 실행 도구의 호출도 실행한다. `job-no-tools`, `job-no-start`, `mcp-no-tools`, `mcp-busy`에서 `hilbench_start_run`을 부르면 정상 시작(`ok:true`, `queued`)이 된다. README의 "모르는 도구"(`-32602`) 행과 다르다. 그래서 클라이언트가 목록에 없는 도구를 부르는 회귀(HC-216 위반)를 서버의 답으로는 볼 수 없다.
  - F2 [경미]와 관찰 3: 이 패키지 시험의 폴더가 TS-12에 어긋난다.
    - `tests/job.rs`는 프로세스 ID와 번호만으로 이름을 짓고 배타적으로 만든다. 같은 이름이 남아 있으면 동작과 무관하게 panic한다.
    - `tests/inspect_contract.rs`와 `tests/contract.rs`는 `create_dir_all`로 만든다. 같은 이름이 있으면 그 폴더를 그대로 쓰고, 끝에서 폴더째 지운다.
  - 관찰 1·2·4: 인용 블록 C·D.
- **TS-11**: `tests/contract.rs`와 `tests/inspect_contract.rs`에는 대기 상한이 없다(T030 r2 리뷰 관찰 1, r3 관찰 3. r2 리뷰의 변이 D7은 240초에 끊었다). `tests/job.rs`는 줄마다 10초 상한이 있다.
- **T030 r3 리뷰 관찰 1**(결정 4): 도구는 있으나 schema 문제인 경우, 준비 뒤 입력이 열려 있음을 계약 시험에서도 본다.
- **T041 r1 리뷰 F1**(인용 블록 B).

지금 main에 들어온 것(이 작업이 기대는 것)
- **T056**: `hbs_rpc`·`hbs_hilbench`·`hbs_agent`의 시험 감독은 작업자를 중계 프로세스 아래에서 돌리고, 작업자의 출력을 RPC 사건 큐로 나르지 않는다. 작업자 안의 진단 출력은 실패해도 panic하지 않는다. 이 패키지의 시험은 그 감독을 쓰지 않는다.
- **T060**(리뷰 중): `hbs_hilbench` 시험의 `drive`가 응답 future를 사건보다 먼저 폴링해, 응답이 ping 답의 쓰기 완료 사건보다 먼저 오면 그 사건을 놓치는 경쟁. 이 패키지의 `tests/inspect_contract.rs`의 `drive`도 future를 먼저 폴링한다.
- **TS-11·TS-12**(`quality-rules.md`).

문서가 정한 것
- **흐름**: "입력 확정 후 hilbench_start_run…", "job_id 보관 → hilbench_get_job 조회 → terminal 확인. hilbench_result_summary와 artifact/log 도구로 결과를 확인한다."(문서 04 §3 L40~L42, HC-089~HC-091)
- **응답과 상태**(문서 04 §5)
  - 시작 응답과 busy 응답(L66~L72)
  - "ok는 요청 성공이지 TC PASS가 아니다."(L74)
  - "active: queued/running/cancelling, terminal: passed/failed/error/cancelled."(L75, HC-096)
  - 끊김과 재조회(L76, HC-097), 취소는 요청(L77, HC-098), 응답 유실 뒤 재전송 금지(L78, HC-099)
  - 진행(L79~L80, HC-100·HC-101)
- **결과**: "exit 0이어도 실제 TC 수와 SUMMARY 판정을 확인한다." "취소·not_run·빈 TC·누락 결과는 실행된 PASS가 아니다."(문서 05 §4, HC-112·HC-113) "reporting_complete·warnings·잘림과 files.*.exists를 확인한다."(§5, HC-121)

이 작업이 기대는 가정 행은 HC-215(결과 자리), HC-216(도구와 사용 가능), HC-217(시작 인자), HC-218(시작 결과), HC-219(세 갈래), HC-220(조회), HC-221(진행), HC-222(취소), HC-223(결과 요약), HC-224(SUMMARY 키)다. 그 밖에 HC-165·HC-168~HC-173과 Q-28~Q-34·Q-37·Q-55~Q-58이 있다.

## 목표

1. 대역 패키지의 integration test가 대역을 시나리오 이름의 사본으로, `mcp serve --workspace <dir>` 인자로 띄운다. 해석기의 공용 세션을 열고 실행 기능(시작, 조회, 진행, 취소, 결과 요약)을 끝에서 끝까지 돌린다.
2. 대역의 job 시나리오 27개와 정상, 그리고 결정 6으로 더한 시나리오마다 해석기의 결과를 고정한다. 기대는 가정 행과 세 문서(접점 7 문서 10·11절, 대역 README "MCP 실행 도구")에서 계산한다.
3. 두 구현이 어긋나는 곳을 찾으면 대역 쪽은 고치고 해석기 쪽은 보고한다(결정 1).
4. 이 패키지의 시험 넷(조회 계약, 검사 계약, 대역의 job, 새 실행 계약)이 TS-11의 대기 상한과 TS-12의 폴더 규칙 아래에서 돈다.
5. 대역이 목록에 없는 도구의 호출을 자기 계약대로 거절한다(T037 F1).

## 매니저 결정

1. **어긋남의 처리.** T024·T030의 결정 1과 같다. 기준은 가정 행이다.
   - 대역이 행과 다르면 이 작업에서 대역을 고친다.
   - 해석기가 행과 다르면 고치지 않고 결함으로 보고한다. 시험은 행의 기대값으로 남기고, gate가 실패하면 `status: blocked`로 보고한다. 기대값을 해석기에 맞추지 않는다.
   - 예외는 결정 8 한 건이다.
   - 행이 정하지 않은 것이면 둘 다 고치지 않고 멈추고 보고한다.
2. **"받는 층의 기대"의 모델 칸은 범위 밖이다.** README의 job 시나리오 표에서 모델 계층의 기대(새 실행 차단, 자동 재시작 없음, job_id 보관)는 R5의 일이다. 이 작업은 접점 10과 해석기의 칸만 본다.
3. **결과 요약의 판정은 접점 7 문서 11절을 따른다.** 이 작업은 요약의 갈래(11.2절), 사실(11.3절), "완전한 결과로 볼 수 없는 이유"와 "얻을 수 없음"(11.4절)이 그 문서대로 나오는지 본다. "통과"를 단정하는 기대를 만들지 않는다(11.5절).
4. **schema 문제에서도 입력이 열려 있음을 계약 시험에서 본다**(T030 r3 리뷰 관찰 1, 매니저 결정. 옛 인용 블록 A의 (가)).
   - 검사의 세 행(`mcp-no-path`, `mcp-extra-required`, `mcp-duplicate-properties`)에는 T030이 정상 행에 쓴 확인을 건다. 준비 뒤 입력이 열려 있음을 순서 있는 ping 교환으로 보는 것이다.
   - job의 세 행(`job-no-tools`, `job-no-start`, `job-extra-required`)에서는 남은 기능을 실제로 불러 응답을 받는다.
   - 이유: 해석기 자신의 시험(T041 수용 기준 15)은 가짜 서버를 상대로 한다. 실제 인자로 띄운 대역을 상대로 "한 기능을 쓸 수 없어도 다른 기능과 입력은 유지한다"(10.1·11.1절)를 보는 것은 계약 시험뿐이다.
5. **대역은 목록에 없는 도구의 호출을 거절한다**(T037 F1). 시나리오의 목록이 알리지 않는 실행 도구를 부르면 README "대역 자신의 오류와 종료"의 "모르는 도구" 행(`-32602`)대로 답한다. 정상과 그 도구를 알리는 시나리오의 동작은 바뀌지 않는다.
6. **시나리오를 더하는 범위**: 인용 블록 C의 권고 (나). 목록은 수용 기준 9다.
7. **관찰 2·4의 쓰임**: 인용 블록 D의 권고 (나). 수용 기준 4와 6이다.
8. **T041 F1을 함께 고친다**(인용 블록 B의 권고 (가). 결정 1의 예외).
   - 준비 결과에서 결과 요약 기능이 사용 불가이면, 호출자는 준비 결과만으로 그 판정의 근거 목록(11.5절의 결과 요약 근거)을 얻을 수 있어야 한다.
   - 고치는 방법은 네가 정한다. 다른 네 기능의 사용 불가와 근거는 바뀌지 않는다.
   - 접점 7 문서 11.1·11.5절의 해당 문장을 고친다.
9. **담당과 리뷰.** 담당은 dev-a다(T036·T041을 했다). 리뷰는 reviewer-hbstudio-2다. 기준은 T060이 병합된 main이다. 결정 8이 `hbs_hilbench`의 시험 파일을 함께 고칠 수 있고, gate의 같은 경쟁을 피하기 위해서다.

## 필독

- `AGENTS.md` (Instruction-Rev 10. 3절, 4절의 규칙 3·6, 5절, 9절)
- `docs\contracts\assumed-contract.md` HC-089~HC-101, HC-103·HC-107·HC-108·HC-111~HC-113·HC-120·HC-121, HC-165·HC-168~HC-174·HC-177, HC-196·HC-200, HC-207~HC-210, **HC-215~HC-224**, 17절
- `docs\contracts\questions-for-hilbench.md` Q-28~Q-34, Q-37, Q-55~Q-58
- `docs\interfaces\hbs_hilbench.md` 9.1(세션의 소유와 사건 구동), 9.2(도구 확인과 경로), **10절 전부(job)**, **11절 전부(결과 요약)**
- `docs\interfaces\hbs_rpc.md`의 MCP 절: `McpError`의 구분, `InvalidKind::DuplicateKey`, 종료 정책
- `docs\architecture\quality-rules.md` FB-2·FB-9, TS-1·TS-5·TS-6·TS-7·TS-10·**TS-11·TS-12**, FX-3
- `crates\hbs_hilbench_double\README.md`의 "MCP 실행 도구", "상태의 순서와 고정 값", "결과 요약의 고정 값", "job 시나리오", "대역 자신의 오류와 종료"
- `D:\hbstudio-wt\coord\tasks\T037-double-job\review-r1.md`(F1, F2, 관찰 1~4)
- `D:\hbstudio-wt\coord\tasks\T041-hilbench-result\review-r1.md`(F1)
- `D:\hbstudio-wt\coord\tasks\T030-inspect-contract\brief.md`(같은 틀), `review-r2.md`(관찰 1·2), `review-r3.md`(관찰 1·3)
- `D:\hbstudio-wt\coord\tasks\T060-test-drive-race\brief.md`(drive의 경쟁)
- `crates\hbs_hilbench_double\tests\inspect_contract.rs`(T030. 대역 사본, 사건 구동, 준비 뒤 입력 확인), `tests\job.rs`(T037. 줄마다의 상한)
- `crates\hbs_rpc\tests\support\bounded.rs`(T040·T056. TS-11의 본보기. 아래 "그 밖의 제약"의 의존 조건을 함께 본다)

## 제약

### 수정 가능 경로
- crates/hbs_hilbench_double/tests/**
- crates/hbs_hilbench_double/src/**
- crates/hbs_hilbench_double/README.md
- crates/hbs_hilbench/src/**
- crates/hbs_hilbench/tests/**
- docs/interfaces/hbs_hilbench.md

### 이번에 허용하는 보호 경로
- docs/interfaces/hbs_hilbench.md (11.1·11.5절: 준비 결과의 결과 요약 사용 불가와 그 근거. 결정 8)

### 접점
- 쓰는 접점: hilbench 클라이언트의 job과 결과 요약(접점 7 10·11절), MCP 클라이언트(접점 10)
- 제안할 접점: 접점 7의 결과 요약 사용 불가의 근거(결정 8). 공개 표면의 모양이 바뀌면 전과 후를 보고서 "접점" 절에 적는다. 그 밖은 없다

### 승인된 의존성 변경
- 없음. 매니페스트와 `Cargo.lock`은 바뀌지 않는다. 대역의 dev 의존(`futures`·`hbs_hilbench`·`hbs_catalog`·`serde_json`)은 그대로다.

### 범위 밖
- **해석기(`hbs_hilbench`)와 `hbs_rpc`의 수정**: 결정 8 밖의 어긋남은 보고서에 결함으로 적어 요청한다(결정 1).
- **모델 계층의 실행 상태**(R5): 새 실행 차단, job_id 보관과 재연결의 흐름, 조회 반복의 간격(결정 2)
- **조회(T024)와 검사(T030) 계약 시험의 기대값.** 바뀌는 것은 대기와 폴더의 방식, 결정 4의 확인, 결정 8로 바뀌는 근거 목록뿐이다.
- **인용 블록 C에서 넣지 않은 주입 상황**: 조회·요약 `data`의 형태 오류, 조회·취소 도구의 부재와 schema 문제. 보고서에 넣지 않은 이유와 함께 적는다.
- hardware 실행, Batch, 준비·Flash 인자, artifact/log 도구, 결과 파일 읽기(HC-216)

### 그 밖의 제약
- **기대값은 가정 행과 문서에서 계산한다**(TS-5). 해석기나 대역을 실행한 출력을 복사해 기대값으로 삼지 않는다. 기대값 옆에 근거(HC ID, 문서의 절)를 적는다.
- **두 구현의 내부를 기대값에 쓰지 않는다**(FX-3, `AGENTS.md` 4절 규칙 6).
  - 시험은 해석기의 공개 표면과 대역의 실행 파일만 쓴다.
  - 해석기의 fixture나 내부 타입으로 대역의 출력을 만들거나 고치지 않는다. 대역에 시나리오를 더할 때 응답은 가정 행에서 손으로 옮긴다. 대역의 실행 파일은 `hbs_hilbench`의 해석 코드로 응답을 만들지 않는다(규칙 6).
- **사건 구동.** 접점 7 9.1·10.5절에 따라 시험이 `McpEvents`를 준비·호출·닫기 동안 응답 future와 함께 구동한다.
- **사건의 단정은 도착 순서에 기대지 않는다.** 응답과 사건(ping 답의 쓰기 완료 등)의 도착 순서는 접점 10이 약속하지 않는다(T060). 사건이 있어야 한다고 단정하는 시험은 그 순서와 무관하게 같은 결과를 낸다. 기존 `tests/inspect_contract.rs`의 단정에 같은 꼴이 있으면 함께 보고, 보고서에 목록을 적는다.
- **대기 상한**(TS-11). 대역의 답이나 사건을 기다리는 모든 자리에서, 답이 오지 않으면 시험이 정해진 시간 안에 실패로 끝난다. 무엇을 기다렸는지 보이고, 자기가 띄운 프로세스를 남기지 않는다.
  - 새 시험과 `tests/contract.rs`, `tests/inspect_contract.rs`에 건다. `tests/job.rs`의 지금 상한은 유지한다.
  - 해석기는 대역을 강제 종료하지 않는 종류로 띄운다(9.1절, I8). 그래서 해석기를 거쳐 띄운 대역이 답하지 않으면, 시험이 그 대역을 해석기 안에서 끝낼 길은 없다.
  - 방법은 네가 정한다. sleep으로 되풀이해 확인하지 않는다(TS-6). 감독 아래에서 도는 시험이 하나도 돌지 않았을 때 통과하지 않아야 한다(TS-11).
  - T040·T056의 감독(`bounded.rs`)은 `hbs_rpc`를 직접 쓴다. 이 패키지의 dev 의존에는 `hbs_rpc`가 없고, 더하면 lock이 바뀐다. 매니페스트나 lock을 바꿔야만 된다고 판단되면 멈추고 보고한다.
  - 작업자 프로세스를 두는 방식이면 T056의 교훈을 따른다: 작업자의 출력이 많거나 감독이 늦게 읽어도 결과가 바뀌지 않는다. 진단 출력의 실패가 panic이 되지 않는다.
- **시험 폴더**(TS-12). 이 패키지의 시험이 `target\` 아래에 만드는 폴더는 성공하면 지운다. 실패한 시험의 폴더는 남길 수 있다. 다른 시험이나 이전 실행이 남긴 폴더와 이름이 겹쳐도 시험이 그것 때문에 실패하지 않고, 그 폴더를 열거나 덮거나 지우지 않는다. 대상은 넷 모두다(`tests/contract.rs`, `tests/inspect_contract.rs`, `tests/job.rs`, 새 시험).
- **시험 시간.**
  - 시나리오 하나에 대역 프로세스 하나(세션 하나)를 기준으로 한다. 재연결은 둘이다. 더 띄우는 경우는 이유를 보고서에 적는다.
  - 보고서에 새 시험이 띄우는 프로세스 수와, 이 패키지의 시험 전체가 gate에서 쓴 시간을 적는다.
- **띄운 대역은 남지 않는다.** 정상의 끝은 세션의 stdin 닫기와 종료 대기뿐이다. 스스로 끝나지 않는 시나리오(`job-start-silent`)는 시험이 세션을 닫아 끝낸다. 시험 뒤에 남은 프로세스를 실행 파일 경로로 확인해 보고서에 적는다. 창 정보는 읽지 않는다.
- **이 PC에서 hilbench를 찾거나 실행하지 않는다.** 대역만 쓴다. 시작 인자의 `script`는 시험이 작업 폴더 안에 만든 가짜 CSV다. 대역은 그 파일을 읽지 않는다(README "MCP 실행 도구").
- 시험 입력은 작게 둔다. cargo는 한 번에 하나다. gate와 시험은 PowerShell에서 직접 돌린다. cargo, rustc, `ops\env.ps1`은 자기 worktree 안에서만 실행한다.

## 수용 기준

gate가 도는 시험과 보고서로 확인할 수 있어야 한다. 결과의 이름은 접점 7 문서 10·11절의 이름을 쓴다.

띄우기와 정상 수명

1. 시험은 빌드된 대역을 한글과 공백이 든 폴더에 시나리오 이름의 사본으로 복사해 띄운다(T030과 같은 방식). 작업 폴더도 한글·공백 경로다. 시작의 `script`는 작업 폴더 안의 한글·공백 경로다.
2. 정상 시나리오에서 준비가 다섯 기능(검사 `inspect`, 시작 `start`, 조회 `get`, 취소 `cancel`, 결과 요약 `summary`)을 모두 쓸 수 있다고 낸다(HC-216, 10.1·11.1절, README의 도구 표).
3. 정상 수명: 시작 → 조회를 terminal까지 → 결과 요약. 시험이 확인하는 것은 다음과 같다.
   - **시작**: `StartOutcome::Started`. `job_id`는 README의 값이고 `status`는 `queued`다(HC-218). 요청 수락이며 TC PASS가 아니다(문서 04 §5 L74).
     - 실제로 보낸 인자는 `StartRecord`의 `JobRecord`(실제 arguments JSON)로 본다. `script`(HC-210의 송신 표기)와 `mode:"mock"`만이다(HC-217, 10.2절).
   - **선택 인자**: `bench_config`, `elf_path`, `report`를 준 시작을 따로 하나 둔다(같은 시나리오의 새 프로세스). 준 키만 실리고, 예시값을 기본값으로 쓰지 않는다(HC-217, 10.2절).
   - **인자 검사**: 위 두 시작 모두 대역이 `-32602 "Invalid job arguments"`로 거절하지 않는다(README "대역 자신의 오류와 종료", 결정 7).
   - **조회의 상태 열**: README "상태의 순서와 고정 값"대로다. 조회는 모두 `GetJobOutcome::Snapshot`이다. 순서는 `running`(진행 25, phase 원문, `sequence`와 `current_tc`·`current_sequence`) → `running`(진행 100, `reporting`) → `passed`(종료 코드 0)다.
     - 진행 `"100"`과 phase `reporting`은 완료가 아니다(HC-100, 10.3절). 두 번째 조회는 active다.
     - `row_reference()`는 TC# `"007"`(인용만 푼 값), Sequence `"3"`이다. `sequence`(기록 순번)를 위치로 쓰지 않는다(HC-101).
     - terminal의 종료 코드는 원래 토큰이다. bench 종료 코드의 뜻을 붙이지 않는다(HC-111을 적용하지 않음, HC-220).
   - **결과 요약**: `SummaryOutcome::Summary`다(11.2절). README의 고정 값이 사실로 나온다(11.3절).
     - `reported_passed()`는 `Some(true)`, `executed_tc_count()`는 `Some(2)`다. `command_results`는 원문이다.
     - `reporting_complete`는 참, `warnings`는 빈 배열, `files`의 두 자리표시는 `exists` 참이다.
     - `limitations`에는 여섯 `ContentUnavailable`만 들고, `unavailable`은 여섯 종류다(11.4절). 그래도 "통과"로 쓰지 않는다(11.5절).
   - **terminal 전의 요약**: terminal이 아닌 조회 snapshot으로 `result_summary`를 부르면, 보내기 전에 `UnavailableReason::JobNotTerminal`이다(11.1절). 대역의 `placeholder-job-not-terminal`이 아니라 해석기 쪽 거절임을 결과의 종류로 확인한다.
   - **두 번째 시작**: 같은 세션의 두 번째 시작은 `StartOutcome::NotStarted`이고 `is_busy()`다(README "대역 자신의 오류와 종료"의 대역 계약, HC-103).
4. **정상 취소**: 시작 → 취소 → 조회 → 결과 요약.
   - 취소는 `CancelOutcome::Accepted`이고 취소 완료가 아니다(HC-098, HC-222). 뒤 조회가 `cancelling` → `cancelled`다.
   - 결정 7(T037 관찰 4): terminal `cancelled`의 종료 코드 원문 `0`은 원문 그대로이고 뜻이 붙지 않는다. 그 job의 요약에는 `JobNotPassed`(상태 `cancelled`)와 `reported_passed()`의 `Some(true)`가 함께 나온다. 어느 쪽도 다른 쪽을 고치지 않는다(11.4절).
5. **재연결**(`job-reconnect`, 프로세스 둘)
   - 세션 A에서 시작하고 `JobId::as_str()`로 job_id를 꺼낸다. A를 `close()`로 닫는다.
   - 같은 작업 폴더로 세션 B를 열고, `JobId::from_saved`로 되살린 job_id로 시작 없이 조회한다. `running` → `passed`다(HC-097·HC-168, 10.4절).
   - 한글·공백·따옴표·빈 문자열의 job_id 바이트가 그대로 다시 나가는지도 본다. 대역은 받은 job_id를 조회 응답에 되돌려 준다.
6. 세션을 `close()`로 닫으면 대역이 stdin EOF로 끝나고 종료 값이 0이다. 해석기는 대역을 강제 종료하지 않는다.

시나리오별 기대

7. 기존 job 시나리오마다 해석기의 결과가 다음과 같다. "사용 불가"는 준비의 기능별 결과(`UnavailableReason`)이고, 그 밖은 해당 호출의 결과다. 각 결과에 원문이 붙는다(10.2·10.3·10.5·11.2절).

   | 시나리오 | 기대 | 근거 |
   |---|---|---|
   | `job-busy` | 시작 `NotStarted`, `is_busy()` | HC-103·HC-218 |
   | `job-unknown-error`, `job-access-denied` | 시작 `NotStarted`. code 원문 그대로(모르는 자리표시 값, `access_denied`). `is_busy()`는 거짓 | HC-107·HC-218 |
   | `job-start-exit` | 시작 `Unknown`(`JobFailure::Mcp`, 응답 없이 끝남). 종료 대기가 17. 다시 보내지 않는다 | HC-099·HC-219 |
   | `job-start-silent` | 시험이 세션을 닫으면 시작 `Unknown`(응답 없음). 대역은 EOF에서 0으로 끝난다 | HC-099·HC-219 |
   | `job-start-no-id` | 시작 `Unknown`(`JobFailure::Invalid`, `job_id` 없음) | HC-218·HC-219 |
   | `job-start-duplicate-envelope` | 시작 `Unknown`(`JobFailure::Invalid`, 겹친 키 `ok`) | HC-215·HC-219·HC-196 ⑦ |
   | `job-start-duplicate-result` | 시작 `Unknown`(`JobFailure::Mcp`의 `InvalidResult(DuplicateKey)`, 키 `isError`) | `interfaces.md` 4.10, HC-215·HC-219 |
   | `job-start-rpc-error` | 시작 `Unknown`(`JobFailure::Mcp`의 JSON-RPC 거절, code `-32000`과 message 원문) | HC-219 |
   | `job-start-tool-error-text` | 시작 `Unknown`(`JobFailure::ToolFailure`, envelope 없는 `isError`) | HC-215·HC-219 |
   | `job-reporting` | 모든 조회가 active, 진행 `"100"`·`reporting`. 완료로 나오지 않는다 | HC-100 |
   | `job-no-location` | `row_reference()`가 `None`(`current_sequence` 없음). `sequence`로 대신하지 않는다 | HC-101·HC-221 |
   | `job-unknown-status` | 상태의 원문 `placeholder-status`. `is_active()`와 `is_terminal()` 모두 거짓 | HC-220·FB-2, 10.3절 |
   | `job-unknown-job`, `job-not-found` | 조회 `GetJobOutcome::NotFound`(code 원문). 끝남이나 실패가 아니다 | HC-107·HC-220 |
   | `job-id-mismatch` | 조회 `GetJobOutcome::Failed`(`JobFailure::Invalid`, 보낸 job_id와 다름) | HC-220 |
   | `job-exit-code` | terminal `failed`, 종료 코드 원문 `17`. bench의 뜻을 붙이지 않는다 | HC-111·HC-220 |
   | `job-cancel-passed` | 취소 `Accepted`. 뒤 조회 `cancelling` → `passed`. 취소 접수와 실제 terminal이 다르다 | HC-098·HC-172 |
   | `job-cancel-exit` | 취소 `CancelOutcome::Unknown`(응답 없이 끝남). 종료 대기가 17. 다시 보내지 않는다 | HC-222 |
   | `job-empty-tc` | 요약의 `limitations`에 `NoExecutedTestCases`, `executed_tc_count()`가 `Some(0)` | HC-113·HC-224, 11.4절 |
   | `job-report-incomplete` | 요약에 `ReportingIncomplete`와 그 자리표시 파일의 `FileAbsent` | HC-121·HC-224, 11.4절 |
   | `job-summary-not-found` | 요약 `SummaryOutcome::NotFound`(code `not_found`). 판정이 없다 | HC-107·HC-223, 11.2절 |
   | `job-summary-empty` | 요약 `Summary`. `ExecutedTcCountNotProvided`·`VerdictNotProvided`·`ReportingCompletenessNotProvided`와 여섯 `ContentUnavailable`이 든다. 0이나 기본값으로 채우지 않는다 | HC-223·HC-224, 11.4절 |
   | `job-no-tools` | 시작·조회·취소·요약이 사용 불가(`ToolAbsent`). 검사는 쓸 수 있다. 다른 도구나 CLI로 대신하지 않는다 | HC-216, 10.1·11.1절 |
   | `job-no-start` | 시작만 사용 불가(`ToolAbsent`). 조회·취소·요약은 쓸 수 있다 | HC-216, 10.1절 |
   | `job-extra-required` | 시작만 사용 불가(`UnsupportedRequired`). 그 인자를 지어 보내지 않는다 | HC-216·HC-217, 10.1절 |

   - 이 표의 형태 오류와 실패가 어느 층(접점 10 / 해석기)에서 왔는지를 시험이 `JobFailure`의 갈래로 단정한다(T030 수용 기준 5와 같다).
   - 결과가 `Unknown`인 행에서 시작이 다시 나가지 않는 것은, 같은 세션의 다음 조작이 대역의 busy를 받지 않는 것으로 본다(대역은 받은 것을 기록하지 않는다).
8. 겹친 키 시나리오 둘에서, 겹친 두 키가 같은 JSON 객체 안의 직접 멤버임을 대역이 보낸 줄의 원문에서 확인한다(T030 수용 기준 10과 같다).
9. 결정 6으로 더한 시나리오마다 해석기의 결과가 다음과 같다. 시나리오의 이름과 고정 값은 네가 정해 README에 적는다. 응답은 행에서 손으로 옮긴다.

   | 상황 | 기대 | 근거 |
   |---|---|---|
   | 시작의 `isError:true`와 형태가 맞는 `ok:false` envelope | 시작 `NotStarted`(envelope의 code·message 원문) | HC-219, 10.2절 |
   | 시작의 `isError:true`와 `ok:true` envelope | 시작 `Unknown`. 도구 실패의 증거로 남고 `Started`가 아니다 | HC-219, 10.2절 |
   | 조회가 응답 없이 끝남 | 조회 `GetJobOutcome::Failed`(`JobFailure::Mcp`, 응답 없음). job의 끝남이 아니다 | HC-097·HC-220, 10.4절 |
   | 취소의 JSON-RPC 오류 | 취소 `CancelOutcome::Unknown`(`JobFailure::Mcp`, code·message 원문). 다시 보내지 않는다 | HC-222 |
   | 요약이 응답 없이 끝남 | 요약 `SummaryOutcome::Failed`(`JobFailure::Mcp`, 응답 없음) | HC-223, 11.2절 |
   | 취소의 `ok:false`(예: `unknown_job`) | 취소 `CancelOutcome::Rejected`(code 원문) | HC-222, 10.4절 |
   | 조회의 찾지 못함이 아닌 `ok:false` | 조회 `GetJobOutcome::Envelope`(code 원문) | HC-220, 10.3절 |
   | terminal `error` | 조회의 `is_terminal()` 참, 상태 원문 `error`. 요약에 `JobNotPassed`(상태 `error`) | HC-096, 10.3·11.4절 |
   | 조회의 `queued` | `is_active()` 참, 상태 원문 `queued` | HC-096, 10.3절 |

10. 결정 4: 검사의 세 행(`mcp-no-path`, `mcp-extra-required`, `mcp-duplicate-properties`)에서 준비 뒤 입력이 열려 있음을 확인한다. job의 세 행(`job-no-tools`, `job-no-start`, `job-extra-required`)에서는 남은 기능을 실제로 불러 응답을 받는다.
    - T030 r3 리뷰의 변이 I9(schema 문제일 때만 준비 도중 입력을 닫음)를 걸면 시험이 실패해야 한다. 보고서에 그 확인을 적는다.
11. 결정 5: 목록이 실행 도구를 알리지 않는 시나리오(`job-no-tools`, `job-no-start`, `mcp-no-tools`, `mcp-busy`)에서 그 도구를 직접 부르면 대역이 `-32602`로 답한다(README "모르는 도구").
    - 대역의 시험(해석기를 쓰지 않는 쪽)이 이것을 확인한다. 해석기는 그 도구를 보내지 않는다(사용 불가).
    - 정상과 다른 시나리오의 기존 기대는 바뀌지 않는다.

대기 상한과 폴더

12. 새 시험과 `tests/contract.rs`, `tests/inspect_contract.rs`가 TS-11의 상한 아래에서 돈다.
    - 확인: 대역이 답하지 않게 바꾼 임시 변경(예: T030 r2 리뷰의 변이 D7, 정상 시작의 답을 보내지 않음)에서 시험이 정해진 시간 안에 실패로 끝나고, 무엇을 기다렸는지 보이고, 대역 프로세스가 남지 않는다.
    - 임시 변경은 자기 worktree 안에서만 하고, 커밋하지 않고, 원래 바이트로 되돌린다. 보고서에 변경, 실패 메시지, 걸린 시간을 적는다.
13. 이 패키지의 시험 넷이 TS-12를 따른다.
    - 이전 실행이 남긴 것처럼 같은 이름의 폴더가 이미 있는 상태를 시험 안에서 만들어도, 시험이 그것 때문에 실패하지 않고 그 폴더를 건드리지 않는다. 시험으로 확인한다.
    - 성공한 시험의 폴더는 남지 않는다.
14. 조회·검사 계약 시험의 기존 기대값은 바뀌지 않는다. 바뀐 것은 대기와 폴더의 방식, 결정 4의 확인, 결정 8로 바뀌는 근거 목록뿐이다. 보고서에 그 자리를 적는다.

보고와 형식

15. 두 구현의 어긋남을 찾으면 보고서의 "어긋남" 표에 적는다.
    - 칸은 시나리오, 조작(준비 / 시작 / 조회 / 취소 / 요약), 행, 해석기의 결과, 대역의 출력, 판정, 처리(대역 수정 / 보고 / 멈춤)다. 없으면 "없음"이다.
    - 인용 블록 C에서 넣지 않은 주입 상황과 그 이유도 적는다.
16. 시험이 띄운 대역은 남지 않는다. 띄운 프로세스 수와 이 패키지의 시험 전체가 gate에서 쓴 시간을 보고서에 적는다.
17. 결정 8: 결과 요약 도구가 있으나 `job_id` 속성이 없는 상황에서, 준비 결과의 결과 요약 사용 불가(`ArgumentAbsent("job_id")`)와 함께 결과 요약의 근거 목록(HC-223·HC-224 포함, 11.5절)을 호출자가 얻는다.
    - 해석기 자신의 시험과, 대역의 시나리오를 띄운 계약 시험이 각각 확인한다.
    - 다른 네 기능의 사용 불가와 준비 전체의 근거 목록에 대한 기존 기대는 바뀌지 않는다. 바꿔야 하면 그 자리와 이유를 보고서에 적는다.
    - 접점 7 문서 11.1·11.5절이 바뀐 표면을 적는다.
18. 보고서와 새 시험 파일 머리에 적는다: "대역 상대 계약 시험, 문서에 있는 것만 구성. 실제 hilbench로 확인한 것이 아니다(연동 미검증, TS-10)."
19. 대역 실행 파일의 일반·build 의존에 워크스페이스 패키지가 없다. 일반 의존은 `serde_json` 하나다. gate의 개발 전용 검사가 통과한다. 보고서에 `cargo tree --locked -p hbs_hilbench_double -e normal`과 `-e dev`의 출력을 붙인다. 매니페스트와 lock의 diff가 없다.

## 추측 금지

- 가정 행이 정하지 않은 것을 기대값으로 정하지 않는다. 그런 경우는 15번의 "행이 정하지 않음"으로 보고한다.
- 실제 hilbench에 대해 다음을 정하지 않는다: 상태 열의 순서와 속도, 진행의 키와 값, 취소에 걸리는 시간, 결과 요약의 모양(Q-56), 재연결이 실제로 되는지(HC-097의 미정).
- 대역의 고정 상태 열, 두 번째 시작의 busy, terminal 전 요약의 오류, 인자 오류의 글자, 종료 코드(0, 17)를 hilbench의 것이라고 적지 않는다. README가 정한 대역의 계약이다.
- 대역 통과를 hilbench 연동 완료로 쓰지 않는다(TS-10).

## 보고

- 파일: D:\hbstudio-wt\coord\tasks\T048-run-contract\report-r1.md (형식: docs\process\workflow.md 5.2. 해당 없는 절은 "없음")
- 검증: gate. `. .\ops\env.ps1` 뒤 `powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T048-run-contract\brief.md`
- 보고서에 적을 것: 어긋남 표, 넣지 않은 주입 상황과 이유, 대기 상한의 확인(임시 변경, 메시지, 시간), 폴더의 확인, 결정 8의 접점 전과 후, 띄운 프로세스 수와 시험 시간, 남은 프로세스와 폴더
- 창의 마지막 줄: `REPORT T048 r1 <커밋> gate=PASS|FAIL`
