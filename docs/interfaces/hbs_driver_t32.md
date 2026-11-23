# hbs_driver_t32 · 계약 40

hbs-driver-t32는 사용자별로 지정한 절대 경로의 TRACE32 Remote API 라이브러리를 장비 통신 층을 통해 사용한다. 대상은 현재 빌드와 같은 비트 수의 DLL이다. 파일 검색이나 다른 DLL로의 대체가 없다. 로드 실패와 선택한 심벌 부재는 이유를 보인다. 바이너리를 배포하거나 실제 DLL을 시험에서 적재하지 않는다.

## ABI와 끝 상태

함수 반환 코드와 out 인자를 분리한다. T32_GetState의 반환이 0일 때만 상태 정수를 소비한다. 0은 디버그 시스템이 내려간 상태, 1은 bootstall, 2는 정지, 3은 실행이다. 다른 정수는 원문을 보존한다. T32_Break 성공만으로 정지를 확인하지 않는다. 새 T32_GetState가 정지를 답해야 한다. 설정·연결에는 T32_Config, T32_Init, T32_Attach, 종료에는 T32_Exit를 사용한다. 문서화된 주소 폭·접근 종류와 출력 버퍼의 크기를 검사한다. 사용자 문자열을 명령문으로 조립하지 않는다. [Lauterbach Remote API for C](https://www2.lauterbach.com/pdf/api_remote_c.pdf)

## 적합성

대역은 testkit에서 만든 x64 cdylib다. 제품 경로는 사용자가 택한 DLL을 받고 시험은 독립 산출물의 경로만 준다. [손 상태 표](../../fixtures/s5/debugger/state.lines)는 반환 코드, 호출 차례, 별도의 읽기를 고정한다. 기한·EOF 시험은 감독된 프로세스에서 수행한다. 블로킹 벤더 함수가 기한 안에 끝난다는 보장은 검증하지 못하면 선언하지 않는다. 검증되지 않은 symbols·flash 기능은 이유와 함께 거부한다. 실장비 미검증이다.
