# T089 r2 리뷰
- task: T089-shape-probe | round: 2 | reviewed_commit: a120b154cd889e4a1a8e16a486f53dca68c1439d
- main_at_review: 826a5f788f689d53fc915352876d7f3101b80340 | merge_tree: 55385842d5e9b5ec2c8e7d8819c2029d67c85634 | conflict: 없음
- gate_on_merge: PASS | verdict: 수정 필요(주요 1)
- reviewer: reviewer-hbstudio-2 (review worktree `D:\hbstudio-wt\review-2`). 리뷰 깊이: 전체. r1은 막힘 보고(MCP stdout 통계)였고 리뷰하지 않았다. 이것이 이 작업의 첫 리뷰다. 보고를 보고 스스로 시작했다(05:21, START 보냄). 초안은 reviewer-hbstudio-1이 썼다.
- 매니저가 짚은 것: 값이 새지 않는지, 실행·검사·설정 도구를 부르지 않는지, 지시서 결정 10의 셋(키도 값일 수 있음, 끝나지 않는 단계, 빈 작업 폴더).

## 수행한 검증

1. **시작 전 확인**(`reviewer.md`, Instruction-Rev 13)
   - 05:21:47에 여유 commit 11.6 GiB였다.
   - 다른 리뷰 빌드는 0개, 다른 cargo 빌드도 0개였다.
   - review worktree는 깨끗했다.
2. **시험 병합**
   - 병합할 때의 main은 지시서의 기준과 같은 826a5f7이다.
   - `merge --no-ff --no-edit a120b15`. 충돌은 없다. 시험 병합 커밋은 `92ef056`, 트리는 `55385842`다.
3. **gate**
   - main의 `tools\gate.ps1`을 그대로 돌렸다(`-Tree` review-2, `-ChangeBase 826a5f7`, 그 안의 `-j 2`).
   - 결과: PASS, exit 0
     - 워크스페이스 모듈 19개(새 패키지 없음, 구조 검사 통과)
     - Paths 13개 승인
     - 통과한 시험 1102개
     - 05:21:47~05:27:38, 최소 여유 commit 7.6 GiB
   - 끝난 뒤 남은 프로세스는 0개다.
4. **두 실행 맥락**: probe가 새 파일을 만들고, 시험이 대역을 띄운다.

   | 맥락 | 권한 | `hbs_hilbench`·`hbs_hilbench_double` |
   |---|---|---|
   | PowerShell 도구 직접(gate) | SeBackupPrivilege·SeRestorePrivilege Disabled | ok |
   | Git Bash에서 띄운 `powershell.exe` | 두 권한 사용 | 160개 ok(05:35:46~05:37:44) |

5. **바뀐 경로**: 13개(+1885)
   - `hbs_hilbench`: `src\probe\{mod,shape,tests}.rs`, `src\bin\hbs_hilbench_probe.rs`, `src\{lib,wire}.rs`, `tests\probe_cli.rs`, `fixtures\probe-*`, `README.md`, `Cargo.toml`
   - `hbs_hilbench_double\tests\probe.rs`
   - `docs\interfaces\hbs_hilbench.md`
   - `Cargo.toml`의 변경은 `futures`(`executor`)를 일반 의존으로 올린 한 줄이다(결정 7). lock은 바뀌지 않았다.

## 매니저가 짚은 것

- **부르는 것**
  - CLI는 `Query::{Capabilities, Catalog, KbStatus, KbGet, KbSearch}` 다섯뿐이다(조회 전용). MCP는 `initialize`, `list_tools`, `close`뿐이다. `call_tool`·실행·검사·job·debug 표면을 부르지 않는다.
  - 닫기는 stdin 닫기와 종료 대기이고, 시간 한도나 kill이 없다.
  - 실행 파일은 16줄 껍데기이고, 자기 PID만 stderr에 적는다.
- **R3**: probe 모듈에 CLI 인자나 도구 이름 글자가 없다. 첫 명령 이름, 검색 질의, MCP 메타데이터(`protocolVersion`, `inputSchema`)를 읽는 것은 `wire.rs`에 있다.
- **값이 새지 않음과 결정 10-1**
  - `Privacy`가 모든 문자열 값의 지문(`values`)과 허용 위치 밖의 값의 지문(`private`)을 모은다.
    - 키는 어떤 문자열 값과 같아도 가린다.
    - 허용된 이름(도구·property 이름, protocolVersion)은 비공개 위치의 값과 같으면 가린다.
  - 저장할 때마다 지금까지의 모든 단계로 다시 그리므로, 뒤 응답의 값이 앞 키도 가린다.
  - 이름 수가 상한에 닿거나 관측이 불완전하면 이름 전체를 가린다. 지문은 내보내지 않는다.
  - 글자로 남은 이름은 `disclosed_names` 하나에 모인다.
  - 변이 V1(키는 가리지 않음)·V2(허용 이름을 비공개로 보지 않음)·V4(이름 상한 무시)가 잡혔다.
- **입력과 파일**
  - 인자는 셋뿐이다. 보고 자리에 무엇이 있으면 거절하고, `create_new`로 만든다. 보고 경로가 작업 폴더 안(실경로 비교)이면 거절한다. 작업 폴더에는 쓰지 않는다.
  - 변이 V5(작업 폴더 안의 보고 허용)가 잡혔다.
