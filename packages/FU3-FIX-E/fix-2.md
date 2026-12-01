# FU3-FIX-E 2회차: 문서 몫 (주도 세션)

- reviewed_commit: 7b591a3eb7cfe4545039c186ada6e7157bb1485b
- **까닭.** 문서 정리 꾸러미 FU3-FIX-D는 이미 병합됐다(main `811cd59f`). 그래서 이 꾸러미의 문서 몫을 여기서 한다.
- **코드 검토.** 그동안 렌즈 A의 검토 에이전트가 `7b591a3e`까지의 코드를 본다. 이 회차는 문서만 고친다. 코드를 고치지 않는다.
- **범위.** `scope.txt`에 아래 문서를 더했다. 그 밖은 그대로다.

## 할 것

1. 보고의 「문서에 고칠 것」을 모두 반영한다. 항목마다 지금 코드에서 사실을 다시 확인한다.
   - `docs/spec/ux.md` 3절: 새 역할 `PC 저장소` / `PC store`.
   - `docs/spec/functional-spec.md` AI 조작 절.
   - `docs/manual/README.md` AI 조작 절. 「에이전트에게 가는 글」 절이 이미 있다(FU3-FIX-D).
   - `docs/architecture/code-map/io.md`, `app.md`.
2. 이어받기 안내(`docs/process/handover.md`) 3.4절:
   - 「엔진이 지은 글의 자리(R-F1, R-F2)」 줄을 「닫힘(꾸러미 FU3-FIX-E)」으로 바꾼다.
   - 「닫힘(꾸러미 FU3-FIX-D)」 자리에 main `811cd59`를 적는다(판정 J92).
   - 판정 J93을 적는다: 엔진 글 속 장비 주소는 프로젝트 벤치 파일의 내용이라 원문 그대로다(J68).
3. 핵심 gate를 기본 설정으로 돌린다.

## 끝

- 같은 가지에 커밋을 더한다. 보고한 커밋은 다시 쓰지 않는다.
- 보고 본문은 마지막 메시지로 낸다. 마지막 줄은 `REPORT FU3-FIX-E <커밋> gate=PASS|FAIL`이다.
- 셸의 현재 폴더를 늘 `D:\hbstudio-wt\g1`로 둔다. `.NET` 파일 함수에도 절대 경로만 준다(J90).
