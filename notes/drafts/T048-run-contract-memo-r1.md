# T048 지시서 초안의 넘김 메모 (reviewer-hbstudio-1 → reviewer-hbstudio-2)

- 작성: reviewer-hbstudio-1, 2026-11-17 09:5x. 매니저의 초안 재배치(T048 초안은 reviewer-hbstudio-2)로 쓰던 것을 넘긴다.
- 이 파일은 넘김용 메모다. 지시서로 낼 파일은 받는 쪽이 따로 만든다. 이 파일은 고치지 않는다.

## 이 초안의 상태

- 아래 "초안 본문"은 매니저의 첫 부탁(09:1x)까지로 썼다. 재료는 M6 나눔 2절, T037 지시서와 보고서·README, T030 지시서와 리뷰 셋이다.
- 지시서의 꼴은 다 갖췄다. 인용 블록 A(schema 문제 셋에서 입력이 열려 있는지를 계약 시험에서도 볼지)는 매니저가 아직 정하지 않았다.

## 아직 반영하지 않은 것

1. **T037 r1 리뷰**(`tasks\T037-double-job\review-r1.md`)에서 넘어온 것. 매니저의 두 번째 메시지에 있다.
   - F1 [경미]: 대역이 목록에 없는 실행 도구의 호출도 실행한다(`job-no-tools`, `job-no-start`, `mcp-no-tools`, `mcp-busy`에서 `hilbench_start_run`이 정상 시작). 이 작업에서 대역을 고치게 넣는다.
   - F2 [경미]와 관찰 3: 대역 패키지 시험 폴더의 이름과 처리가 TS-12에 어긋난다(`tests\job.rs`의 배타 생성, `tests\inspect_contract.rs`의 기존 폴더 재사용과 삭제). TS-11과 한 묶음으로 맞춘다. 본문의 "시험 폴더" 제약은 TS-12의 문장만 옮겼다. 이 두 파일을 이름으로 적지 않았다.
   - 관찰 1: 주입 상황 표에 없는 여덟 묶음이다. 어디까지 넣을지(전부, 일부, 대역 시나리오를 더하는 작업을 따로)를 선택지와 권고로 달라는 것이 매니저의 부탁이다. 아직 쓰지 않았다.
   - 관찰 2(인자 오류 다섯이 같은 글자)와 관찰 4(취소로 끝난 job도 exit_code 0과 `run.passed: true`): 수용 기준의 입력으로 쓸지 아직 정하지 않았다.
2. **이름의 대조.**
   - 본문의 해석기 결과 이름(`Started`, `NotStarted`, `is_busy()`, `Unknown`, `Accepted`, `NotFound`, `Failed`, `JobRecord`)은 접점 7 문서 10절과 하나씩 대조하지 않았다.
   - T041 쪽의 번호(수용 기준 4·7, 결정 A·C·E)도 `T041-hilbench-result-brief.md`와 대조하지 않았다.
   - 지시서로 옮길 때 두 문서와 맞춘다.
3. **수용 기준 3의 "terminal 전 요약은 해석기가 보내기 전에 거절"**은 T041 결정 C로 적었다. 그 결정이 실제로 그렇게 정했는지 확인하지 않았다.

---

# 초안 본문

# T048 hilbench 실행의 계약 시험: 대역의 실행 쪽을 띄워 job과 결과 요약을 끝에서 끝까지 (`hbs_hilbench_double`의 시험)
- task: T048-run-contract | assignee: dev-b | worktree: D:\hbstudio-wt\dev-b
- branch: task/T048-run-contract | base: main@__MAIN__ | Instruction-Rev: 10

