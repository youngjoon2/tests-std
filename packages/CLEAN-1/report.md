# CLEAN-1 보고
- rev: 23 | package: CLEAN-1 | status: done
- branch: pkg/CLEAN-1 | commit: cfcd9298ce97436f51eb92e423fb846da76b3707 | gate: PASS

> 주도 세션이 옮김(요약).

- **지운 파일: 없음.**
  - fixture와 데이터 1,175개는 모두 코드나 계약 문서에 닿는다.
  - 고아 `.rs`는 0개다.
  - 커밋된 생성물과 로그도 0개다.
- **고친 문서 여섯.** 코드 지도의 수(app·io·pure), `overview.md`(53개, `hbs_cmd_calc`), `hbstudio.md`와 `hbs_shell.md`의 죽은 참조.
- **판단 필요(남김).** `s3/digests/conformance.txt`(계약 기준), proptest 회귀 파일, 같은 바이트의 사본들.
- **요청.**
  - `README.md`와 `docs/README.md`의 「51」을 53으로 고쳐 달라.
  - `hbs_sim.md` 30.6의 `tests/vectors/`가 없다.

REPORT CLEAN-1 cfcd9298ce97436f51eb92e423fb846da76b3707 gate=PASS
