# T077 r2 결정 전달
- task: T077-slot-view | round: 2 | based_on: report-r1.md (막힘 보고. 리뷰 전)
- rebase: main@ba6351cc809b921c05d0010b41dc5afcdf865e8e 위로 rebase. r1 커밋(da319ef6124023ffe440db9516e2e2c81fe4badf)을 그 위로 옮긴다. 이 rebase는 이 파일이 허락한다(`AGENTS.md` 6절). gate에 `-ChangeBase ba6351cc809b921c05d0010b41dc5afcdf865e8e`를 준다.
- 리뷰: reviewer-hbstudio-3 | 리뷰 깊이: 전체

r1은 슬롯 패널을 등록하자 T073의 닫기 시험 넷이 실패해 멈추고 물었다. 멈추고 물은 것이 맞다. 원인은 그 시험의 관측 방식이다. 그 시험은 한 tick 뒤의 최신 snapshot에서 `saving=true`를 보려 한다. 그런데 모델은 같은 tick에 준비된 게시를 합쳐 내보낸다(접점 2 문서 10.2·10.7). 그래서 일의 양이 달라지면 그 중간 상태가 보이지 않는다. 제품 동작의 문제가 아니라 시험이 실행 순서에 기댄 것이다.

## 매니저 결정

1. **`crates/hbstudio/src/close/tests.rs`를 고치는 것을 허용한다.** 수용 기준 16의 "hbstudio에서 바꾸는 것"에 이 파일이 더해진다.
   - 네 시험이 "저장 중" 전이를 최신 snapshot이 아니라 게시된 사건의 순서로 관측하게 고친다. 같은 파일의 다른 전이 시험이 쓰는 방식과 같다.
   - 시험이 지키는 약속(한 번만 저장, 진행 중 저장의 재사용, 임시 파일을 남기지 않음, 확인 중에 끝난 실패를 보인 뒤 닫음)은 그대로다. 기대를 약하게 하지 않는다.
   - 고친 뒤 각 시험이, 지키는 동작이 깨지면 실패하는지를 변이 하나씩으로 보인다. T073 리뷰의 M12a와 M19가 그 예다.
2. **제품 코드의 실행 순서를 시험에 맞추지 않는다.** seed, sleep, 일부러 넣는 yield, 제품 쪽 작업 추가는 쓰지 않는다.
3. **모델(`hbs_project`)의 공개 표면이나 시험 지원은 이번에 바꾸지 않는다.** 지금의 사건만으로 관측할 수 없으면 멈추고 보고한다. 그때는 코어 쪽 작업으로 낸다.
4. **gate는 `tools\gate.ps1`을 바꾸지 않고 그대로 돌린다**(그 안의 `-j 4`). gate 밖에서 직접 돌리는 cargo는 `-j 2`다.
5. 보고서 "남은 것"의 조건 대기 표시(접점 6 §6.1의 계약대로)는 그대로 둔다. 리뷰어가 본다.
6. 나머지는 지시서 그대로다.

## 보고

- 파일: D:\hbstudio-wt\coord\tasks\T077-slot-view\report-r2.md (형식: docs\process\workflow.md 5.2)
- 결정 1을 지킨 방법(어떤 사건으로 관측하는지)과 변이의 결과, 전체 gate를 적는다.
- 검증: gate. `. .\ops\env.ps1` 뒤 `powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T077-slot-view\brief.md`
- 창의 마지막 줄: `REPORT T077 r2 <커밋> gate=PASS|FAIL`