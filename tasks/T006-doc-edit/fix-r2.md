# T006 r2 수정 전달
- task: T006-doc-edit | round: 2 | based_on: review-r1.md
- rebase: 필요 없음

r1에서 확인된 것: 시험 병합에 충돌이 없고 gate가 통과한다. 읽기 쪽 공개 표면은 바뀌지 않았다. 수용 기준 21개 가운데 5와 17이 미충족이고 4와 16이 부분 확인이다. 이 회차는 아래를 고친다.

## 반드시 고칠 결함
> F1 [주요] 위치는 다음과 같다.
> - `crates/hbs_doc/src/edit.rs:371-416`(`InsertRow`)
> - `edit.rs:417-428`(`DeleteRow`)
> - `edit.rs:429-478`(`DuplicateRow`/`MoveRow`, 복제 목적지 검사 468-476)
> - `edit.rs:648-657`(이동 목적지 대응)
> - 접점 설명 `docs/interfaces/hbs_doc.md` 6.5절의 "Move/Duplicate 결과 대상이 주석/헤더가 되어 …"
>
> 어긴 요구: 수용 기준 17("폼 편집은 대상 셀의 경계와 컬럼이 확정된 경우에만 되고 아니면 거절된다. 위치를 추측하지 않는다"), 수용 기준 5, HC-146(여러 줄 셀은 미정).
>
> 실패 방식: 열린 큰따옴표가 있는 줄과 그 뒤의 줄은 `Unresolved(QuotedLineBreak)`다. HC-146이 여러 줄 셀을 미정으로 두었으므로 그 구역의 행 경계는 확정되지 않았다. 이 구역에 대한 행 조작이 거절되지 않고 `Ok(changed: true)`로 적용된다. 재현 입력(헤더 `TC#,Sequence,Command,Params,WindowTime,Description` 아래):
>
> - **목적지가 그 구역인 경우.** 본문 `1,1,Fake,,0,ok\n2,1,Fake,"open\n`
>   - `InsertRow{at: End, values: ["3","1","Fake","k=1","0","inserted"], separator: Lf}`: 넣은 행이 `Unresolved(QuotedLineBreak)`가 된다. 넣은 Description을 다시 읽을 수 없다(`cell(Description) == None`).
>   - 첫 행의 `DuplicateRow{at: End}`, `MoveRow{at: End}`: 복제본과 옮긴 행이 같은 상태가 된다. 옮긴 행은 ID를 유지하지만 셀을 읽을 수 없다.
> - **옮기는 행이 그 구역의 행인 경우.** 본문 `1,1,Fake,,0,a\n2,1,Fake,,0,b\n3,1,Fake,"open\n`
>   - 3행의 `MoveRow{at: Before(1행)}`: 건드리지 않은 1·2행이 `Data`에서 `Unresolved(QuotedLineBreak)`로 바뀐다.
>   - 열린 인용 행의 `DuplicateRow`와 `DeleteRow`도 그대로 적용된다.
>
> 기대: 경계와 위치가 확정되지 않은 곳에서는 폼의 행 조작이 호출자가 구분할 수 있는 거절이 되고, 문서는 그대로다. 같은 원칙을 이미 따르는 곳이 있다. 열린 인용 안에서 주석처럼 보이는 줄로 옮기는 경우는 지금도 `RowUnavailableAtDestination`으로 거절된다(`tests/edit_contract.rs:508-533`, 주석 "an apparent comment in an open quote is not an established record"). 데이터 행처럼 보이는 줄의 경우만 빠져 있다. 원문 Replace는 이 구역에서도 계속 되어야 한다(수용 기준 17의 앞 문장).
>
> F2 [경미] 시험이 고정하지 않는 동작이 세 곳 있다. 어긴 요구: `quality-rules.md` TS-1, 수용 기준 16.
>
> - `crates/hbs_doc/src/edit.rs:263-268`과 `:387`: 첫 컬럼 값이 (앞 공백 뒤) `#`로 시작하면 인용하는 처리.
>   - 실패 방식: 두 곳의 강제 인용을 지워도 시험 53개가 모두 통과한다(M01, M02).
>   - 그렇게 바뀌면 `SetCell(Tc, "#x")`나 첫 값이 `#x`인 `InsertRow`는 그 줄을 주석으로 만든다(문서 02 §1 L27). 행이 구조에서 사라지는데 결과는 `Ok`다.
>   - 지금 구현은 맞게 동작한다(P4). 접점 6.2절도 이 동작을 약속한다.
> - `edit.rs:697-707`: 순수 삭제가 지운 행의 ID를 넘기지 않게 하는 조건.
>   - 실패 방식: 이 조건을 지워도 모든 시험이 통과한다(M10).
>   - 조건이 실제로 결과를 가르는 것은 삭제 범위가 행 하나 전체와 다음 행의 앞부분에 걸친 경우다. 예: 본문 `1,1,Fake,,0,a\n22,1,Fake,,0,b\n`에서 1행 전체와 `2` 한 바이트를 지우는 원문 편집. 지금은 남은 행이 ID를 유지한다(P9b. 6.4절 3번). 조건이 없으면 새 ID를 받는다. 이 입력에 시험이 없다.

