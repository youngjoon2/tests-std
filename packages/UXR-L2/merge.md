# UXR-L2 main 합치기 (주도 세션, 2026-12-06)

- 까닭: 끝 42d1dabe를 main ee49ecb257d8344559c430c860529d77c1c47bbd 에 병합하면 `docs/interfaces/hbs_cli.md`가 충돌한다(P3-C2가 같은 문서 끝에 세션·아티팩트·비밀의 절을 넣었다). 주도 세션은 충돌을 손으로 풀지 않는다.
- 할 일: `D:\hbstudio-wt\g1`의 `pkg/UXR-L2`에 main `ee49ecb257d8344559c430c860529d77c1c47bbd`을 합친다(`git merge --no-ff ee49ecb257d8344559c430c860529d77c1c47bbd`). 충돌은 두 쪽의 뜻을 모두 살려 푼다. main에는 그 사이 E-1(gate의 네이티브 단계), P3-C2(3단계 계약 2), UXR-MAN(앱 폴더의 설명서, gate가 `crates/hbstudio/src/assembly_flow.rs`의 `MANUAL_IN_APP_FOLDER`와 `manual_in` 줄을 앵커로 읽음)이 들어왔다. 합친 트리에서 시험이 너의 언어 규칙과 어긋나면(새로 들어온 글의 금지 이형·합쇼체·옛 표지 등) 범위 안이면 고치고, 범위 밖이면 너의 시험 손 목록에 까닭과 함께 적는다. 핵심 gate를 다시 통과시킨다(범위 파일의 base는 이 main으로 옮겨 두었다).
- 커밋 메시지 `UXR-L2: merge main <짧은 해시>`(고친 것이 있으면 따로 커밋). 보고는 마지막 메시지에 충돌 파일과 푼 방법, 더 고친 것, gate 요약. 마지막 줄 `REPORT UXR-L2 <커밋> gate=PASS|FAIL`.
