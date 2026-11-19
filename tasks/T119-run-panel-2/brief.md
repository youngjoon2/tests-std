# T119 M6 실행 패널 2차(M6-2b, 뷰만): 결과 다섯 단계, RESULT 고르기·다시 읽기·다시 잇기, 실행 당시 행과 증거로 이동 (`hbs_view_run`)
- task: T119-run-panel-2 | assignee: dev-b | worktree: D:\hbstudio-wt\dev-b
- branch: task/T119-run-panel-2 | base: main@4cc279b5ec6ae5dbef27ada922b7fcbc55d05a60 | Instruction-Rev: 13
- 리뷰: reviewer-hbstudio-3 | 리뷰 깊이: 전체
- 매니저(11:4x): T116이 리뷰 PASS 뒤 그대로 main에 병합됐다(main 4cc279b. 보고 커밋 8f2378e와 같은 표면). 그래서 아래 "배분 시점"의 조건은 채워졌고 기준은 4cc279b다. 행 잇기 네 결과의 낱말은 이 지시서대로 ux.md 2절의 "정확 / 모호(후보 목록) / 슬롯까지 / 없음"을 쓴다(검사 패널과 같다). 모델이 준비한 행 잇기 문구(T116 리뷰의 지시서 문제 1)는 화면에 쓰지 않고, 그 정리는 모델 쪽 후속으로 둔다. 같은 때 T117(조립 4차, 리뷰 중)이 `hbstudio`와 `Cargo.lock`의 hbstudio 항목을 바꾼다. 이 작업은 실행 패널을 등록하지 않는다(조립 5차).

**배분 시점.** T115는 main 4ccd2cb에 병합됐다. T116(리뷰 중, 보고 커밋 8f2378e)이 병합된 뒤 배분한다. 이 초안은 main 4ccd2cb의 `hbs_view_run`과 T116 보고 커밋의 `hbs_project`·접점 문서(20.6·22.7절)로 대조했다(`reviewer.md` 2절). T116 리뷰의 판정으로 그 표면이 바뀌면 매니저가 기준 줄만 고친다.

**나눔.** 결과 단계(M6-2)는 둘이다. 이 문서는 둘째다.
- M6-2a(T116, 모델만): 결과 단계의 준비된 문구, 실행 조작의 RESULT 요청 셋
- **M6-2b(이 작업, 뷰만)**: 결과 단계 화면
- 조립 5차(뒤, 따로): 실행 패널을 실행 파일에 등록, 실행 조작 서비스 만들기

대조한 것
- **표면**: 화면이 쓸 것이 모두 공개되어 있고 코드로 확인했다(문제 2). 그래서 모델을 바꾸지 않는다.
- **의존**: 행 찾기 결과를 가르려면 `hbs_doc`의 타입(`IndexedRowLookup`, `IndexedLookupError`)을 이름으로 써야 한다. `hbs_project`는 그 타입을 다시 내보내지 않는다(grep). 같은 꼴의 `hbs_view_problems` 매니페스트가 `hbs_doc.workspace = true`를 쓴다. 시험에서 파일 대화상자에 응답하는 수단은 지금 dev 의존(gpui `test-support`)에 있다. 새 외부 패키지는 없다.
- **경로 밖 시험**: `hbs_view_run`에 기대는 다른 패키지가 없다(실행 파일 등록은 조립 5차). 경로 안의 T115 시험이 기존 동작을 단정한다. 결정 9가 그 뜻을 그대로 두게 묶는다.
- **겹침**
  - T117(조립 4차, `hbstudio`), T118(AI-1c-2, `hbs_view_conversation`)과 코드 파일이 겹치지 않는다.
  - lock에서 이 작업은 `hbs_view_run` 항목의 의존 목록만, T117은 `hbstudio` 항목을 바꾼다. 다른 항목이라 함께 갈 수 있다(사용자 결정 13:2x). 나중에 병합되는 쪽이 rebase로 맞춘다.
  - 접점 문서는 고치지 않는다.

## 문제

1. **결과 단계의 화면이 없다**
   - T115 패널은 기록마다 요약 문구와 "MCP mock 결과(실장비 결과 아님)"까지만 보인다.
   - T116이 모델에 더한 준비된 결과 문구와 RESULT 요청 셋을 그릴 화면이 없다.
   - 요구: `requirements.md` RUN-3·RUN-4와 그 아래 수용 문장("실패 행에서 실행 당시 복사본의 행과 증거로 이동한다"), AC-1.7, `ux.md` 2절의 위치 찾기 [요구], 문서 05 §4~§7
