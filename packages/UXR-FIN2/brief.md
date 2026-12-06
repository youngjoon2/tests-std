# UXR-FIN2 물결 2의 남은 코드 (Opus, G 차선)

- **공통.** 먼저 `D:\hbstudio-wt\coord\packages\UXR-W\common.md`와 `D:\hbstudio-wt\coord\packages\UXR-W\judgment.md`(UXR-C3·UXR-FIN 판정)를 끝까지 읽는다.
- **worktree와 base.** 띄우는 글과 범위 파일에 있다.
- **원천.** 조율 가지의 `packages/UXR-FIN/report.md`(「리드에게 요청」 1~3, 「남은 것」), `packages/UXR-C3/report.md`(「계약과 다른 점」 1~7, 「리드에게 요청」 1~6), `packages/UXR-WORK/report.md`(탭 전환기, 다른 탭 닫기).
- **같은 때.** UXR-C4(n2, 문서만)가 물결 3의 계약을 쓴다. 이 꾸러미는 `docs/spec/ux.md`, 용어집, 요구 문서를 고치지 않는다. 고칠 줄은 「문서에 고칠 것」에 적는다.

## 목표

1. **재진입 패닉(먼저).** UXR-FIN이 찾은 후보 (a): `hbs_view_run`의 `RunTools::render`가 `start_entry_reason`으로 조립의 클로저(`assembly_window.rs`의 `set_start_reason`)를 부르고, 그 클로저가 `shell.read(cx)`를 한다. 셸이 고쳐지는 동안(키 사건 안에서 창이 그려질 때) 이 길이 돌면 「cannot read hbs_shell::Shell while it is already being updated」로 패닉한다. render 안에서 셸을 읽지 않게 고치고(판단은 render 밖에서 지어 둔다), 그 차례(셸을 고치는 중에 실행 도구가 그려짐)를 결정적으로 만드는 시험을 둔다. 같은 꼴(render에서 조립 클로저를 거쳐 셸을 읽음)이 다른 패널에 있으면 함께.
2. **탭 전환기와 다른 탭 닫기(ADR 0071 결정 5, `ux.md` 2.1.1절).** `shell.tab.switcher`(Ctrl+Tab, 최근 사용 차례), `shell.tab.switcher_back`(Ctrl+Shift+Tab), `shell.tab.close_others`(저장 안 된 탭은 창 닫기와 같은 「모두 저장」 확인). Ctrl 떼기 확정을 창 없는 시험에서 볼 수 없으면 보고한다. Help 키 목록의 `아직 없음`이 모두 사라진다.
3. **원문 지적의 필드를 닫는다.** `FIELD_BOUND_TESTS`의 넷(`hbs_bench`, `hbs_catalog`, `hbs_plan`, `hbs_script`의 시험, `hbs_plan` `src`의 `#[cfg(test)]`)의 손 지적을 `Diagnostic::paired`/`reword`로 옮기고 `Diagnostic`의 필드를 공개로 두지 않는다. 목록과 그 시험을 지운다. 모양을 `hbs_schema.md`에 적는다.
4. **남은 표지.** 대화 패널(`hbs_view_conversation`)의 `ChannelEnd::Io` 글, `hbs_workspace` `analysis.rs`의 `FindProjectError::Read { detail }`에 운영체제 원문 표지.
5. **UXR-C3가 넘긴 코드 몫.**
   - 끊긴 줄의 `미평가` 뜻: 용어집 3장의 새 행 「미평가(끝의 낱말)」의 뜻을 결과의 뜻 줄에 보인다(`hbs_runs::verdict_meaning_in`, 그 시험, `hbs_view_results`).
   - 「찾기」 패널과 탐색의 글: 영어 줄 번호를 계약의 꼴(`line {n}`)로(상태 표시줄의 `Ln, Col`은 그대로), `1 test files`의 단수, 요청의 한국어는 해요체, 줄 수와 줄 번호의 `{n}줄`이 한 패널에서 헷갈리지 않게, `태그를 읽지 못함`/`태그 알 수 없음`을 한 꼴로, `assembly_rerun_failed.rs` 영어 이유의 대소문자. 언어 원본 시험의 단수 검사가 `1 test files`를 놓친 까닭을 찾아 검사를 고친다.
   - 프로필 여럿의 「실패한 것만 다시 실행」: 계약 UXR-C2의 [요구]대로 프로필마다 다시 돈다(지금은 이유와 함께 꺼짐). 벤치면 지금의 확인을 그대로.
   - 시험 없는 갈래에 시험: 준비 중 바뀜의 벤치 연결과 실행 입력(안전 규칙), 닫혀 있던 아래 영역이 결과 패널로 열림, 시뮬레이션에서 테스트 하나의 직행 시작이 그 테스트만 돎, 실패한 것만 다시 실행의 앱 수준 판단, 문맥 메뉴 셋(문제 패널, `VirtualList` 오른쪽 단추 경로, 이력 메뉴 삭제가 확인 창까지).
   - 용어집 7.4절과 `hbs_cli` `vocabulary.rs`의 `ONE_FORM`을 견주는 시험.
   - `hbs_workspace` `tests/ui_state/mod.rs`의 `a_version_1_file_is_loaded` 이름(판 2를 읽음).
6. **gate가 용어집의 독자를 고르게(UXR-C3 요청 4).** `hbs_cli`의 언어 원본 시험은 용어집을 실행 때 읽어서, 용어집만 고친 꾸러미의 핵심 gate가 그 시험을 고르지 않는다. gate 정책(읽는 파일의 선언, `tools/README.md`의 그 규칙)으로 고르게 한다. 자체 시험에 사례.
7. 바뀐 크레이트 계약 문서를 코드에 맞춘다.

## 수용 기준

1. 목표마다 시험이 있고 보고에 적는다. 새 시험마다 잡을 변이 하나를 이름 붙인다.
2. 목표 1의 시험이 고치기 전 코드로 패닉함을 확인한 방법을 적는다.
3. 안전: 프로필 여럿의 실패만 다시가 벤치에서 사람의 확인 없이 시작하지 않음, 준비 중 바뀜 시험이 벤치 요청이 나가지 않음을 본다.
4. 핵심 gate PASS, `tools\test-gate.ps1` PASS.

## 너무 클 때

목표 1·2·3과 수용 기준 2·3을 먼저 끝내고 커밋한 뒤, 남은 목표를 `status: blocked`로 적는다.

## 보고

`common.md`의 「보고」대로다(worktree의 `target\uxr\report.md`, 쓰지 못하면 마지막 메시지). 마지막 줄 `REPORT UXR-FIN2 <커밋> gate=PASS|FAIL`.

- 범위 메모: `docs/interfaces/hbs_view_conversation.md`는 UXR-C4의 범위라 이 꾸러미가 고치지 않는다. 그 문서에 고칠 줄은 「문서에 고칠 것」에.

