# T089 r2 수정 전달(막힘에 대한 매니저 결정)
- task: T089-shape-probe | round: 2 | based_on: report-r1.md
- rebase: 필요 없음. 브랜치 `task/T089-shape-probe`의 r1 커밋(615aa77ea89b6baf60771e8d6d1fb49237798e1b)에 이어서 커밋한다. 기준은 그대로 main 826a5f7이다.
- 리뷰: reviewer-hbstudio-2 | 리뷰 깊이: 전체

## 막힘

r1 보고의 막힘이 맞다. 지시서 결정 4는 단계마다 stdout의 바이트 수, UTF-8 여부, JSON 문서 하나인지를 요구했고, MCP도 한 단계로 셌다. 그런데 접점 10(`hbs_rpc`)은 MCP 응답의 줄 끝을 떼고 메시지로만 넘긴다. 그래서 지금 표면으로는 MCP stdout의 원래 바이트 수를 얻을 수 없다(보고서의 LF·CRLF 반례). MCP는 메시지가 이어지는 스트림이라 "JSON 문서 하나인지"도 맞지 않는 물음이었다. 지시서의 잘못이다.

## 매니저 결정: 보고서의 선택지 2(접점 10은 그대로)

1. 결정 4의 단계 통계(종료 코드, stdout의 바이트 수와 UTF-8 여부, JSON 문서 하나인지, stderr가 비었는지)는 CLI 다섯 단계에만 적용한다.
2. MCP 단계는 메시지 단위로 적는다.
   - 받은 응답 메시지마다(initialize, 도구 목록) 그 JSON 형태 나무를 적는다. 줄 끝을 뗀 메시지의 바이트 수는 적어도 되고 적지 않아도 된다. 적으면 줄 끝을 뺀 길이라고 밝힌다.
   - 스트림 전체의 바이트 수, 줄 끝의 꼴(LF·CRLF), 스트림 전체가 UTF-8인지는 적지 않는다. 보고에 "이 probe는 MCP 스트림 전체를 관측하지 않는다"를 한 번 적고, 사용자 안내에도 적는다.
   - 응답 대신 오류나 끝남이 오면 그 종류(지금의 오류 종류 이름)만 적는다. 오류 발췌의 글자는 넣지 않는다(결정 4의 값 금지 그대로).
   - 닫은 뒤의 종료: 종료 코드를 얻으면 적고, 얻지 못하면 얻지 못했다고 적는다. 0이나 성공으로 채우지 않는다.
3. 수용 기준 3의 "각 단계의 키와 타입"은 MCP에서는 메시지마다의 키와 타입으로 읽는다. 그 밖의 결정(결정 10의 셋 포함)과 수용 기준은 그대로다.
4. `hbs_rpc`는 고치지 않는다. 고쳐야 할 것이 또 나오면 멈추고 보고한다.

## 범위

수정 가능 경로와 보호 경로는 지시서 그대로다.

## 보고

- 파일: D:\hbstudio-wt\coord\tasks\T089-shape-probe\report-r2.md(형식은 r1과 같다)
- 검증: gate. `. .\ops\env.ps1` 뒤 `powershell -NoProfile -ExecutionPolicy Bypass -File tools\gate.ps1 -Brief D:\hbstudio-wt\coord\tasks\T089-shape-probe\brief.md`
- 빌드: gate는 `tools\gate.ps1` 그대로(`-j 2`), gate 밖에서 직접 돌리는 cargo도 `-j 2`다.
- 창의 마지막 줄: `REPORT T089 r2 <커밋> gate=PASS|FAIL`
- 리뷰는 reviewer-hbstudio-2다(전체).
