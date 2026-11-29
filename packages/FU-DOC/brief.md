# FU-DOC 후속 정리의 문서 몫 모두: 깨진 링크, ADR 0047대로의 글, 낡은 지도와 계약 글, 이어받기 안내 (글만, N, 마지막)

## 문제

공통 `D:\hbstudio-wt\coord\packages\FU\common.md`를 본다. 후속 정리의 코드 꾸러미가 모두 병합됐다: FU-GA(main `2dbda47`), FU-GB(`af19d08`), FU-ENG(`6ca81d7`), FU-RUN(`db033b9`), FU-TOOL(`e7fef78`), FU-LANG(`80c44b1`), FU-RUN2(`9b3e1bb`), FU-LIM(이 지시의 `scope.txt` base 직전). 각 보고가 범위 밖이라 고치지 않은 문서 몫을 적었다. 보고는 `D:\hbstudio-wt\coord\packages\<id>\report.md`(FU-RUN2는 `report-r1.md`도)다. 그리고 FU-TOOL이 들인 gate 단계 `links`가 main의 깨진 링크를 찾았다: 이것이 남아 있는 동안 main의 전체 gate가 실패한다.

## 목표

1. **깨진 링크 여섯.** `docs/interfaces/hbs_control_mcp.md` 141행(둘), `docs/interfaces/hbs_shell.md` 1608행과 1881행, `docs/spec/zed-reference.md` 2267행과 2330행. GitHub이 대괄호 낱말 바로 뒤의 괄호를 목적지로 읽어 링크가 되는 꼴이다(FU-TOOL 보고의 수용 기준 2). 링크로 그려지지 않게 고친다(보이는 글은 그대로). `hbs_view_bench.md`의 셋은 FU-RUN2가 고쳤다.
2. **보고들이 넘긴 문서 몫.** 아래 보고의 "계약과 다른 점, 남은 것"·"리드에게 요청"에서 문서 꾸러미에 넘긴 것을 모두 한다. 각 항목을 기준 트리의 코드에서 다시 확인하고 고친다.
   - FU-GA 요청 2(ux.md 3절 「통로가 닫힘」 행의 글, 코드 지도의 `hbs_assist`, `crates/hbs_ui/NOTICE.md`의 견본 목록, `hbs_ui.md`의 「견본」 두 곳, 코드 지도 색인 287행)
   - FU-GB 「남은 것」 3(코드 지도 `app.md`의 셸 키와 명령 id, 색인 267·275행, 크레이트 항목의 `started_by` 글과 셸 키, overview의 셸 문장)
   - FU-ENG 「남은 것」 4(코드 지도 `io.md`의 `state_result`와 `templates.digests` 판, 설계 16장 752행)
   - FU-RUN 「남은 것」 5(ux.md 3절 「모니터의 머리」 행, 코드 지도, 설명서 2560행 근처, 기능 사양서 2절 D2의 근거)
   - FU-TOOL 「남은 것」 4(`hbs_rpc.md`의 시험 경로와 MCP 상대 이름, 코드 지도 `io.md`·`app.md`의 testBins와 시험 대상, `runtime.md` 427행, 기능 사양서 246행), 그리고 설계 16장과 `hbs_cli.md` 9절이 할 일로 적은 invoke 길의 훑기가 이제 gate에 있다는 「뒤에 바뀜」
   - FU-LANG 「남은 것」 3(`hbstudio.md` 1227행과 1126행, 코드 지도 `io.md`의 `hbs_wire`)
   - FU-RUN2 「남은 것」 1(코드 지도 `app.md`의 `registry_inputs`, `hbs_station`의 의존과 새 모듈, 실행 패널의 새 입력, 모니터의 찾기)
   - FU-LIM 보고가 넘기는 문서 몫(그 보고의 같은 절)
