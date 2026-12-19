/* 캔버스 크기 자유롭게: 가로·세로 다른 크기, 기준점, 덮어쓰기 확인, 저장·되돌리기·내보내기.  node canvas.js */
const {chromium}=require('playwright');
const R=[];const ok=(id,c,msg)=>{R.push([id,!!c]);console.log((c?'PASS':'FAIL'),id,msg)};
(async()=>{const br=await chromium.launch();const p=await br.newPage({viewport:{width:1366,height:860}});
const errs=[];p.on('pageerror',e=>errs.push('PE '+e.message));p.on('console',m=>{if(m.type()==='error')errs.push(m.text())});
await p.goto('http://localhost:8765/web/');await p.waitForTimeout(1500);
const E=(f,a)=>p.evaluate(f,a);
const cnt=()=>E(()=>{let k=0;for(let i=3;i<fin.length;i+=4)if(fin[i])k++;return k});
const f32=await E(()=>Array.from(fin));const n32=await cnt();
// 48×32, 기준점 가운데 위
await p.click('#cvsBtn');ok('C1',await p.isVisible('#cvs'),'크기… 버튼으로 캔버스 크기 창');
await p.fill('#cvW','48');await p.fill('#cvH','32');await p.click('#cvAnc [data-x="1"][data-y="0"]');
ok('C2',/32×32 → 48×32/.test(await p.textContent('#cvInfo')),await p.textContent('#cvInfo'));await p.click('#cvGo');await p.waitForTimeout(400);
const s1=await E(()=>({N,rect:ly.rect,sizes:SIZES.slice(),lab:[...$('resSeg').children].map(b=>b.textContent).join(',')}));
ok('C3',s1.N===48&&s1.rect.w===48&&s1.rect.h===32&&s1.sizes.includes(48),'N=48, 쓸 영역 48×32, 크기 줄: '+s1.lab);
ok('C4',await cnt()===n32,'그림 칸 수 그대로(늘이지 않음): '+await cnt()+' / '+n32);
const same=await E(f=>{let bad=0;for(let y=0;y<32;y++)for(let x=0;x<32;x++){const a=(y*32+x)*4,b=(y*48+x+8)*4;for(let k=0;k<4;k++)if(f[a+k]!==fin[b+k])bad++}return bad},f32);ok('C5',same===0,'가운데 기준으로 8칸 오른쪽에 그대로 옮김');
const out=await E(()=>{let k=0;for(let i=0;i<N*N;i++)if(((i/N)|0)>=32&&fin[i*4+3])k++;return k});ok('C6',out===0,'쓸 영역 바깥은 비어 있음');
await E(()=>{setTool('pen');setCur([255,0,255,255])});const [cx,cy]=await E(()=>{const r=lcd.getBoundingClientRect();return[r.left+10.5/N*r.width,r.top+40.5/N*r.height]});await p.mouse.click(cx,cy);
ok('C7',(await E(()=>edits.get(40*48+10)))?.[0]!==255,'바깥에는 칠해지지 않음');
const png=await E(async()=>{const b=await png1Blob();const d=await decodePNG(await b.arrayBuffer());return[d.w,d.h]});ok('C8',png[0]===48&&png[1]===32,'PNG 저장 48×32: '+png);
const cv=await E(()=>{const c=pngCanvas(4);return[c.width,c.height]});ok('C9',cv[0]===192&&cv[1]===128,'4배 PNG 192×128');
// 원래 32 그림은 그대로
await E(()=>setN(32));await p.waitForTimeout(300);ok('C10',(await E(()=>Array.from(fin))).join()===f32.join(),'32×32 그림은 그대로 남음');
// 같은 N에서 줄이기 + 되돌리기
await p.click('#cvsBtn');await p.fill('#cvW','32');await p.fill('#cvH','20');await p.click('#cvAnc [data-x="1"][data-y="2"]');await p.click('#cvGo');await p.waitForTimeout(300);
const s2=await E(()=>({N,rect:ly.rect}));ok('C11',s2.N===32&&s2.rect.h===20,'같은 크기 칸에서 32×20');
await E(()=>undoNow());await p.waitForTimeout(200);ok('C12',!(await E(()=>ly.rect)),'되돌리기로 32×32');
// 덮어쓰기 확인: 48 칸에 그림이 있으니 48로 가려면 체크 필요
await p.click('#cvsBtn');await p.fill('#cvW','40');await p.fill('#cvH','48');await E(()=>cvsSync());ok('C13',await p.isVisible('#cvWarn')&&await p.isDisabled('#cvGo'),'이미 그림이 있는 크기면 덮어쓰기 확인');
await p.check('#cvOver');ok('C14',!(await p.isDisabled('#cvGo')),'체크하면 바꾸기 가능');await p.click('#cvs [data-close]');
// 저장·다시 열기
await E(()=>setN(48));await E(()=>saveNow());await p.waitForTimeout(500);await p.reload();await p.waitForTimeout(1800);
const s3=await E(()=>({N,rect:ly.rect,sizes:SIZES.slice()}));ok('C15',s3.N===48&&s3.rect&&s3.rect.h===32&&s3.sizes.includes(48),'새로고침 후 48×32 그대로 '+JSON.stringify(s3));
// 작업 공간 보드
await p.click('#spaceBtn');await p.waitForTimeout(300);const bs=await E(()=>{const b=space.boards[0];return boardSize(b)});ok('C16',bs[0]===48&&bs[1]===32,'작업 공간 보드도 48×32');await E(()=>wsClose());
// 동작 공간이 깨지지 않음
await E(()=>setMode('anim'));await p.waitForTimeout(300);await E(()=>setMode('convert'));
await p.screenshot({path:'/tmp/cv.png'});
ok('E0',errs.length===0,'콘솔 에러 없음 '+errs.join(' | '));
await br.close();const f=R.filter(r=>!r[1]).length;console.log(`${R.length-f}/${R.length} pass`);process.exit(f?1:0)})();