2. **지금 표면**(main 4ccd2cb와 T116 8f2378e에서 확인했다)
   - **패널**(T115)
     - `hbs_view_run::create(workspace, control, appearance, window, cx)`
     - 선택 기록의 상세, 백그라운드에서 준비하는 투영(`presentation.rs`)
     - 프로젝트 세대나 스냅샷이 바뀐 옛 표시의 조작을 보내지 않는 검사. 실행 ID는 프로젝트마다 다시 센다.
   - **결과 문구**(20.6절): `RecordView.result: Arc<RunResult>`의 `text: Arc<RunResultText>`
     - `text.stages()`: Job → Summary → Result → Timing → Evidence의 다섯 빌림(`TextStage`)
     - `text.reasons`: 원래 차례의 `ReasonText { source: ReasonSource, source_text, description }`
     - `text.result_status`(고르지 않음 등)와 `text.result: Option<Arc<SelectedResultText>>`
     - `SelectedResultText { path, kind: ResultFileDisplay, status, association_notice, file: Option<ResultFileText> }`
     - `ResultFileText.parts: Vec<PartText>`(Bom / Undecoded / Line). `ResultLinks.file.parts`·`links`와 길이·차례가 같다.
     - `LineText { number, kind: ResultLineDisplay, kind_text, span, raw, cells, problems, link, source_line }`
     - 그 밖에 한계, 형태 오류, 인코딩, 계약 상태, 연결 경로, 해시, `current`(지금 문서 상태 문구)
     - 줄 문구는 읽기·잇기 때 한 번 준비된다. job·요약 게시에서는 같은 Arc가 다시 쓰인다.
   - **행 이동 자료**(18.3·20.6절)
     - `RecordView.result.selected`의 `state`가 `ResultFileState::Read(links)`일 때 `links.links[i]: Option<RowLink>`
     - `RowLink`의 갈래
       - `Lookup(IndexedLookup)`: 정확 / 모호 / 슬롯까지 / 없음, 그리고 `IndexedLookupError`의 미확정·부분 관찰
       - `SourceLine { row, different, unavailable }`: P4 줄 번호
       - `Unlinked(_)`: 잇지 않은 이유. 문구는 `LineText.link`
     - `links.source.row(id) -> Option<LinkedRow { physical_line, raw, current_row }>`
       - 보관한 실행 당시 바이트의 행이다.
       - `current_row`는 지금 문서가 실행 당시 바이트와 완전히 같을 때만 있다. **요청 때 캡처한 스냅샷의 ID**다(18.3절).
       - `ResultLinks`는 그 스냅샷의 stamp를 담지 않는다.
     - RowId는 해석 차례로 매긴 번호다(`hbs_doc`). 다시 읽은 문서나 다른 문서에도 같은 번호가 있을 수 있다.
   - **결과 요청**(22.7절)
     - `select_result(id, path, cx)`, `reread_result(id, cx)`, `relink_result(id, cx)`가 `Result<Task<ResultAvailability>, ResultRejection>`을 준다.
       - 바깥 Err: 즉시 거절. 제출하지 않았다.
       - 바깥 Ok: 실행 서비스에 한 번 넘겼다. 안쪽은 반영 또는 늦은 거절이다.
       - 반환 Task를 놓아도 서비스가 결과를 게시한다.
     - `result_snapshot().record(id)`: `ResultActions { select, reread, relink }`의 각 `ResultAvailability`, 또는 서비스 열기 전·기록 없음의 `ResultRejection`
     - `result_snapshot().operations`: `ResultActionView { id, action: ResultAction, state: Waiting / Applied / Rejected, description }`. 다음 명시적 RESULT 동작에서 끝난 항목이 치워진다. 기록과 따로 있어서 기록이 없어진 뒤의 늦은 거절도 여기에 남는다.
     - `ResultRejection { kind: ResultRejectionKind, description, original }`
     - 지금 문서: 서비스는 **요청하는 호출 안에서** `Workspace.visible`의 게시 스냅샷을 읽는다. 그 경로가 실행 소스와 같고 형식 문서가 아닐 때만 넘긴다. 같은 호출에서 화면도 같은 스냅샷(`OpenDocument::snapshot()`의 `stamp`·`document`)을 읽을 수 있다.
     - 연결, terminal, 요약은 어느 요청의 조건도 아니다.
   - **공유 선택**(10.5절)
     - `Workspace::project()` → `selection()` → `SelectionModel::select(stamp, document, SelectionTarget, cx)`
     - stamp와 document는 같은 현재 게시 스냅샷이어야 한다.
     - `RevisionStamp`는 문서·Editor·revision이 모두 같을 때만 같다. 다시 읽으면 Editor가 바뀐다.
   - **파일 대화상자**
     - gpui `cx.prompt_for_paths(PathPromptOptions { files, directories, multiple, prompt })`. 처음 폴더나 이름을 주는 칸이 없다.
     - `hbs_view_source`·`hbs_view_explorer`가 같은 꼴로 쓴다.
     - gpui 시험 플랫폼에는 이 대화상자에 응답하는 시험 수단이 있다(test-support).
   - **공유 fixture**
     - `fixtures\run_control.rs`(T116이 더함): `result_path`, `select_result`·`reread_result`·`relink_result`, `result_snapshot`, `finish_result`, `disconnect`, `remote_counts`, `hold_run_queue`. `open(name, bytes)`로 실행 소스 바이트를 정한다.
     - `fixtures\results.rs`의 가짜 RESULT 바이트(`MIXED_LINES`, `UNBOUND`, `OPEN_QUOTE`)
