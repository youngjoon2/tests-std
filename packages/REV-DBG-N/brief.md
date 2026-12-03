# REV-DBG-N RSP 디버거 팩의 가상 타깃 적합성 상대 구현 (구현 에이전트, n4)

- **worktree.** `D:\hbstudio-wt\n4`, 가지 `pkg/REV-DBG-N`. `D:\hbstudio-wt\coord\packages\P2\common.md`의 환경과 보고 규칙, 공용 PC 부하 규칙(J122)을 따른다. **모든 PowerShell 호출의 첫 줄은 `Set-Location D:\hbstudio-wt\n4`이다.**
- **계약.** REV-DBG-C가 병합한 계약: ADR 0068, `conformance.md`의 「RSP 가상 타깃 상대」, `hbs_bench.md` 36절, `hbs_link.md`, `hbs_driver_gdb.md`(적합성 터널 바이트 통로, 잃은 대응 뒤의 disconnect), `hbs_driver_t32.md`, `hbs_cli.md`, 손 기준 `fixtures\s14\debugger\`. REV-DBG-C 보고(`packages\REV-DBG-C\report.md`)의 「REV-DBG-N 수용 기준 초안」 1~8이 이 꾸러미의 수용 기준이다. 판정 J161·J180.
- **금지.** GDB·gdbserver 소스를 열지 않는다(GPL, LC-2). RSP는 공개 규격 문서로만. 루프백 TCP를 `pack test`에 열지 않는다. 실장비 검증 수준을 올리지 않는다. 상대(가상 타깃)는 드라이버 코덱과 `hbs_files::debugger_layout`을 부르지 않고 독립으로 계산한다.
- **이 꾸러미가 하는 일.** `decode_rsp_peer`와 binding 검사(`DescriptorKind::NotInThisStage`를 거둠), `hbs_link`의 RSP 가상 타깃 상대, gdb 드라이버의 적합성 터널 통로와 잃은 대응 뒤의 disconnect, `hbs pack test`의 투영과 글, 템플릿 `rsp_debugger`에 `test_peer`와 시험용 배치, `conformance\debugger@1.vectors`의 손 바이트 줄과 템플릿 다이제스트(해시만, 판은 그대로), 그 벡터 파일을 통째로 읽는 시험들, 설명서 「디버거 팩」, 기능 사양서, 코드 지도.
- **수용 기준.** REV-DBG-C 보고의 초안 1~8. 그리고 핵심 gate PASS. 시험 바이트·프로세스 시험은 사건으로 촉발한다.
- **별도 검토.** 안전·프로토콜이다: Fable 검토를 받는다. 볼 곳은 REV-DBG-C 보고의 「별도 검토가 볼 곳」 1~7이고, 보고의 「리드에게 요청」에 실제 파일과 함수로 적는다.
- **보고.** `AGENTS.md` 8절 형식. 마지막 줄은 `REPORT REV-DBG-N <커밋> gate=PASS|FAIL`.