> 초안(reviewer-hbstudio-1, 2026-11-17). 리뷰는 reviewer-hbstudio-2. 기준은 T037(대역의 실행 쪽)과 T041(결과 요약)이 병합된 main이다. T041의 표면이 아직 없으므로, 결과 요약 쪽 수용 기준은 T041 지시서가 정한 관찰 결과(갈래, 이유의 목록, 얻을 수 없는 것)로 적었다. 지시서로 옮길 때 T041의 접점 문서에 맞춰 이름만 바꾼다.
>
> **매니저가 정할 것.** 정한 뒤 "매니저 결정"으로 옮기고 이 인용 블록은 지운다.
>
> | # | 무엇 | 선택지 | 권고와 이유 |
> |---|---|---|---|
> | A | **도구는 있으나 schema 문제인 경우, 준비 뒤 입력이 열려 있다는 것을 계약 시험에서도 확인하는가**(T030 r3 리뷰 관찰 1. 해석기 자신의 시험에서는 T041의 수용 기준 15가 고정한다) | (가) 확인한다. 검사의 세 행(`mcp-no-path`, `mcp-extra-required`, `mcp-duplicate-properties`)에는 T030이 정상 행에 쓴 확인(준비 뒤 입력이 열려 있음을 순서 있는 ping 교환으로 보는 것)을 건다. job의 세 행(`job-no-tools`, `job-no-start`, `job-extra-required`)에서는 남은 기능을 실제로 불러 본다. (나) 해석기 자신의 시험에 맡기고 계약 시험은 지금대로 둔다 | **(가).** 해석기 자신의 시험은 가짜 서버를 상대로 한다. 실제 인자로 띄운 대역을 상대로 "한 기능을 쓸 수 없어도 다른 기능과 입력은 유지한다"(접점 7 문서 9.2·10.1)를 보는 것은 계약 시험뿐이다. T030 r3 리뷰의 변이 I9(schema 문제일 때만 입력을 닫음)는 지금 어느 시험도 잡지 않는다. 확인 수단은 T030에 이미 있어 비용이 작다 |

## 문제

T036(해석기의 job: 시작·조회·취소와 진행)·T041(해석기의 결과 요약)과 T037(대역의 실행 쪽)은 같은 가정 행(HC-215~HC-224)을 서로 다른 사람이 따로 옮겼다. 그래서 두 시험의 범위가 나뉜다.
- 해석기의 시험은 크레이트 안의 가짜 서버로 한다(접점 7 문서 10.6).
- 대역의 시험은 해석기를 쓰지 않는다(T037 지시서, `tests/job.rs`).

실제 인자로 대역을 띄워 해석기의 실행 기능을 돌린 시험이 아직 없다. TS-7은 대역을 상대로 한 계약 시험을 요구한다. 이 작업은 M6 나눔(`notes\drafts\M6-run-results-split.md`)의 R7이고, 조회(T024)와 검사(T030)의 다음 차례다. 두 사람의 읽기가 어긋나면 여기서 드러나야 한다.

함께 다룰 것
- **TS-11**(main faa48fe): 자식 프로세스의 답이나 사건을 기다리는 시험은 시험 쪽에 상한을 둔다. 지금 이 패키지의 계약 시험 둘(`tests/contract.rs`, `tests/inspect_contract.rs`)에는 상한이 없다(T030 r2 리뷰 관찰 1, r3 관찰 3. r2 리뷰의 변이 D7은 240초에 끊었다).
- **T030 r3 관찰 1**(인용 블록 A).
- **T030 r2 관찰 2**(오류 경로의 철자가 문서에 없음): T041이 접점 7 문서에 적는다. 이 작업은 그 문서에 기댄다.

문서가 정한 것
- **흐름**: "입력 확정 후 hilbench_start_run…", "job_id 보관 → hilbench_get_job 조회 → terminal 확인. hilbench_result_summary와 artifact/log 도구로 결과를 확인한다."(문서 04 §3 L40~L42, HC-089~HC-091)
- **응답과 상태**(문서 04 §5)
  - 시작 응답과 busy 응답(L66~L72)
  - "ok는 요청 성공이지 TC PASS가 아니다."(L74)
  - "active: queued/running/cancelling, terminal: passed/failed/error/cancelled."(L75, HC-096)
  - 끊김과 재조회(L76, HC-097), 취소는 요청(L77, HC-098), 응답 유실 뒤 재전송 금지(L78, HC-099)
  - 진행(L79~L80, HC-100·HC-101)
- **결과**: "exit 0이어도 실제 TC 수와 SUMMARY 판정을 확인한다." "취소·not_run·빈 TC·누락 결과는 실행된 PASS가 아니다."(문서 05 §4, HC-112·HC-113) "reporting_complete·warnings·잘림과 files.*.exists를 확인한다."(§5, HC-121)

