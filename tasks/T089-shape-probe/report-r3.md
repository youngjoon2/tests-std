# T089 r3 보고
- Instruction-Rev: 13
- task: T089-shape-probe | round: 3 | status: done
- branch: task/T089-shape-probe | commit: 533397ff3af514ba4b6c6f56bbae28d5bf96ded3 | gate: PASS

## 변경 요약

- F1과 매니저가 포함한 CLI 후속 후보를 함께 고쳤다. 공개 `ProbeRequest::run`을 실제 프로세스와 연결하여, 응답·종료를 아직 받지 못한 시점의 보고 파일을 검증하는 끝에서 끝까지 시험 1건을 추가했다.
- 변경은 `crates/hbs_hilbench_double/tests/probe.rs`와 `tests/support/probe_checkpoint_peer.rs` 두 파일이다. 제품 코드, 대역 본체, 접점, 매니페스트와 lock은 바꾸지 않았다. r2 커밋에 이어 작업했고 rebase하지 않았다.
- CLI 5개와 MCP 초기화·목록·닫기, 총 8개 대기 시점에서 JSON 완결성, `complete:false`, 현재 단계, 이미 끝난 단계의 수·순서·형태를 확인한다. 목록 대기에는 초기화 형태와 협상 개정이, 닫기 대기에는 도구 목록 형태와 5개 도구 메타데이터가 남아야 한다.

## 수용 기준별 근거

| 대상 | 근거 |
|---|---|
| r3 F1 / 결정 10-2 / 수용 기준 11 | `completed_shapes_are_saved_before_each_cli_and_mcp_wait`: 중계 프로세스가 `tools/list` 요청을 대역에 넘기기 전에 보고를 복사한다. 따라서 초기화 응답은 이미 받았지만 목록 응답은 아직 받을 수 없는 상태다. stdin EOF 뒤에는 중계 프로세스가 살아 있고 stdout도 열린 채 보고를 복사하므로 마지막 저장에 기대지 않고 목록 완료분을 검증한다. |
| r3 CLI 포함 결정 | 같은 시험에서 각 CLI 요청을 대역에 보내기 전에 보고를 복사한다. `Capabilities`, `Catalog`, `KbStatus`, `KbGet`, `KbSearch` 각각의 대기 전 파일과 앞 단계 형태를 검사한다. |
| TS-1 / 변이 | MCP 목록 저장 제거, MCP 닫기 저장 제거, 첫 CLI 반복문 저장 제거, KB 반복문 저장 제거의 4개 변이가 모두 새 시험에서 실패했다. 아래 실패 지점과 시간을 적었다. 변이는 전부 원복했으며 제품 파일의 diff는 없다. |
| 기준 1·9 / 범위·검증 | r3 변경은 허용된 대역 `tests/**` 2개 경로뿐이다. 최종 gate PASS. 새 업무 시험 1건이며 기존 probe 계약 시험과 공용 감독·폴더 시험도 gate에서 함께 통과했다. 전체 시험 수와 시간은 아래에 적었다. |
| 기존 기준 2~10·11 안내 | 제품·문서의 기존 계약은 그대로다. 전체 gate로 기존 시험을 회귀 확인했다. README의 무응답 안내, 이름 검토, 빈 작업 폴더 지시도 그대로다. 실제 hilbench 확인으로 세지 않는다. |

## 설계 결정과 이유

1. **기다리는 동안의 파일을 보존한다.** 최종 보고만 읽으면 나중 저장이 빠진 중간 저장을 가린다. 시험용 중계 프로세스가 응답을 보내기 전 또는 자기 종료 전에 파일 사본을 남긴다. 저장이 없는 변이에서도 뒤 저장이 사본을 고칠 수 없다. 사본은 시험이 소유한 `target` 하위에만 쓴다.
2. **시간에 의존하지 않는 순서다.** CLI는 사본을 만든 뒤 대역을 실행한다. MCP는 사본을 만든 뒤 요청을 전달하고 대역 응답 바이트를 그대로 넘긴다. 닫기는 클라이언트 stdin EOF를 실제로 받은 뒤, 중계 프로세스가 끝나기 전에 사본을 만든다. 이 순서 자체가 응답·종료 대기를 보장하므로 sleep, 시간 추정, 파일 폴링, 무기한 방치가 필요 없다.
3. **제품 경로를 그대로 시험한다.** `Report::save`를 시험에서 호출하지 않고 `ProbeRequest::from_args(...).run()`을 사용한다. 제품에 테스트 전용 분기나 IO 교체 접점을 더하지 않았다. 응답은 기존 독립 대역이 생성하며 클라이언트의 해석·생성 코드로 만들지 않는다. 시험 중계기는 hilbench 동작을 새로 정의하지 않는다.
4. **시험 실행 파일만 만든다.** `tests/support`의 std 전용 소스를 gate 환경의 `rustc`로 시험 폴더에 빌드한다. rustc의 현재 폴더는 자기 worktree 루트이고, 산출물은 자기 `target` 아래다. 새 Cargo 대상·패키지·의존성·환경 변수 읽기가 없다. 빌드 실패는 stderr와 함께 시험 실패로 드러나며 다른 컴파일러나 경로로 대신하지 않는다.
5. **프로세스 수명도 시험이 맡는다.** 기존 `bounded::supervise`의 60초 상한과 Windows Job 소유권 안에서 컴파일러, 중계기, 대역을 실행한다. 성공 때 폴더를 지우고 실패 때 진단 폴더를 남길 수 있다. 제품 timeout이나 hilbench 강제 종료 기능은 추가하지 않았다.

