# AIC-P 조립: AI 조작이 사람의 명령과 같은 길로 (AI 조작 통로, 물결 4, G)

## 문제

소유자 요구(2026-11-27, 말 그대로): "사용자가 환경 세팅, TC 수행 등 hb studio에서 제공하는 주요 기능들에 대해서 어떤 동작을 AI 에이전트에게 시키면 AI에이전트가 HB Studio 동작을 직접 제어할 수 있도록 하면 좋겠어." 소유자의 답: 범위는 벤치 실행까지(무장 확인 창은 매번 사람), 승인은 바꾸거나 실행할 때만이고 설정으로 승인 없이 진행할 수 있음, 파일 변경은 검토 유지.

계약 59와 물결 1~3(코덱, 설정 11, 서버와 파이프, 카드 뷰, 시작한 쪽, 대화의 통로와 카드 모델)이 병합되었다. 남은 것은 조립이다: 대화를 조작 서버와 함께 열고, 모델이 낸 조작을 동작 표 서른다섯마다 사람의 명령과 같은 판단과 같은 일로 하고, 사람의 창(무장, 벤치 실행 확인, 실행 전 확인, 마법사)을 잇는 것.

## 목표

내용은 `D:\hbstudio-wt\coord\packages\AIC-C\plan.md`의 「AIC-P」 절과 「가용성 판단의 자리」 표다.

## 판단 (주도 세션)

1. **같은 길.** 조작마다 가용성은 그 사람의 명령이 쓰는 판단 함수로, 수행은 그 명령과 같은 모델의 일로 한다. 조작 전용의 판단이나 지름길을 짓지 않는다. 판단이 뷰나 조립 안에 갇혀 있으면 「가용성 판단의 자리」 표대로 함수로 나누고 사람의 명령도 그 함수를 부르게 한다.
2. **AI가 시작하는 벤치 실행은 실행마다 사람의 확인**(ADR 0045 B의 12). 무장되지 않았으면 무장 대화상자, 이미 무장된 세션이면 벤치 실행 확인 창. 설정 11, 늘 허용, 카드의 [허용]은 그것을 대신하지 않는다. 사람이 시작하는 실행은 지금 그대로(O2)다.
3. **사람이 수락했거나 쓴 내용으로만 실행**(계약 59의 4.4절): 대화 폴더 뿌리의 최종 경로 견줌, 프로젝트 경로, 최근 폴더, 덮지 않는 내보내기, 가져오기는 제안(수락 뒤 새 쓰기). 연결점·링크를 거친 경로도 최종 경로로 본다.
4. **사람만인 것에는 도구가 없다**(계약 59의 3.6절). 조작이 사람의 창을 띄울 수는 있어도 답은 사람만 한다. 표를 훑는 시험으로 본다(plan의 기준 3).
5. 앞 꾸러미의 판정이 넘긴 것(판정 파일 `packages/FR/judgment.md`의 「AIC-S」~「AIC-A」 절):
   - AIC-S: `set_setting`은 `controls_unavailable_in` → `appearance_change` → `Settings::set`/`reset` → `field_refusal`의 차례로 설정 창과 같은 길이다(`LookSetting` → `AppearanceSetting`). 스냅샷마다 설정 11을 모델에 준다. 설정 11의 잘못된 값이 상태 표시줄에 드는 조립 시험을 더한다.
   - AIC-W: `get_run`의 `person.left`는 모델의 `PersonWait::left`를 그대로 싣는다(시계 이름 `engine`, `ux.md` 3절).
   - AIC-V: 그려진 `수행함` 카드를 실제 모델로 보는 앱 시험. 카드의 답과 거두기가 서로 다른 모델 메서드로 가는 것을 결과로 가르는 시험. `hbs_view_run`의 `File not in the project`를 계약 59의 영어 `No such file in the project`와 맞춘다.
   - AIC-R: 시작한 쪽은 `RunView::started_by()`, `RunEntry::started_by()`(`Option<Option<_>>`, 바깥 `None`은 모름), `RunResults::started_by()` 메서드다. 조작의 시작은 `RunChoices { started_by: Some(StartedBy::Agent { .. }), .. }`로 `start_with`에 준다. `export_record`의 가용성은 `ResultsView::export_reason(Some(&record))`의 이유 그대로다(`고른 기록 없음`, `기록을 내보내는 중`. "기록 미완"은 이유가 아니다). 실행 패널에 `시작 · AI 에이전트 · …` 행을 더한다(ux 3절, `RunView::started_by()`). 계약 59 10절의 `hbs_record::started_by` 항목을 구현대로 고친다.
   - AIC-M2: 계약 59의 10절 의존 줄(Win32_Security_Authorization은 dev 의존, Win32_Security_Cryptography를 더함), 9절 「시험(구현 꾸러미 AIC-M)」의 손 기준 수(여섯)와 AIC-M2의 시험 다섯, 10절에 `reply`의 끝의 뜻(서버의 끝이 사라졌으면 `Ended(Closed)`, 그 밖의 쓰기 실패만 `Io`)을 맞춘다(`AIC-M2
eport.md`).
   - AIC-A: 대화는 `Peer::start_with_control`로 연다(조작 서버가 없으면 지식 서버만, 그 글은 AIC-A가 지었다). 옮긴 뒤 쓰이지 않는 `Peer::start`는 지운다(쓰지 않는 코드를 남기지 않는다). `import_test`는 사람의 가져오기와 같은 변환을 한 뒤, 그 카드가 수행 중일 때 `propose_new_file`(텍스트는 `Arc<TextDocument>`)을 부른다. 새 파일 제안의 분석과 수락은 AIC-A가 조립의 검토 길에 이미 넣었다(`NewFileProposed`, `Check::assess_at`, 덮지 않는 게시). 그 보고의 「계약과 다른 점, 남은 것」을 읽는다.