3. **T116 문구와 `ux.md` 어휘가 다른 곳**
   - 행 찾기의 준비 문구(`LineText.link`)는 "이은 행 / 모호: 후보 N개 / 슬롯만: 행 N개 / 찾지 못함"이다.
   - `ux.md` 2절의 [요구]는 "정확 / 모호(후보 목록) / 슬롯까지 / 없음"이다. 검사 패널(`hbs_view_problems`)은 순수 계층의 `IndexedRowLookup`을 갈라 이 넷을 쓴다.
   - 그래서 네 결과의 이름은 화면이 붙인다(결정 6). 모델을 바꾸지 않는다.

정해진 것(다시 정하지 않는다)
- 고른 RESULT는 늘 "사용자가 이 실행의 결과로 고름(연결 미검증)"이다. 경로를 결과 폴더·stem·SUMMARY files·실행 소스에서 만들지 않는다(HC-122·177, 22.7절).
- 결과 요청은 사용자 동작마다 한 번이다. 저절로 다시 읽거나 다시 잇지 않는다(22.7절).
- 다섯 단계에서 앞 단계는 뒤 단계를 막지 않는다. 종합 판정은 없다(20.2·20.6절).
- RESULT의 Result·Details·ReasonCode는 해석하지 않는다(18.2절, 문서 05 §6).
- 실행 당시 행과 지금 문서의 행을 섞지 않는다(18.3절). 모호를 첫 후보로 고르지 않는다(FB-8).
- 해시 같음은 실제 실행 검증이 아니다(HC-236·240).

## 목표

1. 사용자가 기록마다 결과를 문서 05 §5 순서로 읽는다. 무엇이 없고 왜 완전하다고 볼 수 없는지가 보인다.
2. 사용자가 파일 대화상자로 RESULT를 골라 그 기록에 붙이고, 명시적으로 다시 읽고 다시 잇는다. 할 수 없는 동작은 이유와 함께 비활성이다.
3. RESULT 줄에서 실행 당시 행과 증거를 본다. 지금 문서가 실행 당시와 같을 때만 그 행을 공유 선택으로 고른다.

## 매니저 결정

1. **나눔**
   - 이 작업: `hbs_view_run`의 결과 단계 화면, 그 시험·견본·README
   - 모델(`hbs_project`와 그 fixture), 실행 파일, 다른 뷰, 키트, 셸, 접점 문서는 바꾸지 않는다. 모자라면 멈추고 보고한다.
   - `create`의 꼴을 바꾸지 않는다(조립 5차가 쓴다). 생성자·render에서 키를 등록하지 않는다.
2. **갈래와 문구의 출처**(C2 결정 3)
   - 가를 수 있는 것
     - `hbs_project`의 enum: `TextStage`, `ReasonSource`, `ResultFileDisplay`, `ResultLineDisplay`, `PartText`, `JobClass`, `CurrentDocument`, `ResultAction`, `ResultActionState`, `ResultRejectionKind`, `RowLink`, `Unlinked`, `ResultFileState`
     - 순수 계층: `IndexedRowLookup`, `IndexedLookupError`
   - `ResultFileState`는 `Read(links)`에서 링크를 꺼낼 때만 가른다. `ResultFileState`·`Unlinked` 안쪽의 IO 유래 값은 묶거나 `{:?}`로 보이지 않는다. 20.6절이 가르지 말라고 적은 타입 목록을 따른다.
   - 보이는 글은 준비된 문구, 원문 문자열, `description`, 네 결과의 이름(결정 6)이다. 원문(줄, 셀, 경로)은 다듬지 않는다.
