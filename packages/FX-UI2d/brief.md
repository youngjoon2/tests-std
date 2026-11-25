# FX-UI2d 정지한 실행의 결과 화면과 화면 쪽 남은 몫

## 문제

1. **정지 사실이 화면에 없다(판단 D-1의 화면 몫).** FX-STOP(`packages/FX-STOP/report.md`)이 기록과 접기를 바꿨다. 접힌 결과에 새로 생긴 것은 넷이다:
   - `TestResult::stopped`: 정지가 끊은 테스트의 이유
   - `RunResult::not_run`: 선택했으나 정지로 돌지 않은 테스트, `미평가(정지)`
   - `RunResult::stops`: 사람의 정지 줄
   - `RunResult::node_errors`: 노드 오류

   지금 결과 화면은 끊긴 테스트를 이유 없이 `중단`으로 보이고, 나머지 셋은 보이지 않는다. 실행 패널이 정지로 끝난 실행을 보일 때도 같은 사실이 보여야 한다(FX-STOP 요청 3).
2. **기록 삭제와 기록 걷기의 팔레트 명령이 없다**(FR-GAP-17의 남은 몫, `packages/FX-UI1b/report.md` 요청 1). 결과 패널의 [기록 삭제], 기록 걷기의 [계속]·Step·[기록 끝으로]·[원본 줄]을 팔레트에서 찾을 수 없다. 꺼진 명령은 그 단추와 같은 이유를 보인다.
3. **한 언어 장치가 짚은 자리(FX-UI1b 요청 3).** `crates/hbstudio/tests/surface/one_language.rs`의 `LEFT_TO_OTHERS`에 적힌 자리가 있다. 짝의 반쪽을 혼자 읽거나 다른 크레이트의 `Display`를 화면 글에 넣는 자리다: `hbs_assist/src/display.rs`, `peer.rs`, `hbs_runs/src/load.rs`, `reviewed_input.rs`, `hbs_view_monitor/src/form.rs`, `form/direct.rs`, `hbstudio/src/assembly_assist.rs`. 그 자리를 화면 언어로 고치고 목록에서 지운다. 시스템 글이면 이유와 함께 그 장치의 시스템 글 목록으로 옮긴다.
4. **행의 글 복사(FR-UXB-13의 뷰 몫, FX-UI1b 요청 4).** 키트가 트리의 Ctrl+C와 목록의 `set_copy_text`를 더했다. 결과 행(실행 폴더 경로 포함), 대화 기록 행, 팩 상세, 무장 근거 트리에서 고른 행의 글을 복사한다. 설명서는 기록 내보내기에서 이력 행의 폴더 경로를 명령줄에 옮기라고 안내한다.

## 목표

위 넷의 실패 방식이 더는 나오지 않는다.

## 필독

- `AGENTS.md`
- `D:\hbstudio-wt\coord\packages\FR\fix-common.md`(공통 규칙). 이 꾸러미의 `hbstudio` 시험 모듈은 `fx_ui2d`이고, `mod fx_ui2d;` 줄은 `mod fx_ui2c;` 줄 바로 뒤에 둔다. 계약 문서의 절은 파일 끝에 붙이지 않는다.
- `D:\hbstudio-wt\coord\packages\FR\judgment.md`의 4절 D-1과 9절
- `packages/FX-STOP/report.md`, `FX-UI1b/report.md`, `FX-UI2b/report.md`, `FX-UI2c/report.md`
- `docs/interfaces/hbs_record.md`의 "기록 판 2" 절, `hbs_runs.md`, `hbs_view_results.md`, `hbs_view_run.md`, `docs/spec/ux.md` 3절(판정 낱말)

## 범위 밖

- 기록 머리가 뿌리에서 쓴 경로를 표시하는 몫(FX-MRG2 요청 1). 기록을 쓰는 쪽이 먼저 바뀌어야 한다(FX-ENG2 뒤).
- 작업공간 쪽 멀티 프로필(FX-GEN-W), 계획·엔진·명령줄(FX-GEN, FX-CLI3가 고치는 중).

## 수용 기준

공통 규칙 4절. 정지로 끝난 실행의 결과는 `hbs_record`의 손 기록이나 재생 상대로 지은 기록을 열어, 그린 글로 확인한다. 끊긴 테스트는 `중단(정지)`나 `중단(두 번째 정지)`, 돌지 않은 테스트는 `미평가(정지)`다. 정지 줄과 노드 오류 행도 그 글로 확인한다.

## 보고

`D:\hbstudio-wt\coord\packages\FX-UI2d\report.md`
