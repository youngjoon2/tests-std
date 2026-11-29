# FU-TOOL gate의 빈 곳: Markdown 링크, 앱 실행 폴더의 배치, invoke 길, 시험 실행 파일, hbs_rpc의 시험 예외 (도구, N)

## 문제

공통 `D:\hbstudio-wt\coord\packages\FU\common.md`를 본다. gate가 보지 못하는 것이 다섯 남았다(이어받기 안내 3.4절, 보드).

1. **Markdown 링크.** gate의 단계에 링크 검사가 없다. 수용 항목 ACC-0.2는 "링크 검사가 통과한다"를 자동 시험으로 확인했다고 적지만, 지금 gate에는 그 단계가 없고 문서 꾸러미가 스스로 스크립트로 본다(`docs/process/workflow.md` 1절). 주도 세션의 손 검사(2026-11-29)로는 추적되는 `.md`의 상대 링크 4007개가 모두 맞는다.
2. **앱 실행 폴더의 배치.** `ops\build-app.*`가 꾸리는 이름이 코드의 자리와 같은지는 gate 자체 시험(`tools\test-gate.ps1`의 `build-app-*`)만 본다. 크레이트만 고치는 꾸러미가 자리 이름을 바꾸면 핵심 gate는 지나간다(꾸러미 APP-DIR 보고의 요청 1).
3. **invoke 길의 소스 훑기.** 설계 16장과 `docs/interfaces/hbs_cli.md`가 할 일로 적은 훑기(코드 어댑터의 invoke 길을 가두는 것)가 `tools/policy/layers.json`의 `api` 규칙에 없다. `docs/architecture/quality-rules.md` HB-11의 확인 칸이 "그 훑기는 gate에 없다"고 적는다. 지금은 타입의 비공개와 `compile_fail` 문서 시험이 지킨다.
4. **시험 실행 파일.** `layers.json`의 `testBins.map`에 빠진 것이 셋이다(코드 지도 `docs/architecture/code-map/app.md`가 찾음): `hbs_station`(시험 `tests/probes/`가 `hbs.exe`, `hbs-sim.exe`를 복사), `hbs_view_run`(`tests/run/`의 `hbs-peer.exe`), `hbs_view_bench`(`tests/approval/live.rs`가 `hbs_cli`의 예제 `approval_session.exe`와 `hbs-driver-std.exe`).
5. **`hbs_rpc`의 시험 예외.** `layers.json`의 `integrationTests`는 크레이트마다 통합 시험 실행 파일 하나이고 "Listed crates are pre-pivot exceptions to remove"라면서 `exempt`에 `hbs_rpc`를 둔다. `crates/hbs_rpc/tests/`에는 `contract.rs`, `mcp.rs`, `transport.rs` 셋이 있다.

## 목표

1. gate가 추적되는 Markdown 파일의 상대 링크(파일과 GitHub 머리 앵커)를 본다. 핵심 gate(바뀐 문서와 그 문서로 링크하는 문서)와 전체 gate(전부)에서 돈다. 깨지면 파일, 줄, 링크를 적고 실패한다. 바깥 URL은 보지 않는다(네트워크 없음).
2. 앱 실행 폴더의 배치 검사가 핵심 gate에서도 돈다(그 자리 줄이 든 크레이트 파일이나 `ops\build-app.*`가 바뀌면). 자체 시험의 검사는 그대로 두거나 gate 쪽으로 옮긴다. 둘 다 두면 같은 규칙을 두 곳에 짓지 않는다.
3. invoke 길의 훑기를 설계 16장과 `hbs_cli.md`가 적은 뜻대로 `api` 규칙으로 둔다. 무엇을 가두는지는 그 두 문서와 계약 34c(`docs/interfaces/conformance.md`)에서 읽는다. 문서가 정하지 않은 것을 만나면 고치지 말고 보고한다.
4. `testBins.map`에 셋을 더한다. 깨끗한 `target`이나 그 크레이트만 고른 gate에서 그 시험이 실행 파일을 찾는지 확인하는 방법을 정하고 결과를 보고한다(전체 빌드를 처음부터 다시 할 필요는 없다. 방법은 네가 정한다).
5. `hbs_rpc`의 통합 시험을 실행 파일 하나로 모으고 `exempt`에서 뺀다. 시험의 내용과 수는 바꾸지 않는다(모으기만 한다).
6. 문서: `tools/README.md`(단계, 정책), `docs/architecture/quality-rules.md` HB-11의 확인 칸, `docs/process/workflow.md` 1절(문서 꾸러미의 링크 검사). 설계 16장, `hbs_cli.md`, 요구의 ACC-0.2는 고치지 않는다(뒤의 문서 꾸러미와 주도 세션의 상태 칸).

## 판단 (주도 세션)

1. gate의 단계와 정책은 `tools/README.md`가 원천이다. 새 단계를 두든 기존 단계(`scans`, `format` 같은 것)에 넣든 네가 정하고 이유를 적는다. 새 외부 도구를 설치하지 않는다(PowerShell 5.1과 저장소의 도구만).
2. 지금 트리에서 새 검사가 실패하면(깨진 링크, invoke 길의 위반) 고치지 말고 보고한다. 단, 이 꾸러미가 고친 문서의 링크는 이 꾸러미가 맞춘다.
3. gate 자체 시험(`tools\test-gate.ps1`)에 새 검사마다 통과와 실패의 사례를 더한다.

## 범위

`scope.txt`의 경로다. `tools/`의 파일과 `docs/process/workflow.md`는 `protected` 줄로 허락한다.

## 수용 기준

1. 목표 1~5마다 gate나 정책이 바뀌었고, 그것이 잡는 변이 하나씩을 실제로 넣어 실패를 본 뒤 되돌렸다(보고에 출력의 줄).
2. 지금 main 트리에서 새 검사가 모두 통과한다(전체 gate의 그 단계 줄을 보고에 붙인다. 전체 gate는 `-Mode full -Tree <이 worktree>`로 돌린다).
3. `hbs_rpc`의 시험 수가 모으기 전과 같다(전과 뒤의 `test result` 줄).
4. 핵심 gate PASS, gate 자체 시험 PASS.

## 보고

`D:\hbstudio-wt\coord\packages\FU-TOOL\report.md`

## 범위의 덧말 (주도 세션)

같은 물결의 다른 꾸러미와 범위가 겹치지 않게 나눴다. 시험 하네스 파일(`crates/hbs_cli/tests/hbs_cli.rs`, `crates/hbstudio/tests/hbstudio.rs` 같은 것)은 범위에 든 꾸러미만 고친다. 범위 밖의 파일을 고쳐야 하면 멈추고 보고한다(뒤의 문서 꾸러미 FU-DOC가 문서 몫을 모은다).
