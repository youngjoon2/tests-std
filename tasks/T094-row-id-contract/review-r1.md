# T094 r1 리뷰
- task: T094-row-id-contract | round: 1 | reviewed_commit: 1cae489f5f665c1504ccad3814edec4e7c32ddd3
- main_at_review: 8f4dd1fc8def6497184811bb8e3d5817e983d85a | merge_tree: d898a275cb7f070350dfe91ce9aaafbff43176e0 | conflict: 없음
- gate_on_merge: PASS(최종 재게이트) | verdict: PASS
- reviewer: reviewer-hbstudio-2 (review worktree `D:\hbstudio-wt\review-2`). 리뷰 깊이: 전체. 보고를 보고 스스로 시작했다(08:26, START 보냄). 초안은 reviewer-hbstudio-1이 썼다.

## 수행한 검증

1. **시작 전 확인**(`reviewer.md`, Instruction-Rev 13)
   - 08:26:58에 여유 commit 12.3 GiB였다.
   - 다른 리뷰 빌드는 0개, 다른 cargo 빌드도 0개였다.
   - review worktree는 깨끗했다.
2. **첫 gate(e63c6b7 위)와 재게이트(e3943c9 위): 둘 다 FAIL. 원인은 이 작업 밖이다.**
   - e63c6b7 + 1cae489(트리 `a65b117f`), 08:26:59~08:30:38: FAIL [tests]
   - e3943c9 + 1cae489(트리 `1643df6f`), 08:31:30~08:33:27: FAIL [tests]. CPU 묶음(`cpus=14,15`) 아래다.
   - 둘 다 `hbs_agent`의 `tests\conversation.rs:628`(`permissions_suspend_then_decide_or_cancel_and_dropped_turn_resumes`) 하나만 실패했다. 두 번째 `resumed.cancel()`이 `AlreadyCancelled`가 아니다.
   - main e3943c9만 두고(이 작업 없이) `cargo test -p hbs_agent --test conversation -j 2`를 세 번 돌렸다: 실패 2, 통과 1. 이 작업은 `hbs_agent`와 그 의존을 바꾸지 않는다.
   - 매니저가 정한 순서대로, T095(그 시험의 고침)가 병합된 main 위에서 재게이트했다(아래 3).
3. **최종 재게이트**(T095와 ADR 0015 문서 묶음이 병합된 main 8f4dd1f 위)
   - `merge --no-ff --no-edit 1cae489`. 충돌은 없다. 시험 병합 커밋은 `775e093`, 트리는 `d898a275`다.
   - main의 `tools\gate.ps1`을 그대로 돌렸다(`-Tree` review-2, `-ChangeBase 8f4dd1f`, 그 안의 `-j 2`). env 출력에 `cpus=14,15`가 있다.
   - 결과: PASS, exit 0
     - 워크스페이스 모듈 19개
     - Paths 20개 승인
     - 통과한 시험 1162개
     - 09:11:24~09:19:45, 시작 전 여유 commit 11.6 GiB, 최소 7.5 GiB
   - 끝난 뒤 남은 프로세스는 0개다.
   - 아래의 두 실행 맥락과 변이는 e3943c9 + 1cae489(트리 `1643df6f`) 위에서 했다. 8f4dd1f와의 차이는 T095(`hbs_agent`의 시험만)와 문서뿐이라 그 결과가 그대로 적용된다.
4. **두 실행 맥락**: 계약 시험이 실제 대역 실행 파일을 띄운다.

   | 맥락 | 권한 | `hbs_hilbench` + `hbs_hilbench_double` |
   |---|---|---|
   | PowerShell 도구 직접(gate) | SeBackupPrivilege·SeRestorePrivilege Disabled | `hbs_agent`의 위 시험 말고 모두 ok |
   | Git Bash에서 띄운 `powershell.exe` | 두 권한 사용 | 모두 ok(새 `source_locator` 8, `locator_contract` 6 포함. 08:41:35~08:45:01, e3943c9 + 1cae489) |

5. **바뀐 경로**: 20개(+1782/−35)
   - `hbs_hilbench`: `src\{locator,wire,result,model,error,lib}.rs`, `src\probe\mod.rs`, 새 `tests\source_locator.rs`, `tests\result_read.rs`(새 인자만), `fixtures\result-locator.csv`와 README
   - `hbs_hilbench_double`: `src\{locator,debug,job,main,mcp_responses,responses}.rs`, 새 `tests\locator_contract.rs`, README
   - 접점 7 문서
   - 매니페스트와 lock은 바뀌지 않았다.

## 규칙 3과 규칙 6