수용 기준 4에 대한 리뷰의 대조 결과도 이 회차에서 채운다.
> 4. 부분 확인.
>    - 원문, 셀, Params 값 편집은 속성 시험이 지역성을 확인한다. M06·M07이 걸렸다.
>    - 행 조작(추가·삭제·복제·이동)과 Params의 추가·제거·키 바꾸기는 속성 시험에 없다. 고정 바이트 계약 시험만 있다. 이 계열의 변이(M15~M25)는 메모리 중지로 돌리지 못했다. 그래서 "어떤 편집이든 … 속성 테스트가 확인한다"를 이 계열에서는 확인하지 못했다.

지시서의 수용 기준 4는 "어떤 편집이든"이 대상이고 "속성 테스트가 임의의 문서와 임의의 편집으로 확인한다"이다. 수용 기준 8도 같은 범위에 걸린다(리뷰: "속성 시험에 들어 있는 편집 종류는 4번과 같은 범위다").

## 기각하거나 보류한 것과 이유

- 기각한 것은 없다. F2는 경미하지만 같은 파일을 고치는 회차라 함께 고친다.
- 리뷰가 돌리지 못한 변이 시험 10개(행 조작과 Params 추가·제거 쪽)는 r2 리뷰에서 리뷰어가 한다. 개발자가 할 일이 아니다.
- 편집 비용(1만 행에서 중앙값 약 20 ms)과, revision이 Editor마다 0부터 세는 점은 이 회차에서 다루지 않는다. 모델 계층 접점의 지시서에서 다룬다.

## 범위

- 위 결함과, 수용 기준 4·8의 속성 테스트가 다루는 편집의 범위. 그 밖의 변경은 하지 않는다. 확정된 읽기 쪽 공개 표면은 바꾸지 않는다.
- 원문 Replace는 미확정 구역에서도 계속 되어야 한다(수용 기준 17의 앞 문장).
- 접점 설명 `docs/interfaces/hbs_doc.md`가 바뀐 동작과 맞아야 한다(F1이 가리킨 6.5절 포함).
- 수정 가능 경로와 제약은 지시서(`D:\hbstudio-wt\coord\tasks\T006-doc-edit\brief.md`)와 같다.
- 브랜치는 r1과 같은 `task/T006-doc-edit`다. 보고한 커밋 `52b62741980fde368d1cf48ef8f87e038d82df81` 위에 새 커밋으로 쌓는다. worktree는 지금 `task/T008-catalog`에 있다. T008의 브랜치와 커밋은 건드리지 않는다(리뷰 중이다).
- cargo, rustc, `ops\env.ps1`은 자기 worktree 안을 현재 폴더로 두고만 실행한다.
- 이 PC는 메모리 여유가 적다(2026-11-17 00:36에 commit 여유 약 11 GiB). 입력 크기에 비례해 메모리를 크게 쓰는 시험을 더하지 않는다.

## 보고

- 파일: D:\hbstudio-wt\coord\tasks\T006-doc-edit\report-r2.md (형식은 r1과 같다. 해당 없는 절은 "없음")
- 검증: gate. `. .\ops\env.ps1` 뒤 `powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T006-doc-edit\brief.md`
- 창의 마지막 줄: `REPORT T006 r2 <커밋> gate=PASS|FAIL`