3. **다섯 단계**
   - 선택 기록의 결과를 Job → Summary → Result → Timing → Evidence 차례로 보인다(`text.stages()`).
   - 어느 단계도 앞 단계의 상태 때문에 숨거나 막히지 않는다. active job에서도 RESULT를 고르고 읽을 수 있다.
   - 이유 목록(`text.reasons`)을 출처 문구와 함께 원래 차례대로, 겹친 것도 그대로 보인다.
   - 고른 RESULT 곁에 연관 안내("사용자가 이 실행의 결과로 고름(연결 미검증)")가 늘 보인다.
   - 전체 판정(PASS·FAIL·완료)을 만들지 않는다. 줄이나 단계의 색·아이콘을 Result·ReasonCode·passed 값으로 정하지 않는다.
   - 펼침·접힘과 배치는 네가 정한다.
4. **RESULT 고르기**
   - "RESULT 고르기"는 파일 대화상자 하나를 연다(파일 하나, 폴더 아님). 처음 폴더·이름을 정하지 않는다.
   - 취소하면 아무것도 보내지 않는다.
   - 경로 하나를 받으면 대화상자를 연 때의 기록에 `select_result`를 한 번 부른다. 경로는 바꾸지 않는다(정규화, 존재 확인, 확장자 거르기 없음).
   - 대화상자 오류는 그 원인 글을 보이고 보내지 않는다.
   - 대화상자가 열린 동안 프로젝트가 바뀌었으면 새 프로젝트의 같은 번호 기록에 보내지 않는다.
   - 대화상자가 열린 동안 다시 열 수 있게 할지는 네가 정한다. 대화상자 하나에 요청은 하나 이하다.
5. **다시 읽기·다시 잇기·가능 여부·거절**
   - 세 단추의 가능 여부와 이유는 `result_snapshot().record(id)`의 것 그대로다. 화면이 조건(연결, terminal, 요약 등)을 더하지 않는다.
   - 누르면 해당 메서드를 한 번 부른다. 문서 편집, job 게시, 시각, 파일 변경으로 저절로 다시 읽거나 다시 잇지 않는다.
   - 즉시 거절(바깥 Err)은 바로 description을 보인다.
   - 대기·반영·늦은 거절(`operations`)은 어느 기록의 어느 동작인지와 함께 description을 보인다. 그 기록이 없어진 뒤의 늦은 거절도 보인다.
   - 파일 읽기 실패는 요청 오류가 아니다. 결과 단계의 파일 상태와 그 문구로 보인다.
6. **행과 증거로 이동**
   - **줄 목록**: RESULT 줄마다(데이터 아닌 줄 포함) 원문, 셀 원문, 문제, 연결 문구를 볼 수 있다. 줄 목록은 가상 목록이다.
   - **네 결과의 이름**
     - `RowLink::Lookup`은 "정확 / 모호(후보 목록) / 슬롯까지 / 없음"이다(`ux.md` 2절, 검사 패널과 같은 말). 모델의 연결 문구를 상세로 함께 보여도 된다.
     - `IndexedLookupError`는 불완전으로 보인다. 부분 관찰을 완전한 답으로 쓰지 않는다.
     - `SourceLine`은 정확(P4 줄 번호)이고 다른 열·없는 열을 함께 보인다.
     - 잇지 않은 줄은 그 이유(준비 문구)다.
   - **실행 당시 행**
     - 정확·P4는 그 행, 모호는 사용자가 고른 후보, 슬롯까지는 그 슬롯의 행들을 `links.source.row`의 물리 줄 번호와 원문으로 보인다.
     - 지금 문서가 없거나 달라도 늘 볼 수 있다.
     - 모호의 후보는 파일 차례이고 하나도 저절로 고르지 않는다. 후보 목록은 보이는 만큼만 만든다.
   - **지금 문서에서 고르기**(공유 선택)
     - 그 연결의 `current_row`(슬롯까지는 그 슬롯)가 있고, 그 ID를 만든 요청 때 보이던 스냅샷과 지금 보이는 문서의 게시 스냅샷이 같을 때(같은 문서·Editor·revision)만 `SelectionModel::select`로 고른다.
     - 그 밖에는 공유 선택을 바꾸지 않고 이유를 보인다: 요청 뒤 편집, 다시 읽기, 다른 문서, 형식 문서, 지금 문서 제공 안 됨, 이 패널이 그 요청의 스냅샷을 모름. 다시 잇기 안내를 둘지는 네가 정한다.
     - 패널끼리 직접 이동을 지시하지 않는다(10.5절).
   - **실패 줄을 화면이 고르지 않는다.** Result 칸을 해석하지 않으므로 모든 데이터 줄에 같은 이동이 있다.
   - **증거**: 아래를 이 패널 안에서 본다. 파일을 열거나 경로를 만들지 않는다.
     - 선택한 줄의 원문·셀·문제
     - job·요약의 응답 원문(`EvidenceText`)
     - SUMMARY files의 이름·존재·원문
     - TIMING·TRACE·snapshots·BLF의 획득 불가 문구
