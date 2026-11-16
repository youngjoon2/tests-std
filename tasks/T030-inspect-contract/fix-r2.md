# T030 r2 수정 전달
- task: T030-inspect-contract | round: 2 | based_on: report-r1.md (r1은 리뷰하지 않았다. 이유는 아래에 있다)
- rebase: main@194c6f1b829a701a2bc9de8ddabf5dfaa29ef2ba 위로 rebase. 브랜치 `task/T030-inspect-contract`의 r1 커밋(bea45d4c4c069199a48257ff1427de3b179afa16)을 그 위로 옮긴다.

r1은 gate를 통과했고 대역의 30개 시나리오에서 어긋남이 없다고 보고됐다. 그대로 리뷰에 보내지 않은 이유는 하나다. 이 시험이 쓰는 검사 세션의 표면을 T036(dev-a. `hbs_hilbench`의 실행 시작과 조회와 취소)이 바꿨고, 그것이 먼저 병합됐다. r1은 새 main 위에서 컴파일되지 않는다. 이 회차는 시험을 새 표면에 맞춘다. 대역의 동작과 시나리오는 그대로다.

## 바뀐 것

T036 r2 리뷰(`D:\hbstudio-wt\coord\tasks\T036-hilbench-job\review-r2.md`)의 "T030과 어긋날 자리" 절이다. 리뷰어가 네 r1 보고서의 시나리오 표와 견줘 적었다.

> T030 r1의 시나리오 표(`tasks\T030-inspect-contract\report-r1.md` 41~72행) 가운데 T036이 기대를 바꾸는 줄이다.
>
> - **도구 쪽 넷**(`mcp-no-tools`, `mcp-no-path`, `mcp-extra-required`, `mcp-duplicate-properties`)
>   - prepare가 실패에서 **성공**(`SessionReady`)으로 바뀐다. 이유는 `SessionReady.inspect`의 `Err`와 검사 호출의 `Unavailable`로 옮겨 간다.
>   - `PathArgumentAbsent`는 `ArgumentAbsent("path")`가 된다.
>   - 그 `Unavailable`의 근거는 지금처럼 검사 목록이다.
>   - `mcp-no-tools`(도구 0개)에서는 stdin이 열린 채로 남으므로, 대역이 끝나는 것은 명시적 close 뒤다.
> - **준비 실패 둘**(`mcp-init-error`, `mcp-unknown-scenario`): 이유는 같다. 하지만 준비 단계의 근거 목록이 검사와 job의 합집합(HC ID 순서)으로 바뀐다. 그래서 T030이 "DocumentedUnverified 12개와 AssumedUnverified 14개를 정확한 순서로" 대조한 준비 성공·실패의 근거 단정이 바뀐다. 준비 성공 행(`normal` 등)도 같다.
> - **나머지 시나리오**(검사 결과의 해석, ping, silent, exit, rpc-error): 이름 바꾸기(`SessionRequest`, `Session`, `SessionReady`, `Unavailable`, `UnavailableReason`) 말고는 기대가 바뀌지 않는다. 검사 응답의 근거 목록도 그대로다.
> - `normal`의 `SessionReady`에서 시작·조회·취소는 `ToolAbsent`다. T029의 대역은 검사 도구만 알린다. T030이 그 필드를 단정한다면 그 기대도 적어야 한다.

새 표면의 설명은 rebase한 뒤의 `docs\interfaces\hbs_hilbench.md` 4절, 9절, 10절에 있다. 전과 후를 나란히 놓은 표는 `D:\hbstudio-wt\coord\tasks\T036-hilbench-job\report-r2.md`의 "접점" 절에 있다.

## 매니저 결정

1. **기대값의 원천은 그대로다.** 가정 행과 두 문서(접점 7 문서, 대역 README)에서 계산한다(TS-5). 새 표면에 맞춰 옮기는 것은 셋이다: 이름, 결과가 드러나는 자리(준비 단계인지 검사 호출인지), 준비 단계의 근거 목록. 검사 응답의 해석에 대한 기대(오류 목록과 위치, 잘림, 검사의 성격, 원문, 겹친 키의 두 층)는 바꾸지 않는다.
2. **도구 쪽 네 시나리오**는 "준비는 성공하고 검사만 사용 불가"를 확인한다. 검사 호출이 서버에 나가지 않는다는 것은 지금처럼 결과의 종류로 확인한다. 도구가 하나도 없는 시나리오에서 대역이 끝나는 것은 세션을 닫은 뒤임을 확인한다.
3. **정상 시나리오에서 시작, 조회, 취소가 "사용 불가(도구 없음)"인 것을 한 번 단정한다.** 지금의 대역은 검사 도구만 알린다. 대역에 실행 도구를 더하는 작업(T037)이 이 단정을 고친다.
4. **대역 쪽(`src`, README)은 이 회차에 바꿀 이유가 없다.** 바꿔야 하는 어긋남을 찾으면 r1과 같은 규칙이다: 대역이 가정 행과 다르면 고치고, 해석기가 다르면 고치지 않고 보고한다.
5. **실행 기능(시작, 조회, 취소)의 계약 시험은 이 작업이 아니다.** T037 뒤의 계약 시험에서 한다.

## 기각하거나 보류한 것과 이유

- 없음. 리뷰가 없었다.

## 범위

- rebase와 위의 맞춤뿐이다. 수정 가능 경로와 그 밖의 제약은 지시서(`D:\hbstudio-wt\coord\tasks\T030-inspect-contract\brief.md`)와 같다. 지시서가 가리키는 접점 7 문서의 절 번호와 이름은 rebase 뒤의 문서에 맞춰 읽는다.
- rebase에서 `Cargo.lock`이 충돌하면 손으로 합치지 않고 다시 만든다. 기준과의 차이는 `hbs_hilbench_double` 항목의 `futures` 한 줄이어야 한다.
- gate와 시험은 지금처럼 PowerShell에서 직접 돌린다.
- cargo, rustc, `ops\env.ps1`은 자기 worktree 안에서만 실행한다. cargo는 한 번에 하나만 돌린다.

## 보고

- 파일: D:\hbstudio-wt\coord\tasks\T030-inspect-contract\report-r2.md (형식은 r1과 같다. 해당 없는 절은 "없음". 맨 위의 Instruction-Rev는 지금 `AGENTS.md`의 번호를 적는다)
- 보고서에 더 적을 것: 시나리오별 결과 표를 새 표면의 이름으로 다시 적고, r1과 기대가 달라진 줄을 표시한다. 프로세스 수와 시험 시간, 남은 프로세스의 확인도 다시 적는다.
- 검증: gate. rebase한 뒤에는 바뀐 경로를 새 기준에서 세어야 하므로 `-ChangeBase`를 준다. `. .\ops\env.ps1` 뒤 `powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T030-inspect-contract\brief.md -ChangeBase 194c6f1b829a701a2bc9de8ddabf5dfaa29ef2ba`
- 창의 마지막 줄: `REPORT T030 r2 <커밋> gate=PASS|FAIL`
