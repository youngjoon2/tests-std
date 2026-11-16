# 요청: Zed 기준 참고서 (매니저 → reviewer-hbstudio-2, 2026-11-16)

사용자 지시(2026-11-16): "zed를 많이 참고해줘. 특히 appearance, 설정, AI 대화 관련해서는 필요한 부분 참고해서 가져가도 될 듯. 에디터를 따라하라는 건 아니야. 기능적으로 zed와 방향이 다르니까."

## 할 일

1. Zed의 appearance, 설정, AI 대화를 공개 자료로 조사해 hbstudio용 기준 참고서를 쓴다.
   - 과제 정의는 매니저가 쓰다 멈춘 스크립트에 그대로 있다. 그 안의 `COMMON`(배경, 라이선스 경계, 방법), `TOPICS`(세 주제의 조사 항목), 합성 지시(참고서의 구성 1~6과 conflicts, open_questions)를 따른다:
     `%USERPROFILE%\.claude\projects\D--hbstudio\0f60ca64-036c-4957-8a4c-4893d077fc71\workflows\scripts\zed-reference-wf_ec8da681-779.js`
   - 스크립트를 실행하지는 않는다. 과제 설명으로만 읽는다. 일을 어떻게 나눌지는 네가 정한다.
   - 핵심 주장은 출처에서 다시 확인하고, 확인하지 못한 것은 "미확인"으로 적는다.
2. 결과 파일: `D:\hbstudio-wt\coord\notes\zed-reference.md`. 끝에 "현재 문서와 충돌하는 곳"과 "사용자에게 여쭐 것"을 둔다.
3. 이어서 그 참고서를 반영하는 main 문서의 초안을 `D:\hbstudio-wt\coord\notes\zed-docs-draft\`에 파일별로 쓴다. main은 직접 고치지 않는다.
   - `adr-0009-zed-as-reference.md`: Zed를 기준으로 삼는 범위(appearance, 설정, AI 대화)와 라이선스 경계. 형식은 `docs\adr\README.md`를 따른다.
   - `ux-additions.md`: `docs\spec\ux.md`에 더하거나 바꿀 내용.
   - `settings-rule-change.md`: `docs\architecture\quality-rules.md` 2장과 `AGENTS.md` 3절의 "설정은 넷뿐"을 어떻게 고칠지. 원칙(불필요한 설정을 만들지 않는다)은 유지하고, Zed 방식에서 필요한 항목만 든다. 항목마다 근거를 적는다.

## 지킬 것

- 라이선스 경계: GPL인 Zed 크레이트의 소스 코드를 열지 않는다(GitHub에서도 로컬에서도). 읽어도 되는 것은 스크립트의 `COMMON`에 적혀 있다.
- 코드를 가져올지(GPL)는 사용자에게 여쭌 상태다(보드의 결정 대기 5번). 답이 오기 전에는 "모양, 구성, 동작만 따르고 코드는 직접 쓴다"를 전제로 쓴다.
- 구현 방법(타입, 함수)을 처방하지 않는다. 관찰되는 모양과 동작으로 적는다.
- 웹 요청에 이 프로젝트나 사용자의 이름, 경로를 넣지 않는다.
- 끝나면 매니저에게 한 줄로 알린다: `DONE zed-reference <결과 파일 경로>`.
