# PKX 보고 (수정 회차 3, 판정 J121)
- rev: 23 | package: PKX | status: done
- branch: pkg/PKX | commit: 8f2556dbb5d48af41d9ab12a0c3ba87fd264c743 | gate: PASS

> 주도 세션이 옮김(요약). 앞 회차는 `report-1.md`, `report-2.md`, `report-3.md`. 이번 회차의 커밋은 9c0c0af3(코드·시험), 8f2556db(문서)다.

## 변경 요약
- **F1 (좁힘).** 새 `archive/held.rs`(Windows)가 준비 폴더의 손잡이다.
  - 폴더는 만든 바로 뒤에 링크를 따라가지 않고 잡는다(함께 쓰기는 읽기만).
  - 파일은 `create_new`부터 쓰기와 지우기를 막는다. 다 쓰면 다시 열어 정체와 바이트를 견준다.
  - 정리는 정체가 같을 때만 그 핸들로 지운다.
  - ADR 0060 「안고 가는 위험」을 다시 적었다: 만들기와 잡기 사이, 쓰는 도중의 접합점(재분석 지점 설정을 막는지는 확인하지 않음), 정리 전에 링크가 다시 바뀔 때, 두 설치가 같은 순간.
- **F2 (계약 고침).** `shown_name`: 제어·서식 문자는 `⟨U+001B⟩`, UTF-8이 아닌 바이트는 `⟨0xFF⟩`, `⟨`는 `⟨U+27E8⟩`로 보인다. 상한은 1024바이트이고, 넘으면 `…(잘림: 이름은 <n>바이트)`를 붙인다. `hbs_files.md`와 ADR 0060을 고쳤다. 시험은 제어 줄 한도 안에 드는 것을 본다.
- **F3 (고침).** 새 준비 폴더를 만들기 전에 `sweep`이 같은 부모의 `.hbs-archive-*`(링크가 아닌 폴더)를 지운다. 쓰는 중인 것은 손잡이가 지키므로 남는다. 이름이 겹치면 다음 번호를 쓴다(64번까지).
- **F4 (시험).** 거부 목록에 더했다: 끝 레코드 둘, `MultiDisk` 넷, `TooManyEntries` 둘, ZIP64 위치자와 덧붙임, 로컬 머리 다섯 칸, 서술자, 스트림 뒤 바이트, UTF-8이 아닌 이름. 새 시험 아홉(쓰기 실패 뒤 정리, Drop, 남은 폴더, 이름 표시, `hbs_cli`의 실패 뒤 정리)도 더했다.
- **F5 (고침).** `inflate-in-files`에 `flate2`, `zune_inflate`, `fdeflate`, `zlib_rs`를 더했다. 이름을 바꾼 의존은 gate가 보지 못한다. 그래서 `hbs_files` 시험 `no_other_manifest_declares_a_decompression_crate`가 모든 매니페스트를 읽어 거부한다. `tools/README.md`에 적었다.
- **F6 (고침).** 외부 속성 상위의 링크 모드는 만든 시스템과 상관없이 `Link`다.
- **J120 (고침).** 설계 16장의 팩 관리자 행과 S5-OD-13, 설계 README.

## gate 출력
```
[gate] PASS (core: inputs, toolchain, paths, format, links, vendor, layers, scans, dependencies, clippy, tests)
[test-gate] PASS (590 passed, 0 failed)
```
다섯째에 PASS였다. 앞의 넷은 다른 worktree의 부하로 `hbs_cli`의 시간 의존 시험(`shipped_templates_…`, `bench_run`, `aic_cli`)이 떨어졌다.

## 남은 것
- 쓰는 도중 접합점의 시험은 없다(도우미가 없다).
- 리드에게 요청: 이름을 바꾼 외부 의존을 gate가 보게 할지 정해 달라.

REPORT PKX 8f2556dbb5d48af41d9ab12a0c3ba87fd264c743 gate=PASS