6. 이 꾸러미는 별도 검토가 붙는다(ADR 0026: 실행과 무장의 길, 벤치 실행 확인, 경로 규칙).

## 필독

- `AGENTS.md`(Rev 18)
- `docs/adr/0045-ai-agent-operates-the-app.md`
- `docs/interfaces/hbs_control_mcp.md` 전부
- `docs/interfaces/hbstudio.md`, `hbs_view_run.md`, `hbs_view_bench.md`, `hbs_view_dut.md`의 「AI 조작」 절, `hbs_assist.md`, `hbs_agent.md`
- `docs/spec/ux.md` 3절, 8.1절, 11절
- `fixtures/s10/control/` 전부
- `D:\hbstudio-wt\coord\packages\AIC-C\plan.md`(특히 「가용성 판단의 자리」, 「AIC-P」)
- `D:\hbstudio-wt\coord\packages\AIC-{W,S,M,V,R,A}\report.md`와 `AIC-M\review.md`
- `packages/FR/judgment.md`의 「AIC-C」~「AIC-A」 절

## 범위

`scope.txt`의 경로다.

## 수용 기준

plan.md 「AIC-P」의 수용 기준 1~9다(ACC-7.9~7.16). 덧붙여:

10. 판단 5의 시험들.
11. 새 시험마다 그것이 잡을 변이 하나를 보고에 적는다.
12. 시험은 실제 AI 에이전트, 실장비, GUI 띄우기를 쓰지 않는다(재생 ACP 상대, 시험이 띄우는 실제 `hbs_control_mcp.exe`, 재생 엔진이나 시뮬레이터). `%LOCALAPPDATA%\hbstudio`에 쓰지 않는다.
13. 트리에 `NotInThisStage`가 없다.

## 추측 금지

- 사람의 창(벤치 실행 확인)의 글과 키는 `hbs_view_bench.md`의 「AI 조작: 벤치 실행 확인」과 `ux.md` 8.1에서만 읽는다.
- 판단 함수를 나누다 사람의 명령의 동작이 바뀌어야 할 것 같으면 바꾸지 말고 보고한다.

## 보고

`D:\hbstudio-wt\coord\packages\AIC-P\report.md`