- **결정 10-3과 안내**: README에 다음이 있다. 자리표시 경로만 쓰고, 이 PC의 경로는 없다.
  - 새로 만든 빈 폴더
  - `disclosed_names` 전체를 확인하고, 민감한 이름이 남으면 보내지 말고 알릴 것
  - MCP 스트림 전체는 관측하지 않음
  - hilbench 버전은 따로 적을 것
  - 무응답이면 부분 보고를 복사하고 probe PID만 끝낼 것
- **fix-r2**: CLI 다섯 단계에만 stdout 통계를 적고, MCP는 메시지마다의 형태와 오류다. "MCP 스트림 전체를 관측하지 않음"이 보고와 README에 있다. 종료를 관측하지 못하면 `exit_observed:false`다.
- **결정 10-2(끝나지 않는 단계)**: 아래 F1이다.

## 변이 시험

`cargo test -j 2 --target-dir <review-2>\target --locked --offline --no-fail-fast`를 한 번에 하나씩 돌렸다. V1~V4는 `-p hbs_hilbench --lib`, V5~V7은 `-p hbs_hilbench -p hbs_hilbench_double`로 돌렸다(05:28:13~05:34:44. 시작 전 같은 확인을 다시 했다: 여유 commit 11.6 GiB, 다른 빌드 0개). 매번 `git checkout`으로 되돌렸고, 남은 프로세스는 0개였다. 남은 시험 폴더는 지웠다.

| 변이 | 바꾼 것 | 결과 |
|---|---|---|
| V1 | 키는 문자열 값과 같아도 가리지 않음 | 잡힘: 시험 셋 |
| V2 | 허용 이름을 비공개 값으로 보지 않음 | 잡힘: 시험 셋 |
| V4 | 이름 수 상한을 무시 | 잡힘: `privacy_saturation_and_long_names_are_explicit_and_bounded` |
| V5 | 작업 폴더 안의 보고 경로 허용 | 잡힘: `argument_errors_and_exclusive_creation_leave_report_and_workspace_untouched` |
| **V6** | **MCP 닫기 대기 전의 저장(`report.save(file, "McpClose")`)을 뺌** | **살아남음(F1)** |
| **V7** | **MCP 도구 목록 대기 전의 저장(`report.save(file, "McpListTools")`)을 뺌** | **살아남음(F1)** |

## 결함

**F1 [주요] 끝나지 않는 단계가 있어도 앞 단계의 보고가 남는다는 것을 MCP 단계에서 시험하지 않고, 보고서에 대역으로 시험할 수 없는 이유도 없다.** 지시서 결정 10-2("한 단계가 응답하지 않거나 끝나지 않아도, 끝난 단계들의 보고를 사용자가 얻는다", "대역으로 시험할 수 없으면 그 이유를 보고서에 적는다")와 수용 기준 11.

- 실패 방식
  - `crates/hbs_hilbench/src/probe/mod.rs`의 `mcp`에서 `report.save(file, "McpListTools")?`(목록 대기 전)나 `report.save(file, "McpClose")?`(닫기 대기 전)를 빼도(변이 V7·V6) 모든 시험이 통과한다.
  - 그 상태에서는 다음이 일어난다.
    - 실제 hilbench의 MCP가 `tools/list`에 답하지 않으면, 사용자가 받는 파일에 이미 받은 initialize 응답(협상 개정)의 형태가 없다.
    - MCP 서버가 stdin 닫기 뒤 끝나지 않으면, 받은 도구 목록의 형태가 없다.
    - 닫기에는 시간 한도도 kill도 없으므로, 그 뒤의 마지막 저장은 오지 않는다. README대로 사용자가 probe PID를 끝내면 그 파일이 남는다.
  - 이 둘은 probe가 모으려는 MCP 정보 전부다.
- 지금 시험이 잡지 못하는 이유
  - `checkpoints_remain_readable_while_pending_and_remove_old_tail_after_redaction`은 `Report::save`를 직접 부르는 단위 시험이다. `run`·`mcp`가 대기 전에 저장하는지(저장의 자리)는 보지 않는다.
  - 대역 시나리오는 모두 stdin EOF에 끝나므로(그 시험의 주석), 대역 끝에서 끝까지 시험도 대기 중의 파일 내용을 보지 않는다.
  - 보고서의 수용 기준 표와 설계 절에 "대역으로 시험할 수 없는 이유"가 없다. 이 작업의 수정 가능 경로는 대역의 `tests\**`뿐이고 `src`는 아니다.
- 지금 코드는 맞다.

## 관찰

1. CLI 단계의 대기 전 저장(`run`의 단계마다)도 같은 방식이라, 저장의 자리를 시험하지 않는다. F1과 같은 성격이다.
2. 키로만 나오는 민감한 이름(값으로는 한 번도 나오지 않는 명령·보드 이름 등)은 자동으로 가릴 수 없다. README가 `disclosed_names`를 사람이 확인하게 하는 것으로 그 한계를 다룬다(결정 10-1대로).
