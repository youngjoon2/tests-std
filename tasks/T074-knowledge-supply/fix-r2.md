# T074 r2 결정 전달
- task: T074-knowledge-supply | round: 2 | based_on: report-r1.md (막힘 보고. 리뷰 전)
- rebase: main@80549f9078fc041ad1989613822e9aa4a821c735 위로 rebase. 브랜치 `task/T074-knowledge-supply`의 r1 커밋(65547e8933d43c4a2a6e3e73d30bb0f095122d26)을 그 위로 옮기고 이어서 커밋한다. 이 rebase는 이 파일이 허락한다(`AGENTS.md` 6절).

r1은 수용 기준 10(실제 셸 등록 시험)을 지시서가 승인한 의존 안에서 할 수 없어 멈추고 물었다. 멈추고 물은 것이 맞다. r1 뒤에 main에 T072(새 순수 모듈 `hbs_script`, `Cargo.toml` members와 lock)와 문서 커밋이 들어왔다. 지금 main 위의 시험 병합에 충돌은 없지만, 리뷰를 새 main 위에서 하도록 함께 옮긴다.

## 매니저 결정

1. **승인한다: `hbs_view_knowledge`의 dev 의존에 `hbs_shell`(워크스페이스 패키지)을 더한다.**
   - 시험 전용이다. 일반 의존은 그대로다.
   - 이것으로 수용 기준 10을 닫는다. 실제 셸에 등록되는 것을 시험이 보인다. r1의 시험용 Root는 셸을 대신 검증한 것으로 세지 않는다는 판단이 맞다.
   - `Cargo.lock`과 새 기준의 차이는 이 작업이 더한 패키지 항목과 그 연결(이 dev 의존 포함)뿐이어야 한다. 새 외부 패키지는 없다.
2. **보고서 "남은 것" 3은 맞다.** 지금의 catalog 응답 계약은 분류·대기 성격·역할·증거 종류를 주지 않는다. 그래서 불러와도 그 항목은 미확정일 수 있다. 이름이나 lifecycle로 채우지 않은 것이 맞다. 이 작업에서는 더 하지 않는다. 공급의 길은 따로 정한다.
3. **rebase.** 충돌은 네가 rebase에서 푼다. members는 양쪽 패키지를 모두 둔다. lock은 손으로 합치지 않고 다시 만든다.
4. 나머지는 지시서 그대로다. 수정 가능 경로와 보호 경로도 같다(새 매니페스트와 lock은 이미 허용돼 있다).

## 보고

- 파일: D:\hbstudio-wt\coord\tasks\T074-knowledge-supply\report-r2.md (형식: docs\process\workflow.md 5.2. 맨 위의 Instruction-Rev는 지금 `AGENTS.md`의 번호를 적는다)
- 결정 1을 지킨 방법과 수용 기준 10의 시험, rebase 전과 후의 커밋, 푼 충돌, lock 차이의 요약을 적는다.
- 검증: gate. rebase한 뒤에는 바뀐 경로를 새 기준에서 세어야 하므로 `-ChangeBase`를 준다. `. .\ops\env.ps1` 뒤 `powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T074-knowledge-supply\brief.md -ChangeBase 80549f9078fc041ad1989613822e9aa4a821c735`
- 창의 마지막 줄: `REPORT T074 r2 <커밋> gate=PASS|FAIL`
- 리뷰는 reviewer-hbstudio-2다(전체).