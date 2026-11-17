# T055 r2 보고서 고치기 (매니저, 2026-11-17 14:5x)

`report-r2.md`의 185행과 198행(컴파일러 출력의 `-->`, `:::` 줄)에 사용자 프로필 아래의 cargo 캐시 경로가 들어 있다. 조율 폴더는 origin에 올라가므로 사용자 경로를 적지 않는다(`AGENTS.md` 3절).

- 그 두 줄에서 cargo git 캐시까지의 앞부분을 `<cargo git checkout>`으로 바꾼다. 예: `<cargo git checkout>\zed-…\e8bc16a\crates\gp…`.
- 보고서의 다른 곳에도 같은 종류의 경로가 있으면 같이 바꾼다.
- 코드, 커밋, 브랜치는 그대로 둔다. 보고서 파일만 고친다.
- 끝나면 창의 마지막 줄에 `REPORT T055 r2 ffab4b3b65677b143b9dc82ec1af5e29be51e8c0 gate=PASS`를 다시 출력한다.