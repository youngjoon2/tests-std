# DOC-REV 문서 정리: 2단계 화면·키·리뷰 반영·슬롯 물결 뒤 (구현 에이전트, n5)

- **worktree.** `D:\hbstudio-wt\n5`, 가지 `pkg/DOC-REV`. `D:\hbstudio-wt\coord\packages\P2\common.md`의 환경과 보고 규칙을 따른다. **모든 PowerShell 호출의 첫 줄은 `Set-Location D:\hbstudio-wt\n5`이다.**
- **원천.** 판정 J151~J198(`packages\IMP\plan.md`)의 「문서 정리 몫」·「범위 밖 문서」·「이어받기 안내」 줄, 각 꾸러미 보고의 「리드에게 요청」에서 범위 밖이라 남긴 문서 몫. 이 꾸러미는 코드를 바꾸지 않는다.
- **할 일(빠짐없이 찾아 표로 보고).** 적어도 아래를 포함한다.
  1. **설계(보호 경로, 이 꾸러미에 허락).** 설계 6.7(또는 6.5)에 「슬롯 줄의 오류는 미루지 않고 그 자리에서 슬롯을 끊는다. 판정 실패만 슬롯 끝까지 미룬다」(J192·J194). 설계 목차(README)의 결정 줄에 SLOT·REV·KEY-G3·CSVD-G·SUITE-G의 요약이 빠졌으면 더한다.
  2. **접점 등록부** `docs/architecture/interfaces.md`의 상태 칸(J160의 156·168·169행 등, 이번 물결의 계약 상태).
  3. **수 맞추기.** 영어 `README.md`와 `docs/README.md`의 수(J160의 「51」), `README.md`의 Portable ZIP에 VC++ 재배포 불필요 문장(J170), `code-map/README.md` 38행의 `.cargo/config.toml` 설명(J170).
  4. **실행 구조** `runtime.md`의 LB-G 「이 PC」(J151), `hbs_sim.md` 30.6(J160).
  5. **옛 시험 이름.** `safety-gate.md` 228·247~250행, `hbs_driver_t32.md` 28행, `hbs_driver_gdb.md` 27행(J196), `handover.md` 252행(J186) 등 시험을 나눈 꾸러미(LOAD-5~9)가 남긴 옛 이름.
  6. **코드 지도.** LOAD-5·6·7·9의 `hbs_cli`·드라이버 시험 파일과 `Host::pace`, `run::run_paced`(LOAD-6), `hbs_testkit`의 `! ready`(LOAD-5), `tests/runtime/shipped.rs`(LOAD-9), `src/fixtures/stall_tests.rs`.
  7. **계약 문서의 남은 줄.** `hbs_keymap.md` 12.2 Free 표에 `hbstudio.editor.convert_line_again`(J173), `hbs_control_mcp.md`의 「표 밖」 명령 목록(J173), `scenario-csv.md` 마지막 줄의 CSVD-G 완료 표기(J173), `hbs_script.md` 24절과 빠른 수정 제목 표(J173), `requirements.md` ACC-7.21 상태 칸(J167·J171).
  8. **이어받기 안내** `docs/process/handover.md`(보호 경로, 이 꾸러미에 허락): 기준 커밋을 이 꾸러미의 base로, 이번 물결(KEY-G1~G3, SUITE-G, CSVD-G, LB-G, CALC-G, REV-*, SLOT-*, LOAD-*, MON-FIX·2, PKG-HINT-G)의 끝난 것, 열린 줄(J155·J156·J162의 남은 것, 순서 기대 가정 A1~A8의 팀 확인, 슬롯 화면 소유자 확인, E와 3단계), 처음 할 일.
  9. **소유자 확인 목록.** 이번 물결의 「소유자 확인 필요」를 `docs/spec/requirements.md`의 소유자 확인 항목에 모은다(키 편집기·편집기 키의 실제 키보드와 한글 입력기, 실행 묶음 화면, CSV 초안 가져오기, 팩 관리자 이유 줄, 슬롯 레인·칩·막대, 영어 `Event` 겹침 등).
- **금지.** 코드, 시험, fixture를 바꾸지 않는다. 판정과 다른 내용을 지어내지 않는다: 모르는 것은 보고에 적는다.
- **수용 기준.** 위 항목마다 고친 곳(파일:줄)을 표로 보고. 핵심 gate PASS(`links` 단계 포함).
- **보고.** `AGENTS.md` 8절 형식. 마지막 줄은 `REPORT DOC-REV <커밋> gate=PASS|FAIL`.