7. **비용**(PF-1·PF-2·PF-4)
   - render에 IO·정렬·문구 만들기가 없다. 줄이 많아도 그리는 행은 보이는 범위에 비례한다.
   - 줄 자료는 모델이 준비한 Arc를 빌린다. job·요약 게시나 다른 기록의 변경으로 줄 자료를 다시 만들거나 복사하지 않는다.
   - 타이머와 폴링이 없다.
8. **키보드**
   - Tab·Enter·Space로 세 단추, 줄 목록, 후보 고르기, 지금 문서에서 고르기에 닿는다.
   - 앱 단축키를 더하지 않는다. 디버거 예약 키(F5·F6·F9·F10·F11)와 셸 키를 쓰지 않는다.
9. **T115의 것**
   - 시작·입력·기록·취소·관찰 멈춤·해소·다시 관찰의 동작과 문구는 그대로다.
   - T115 시험의 단정은 뜻을 바꾸지 않는다. 배치 때문에 좌표·개수 같은 값을 고쳐야 하면 보고서에 그 시험과 이유를 적는다.
   - T115 r2 리뷰의 경미 F1·F2(같은 패키지 시험의 빈틈)를 이 작업에서 닫는다(수용 기준 10).
10. **견본**: T115 견본에 결과 장면을 더한다.
    - 견본 폴더에 가짜 RESULT 파일 몇 개를 써 두고, 패널의 "RESULT 고르기"(실제 대화상자)로 고른다.
    - 장면
      - 고르지 않음, 읽는 중
      - 정확·모호·슬롯까지·없음이 섞인 줄
      - 깨진 줄, 주석 같은 줄, 빈 줄, 형태 오류(머리 없음 등), 닫히지 않은 인용
      - 읽기 실패(고른 뒤 지운 파일의 다시 읽기)
      - 지금 문서 같음, 편집 뒤 다름
    - P4(SourceLine) 장면은 공개 Backend로 만들 수 있으면 더하고, 못 하면 보고서에 적는다.
    - 공유 선택이 바뀐 것을 견본에서 볼 수 있게 한다(방식은 네가 정한다).
    - "가짜 자료" 표시, 실제 hilbench·대역 실행 파일·사용자 설정·실제 Local AppData를 쓰지 않는 것, 폴더 규칙은 T115 견본 그대로다.
11. **담당과 리뷰.** 담당은 dev-b(UI)다. 리뷰는 reviewer-hbstudio-3이고 깊이는 전체다(사용자가 고른 결과의 정직성, 행 연결과 공유 선택). 초안을 쓴 reviewer-hbstudio-1은 리뷰하지 않는다.

## 필독

