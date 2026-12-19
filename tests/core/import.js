/* 열기 창: 원본 크기로 열기 · 캔버스 크기 직접 지정.  node import.js (fx/ 이미지 + ../ux/fx/char1254.png) */
const {chromium}=require('playwright');const fs=require('fs');
const R=[];const ok=(id,c,msg)=>{R.push([id,!!c]);console.log((c?'PASS':'FAIL'),id,msg)};
(async()=>{const br=await chromium.launch();const p=await br.newPage({viewport:{width:1366,height:860}});
const errs=[];p.on('pageerror',e=>errs.push('PE '+e.message));p.on('console',m=>{if(m.type()==='error')errs.push(m.text())});
await p.goto('http://localhost:8765/web/');await p.waitForTimeout(1500);
const E=(f,a)=>p.evaluate(f,a);
async function feed(file){const [fc]=await Promise.all([p.waitForEvent('filechooser'),p.click('#openImg')]);await fc.setFiles(file);await p.waitForSelector('#imp:not([hidden])',{timeout:5000});await p.waitForTimeout(300)}
const go=async()=>{await p.click('#impGo');if(await p.isVisible('#imp'))await p.click('#impGo');await p.waitForTimeout(900)};
const st=()=>E(()=>({N,rect:ly.rect||null,lab:szL(N)}));
const srcPx=f=>{const {execSync}=require('child_process');return JSON.parse(execSync(`python3 -c "from PIL import Image;import json;im=Image.open('${f}').convert('RGBA');print(json.dumps([im.size,list(im.tobytes())]))"`).toString())};
// 1) 40×24 도트 → 기본 '원본 크기'
await feed('fx/sprite40x24.png');
const d1=await E(()=>({sz:imp.sz,mode:imp.mode,orig:$('impOrig').textContent,cn:$('impCN').textContent}));ok('I1',d1.sz==='orig'&&d1.mode==='keep'&&/40×24/.test(d1.orig),'작은 도트는 기본이 원본 크기 그대로: '+JSON.stringify(d1));
await go();let s=await st();ok('I2',s.N===40&&s.rect&&s.rect.w===40&&s.rect.h===24,'40×24 캔버스로 열림 '+JSON.stringify(s));
const [[w,h],raw]=srcPx('fx/sprite40x24.png');const same=await E(([raw,w,h])=>{let bad=0;for(let y=0;y<h;y++)for(let x=0;x<w;x++)for(let k=0;k<4;k++){const a=raw[(y*w+x)*4+k],b=fin[(y*N+x)*4+k];if(raw[(y*w+x)*4+3]===0&&b===0&&k<3)continue;if(a!==b)bad++}return bad},[raw,w,h]);ok('I3',same===0,'픽셀 1:1 그대로 (다른 값 '+same+')');
const png=await E(async()=>{const b=await png1Blob();const d=await decodePNG(await b.arrayBuffer());return[d.w,d.h]});ok('I4',png.join()==='40,24','PNG 저장도 40×24');
// 2) 3배로 키운 도트 → 원본 크기 = 40×24로 되돌림
await feed('fx/sprite40x24_x3.png');const d2=await E(()=>({of:imp.of,orig:$('impOrig').textContent}));ok('I5',d2.of===3&&/40×24/.test(d2.orig),'3배 도트 감지 → '+d2.orig);await go();s=await st();ok('I6',s.N===40&&s.rect.h===24,'3배 도트도 40×24로');
// 3) 직접 지정 64×48, 그대로(1:1), 아래 가운데
await feed('fx/sprite40x24.png');await E(()=>{document.querySelector('#impN [data-n="custom"]').click()});await p.fill('#impCW','64');await p.fill('#impCH','48');await p.click('#impAnc [data-x="1"][data-y="2"]');await p.waitForTimeout(200);
const cn=await p.textContent('#impCN');ok('I7',/64×48/.test(cn),'미리보기 '+cn);await go();s=await st();ok('I8',s.N===64&&s.rect&&s.rect.w===64&&s.rect.h===48,'64×48 캔버스 '+JSON.stringify(s));
const pos=await E(([raw,w,h])=>{let bad=0;const ox=12,oy=24;for(let y=0;y<h;y++)for(let x=0;x<w;x++){if(raw[(y*w+x)*4+3]!==fin[((y+oy)*N+x+ox)*4+3])bad++}return bad},[raw,w,h]);ok('I9',pos===0,'아래 가운데(12,24)에 1:1로 놓임');
// 4) 직접 지정 48×32, 도트로 변환 (큰 그림)
if(fs.existsSync('../ux/fx/char1254.png')){await feed('../ux/fx/char1254.png');await E(()=>{document.querySelector('#impMode [data-v="conv"]').click();document.querySelector('#impN [data-n="custom"]').click()});await p.fill('#impCW','48');await p.fill('#impCH','32');await p.waitForTimeout(300);
 await go();s=await st();const bb=await E(()=>{let x0=N,y0=N,x1=-1,y1=-1;for(let i=0;i<N*N;i++)if(fin[i*4+3]){const x=i%N,y=(i/N)|0;x0=Math.min(x0,x);x1=Math.max(x1,x);y0=Math.min(y0,y);y1=Math.max(y1,y)}return[x0,y0,x1,y1]});
 ok('I10',s.N===48&&s.rect.h===32&&bb[3]<32&&bb[2]<48&&bb[3]-bb[1]>=20,'48×32 안에 맞춰 변환 '+JSON.stringify(s)+' bbox '+bb)}
// 5) 지금 작업에 바꿔 넣기 + 원본 크기
await feed('fx/sprite40x24.png');await E(()=>{document.querySelector('#impDest [data-v="replace"]').click()});await go();s=await st();ok('I11',s.N===40&&s.rect&&s.rect.h===24,'지금 작업에 바꿔 넣기도 40×24 '+JSON.stringify(s));
// 6) 기본 크기는 그대로
await feed('fx/sprite40x24.png');await E(()=>{document.querySelector('#impMode [data-v="conv"]').click();document.querySelector('#impN [data-n="64"]').click()});await go();s=await st();ok('I12',s.N===64&&!s.rect,'64×64 변환은 예전처럼 '+JSON.stringify(s));
// 새로고침 유지
await E(()=>saveNow());await p.waitForTimeout(400);await p.reload();await p.waitForTimeout(1800);s=await st();ok('I13',s.N===64,'새로고침 후 '+JSON.stringify(s));
await feed('fx/sprite40x24.png');await p.waitForTimeout(200);await p.screenshot({path:'/tmp/imp.png'});
ok('E0',errs.length===0,'콘솔 에러 없음 '+errs.join(' | '));
await br.close();const f=R.filter(r=>!r[1]).length;console.log(`${R.length-f}/${R.length} pass`);process.exit(f?1:0)})();