변이 명령은 각각 `cargo test -p hbs_hilbench_double --test probe completed_shapes_are_saved_before_each_cli_and_mcp_wait --locked -j 2 -- --exact`이며 한 번에 하나씩 실행했다.

| 변이 | 실패 지점 | 경과 시간 |
|---|---|---|
| `report.save(file, "McpListTools")?` 제거 | 목록 대기 사본의 active가 `McpInitialize`로 남아 실패 | 6.647초 |
| `report.save(file, "McpClose")?` 제거 | 닫기 대기 사본의 active가 `McpListTools`로 남아 실패 | 6.358초 |
| 첫 CLI 반복문의 `report.save(&mut file, name)?` 제거 | 첫 대기 사본이 빈 파일이어서 JSON 판독 실패 | 9.532초 |
| KB 반복문의 같은 저장 제거 | KB get 대기 사본의 active가 `KbStatus`로 남아 실패 | 6.554초 |

단독 시험은 PASS, cargo가 보고한 실행 시간 1.83초(명령 전체 4.295초)였다. 개발 중 처음에는 시험 기대값의 보고 필드 이름을 `protocol_version`으로 잘못 적어 실패했고, 접점의 실제 필드 `protocol`로 고쳤다. 제품 수정은 없었다.

## gate 출력

1차 gate는 4.249초에 format 단계에서 실패했다. 위 시험 기대값을 고친 뒤 짧아진 단정식의 rustfmt 줄바꿈을 적용하지 않은 것이 원인이며, rustfmt로 고쳤다.

```text
Diff in \\?\D:\hbstudio-wt\dev-a\crates\hbs_hilbench_double\tests\probe.rs:308:
                 field(field(&initialize["shape"], "result"), "protocolVersion")["type"],
                 "string"
             );
-            assert_eq!(
-                initialize["metadata"]["protocol"]["literal"],
-                "2025-11-25"
-            );
+            assert_eq!(initialize["metadata"]["protocol"]["literal"], "2025-11-25");
         }
         if index == 7 {
             let listed = stage(&saved, "McpListTools");
[gate] FAIL [format]: cargo failed (exit 1)
```

2차 gate는 PASS, 305.739초다. 전체 시험 1,103건이 통과했다. 117개 결과 묶음의 cargo 보고 실행 시간 합계는 180.00초이며 gate 전체 경과 시간과 구별한다. probe 시험 대상은 업무 시험 4건과 기존 공용 시험 2건, 총 6건이 2.77초에 통과했다. 최종 gate 뒤 제품·시험 코드를 더 고치지 않고 커밋했다. `git diff --check`가 통과했고 커밋 뒤 작업 트리는 깨끗하다.

최종 요약부 원문(변경 경로 14개는 r1·r2를 포함한 작업 전체이며, r3 커밋의 변경은 위 2개다):

```text
licenses ok, sources ok
[gate] START paths
[gate] Paths: 14 changed paths authorized (committed, index, working tree, untracked)
[gate] PASS (inputs, toolchain, format, clippy, tests, dependencies, paths)
```

원본 로그는 자기 worktree의 `target/T089-gate-r3.log`, `target/T089-gate-r3-2.log`와 대응 시간 파일이다. 단독 시험은 `target/T089-r3-checkpoint.log`, 변이는 `target/T089-r3-mutation-{mcp-list,mcp-close,cli-first,cli-kb}.log`에 있다. 실패한 개발·변이 시험의 폴더는 자기 `target` 아래에 진단용으로 남겨 두었다.

## 접점

없음. 공개 API·보고 형식·접점 문서·공용 fixture 변경 없음.

## 지시서와 다른 점, 남은 것

- 범위 변경 없음. 기존 대역 본체의 무한 대기 시나리오를 추가하지 않고 허용된 `tests/**` 안의 중계기로 실제 대기 시점을 관찰했다. 사본을 얻은 뒤 응답·종료를 진행하므로 무한 대기 지속 시간 자체를 시험했다고 주장하지 않는다.
- 실제 hilbench, 네트워크, 장비, UI 입력·화면 도구를 사용하지 않았다. 실제 설치본의 형태·동작은 여전히 사용자 PC에서 확인할 사항이다.

## 의존성과 lock 변경, 가져온 코드의 출처와 라이선스

없음. 새 외부 코드 복사 없음. 기존 대역의 감독·폴더 도우미를 그대로 사용하며, 새 중계기는 std만 사용한다. 매니페스트·Cargo.lock 변경 없음.

## "연동 미검증"으로 둔 가정

기존 가정 상태 그대로다. 이번 시험은 Studio의 보고 저장 순서에 대한 회귀 시험이며, 실제 hilbench의 응답 형태나 종료 동작을 확인하지 않는다. 새 가정 제안 없음.

## 매니저에게 요청

없음.

## 사용자 지시

> [dev-a] T089 r3: D:\hbstudio-wt\coord\tasks\T089-shape-probe\fix-r3.md를 읽고 수행