이 작업이 기대는 가정 행: HC-215(결과 자리), HC-216(도구와 사용 가능), HC-217(시작 인자), HC-218(시작 결과), HC-219(세 갈래), HC-220(조회), HC-221(진행), HC-222(취소), HC-223(결과 요약), HC-224(SUMMARY 키). 그 밖에 HC-165·HC-168~HC-173과 Q-28~Q-34·Q-37·Q-55~Q-58이 있다.

## 목표

1. 대역 패키지의 integration test가 대역을 시나리오 이름의 사본으로, `mcp serve --workspace <dir>` 인자로 띄운다. 해석기의 공용 세션을 열고 실행 기능(시작, 조회, 진행, 취소, 결과 요약)을 끝에서 끝까지 돌린다.
2. 대역의 job 시나리오 27개와 정상마다, 해석기의 결과를 가정 행과 두 문서(접점 7 문서 10절과 T041이 더한 절, 대역 README "MCP 실행 도구")에서 계산해 고정한다.
3. 두 구현이 어긋나는 곳을 찾으면 대역 쪽은 고치고 해석기 쪽은 보고한다(결정 1).
4. 이 패키지의 계약 시험 셋(조회, 검사, 실행) 모두가 TS-11의 대기 상한 아래에서 돈다.

## 매니저 결정

(인용 블록의 A를 정한 뒤 옮긴다.)

1. **어긋남의 처리.** T024·T030의 결정 1과 같다. 기준은 가정 행이다.
   - 대역이 행과 다르면 이 작업에서 대역을 고친다.
   - 해석기가 행과 다르면 고치지 않고 결함으로 보고한다. 시험은 행의 기대값으로 남기고, gate가 실패하면 `status: blocked`로 보고한다. 기대값을 해석기에 맞추지 않는다.
   - 행이 정하지 않은 것이면 둘 다 고치지 않고 멈추고 보고한다.
2. **"받는 층의 기대"의 모델 칸은 범위 밖이다.** README의 job 시나리오 표에서 모델 계층의 기대(새 실행 차단, 자동 재시작 없음, job_id 보관)는 R5의 일이다. 이 작업은 접점 10과 해석기의 칸만 본다.
3. **결과 요약의 판정은 T041의 표면을 따른다.** 이 작업은 요약의 갈래, 사실, "완전한 결과로 볼 수 없는 이유"와 "얻을 수 없음"이 T041의 접점 문서대로 나오는지 본다. "통과"를 단정하는 기대를 만들지 않는다(T041 결정 E).
4. **담당과 시점.** 담당은 dev-b, 리뷰는 reviewer-hbstudio-2다. 기준은 T037과 T041이 병합된 main이다.

## 필독

- `AGENTS.md` (Instruction-Rev 10. 3절, 4절의 규칙 6, 5절, 9절)
- `docs\contracts\assumed-contract.md` HC-089~HC-101, HC-103·HC-107·HC-108·HC-111~HC-113·HC-120·HC-121, HC-165·HC-168~HC-174·HC-177, HC-196·HC-200, HC-207~HC-210, **HC-215~HC-224**, 17절
- `docs\contracts\questions-for-hilbench.md` Q-28~Q-34, Q-37, Q-55~Q-58
- `docs\interfaces\hbs_hilbench.md` 9.1(세션의 소유와 사건 구동), 9.2(도구 확인과 경로), 10절 전부(job), T041이 더한 결과 요약 절
- `docs\interfaces\hbs_rpc.md`의 MCP 절: `McpError`의 구분, `InvalidKind::DuplicateKey`, 종료 정책
- `docs\architecture\quality-rules.md` FB-2·FB-9, TS-1·TS-5·TS-6·TS-7·TS-10·**TS-11·TS-12**, FX-3
- `crates\hbs_hilbench_double\README.md`의 "MCP 실행 도구", "상태의 순서와 고정 값", "결과 요약의 고정 값", "job 시나리오", "대역 자신의 오류와 종료"
- `D:\hbstudio-wt\coord\tasks\T030-inspect-contract\brief.md`(같은 틀), `review-r2.md`(관찰 1·2), `review-r3.md`(관찰 1·3)
- `crates\hbs_hilbench_double\tests\inspect_contract.rs`(T030. 대역 사본, 사건 구동, 준비 뒤 입력 확인)
- `crates\hbs_rpc\tests\support\bounded.rs`(T040. TS-11의 본보기)

