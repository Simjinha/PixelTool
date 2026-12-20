# 핵심 기능 검수 (Phase 1 · 2 · 3)

```
(cd ../.. && npx http-server -p 8765 -c-1 &)
node phase1.js   # 모디파이어 · 휴 시프트
node phase2.js   # 벡터 드로잉 · 벡터 파츠 애니메이션
node phase3.js   # 작업 공간 · 슬라이스 내보내기 · 타일 빌더 (PIL 필요)
node canvas.js   # 캔버스 크기 자유롭게
node import.js   # 열기 창 원본 크기 · 직접 지정
node bones.js    # 애니메이션 고개 · 몸통 기울이기
node alayers.js  # 애니메이션 레이어
node atools.js   # 애니메이션 화면 그리기 도구 12가지
node asave.js    # 동작별 저장 (PIL 필요)
node dscale.js   # 도트 크기 자유롭게 · 도트 → 벡터
node vtools.js   # 벡터 붓 · 선 고르기 · 도형 · 속성 줄
node wline.js    # 마술봉: 선은 선 전체 (대각선·비슷한 색)
node bigcanvas.js # 큰 캔버스 4160×3520: 한도 · 보이는 부분만 그리기 · 붓질 · 확대
```