3. **ADR 0047대로 남은 "다음 시작"과 "시작할 때".** DOC-LAST 보고(`D:\hbstudio-wt\coord\packages\DOC-LAST\report.md`)의 「남은 것」 1의 자리: 설계 16장 139행, `hbs_rpc.md` 429·431·492·572행, `docs/architecture/interfaces.md` 267행, 코드 지도 `io.md` 46행, `hbs_engine.md` 1381행, `hbs_machine_store.md` 94행, `hbs_testkit.md` 369·431행, `docs/spec/requirements.md`의 DUT-8과 312행. 결정 기록(`docs/adr/0021` 등)은 이력이라 두지 않고 고치지 않는다.
4. **그 밖의 열린 문서 후보.** 기능 사양서 3.1 표의 `engine`, `pack enable`, `probe`, `safe` 행에 입구 `crates/hbs_cli/src/stage_three.rs`. 코드 지도 색인 「기능에서 코드로」의 FS-UI-10 행에 `crates/hbstudio/src/app_window.rs`. `docs/interfaces/conformance.md` 34c 절이 코드의 개발 중 허용(`crates/hbs_cli/src/packs/command_test.rs`의 `development_folder` 갈래)을 말하지 않음. `docs/architecture/overview.md`의 DR-2와 설계 11장 규칙 2의 "gpui는 모델과 UI 크레이트에만"이 `hbstudio`(실행 파일, gpui)와 엇갈려 읽힘(표와 `AGENTS.md` 규칙 2의 괄호대로 글을 맞춤). 설계 6장 186행 근처의 한계 문장에 벤치의 몫(설계 7장과 계약으로 링크).
5. **「뒤에 바뀜(꾸러미 X)」의 커밋.** 후속 꾸러미들이 main 커밋을 몰라 꾸러미 id로 적은 자리(`뒤에 바뀜(꾸러미 FU-…)`, `뒤에 바뀜(FU-…)`, `바로잡음(FU-…)` 같은 꼴)를 위의 병합 커밋으로 채운다(`git grep`으로 찾는다).
6. **이어받기 안내 `docs/process/handover.md`.** 기준을 이 지시의 base로 올리고, 2.1의 표에 후속 정리(FU)의 줄을 더하고, 3.4절의 항목마다 지금 상태(닫힘과 그 main 커밋, 아직 열림과 근거)를 고친다. 새로 열린 후보(판정 파일 `D:\hbstudio-wt\coord\packages\FR\judgment.md`의 「FU」 절에서 "뒤"로 둔 것)를 더한다. 하지 않기로 한 계약 변경 후보 넷과 안전 쪽 둘은 그 까닭과 함께 적는다(공통 파일).

## 판단 (주도 세션)

1. 공통 규칙 1~7을 따른다. 코드는 고치지 않는다(문서와 `NOTICE.md`만).
2. 설계와 결정 기록의 글을 바꾸는 곳(설계 6장, 11장, 16장)은 이미 내려진 결정(ADR 0047, 계층 정책)대로 사실을 맞추는 것이다. 새 결정이 필요해 보이면 고치지 말고 보고한다.
3. 요구 `requirements.md`의 수용 체크리스트 상태 칸은 고치지 않는다(주도 세션의 상태 칸. ACC-0.2는 주도 세션이 고친다).
4. 핵심 gate의 `links` 단계가 이 꾸러미의 모든 고친 문서를 본다. 그리고 전체 gate의 `links` 단계(`-Mode full -Tree <이 worktree>`의 그 단계 줄)가 깨진 링크 0을 보여야 한다(전체 gate 전체가 통과할 필요는 없다. 그 단계 줄을 보고에 붙인다).

## 범위

`scope.txt`의 경로다.

## 수용 기준

1. 목표 1의 여섯이 링크로 그려지지 않고, 전체 gate의 `links` 단계가 깨진 링크 0이다(그 줄).
2. 목표 2~5의 항목마다 고친 자리와 확인한 코드를 보고의 표에 적었다. 고치지 않은 항목은 이유가 있다.
3. 이어받기 안내가 목표 6대로 고쳐졌다.
4. 절 제목이 바뀌지 않았다(확인 방법과 결과).
5. 핵심 gate PASS.

## 보고

`D:\hbstudio-wt\coord\packages\FU-DOC\report.md`
