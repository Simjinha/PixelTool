# UX 명세서 검수 테스트 (T01~T09)

```
cd tests/ux
python3 mkfx.py                 # fx/ 에 대체 테스트 이미지 생성 (PIL, numpy)
(cd ../.. && python3 -m http.server 8765 &)
mkdir -p out && node accept.js  # Playwright, 결과는 out/results.json
```

실제 캐릭터 `4835.png` 대신 같은 조건(1254×1254 투명 배경, 안티에일리어싱)의 `fx/char1254.png`를 만들어 써요.
