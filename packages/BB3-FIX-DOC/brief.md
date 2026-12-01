# BB3-FIX-DOC BB3 고침의 문서 (구현 에이전트, g2)

- **공통.** 먼저 `D:\hbstudio-wt\coord\packages\BB3-FIX\common.md`를 끝까지 읽는다. 「문서 꾸러미의 몫」에 적힌 그 꾸러미가 이것이다.
- **worktree.** `D:\hbstudio-wt\g2`, 가지 `pkg/BB3-FIX-DOC`, base는 `scope.txt`의 `base`다. BB3 고침이 모두 병합된 main이다.
- **코드.** 이 꾸러미는 코드를 고치지 않는다. 문서가 지금 코드와 다르면 코드를 읽어 사실을 확인하고 문서를 고친다. 코드가 틀렸다고 보이면 고치지 말고 「리드에게 요청」에 적는다.

## 원천: 다섯 보고의 「문서에 고칠 것」과 판정

1. **다섯 보고의 「문서에 고칠 것」.** 모두 `D:\hbstudio-wt\coord\packages\` 아래 파일이다.
   - `BB3-FIX-OP/report.md`
   - `BB3-FIX-UI/report.md`
   - `BB3-FIX-FN/report-1.md`와 `report.md`
   - `BB3-FIX-TOOL/report.md`
   - `BB3-FIX-REST/report.md`
2. **판정**(`D:\hbstudio-wt\coord\packages\BB3\judgment.md`).
   - **J96.** 1·3·4의 설명서 몫이다.
   - **J101.** `HeldPath`가 쥔 조상 폴더 핸들은 그 폴더의 이름 바꾸기를 막지 않는다.
     - 「이름을 안정되게 쥔다」 같은 글을 사실대로 고친다. 지키는 성질은 「확인한 자리에 쓰거나, 아니면 거부한다」이고, 그것은 수행 직전 최종 이름을 다시 묻는 데(`NameChanged`)서 온다.
     - 고칠 곳: `hbs_files.md`와 그 글이 든 곳
     - `NameChanged` 거부를 보는 시험이 있는지 찾아 적는다. 없으면 이어받기 안내의 열린 줄이다.
   - **J102의 4.** BB3-FIX-OP가 `ux.md` 3절에 더한 이유 낱말을 용어집 `glossary.md`에 넣는다. 낱말은 다음과 같다:
     - `열린 프로젝트가 바뀜`
     - `경로에 NUL 글자가 있음`
     - `시스템의 글 없음`
     - `고른 기록 없음`
     - 뜻이 넓어진 `경로에 상위 폴더가 없음`과 `대상이 이미 있음`
   - **J103 N1.** `hbs_cli.md` 22.5의 읽기 고장 줄을 사실대로 고친다. 쥔 것이 없으면 `Ended(Fault)`만으로 온 끝은 같은 stderr 줄과 0이다.
   - **J99.** `runtime.md` 6.3절 「끝」: 빈 인자(`""`)도 인자다.
3. **이어받기 안내 `docs/process/handover.md`.**
   - 기준 커밋을 이 꾸러미의 base로 바꾼다.
   - **닫힌 것.** BB3-FN·BB3-UI 결함 가운데 고친 것, BB3-FIX-UI가 남긴 「`hbs_view_run`의 막대 없는 두 곳」(BB3-FIX-REST)이다.
   - **열린 줄.**
     - FN-F12(J94의 E-F2와 같은 뿌리)
     - `hbs_engine_client` 시험의 `Lease` 사본(J100)
     - 출력 실패 진단 줄의 LF(J103 N2)
     - 부하에서 흔들리는 시험들(J101, J103 N3, BB3-FIX-FN 보고의 둘)
     - `NameChanged` 시험이 없으면 그 줄
     - BB3-UI의 A(장면 그림)가 화면 잠김으로 보류됨(J97)
     - 앞에 있던 열린 줄은 그대로 둔다.
   - 외부 패키지 소스를 저장소에 담는 일(꾸러미 VENDOR, J98)은 따로 돈다. 그 몫은 적지 않는다.

## 범위 밖 (고치지 않는다)

- `docs/process/setup.md`, `docs/architecture/dependencies.md`, `tools/README.md`는 꾸러미 VENDOR의 몫이다. 그 문서에 고칠 것이 있으면 「리드에게 요청」에 적는다.

## 수용 기준

1. **목록 대조.** 원천의 항목마다 고친 파일과 절이 보고의 표에 있다. 고치지 않은 항목은 까닭을 적는다.
2. **행 번호.** 문서가 말하는 함수·시험·파일 이름은 지금 코드에 있다. 보고의 행 번호는 바뀌었을 수 있으니 이름으로 찾는다.
3. **gate.** 핵심 gate PASS(문서 링크 검사 포함).

## 보고

공통의 「보고」대로 한다. 마지막 줄은 `REPORT BB3-FIX-DOC <커밋> gate=PASS|FAIL`이다.
