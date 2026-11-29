# UIX-B 진행

- 가지 pkg/UIX-B
- 최종 커밋 615c9cb3cab811253b46071bf054bf4ab8ce78ab
- 기준 ba45f7535aa3cb90cabfab565c0a041be97daf6b
- 수정 회차 핵심 gate FAIL (371cb5a9)
- 병합 검증 PASS (담당 15개 크레이트)

## 단계와 커밋

- 157a3f89 UIX-B: Group project scripts, commands and DUT profiles in the explorer
- 4ce3a049 UIX-B: Display converted CSV cells, source lines and refusal details
- 3dbc429d UIX-B: Align diagram events and chain labels in a single virtual list
- 407d1ae3 UIX-B: Index DUT roles and bind the selected profile in the explorer
- e10bdb7f UIX-B: Organize slot cards, role timelines and source rows
- 7dfa6503 UIX-B: Group command, run and inspection panel content
- 0a27e38c UIX-B: Merge the shared screen component kit
- f0247b68 UIX-B: Show CSV details and group record exports in the shared kit
- 896032cb UIX-B: Apply kit sections to equipment, authoring and review panels
- 339f4cf1 UIX-B: Render virtual slot cards and distinguish timeline limits from durations
- e4f7e401 UIX-B: Show command source and verify explorer and CSV labels at UI 14
- 24c9d7b5 UIX-B: Size run choices and verify bilingual panel controls
- 2a5e28a0 UIX-B: Verify command and wizard labels and simplify run choice rendering
- c2b6830b UIX-B: Preserve keyboard navigation and wrap bench safety details
- 53f5d707 UIX-B: Supply both export menu titles to the shared menu

## 확인한 것

- 키트 병합은 0a27e38c에서 충돌 없이 끝났다. 탐색기의 공개 연결점은 ExplorerView::bind_context(&workspace_context, cx)다. 현재 프로필, 변경 및 해제를 창 없는 시험으로 확인했다.
- 담당 크레이트 15개의 시험과 Clippy를 실행했다. 실행 설정의 선택 키, CSV 표 전환 뒤 포커스, 벤치 안전 사유 표시와 결과 메뉴의 두 언어를 조립 시험으로도 확인했다.
- 영어·한국어 × One Dark·One Light, 1280×800의 실제 장면 10개, 40장을 g2/target/uix/shots에 두었다. 실행 설정과 벤치 장면 8장은 수정 뒤 다시 찍었다.

- b37575e7 수정 회차에서 탐색기의 누락된 항목·구역 설명·개수·그룹 원문 이동을 고쳤고 상속 프로필 저장 후 재색인 시험을 추가했다.

- 6e9d1677 프로필 저장에서 실제로 새로 훑는 경로를 Windows 정규 경로와 맞췄다. CSV의 창 줄 범위·원문과 거부 행의 Enter·두 번 누르기 시험을 통과했다.

- 1fab9321 다이어그램의 행·상대 축·대기 상한과 원인 표기, 접기·부모·첫 자식 키 및 선택 실패 처리를 고쳤다.

- 6daf4165 슬롯 카드·역할별 창 구간과 끝·간단한 Rows·상세·원문 이동을 구현했다. 다이어그램에서 대기 상한의 긴 설명을 선택 상세로 옮겼다.

- dfdb9de0 실행 설정 포인터·초점, 벤치 초점, 측정 계열 선택, 팩 상세, 명령 원문과 결과 내보내기의 수정 및 시험을 커밋했다.

- 21199b94 실물에서 확인한 초기 Rows의 장문과 서로 다른 카드 폭을 고쳤다. 일반·선택 행의 근거는 Details에서 검사한다. CSV 선택은 띠 위에 드러난다.

- 371cb5a9 CSV의 한 줄·여러 줄을 명시하고 탐색기의 저장본 안내를 공용화했다. 실행·벤치·슬롯 계약을 실제 상세와 Tab 차례로 맞췄다.

## 막힘

- 수정 회차 R2-F6에서 표의 띠가 선택·호버 아래에서 행 전체를 차지하려면 hbs_ui::Table의 행 배경 입력이 필요하다. 현재 키트는 셀의 내용만 위임한다.
- R2-F10에서 원문 변환과 표가 CSV 셀·원문 범위·거부 낱말을 공유하려면 hbs_plan::scenario_csv의 구조화 결과가 필요하다. 현재 공개 결과는 CSV 문자열 또는 거부 목록이다.
- 구역 아이콘의 도움말은 기존 Tree의 화면 좌표와 Tooltip을 이용해 뷰에서 처리했다.

## 수정 회차 결과

담당 15개 크레이트 시험·Clippy 통과. 장면 10개 40장. 최종 핵심 gate는 조립 시험 22개에서 실패했다. 실패 이름과 사유, R2-F6·F10의 범위 요청, 공통 문서 몫은 [보고서](report.md)에 있다.

REPORT UIX-B 371cb5a9c521e2460a27233d8b3623718940c778 gate=FAIL

## UIX 병합 결과

- 병합 커밋 `615c9cb3cab811253b46071bf054bf4ab8ce78ab`의 첫 부모는 UIX-B `371cb5a9c521e2460a27233d8b3623718940c778`, 둘째 부모는 UIX `76e03ae021900b9de525d47d86c72eb4df6f892e`이다.
- 팩 상세의 팩·드라이버·파일 구역 제목을 유지했다. 팩 목록과 상세의 데이터 행은 폭을 넘으면 말줄임표를 보이고, 포인터를 올리거나 Ctrl+C를 누르면 전체 문구를 읽을 수 있다. 벤치 계약에는 안전 상태로 단추의 사유, 통전 기록부 상태의 줄바꿈, Tab 이동 순서를 함께 기록했다.
- 배치 시험은 키트의 UI 본문 크기로 글자 폭을 비교한다. 벤치 시험은 같은 사유를 넓은 창과 좁은 창에서 비교한다. 소유자 승인으로 `docs/spec/ux.md` 2.1절의 구분선 한 줄을 표 머리글 아래로 옮겼다. 탐색기 계약과 시험은 2.1절 표의 화면 이름과 2.1.3절의 패널 제목을 각각 확인한다.
- 담당 15개 크레이트의 전체 기능 시험 911개 통과(실패 0, 무시 0). Clippy는 `--all-targets --all-features -- -D warnings`로 통과했고 `cargo fmt --check`도 통과했다. 검증 기록은 worktree의 `target/uix-b-merge-tests-final.log`, `target/uix-b-merge-clippy.log`, `target/uix-b-merge-fmt.log`에 있다. 조립 시험은 UIX 담당이다.