- `AGENTS.md`(Instruction-Rev 13): 2절, 3절(창·입력 금지, 사용자 정보), 4절 규칙 4, 8절, 9절
- `docs\05_HW_설정과_결과_핵심.md` §4~§7, `docs\04_CLI_MCP_연동_핵심.md` §5
- `docs\spec\requirements.md` RUN-3·RUN-4와 그 아래 수용 문장, AC-1.7. `docs\spec\ux.md` 2절(위치 찾기 [요구]), 3절(고정 어휘)
- `docs\architecture\quality-rules.md` PF-1·PF-2·PF-4, FB-2·FB-5·FB-8, TS-1·TS-12
- `docs\interfaces\hbs_project.md` 10.5절, 18절, 20절 전부(20.6 포함), 22.5절, 22.7절
- `docs\contracts\assumed-contract.md` HC-122·HC-123·HC-177·HC-225·HC-236~240
- 조율 폴더 `tasks\T116-result-text\`의 지시서·마지막 보고(접점 절)·리뷰, `tasks\T115-run-panel\report-r1.md`·`review-r2.md`
- `crates\hbs_view_run\` 전부
- `crates\hbs_project\src\run_control\results.rs`, `src\results\text.rs`·`file_text.rs`, `src\rowlink.rs`, `src\selection.rs`, `fixtures\run_control.rs`·`fixtures\results.rs`, `tests\run_control_results.rs`
- `crates\hbs_view_problems\src\presentation.rs`·`panel.rs`(네 결과의 이름, 후보, 공유 선택의 꼴), `crates\hbs_view_source\src\lib.rs`의 `prompt_open`(대화상자의 꼴)

## 제약

### 수정 가능 경로
- crates/hbs_view_run/**
- Cargo.lock

### 이번에 허용하는 보호 경로
- crates/hbs_view_run/Cargo.toml (일반 의존에 `hbs_doc` 한 줄. 쓰지 않으면 바꾸지 않는다)
- Cargo.lock (`hbs_view_run` 항목의 의존 목록만. 새 외부 패키지는 없다)

### 접점
- 쓰는 접점: 접점 2(결과 20절, 행 연결 18절, 공유 선택 10.5절, 실행 조작 22절), 위젯 키트(접점 3: 단추, 가상 목록, 툴팁, 키 등록 의무)
- 제안할 접점: 없다. 생성 함수는 그대로이고 패키지 README에 적는다.

### 승인된 의존성 변경
- `hbs_view_run`의 일반 의존에 `hbs_doc`(경로 의존, `hbs_doc.workspace = true`)
  - 대조한 꼴은 main의 `hbs_view_problems` 매니페스트다.
  - gate가 뷰에서 순수 계층으로의 의존을 허용한다.
- dev 의존은 그대로다(gpui `test-support`, `gpui_platform`, `futures`). 새 외부 패키지는 없다. 워크스페이스 `Cargo.toml`은 바꾸지 않는다.

### 범위 밖
- 모델·공유 fixture·접점 문서의 변경(T116 문구의 어휘 포함). 모자라면 멈추고 보고한다.
- 실행 파일 등록과 실행 조작 서비스 만들기(조립 5차)
- 보관한 실행 당시 바이트를 문서로 열기
- TIMING·TRACE·snapshots·BLF·BATCH_SUMMARY를 받는 길(모델 표면이 없다)
- live 위치를 다이어그램·슬롯에 표시, 디버그 조작(M7), 형식 원천 위치 연결
- 앱 단축키, 자동 다시 읽기·다시 잇기

### 그 밖의 제약
- **기존 시험**: `hbs_project`의 시험이 그대로 통과한다(이 작업은 모델을 바꾸지 않는다). 경로 안의 T115 시험은 결정 9를 따른다.
- **공유 fixture**: `crates\hbs_project\fixtures\`의 파일을 T115처럼 `#[path]`로 쓰고 고치지 않는다. 더 필요한 가짜 자료는 이 패키지의 시험·견본 안에 둔다.
- **프로세스**: 시험과 견본에서 hilbench, 대역 실행 파일, 실제 에이전트를 띄우지 않는다. 메모리 상대만 쓴다.
- **시각**: 시험은 sleep 없이 gpui 시험 실행기의 가짜 시각이나 fixture의 `advance`를 쓴다(TS-1).
- **창과 입력**
  - gate의 시험은 gpui 시험 플랫폼이다. 시험 플랫폼 안의 가짜 키·클릭과 경로 대화상자 응답은 허용한다.
  - 실제 창, 실제 대화상자, 데스크톱 입력, 화면·창 상태 읽기는 쓰지 않는다. 견본을 띄우지 않는다.
