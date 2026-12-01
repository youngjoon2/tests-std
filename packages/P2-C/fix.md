# P2-C 수정 회차 1 (주도 세션, 판정 J116)
- reviewed_commit: e863e33629bcbd98d672cc294b153c967d75e65d

보고를 받아들인다. 판 결정(host_api `^1`, 프로토콜 1, `RECORD_VERSION`은 첫 구현 꾸러미가 올림)과 이름 결정(`computed_from`, `hbs_schema`의 `BenchLayer`·`StopOn`)을 받아들인다.

## 할 것

**N1. 범위 파일.** 19행을 `path docs/architecture/dependencies.md`로 고쳤다(주도 세션의 잘못이었다). 공식 범위로 gate를 다시 통과시킨다.

**N2. main을 합친다.**
- 이 가지에 main `7cdbb49651f0db8c48ace2f520a4f5eecd72647b`(ONB-1)를 합치고 충돌을 푼다: `git merge 7cdbb496`.
- `scope.txt`의 base는 그 커밋으로 옮겼다. 새 셸은 `.\ops\env.ps1`부터 실행한다.
- `AGENTS.md`도 ONB-1이 6절에서 고쳤다.

**N3. 범위 밖이던 문서(요청 3).** 범위에 더했다. 고칠 것:
- `docs/design/README.md`: 목차와 확정 결정에 ADR 0057~0059
- `AGENTS.md` 5절: 실행 파일 표에 `hbs_cmd_calc`, 정규식은 `hbs_cmd_calc`에만 있다는 규칙. `Instruction-Rev`를 23으로 올린다.
- `tools/README.md`: api 규칙 `regex-only-in-calc`와 `hbs_cmd_calc`의 reach 규칙
- `docs/architecture/interfaces.md`: 계약 등록
- `docs/architecture/runtime.md`: `hbs-cmd-calc.exe` 프로세스

## 다른 요청의 판정
- **ADR 색인의 0056(요청 2).** 나중에 병합되는 쪽이 main을 합치며 정리한다.
- **`tokens-vanishing-slot-file-is-busy`(요청 4).** 꾸러미 TOK(n1)가 따로 조사한다.

## 보고
- 같은 가지에 커밋을 더한다(합침 커밋 포함).
- 핵심 gate와 자체 시험을 다시 돌린다.
- 보고 본문을 새로 써서 마지막 메시지로 낸다(맨 앞에 N1~N3).
- 마지막 줄은 `REPORT P2-C <커밋> gate=PASS|FAIL`이다.