# TOK 흔들리는 빌드 자리 자체 시험 (구현 에이전트, n1)

- worktree는 `D:\hbstudio-wt\n1`, 가지는 `pkg/TOK`, base는 `scope.txt`의 `base`다. `D:\hbstudio-wt\coord\packages\ONB\common.md`의 「지켜야 할 것」을 따른다.

## 문제
- gate 자체 시험의 `tokens-vanishing-slot-file-is-busy`가 이 PC에서 자주 실패한다.
- 실패 글은 `state: free ; wait: No build slot became free within 1 s. Holders: slot-1: being released`(때로 `state: busy`)다.
- 실패하는 곳: 기준 커밋(`65d7fee1`)과 오늘의 여러 worktree. 다른 꾸러미가 함께 빌드할 때 특히 잦다.
- 같은 실행의 C# 쪽 같은 사례 `helper-tokens-vanishing-slot-file-is-busy`는 통과한다.
- 이어받기 안내 3.4에 열린 줄로 있었다(J90).
- 이 실패 때문에 `tools\`를 고치는 꾸러미마다 「자체 시험 PASS」를 판정할 수 없다.

## 목표
1. **원인을 찾는다.** 둘 가운데 무엇이 틀렸는지 가르고, 근거(관찰, 재현 방법)를 보고에 적는다.
   - 시험이 틀렸는가: 시간에 기댄다, 다른 프로세스의 빌드 자리와 섞인다, 지울 대기(delete pending) 파일의 Windows 동작을 잘못 가정한다.
   - 빌드 자리 코드(`tools\lib\tokens.ps1`)가 틀렸는가: 「being released」 자리를 다루는 방식.
2. **고친다.** 제품 코드(빌드 자리)가 틀렸으면 코드를 고친다. 시험이 틀렸으면 시험을 고친다.
   - 고친 시험은 부하와 상관없이 결정적이다. 사건으로 촉발하고, sleep이나 짧은 고정 기한에 기대지 않는다(`AGENTS.md` 12절).
   - 시험이 보던 성질(사라지는 자리 파일이 바쁘면 그것을 기다리지 않고 알린다는 것)은 그대로 본다.
3. **확인.** 그 사례를 부하 아래에서 여러 번(예: 다른 빌드가 도는 동안 20번) 돌려 모두 통과하는 것을 보고에 적는다. 자체 시험 전체 PASS다.

## 하지 않는 것
- 빌드 자리의 수(2), 작업 수, 디스크 문턱을 바꾸지 않는다.
- 다른 시험을 고치지 않는다.

## 보고
- `AGENTS.md` 8절 형식이고, 보고 본문은 마지막 메시지로 낸다.
- 마지막 줄은 `REPORT TOK <커밋> gate=PASS|FAIL`이다.