- **사용자 정보**: 시험은 실제 Local AppData를 쓰지 않는다. `target\` 아래 가짜 자리를 쓰고 지운다(TS-12). 프로젝트 폴더와 상태 폴더를 따로 둔다. RESULT 내용은 명백한 가짜 값이다.
- **빌드**: gate는 `tools\gate.ps1`을 그대로 돌린다(`-j 2`, T080). gate 밖의 cargo도 `-j 2`다. cargo는 한 번에 하나다. gate와 시험은 PowerShell 도구에서 직접 돌린다.
- 부품의 모양과 배치, 시험 설계는 네가 정한다. 아래 수용 기준은 관찰되는 결과만 말한다.

## 수용 기준

1. **경계**
   - 변경은 수정 가능 경로뿐이고, 매니페스트·lock은 승인된 변경뿐이다.
   - 패키지 소스에 `hbs_rpc`·`hbs_hilbench` 글자와 `{:?}` 표시가 없다. `src`(시험 모듈 제외)에 파일 IO가 없다(리뷰어가 grep으로 확인).
   - 20.6절이 가르지 말라고 적은 타입을 match하거나 묶지 않는다(리뷰어가 코드로 확인).
2. **다섯 단계**(결정 3). 공유 fixture로 만들 수 있는 기록에서 확인한다.
   - 다섯 단계가 Job → Summary → Result → Timing → Evidence 차례로 보이고, 각 단계의 준비 문구가 바이트 그대로다.
   - active job의 기록에서도 고른 RESULT의 줄이 보인다.
   - 이유 목록이 `text.reasons`와 개수·차례·출처 문구가 같다.
   - TIMING은 미확인 문구이고 0이 아니다. 전체 PASS·FAIL·완료 글이 없다.
   - 연관 안내가 화면에 그려진다. 그려지지 않으면 시험이 실패한다.
3. **RESULT 고르기**(결정 4). 시험 플랫폼의 대화상자 응답으로 확인한다.
   - 누르면 대화상자가 하나 열리고, 그 선택지가 파일 하나·폴더 아님이다.
   - 취소: 결과 요청이 없고 기록의 결과가 그대로다.
   - 한글·공백이 든 절대 경로 하나: 그 기록의 고른 경로가 받은 경로와 같고, 요청이 하나다. 원격 요청 수(`remote_counts`)가 그대로다.
   - 없는 파일의 경로: 요청은 반영되고, 결과 단계의 파일 상태가 읽기 실패와 그 문구다(요청 오류 아님).
   - 대화상자가 열린 동안 프로젝트를 바꾸고 응답하면 새 프로젝트의 기록에 요청이 가지 않는다.
   - 대화상자가 열린 동안 그 기록을 해소하고 응답하면 보내지 않거나 모델의 즉시 거절(기록 없음)이 보인다. 다른 기록에 가지 않는다.
4. **다시 읽기·다시 잇기와 가능 여부**(결정 5)
   - 세 단추의 활성과 이유가 `record(id)`와 같다.
     - 고르기 전: 다시 읽기·다시 잇기가 비활성이고 "RESULT 고르지 않음" 문구다.
     - 읽기 실패 뒤: 다시 잇기가 비활성이고 "읽은 RESULT 바이트 없음" 문구다.
   - 연결이 없을 때(끊은 뒤, 보관 기록을 복원하고 연결하지 않은 때)에도 고르기가 활성이고 읽힌다. 연결 요청이 늘지 않는다.
   - 고른 뒤 파일을 바꾸면 다시 읽기 전까지 줄이 그대로이고, 다시 읽기 한 번 뒤에 새 줄이다.
   - 파일을 지운 뒤 다시 잇기는 앞의 바이트로 이어진다.
   - 문서 편집, job 조회 게시, 가짜 시각 진행 뒤에도 결과 요청이 늘지 않고 줄 자료가 그대로다.
5. **거절과 대기**(결정 5)
   - 즉시 거절이 그 자리에서 description으로 보인다.
   - `hold_run_queue` 동안 대기 문구가 그 기록·동작과 함께 보인다.
   - 두 번 고르면 앞 요청이 밀림으로 보이고, 앞 요청의 완료가 뒤 선택을 덮지 않는다.
   - 고른 뒤 바로 해소하면 늦은 거절(기록 없음)이 보인다.
6. **행과 증거**(결정 6). 같은 슬롯에 같은 명령이 반복된 실행 소스와 그 행들을 가리키는 RESULT로 확인한다.
   - 정확·모호·슬롯까지·없음의 줄이 각각 그 이름과 연결 문구로 보인다. 잇지 않은 줄(머리, 깨진 줄 등)은 이유가 보인다.
   - 정확한 줄에서 실행 당시 행의 물리 줄 번호와 원문이 보인다. 지금 문서가 달라도 보인다.
   - 모호한 줄: 후보가 파일 차례로 보이고 공유 선택이 바뀌지 않는다. 후보 하나를 고르면 그 후보의 실행 당시 원문이 보인다.
   - 지금 문서가 실행 당시와 같고 요청 뒤 바뀌지 않았으면, 고르기로 공유 선택이 그 행(슬롯까지는 그 슬롯)이 된다.
   - 아래 각각에서 공유 선택이 바뀌지 않고 이유가 보인다.
     - 요청 뒤 편집(행을 더하거나 지움)
     - 같은 파일을 다른 바이트로 다시 읽음(같은 번호의 행이 있어도)
     - 다른 문서가 보임
     - 지금 문서 제공 안 됨
     - 편집 뒤 다시 잇기(다름)
   - Result 칸이 가짜 `FAKE_OK`인 줄에도 Fail인 줄과 같은 이동이 있다.
   - job·요약의 응답 원문, SUMMARY files, 획득 불가 문구가 패널에 보인다.
7. **비용**
   - 1만 줄 RESULT에서 만드는 줄 행이 보이는 범위에 비례한다.
   - 읽은 뒤 job 조회 게시가 와도 줄 자료를 다시 만들지 않는다.
   - 유휴에서 가짜 시각을 진행해도 그리기·요청이 늘지 않는다.
8. **키보드**: Tab·Enter·Space만으로 3~6의 흐름이 된다(대화상자 응답은 시험 플랫폼). 새 앱 바인딩이 없다.
9. **T115의 것**
   - T115 시험이 단정의 뜻을 바꾸지 않고 통과한다.
   - 옛 표시(프로젝트 세대나 스냅샷이 바뀐 것)에서 누른 결과 단추는 보내지 않는다.
10. **T115 r2 리뷰의 경미 결함**(`tasks\T115-run-panel\review-r2.md`)
    - **F1**: `crates/hbs_view_run/src/tests.rs`. 어긴 요구: `AGENTS.md` 2절 4(상태를 섞지 않는다), 22.2절("동작 반환의 `Ok(())`는 큐에 넣었다는 뜻이며 시작됨·취소됨·PASS가 아니다"), TS-1.
      - 실패 방식: 조작을 보낸 뒤의 안내가 "완료"라고 말해도 시험이 모두 통과한다.
      - 리뷰의 변이 R8: 제출 성공 안내 "조작 제출됨(완료를 뜻하지 않음)"을 "완료"로 바꿨다. 시작·취소·해소를 누른 직후 화면이 끝났다고 보이는데도 13개가 통과했다.
      - 기대: 그런 변경에서 시험이 실패한다.
    - **F2**: 같은 파일. 어긴 요구: T115 수용 기준 6("연동 미검증과 MCP mock 결과 안내가 늘 보인다"), T115 결정 6, TS-1.
      - 실패 방식: 패널 머리의 연동 미검증 안내가 그려지지 않아도 시험이 통과한다.
      - 리뷰의 변이 R9: render에서 그 안내 줄을 뺐는데도 13개가 통과했다. 시험은 준비한 값만 보고 머리에 그려지는지는 보지 않는다.
      - 기대: 그런 변경에서 시험이 실패한다.
11. **견본**: 컴파일되고 시험된다(`test = true`). 결정 10의 장면이 메뉴에 있다.
12. **견본 점검표**(사용자 확인 필요, 10분. 실행 파일 점검은 조립 5차 뒤)
    - 실제 파일 대화상자: 취소, 한글·공백 경로
    - 다섯 단계의 차례와 문구, 연관 안내, 이유 목록
    - 줄 목록의 스크롤, 긴 줄의 말줄임과 툴팁, 데이터 아닌 줄
    - 모호의 후보 고르기, 지금 문서에서 고르기와 편집 뒤에 막힘
    - 다시 읽기·다시 잇기, 늦은 거절
    - 높은 DPI와 좁은 패널
13. **보고**: 보고서에 다음을 적는다. gate가 통과한다. 커밋된 변경은 "수정 가능 경로"의 파일뿐이다.
    - 화면 배치, 문구 표(근거: 20.6·22.7절), 네 결과의 이름
    - 지금 문서에서 고르는 조건을 어떻게 판단하는지
    - 대화상자의 흐름(열린 동안의 프로젝트 변경과 해소)
    - `hbs_doc` 의존을 더했는지
    - 조립 5차가 할 일(생성 함수가 그대로인지), 남긴 것
    - 시험의 수와 시간, gate의 시간

## 추측 금지

- RESULT를 그 실행의 확인된 결과로 쓰지 않는다. 늘 "사용자가 이 실행의 결과로 고름(연결 미검증)"이다.
- RESULT 경로를 결과 폴더·stem·SUMMARY files·실행 소스 경로에서 짐작하지 않는다. 대화상자에 처음 폴더·이름을 넣지 않는다.
- Result·Details·ReasonCode·`Executed=No`를 해석하지 않는다. 실패 줄을 화면이 고르지 않는다(문서 05 §6).
- 모호를 첫 후보로, 슬롯까지를 행 하나로, 불완전을 완전한 답으로 쓰지 않는다.
- 실행 당시 행 ID를 다른 스냅샷의 행으로 쓰지 않는다. 같은 번호라도 다시 읽은 문서나 다른 문서의 행이 아니다(18.3절).
- 해시 같음, terminal, `passed`, 요약 수신을 실제 실행 검증이나 PASS로 쓰지 않는다. 메모리 상대의 동작을 실제 hilbench의 동작처럼 쓰지 않는다.
- 없는 TIMING을 0으로, 없는 파일을 빈 결과로 보이지 않는다.

## 보고

- 파일: D:\hbstudio-wt\coord\tasks\T119-run-panel-2\report-r1.md (형식: docs\process\workflow.md 5.2)
- 검증: gate. `. .\ops\env.ps1` 뒤 `powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T119-run-panel-2\brief.md`
- 창의 마지막 줄: `REPORT T119 r1 <커밋> gate=PASS|FAIL`