## 제약

### 수정 가능 경로
- crates/hbs_hilbench_double/tests/**
- crates/hbs_hilbench_double/src/**
- crates/hbs_hilbench_double/README.md

### 이번에 허용하는 보호 경로
- 없음

### 접점
- 쓰는 접점: hilbench 클라이언트의 job과 결과 요약(접점 7 10절과 T041의 절), MCP 클라이언트(접점 10)
- 제안할 접점: 없음

### 승인된 의존성 변경
- 없음. 매니페스트와 `Cargo.lock`은 바뀌지 않는다. dev 의존의 `futures`·`hbs_hilbench`·`hbs_catalog`·`serde_json`은 그대로다.

### 범위 밖
- **`hbs_hilbench`과 `hbs_rpc`의 수정.** 어긋남이 그쪽이면 보고서에 결함으로 적어 요청한다(결정 1).
- **모델 계층의 실행 상태**(R5): 새 실행 차단, job_id 보관과 재연결의 흐름, 조회 반복의 간격(결정 2)
- **조회(T024)와 검사(T030)의 기대값.** 바뀌는 것은 대기 상한을 거는 방식뿐이다(TS-11). 기존 기대값은 바뀌지 않는다.
- hardware 실행, Batch, 준비·Flash 인자, artifact/log 도구, 결과 파일 읽기(HC-216)

### 그 밖의 제약
- **기대값은 가정 행과 문서에서 계산한다**(TS-5). 해석기나 대역을 실행한 출력을 복사해 기대값으로 삼지 않는다. 기대값 옆에 근거(HC ID, 두 문서의 절)를 적는다.
- **두 구현의 내부를 기대값에 쓰지 않는다**(FX-3, `AGENTS.md` 4절 규칙 6).
  - 시험은 해석기의 공개 표면과 대역의 실행 파일만 쓴다.
  - 해석기의 fixture나 내부 타입으로 대역의 출력을 만들거나 고치지 않는다. 대역에 시나리오를 더해야 하면 응답은 가정 행에서 손으로 옮긴다.
- **사건 구동.** 접점 7 9.1·10.5에 따라 시험이 `McpEvents`를 준비·호출·닫기 동안 응답 future와 함께 구동한다.
- **대기 상한**(TS-11). 대역의 답이나 사건을 기다리는 모든 자리에서, 답이 오지 않으면 시험이 정해진 시간 안에 실패로 끝난다. 무엇을 기다렸는지 보이고, 자기가 띄운 프로세스를 남기지 않는다.
  - 새 시험과 기존 `tests/contract.rs`, `tests/inspect_contract.rs`에 모두 건다.
  - 방법은 네가 정한다. T040의 감독(`crates\hbs_rpc\tests\support\bounded.rs`)이 본보기다. sleep으로 되풀이해 확인하지 않는다(TS-6).
  - 감독 아래에서 도는 시험이 하나도 돌지 않았을 때 통과하지 않아야 한다(TS-11).
- **시험 폴더**(TS-12). 시험이 `target\` 아래에 만드는 폴더는 성공하면 지운다. 다른 시험이나 이전 실행의 폴더와 이름이 겹쳐도 그것 때문에 실패하지 않고, 그 폴더를 건드리지 않는다.
- **시험 시간.**
  - 시나리오 하나에 대역 프로세스 하나(세션 하나)를 기준으로 한다. 재연결은 둘이다. 더 띄우는 경우는 이유를 보고서에 적는다.
  - 보고서에 새 시험이 띄우는 프로세스 수와, 이 패키지의 시험 전체가 gate에서 쓴 시간을 적는다.
- **띄운 대역은 남지 않는다.** 해석기는 대역을 강제 종료하지 않는 종류로 띄운다(9.1, I8). 끝은 stdin 닫기와 종료 대기뿐이다. 스스로 끝나지 않는 시나리오(`job-start-silent`)는 시험이 세션을 닫아 끝낸다. 시험 뒤에 남은 프로세스를 실행 파일 경로로 확인해 보고서에 적는다.
- **이 PC에서 hilbench를 찾거나 실행하지 않는다.** 대역만 쓴다. 시작 인자의 `script`는 시험이 작업 폴더 안에 만든 가짜 CSV다. 대역은 그 파일을 읽지 않는다(README "MCP 실행 도구").
- 시험 입력은 작게 둔다. cargo는 한 번에 하나다. gate와 시험은 PowerShell에서 직접 돌린다.

## 수용 기준

gate가 도는 시험과 보고서로 확인할 수 있어야 한다. 결과 종류의 이름은 접점 7 문서 10절과 T041의 절의 이름을 쓴다.

띄우기와 정상 수명

1. 시험은 빌드된 대역을 한글과 공백이 든 폴더에 시나리오 이름의 사본으로 복사해 띄운다(T030과 같은 방식). 작업 폴더도 한글·공백 경로다. 시작의 `script`는 작업 폴더 안의 한글·공백 경로다.
2. 정상 시나리오에서 준비가 다섯 기능(검사, 시작, 조회, 취소, 결과 요약)을 모두 쓸 수 있다고 낸다(HC-216, README의 도구 표).
3. 정상 수명: 시작 → 조회를 terminal까지 → 결과 요약. 시험이 확인하는 것은 다음과 같다.
   - **시작**: `Started`. `job_id`는 README의 값이고 `status`는 `queued`다(HC-218). 요청 수락이며 TC PASS가 아니다(문서 04 §5 L74). 실제로 보낸 인자는 해석기의 기록(10.2절의 `JobRecord`)으로 본다: `script`(HC-210의 송신 표기)와 `mode:"mock"`만이다(HC-217).
   - **선택 인자**: `bench_config`, `elf_path`, `report`를 준 시작을 따로 하나 둔다(같은 시나리오의 새 프로세스). 준 키만 실리고, 예시값을 기본값으로 쓰지 않는다(HC-217, 10.2절).
   - **조회의 상태 열**: README "상태의 순서와 고정 값"대로다. `running`(진행 25, phase 원문, `sequence`와 `current_tc`·`current_sequence`) → `running`(진행 100, `reporting`) → `passed`(종료 코드 0).
     - `progress=100`과 `reporting`은 완료가 아니다(HC-100). 두 번째 조회는 active다.
     - 행 위치는 TC# `"007"`(인용만 푼 값), Sequence `"3"`이다. `sequence`(기록 순번)를 위치로 쓰지 않는다(HC-101).
     - terminal의 종료 코드에 bench 종료 코드의 뜻을 붙이지 않는다(HC-111을 적용하지 않음, HC-220).
   - **결과 요약**: T041의 "요약" 갈래. README의 고정 값이 사실로 나온다(`run.passed` 참의 원문, 실행 TC 수 2, `command_results` 원문, `reporting_complete` 참, 빈 `warnings`, `files`의 두 자리표시 `exists` 참). "통과"는 나오지 않는다. 실측과 RESULT·TIMING 등은 "얻을 수 없음"이다(T041 결정 A·E).
   - **terminal 전의 요약**: terminal이 아닌 조회 결과로 요약을 부르면 해석기가 보내기 전에 거절한다(T041 결정 C). 대역의 `placeholder-job-not-terminal`이 아니라 해석기 쪽 거절임을 결과의 종류로 확인한다.
   - **두 번째 시작**: 같은 세션의 두 번째 시작은 `NotStarted`이고 `is_busy()`다(README "대역 자신의 오류와 종료"의 대역 계약, HC-103).
4. 정상 취소: 시작 → 취소 → 조회. 취소는 `Accepted`이고 취소 완료가 아니다(HC-098, HC-222). 뒤 조회가 `cancelling` → `cancelled`다.
5. 재연결(`job-reconnect`, 프로세스 둘): 세션 A에서 시작하고 job_id를 저장 가능한 문자열로 꺼낸다. A를 닫고, 같은 작업 폴더로 세션 B를 열고, 그 문자열로 되살린 job_id로 시작 없이 조회한다. `running` → `passed`다(HC-097·HC-168, 10.4절). 한글·공백·따옴표·빈 문자열의 job_id 바이트가 그대로 다시 나가는지도 본다(대역은 받은 job_id를 조회 응답에 되돌려 준다).
6. 세션을 `close()`로 닫으면 대역이 stdin EOF로 끝나고 종료 값이 0이다. 해석기는 대역을 강제 종료하지 않는다.

시나리오별 기대

7. job 시나리오마다 해석기의 결과가 다음과 같다. "사용 불가"는 준비의 기능별 결과이고, 그 밖은 해당 호출의 결과다. 각 결과에 원문이 붙는다(10.2·10.3·10.5절).

   | 시나리오 | 기대 | 근거 |
   |---|---|---|
   | `job-busy` | 시작 `NotStarted`, `is_busy()` | HC-103·HC-218 |
   | `job-unknown-error`, `job-access-denied` | 시작 `NotStarted`, code 원문 그대로(모르는 자리표시 값, `access_denied`) | HC-107·HC-218 |
   | `job-start-exit` | 시작 `Unknown`(응답 없이 끝남). 종료 대기가 17. 다시 보내지 않는다 | HC-099·HC-219 |
   | `job-start-silent` | 시험이 세션을 닫으면 시작 `Unknown`(응답 없음). 대역은 EOF에서 0으로 끝난다 | HC-099·HC-219 |
   | `job-start-no-id` | 시작 `Unknown`(해석기의 형태 오류, `job_id` 없음) | HC-218·HC-219 |
   | `job-start-duplicate-envelope` | 시작 `Unknown`(해석기의 형태 오류, 겹친 키 `ok`) | HC-215·HC-219·HC-196 ⑦ |
   | `job-start-duplicate-result` | 시작 `Unknown`(접점 10의 형태 오류 `InvalidResult(DuplicateKey)`, 키 `isError`) | `interfaces.md` 4.10, HC-215·HC-219 |
   | `job-start-rpc-error` | 시작 `Unknown`(접점 10의 거절, code `-32000`과 message 원문) | HC-219 |
   | `job-start-tool-error-text` | 시작 `Unknown`(envelope 없는 `isError`) | HC-215·HC-219 |
   | `job-reporting` | 모든 조회가 active, 진행 100·`reporting`. 완료로 나오지 않는다 | HC-100 |
   | `job-no-location` | 조회의 행 위치 없음(`current_sequence` 없음). `sequence`로 대신하지 않는다 | HC-101·HC-221 |
   | `job-unknown-status` | 조회의 상태가 모르는 값(원문 `placeholder-status`). active도 terminal도 아니다 | HC-220·FB-2 |
   | `job-unknown-job`, `job-not-found` | 조회 `NotFound`(code 원문). 끝남이나 실패가 아니다 | HC-107·HC-220 |
   | `job-id-mismatch` | 조회 `Failed`(해석기의 형태 오류, 보낸 job_id와 다름) | HC-220 |
   | `job-exit-code` | terminal `failed`, 종료 코드 원문 17. bench의 뜻을 붙이지 않는다 | HC-111·HC-220 |
   | `job-cancel-passed` | 취소 `Accepted`. 뒤 조회 `cancelling` → `passed`. 취소 접수와 실제 terminal이 다르다 | HC-098·HC-172 |
   | `job-cancel-exit` | 취소 `Unknown`(응답 없이 끝남). 종료 대기가 17. 다시 보내지 않는다 | HC-222 |
   | `job-empty-tc` | 요약에 "실행된 TC 없음"이 이유로 든다. 실행 TC 수 0 | HC-113·HC-224, T041 수용 기준 7 |
   | `job-report-incomplete` | 요약에 "보고 미완"과 그 자리표시 파일의 "파일 없음"이 이유로 든다 | HC-121·HC-224, T041 수용 기준 7 |
   | `job-summary-not-found` | 요약의 "job을 찾지 못함" 갈래(code `not_found`). 판정이 없다 | HC-107·HC-223, T041 수용 기준 4 |
   | `job-summary-empty` | 요약의 각 값이 "제공 안 됨"이고 그 이유들이 든다. 0이나 기본값으로 채우지 않는다 | HC-223·HC-224, T041 수용 기준 7 |
   | `job-no-tools` | 실행 기능 넷이 사용 불가(도구 없음). 검사는 쓸 수 있다. 다른 도구나 CLI로 대신하지 않는다 | HC-216, 10.1절 |
   | `job-no-start` | 시작만 사용 불가(도구 없음). 조회·취소·요약은 쓸 수 있다 | HC-216, 10.1절 |
   | `job-extra-required` | 시작만 사용 불가(모르는 필수 인자). 그 인자를 지어 보내지 않는다 | HC-216·HC-217, 10.1절 |

   - 이 표의 "형태 오류"가 어느 층(접점 10 / 해석기)에서 왔는지를 시험이 갈래로 단정한다(T030 수용 기준 5와 같다).
   - 결과가 "결과 불명"(`Unknown`)인 행에서 시작이 다시 나가지 않는 것은, 같은 세션의 다음 조작이 대역의 busy를 받지 않는 것으로 본다(대역은 받은 것을 기록하지 않는다).
8. 겹친 키 시나리오 둘에서, 겹친 두 키가 같은 JSON 객체 안의 직접 멤버임을 대역이 보낸 줄의 원문에서 확인한다(T030 수용 기준 10과 같다).
9. 인용 블록 A를 (가)로 정하면: 검사의 세 행(`mcp-no-path`, `mcp-extra-required`, `mcp-duplicate-properties`)에서 준비 뒤 입력이 열려 있음을 확인한다. job의 세 행에서는 남은 기능을 실제로 불러 응답을 받는다. T030 r3 리뷰의 변이 I9(schema 문제일 때만 준비 도중 입력을 닫음)를 걸면 시험이 실패해야 하고, 보고서에 그 확인을 적는다.

대기 상한

10. 새 시험과 `tests/contract.rs`, `tests/inspect_contract.rs`가 모두 TS-11의 상한 아래에서 돈다.
    - 확인: 대역이 답하지 않게 바꾼 임시 변경(예: T030 r2 리뷰의 변이 D7, 정상 시작의 답을 보내지 않음)에서 시험이 정해진 시간 안에 실패로 끝나고, 무엇을 기다렸는지 보이고, 대역 프로세스가 남지 않는다.
    - 임시 변경은 자기 worktree 안에서만 하고, 커밋하지 않고, 원래 바이트로 되돌린다. 보고서에 변경, 실패 메시지, 걸린 시간을 적는다.
11. 조회·검사 계약 시험의 기존 기대값은 바뀌지 않는다. 바뀐 것은 대기의 방식뿐이다. 보고서에 그 자리를 적는다.

보고와 형식

12. 두 구현의 어긋남을 찾으면 보고서의 "어긋남" 표에 적는다. 칸은 시나리오, 조작(준비 / 시작 / 조회 / 취소 / 요약), 행, 해석기의 결과, 대역의 출력, 판정, 처리(대역 수정 / 보고 / 멈춤)다. 없으면 "없음"이다.
13. 시험이 띄운 대역은 남지 않는다. 띄운 프로세스 수와 이 패키지의 시험 전체가 gate에서 쓴 시간을 보고서에 적는다.
14. 보고서와 시험 파일 머리에 적는다: "대역 상대 계약 시험, 문서에 있는 것만 구성. 실제 hilbench로 확인한 것이 아니다(연동 미검증, TS-10)."
15. 대역 실행 파일의 일반·build 의존에 워크스페이스 패키지가 없다. 일반 의존은 `serde_json` 하나다. gate의 개발 전용 검사가 통과한다. 보고서에 `cargo tree --locked -p hbs_hilbench_double -e normal`과 `-e dev`의 출력을 붙인다.

## 추측 금지

- 가정 행이 정하지 않은 것을 기대값으로 정하지 않는다. 그런 경우는 12번의 "행이 정하지 않음"으로 보고한다.
- 실제 hilbench에 대해 다음을 정하지 않는다: 상태 열의 순서와 속도, 진행의 키와 값, 취소에 걸리는 시간, 결과 요약의 모양(Q-56), 재연결이 실제로 되는지(HC-097의 미정).
- 대역의 고정 상태 열, 두 번째 시작의 busy, terminal 전 요약의 오류, 종료 코드(0, 17)를 hilbench의 것이라고 적지 않는다. README가 정한 대역의 계약이다.
- 대역 통과를 hilbench 연동 완료로 쓰지 않는다(TS-10).

## 보고

- 파일: D:\hbstudio-wt\coord\tasks\T048-run-contract\report-r1.md (형식: docs\process\workflow.md 5.2)
- 검증: gate. `. .\ops\env.ps1` 뒤 `powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T048-run-contract\brief.md`
- 창의 마지막 줄: `REPORT T048 r1 <커밋> gate=PASS|FAIL`