- 새 wire 글자(`source_locator`, `source_line`, `script_sha256`, `attached`, 열 이름 `SourceLine`)는 제품 코드에서 `hbs_hilbench\src\wire.rs`에만 있다. `locator.rs`는 `wire::`를 부르기만 한다.
- `hbs_project`, `hbs_doc`, `hbs_debug`, `hbs_rpc`는 바뀌지 않았다(결정 2).
- 대역의 `src`에 `hbs_hilbench::`가 없다. 대역의 `locator.rs`는 손으로 쓴 JSON 글자와 `serde_json` 값으로 응답을 만든다. 대역의 매니페스트는 바뀌지 않았다.
- 대역의 새 갈래는 모두 `locator::enabled(scenario)`(새 시나리오 15개의 목록) 아래에 있다. 그래서 기존 시나리오의 capabilities와 응답 바이트는 그대로다. 기존 계약 시험은 바뀌지 않고 통과한다.

## 지시서의 결정(골라 본 것)

- **결정 3: 사용 가능 여부**
  - `SourceLocatorAvailability::assess`는 이유를 `CapabilityAbsent`, `NotObject`, `Missing`, `DuplicateKey`, `WrongType`, `UnknownSchema`로 나누고, 원문(`raw`)을 함께 둔다.
  - 곳마다 `at(place)`가 `NotAttached(place)`를 준다.
  - `attached`는 모르는 이름, 겹침, 순서를 그대로 둔다(`placeholder-future`).
  - 같은 실행 파일의 capabilities를 넘기는 책임은 `DebugAvailability`처럼 호출자에게 있다고 문서와 주석에 적었다. 지시서가 맡긴 선택이다.
- **결정 4: 두 값의 꼴**
  - `source_line`은 첫 글자가 1~9이고 모두 10진 숫자인 JSON 토큰이다. 글자를 그대로 보관하고 크기 상한이 없다.
  - `script_sha256`은 길이 64이고 `0-9a-f`만 있는 문자열이다. 인용을 푼 값과 원래 JSON 토큰을 함께 보관한다.
- **결정 5: 네 곳**
  - 알리지 않은 곳은 기존 결과와 원문 그대로다(`source`가 None. 시험 `unadvertised_places_keep_legacy_outcomes_and_exact_opaque_bytes`).
  - 형태 오류는 그 응답 전체의 오류이고, 부분 값을 내보내지 않는다.
  - RESULT는 해석기 하나에 기대 헤더(`ResultHeader::Original | SourceLocator`)를 넘긴다. 바이트를 보고 고르지 않는다. 그래서 `ResultFile::parse`의 인자가 하나 늘었다(기존 시험은 `Original`만 더함).
- **결정 6: 근거**: `ContractStatus::ProposedUnverified`를 더했다. P4 행은 그것을 달고, 기존 결과의 근거는 그대로다. 이 enum을 쓰는 다른 모듈은 아직 없다.
- **결정 7: 대역**
  - 가짜 해시는 `a` 64개다. README와 주석에 어떤 실제 바이트의 해시도 아니라고 적었다.
  - 주입 시나리오는 지시서의 갈래(객체 아님, 필수 키 없음, 겹침, 타입, 모르는 schema, 일부만 붙임, 줄 0·음수·문자열, 해시 대문자·63글자)를 하나씩 둔다.

## 변이 시험

`cargo test -j 2 --target-dir <review-2>\target --locked --offline --no-fail-fast`를 한 번에 하나씩 돌렸다. L1은 `-p hbs_hilbench -p hbs_hilbench_double`, 나머지는 `-p hbs_hilbench --tests`다(e3943c9 + 1cae489 위, 08:34:51~08:40:37. 시작 전 같은 확인을 다시 했다: 여유 commit 12.0 GiB, 다른 빌드 0개). 매번 `git checkout`으로 되돌렸고, 남은 프로세스는 0개였다. 남은 시험 폴더(`T048-supervisor-*` 2개)는 지웠다.

| 변이 | 바꾼 것 | 결과 |
|---|---|---|
| L1 | 어떤 곳이든 붙은 것으로 봄 | 잡힘: `unadvertised_places_keep_legacy_outcomes_and_exact_opaque_bytes` 등 |
| L2 | `source_line`의 첫 글자에 0을 허용 | 잡힘: `invalid_source_lines_fail_whole_responses_with_paths_and_proposal_evidence` 등 |
| L3 | 해시에 대문자를 허용 | 잡힘: `hashes_are_strict_in_every_advertised_place_and_preserve_json_escapes` |
| L4 | 해시의 길이를 보지 않음 | 잡힘: 같은 시험 |
| L5 | RESULT가 늘 열 개의 열을 기대 | 잡힘: `result_read`의 기존 시험 셋 |
| L6 | 열 번째 열을 기대할 때 P4 근거를 빼먹음 | 잡힘: `result_header_is_explicit_and_bad_source_cells_keep_all_nine_values` |

## 결함

없음.

## 관찰

1. `SourceLocatorAvailability::contracts`는 `self`를 보지 않고 늘 같은 P4 근거 목록을 준다. 지금은 뜻의 문제가 없다(어느 곳이 붙었든 근거 행은 같다).
