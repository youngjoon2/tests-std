# LB-N 수정 회차 2 (주도 세션)
- reviewed_commit: cc2bfdcd00397512d2a8dc644e7291503f15ffbc

- **N1.** main `fe8881387843b431af3e41db402aff5060714928`(PKX, CALC-N1 병합)을 이 가지에 합친다. 겹치는 곳: `hbs_files.md`(PKX), 기록 판 5(`RECORD_VERSION`, `version5.rs`, 시험 지원의 `reversioned`, `hbs_record.md`, `hbs_wire.md`), `hbs_cli` 시험 지원. 두 쪽의 동작을 모두 살린다. 판 5는 한 번만 올라간 것이다(두 꾸러미의 멤버가 함께 판 5다). `scope.txt`의 base를 옮겼다.
- 핵심 gate를 다시 통과시킨다. 보고 본문을 새로 써서 마지막 메시지로 낸다(맨 앞에 N1). 마지막 줄은 `REPORT LB-N <커밋> gate=PASS|FAIL`.
