/* 큰 캔버스(한도 4160×3520): 한도, 보이는 부분만 그리기, 붓질 속도, 확대, PNG 크기.  node bigcanvas.js */
const {chromium}=require('playwright');
const R=[];const ok=(id,c,msg)=>{R.push([id,!!c]);console.log((c?'PASS':'FAIL'),id,msg)};
(async()=>{const br=await chromium.launch();const p=await br.newPage({viewport:{width:1366,height:860}});
const errs=[];p.on('pageerror',e=>errs.push('PE '+e.message));p.on('console',m=>{if(m.type()==='error')errs.push(m.text())});
await p.goto('http://localhost:8765/web/');await p.waitForTimeout(1500);
const E=(f,a)=>p.evaluate(f,a);
// 한도: 창에 넘치게 적으면 4160×3520으로 잘라요
await p.click('#cvsBtn');await p.fill('#cvW','9999');await p.fill('#cvH','9999');
ok('K1',/→ 4160×3520/.test(await p.textContent('#cvInfo')),await p.textContent('#cvInfo'));
const t0=Date.now();await p.click('#cvGo');await p.waitForTimeout(300);
const s=await E(()=>({N,rect:ly.rect,nb:!!ly.nb,ed:edits.size}));
ok('K2',s.N===4160&&s.rect.w===4160&&s.rect.h===3520,'N=4160, 쓸 영역 4160×3520 ('+(Date.now()-t0)+'ms)');
ok('K3',s.nb&&s.ed<20000,'칠한 칸만 손본 칸으로 굳힘(변환 끔): '+s.ed+'칸');
// 화면 그리기: 보이는 부분만, 빠르게
const rt=await E(()=>{const t=performance.now();for(let k=0;k<5;k++)render();return(performance.now()-t)/5});
ok('K4',rt<30,'화면 한 번 그리기 '+rt.toFixed(1)+'ms');
const zm=await E(()=>zMax());ok('K5',zm>=120,'최대 확대 '+zm+'배(칸 하나가 32픽셀쯤)');
await E(()=>{setZoom(40);const v=$('vport');v.scrollLeft=(v.scrollWidth-v.clientWidth)/2;v.scrollTop=(v.scrollHeight-v.clientHeight)/2});await p.waitForTimeout(300);
const vr=await E(()=>{const c=$('lcdV');return{w:c.width,h:c.height,W,vis:visCells(N)}});
ok('K6',vr.w<=4096&&vr.W>20000&&vr.vis[2]-vr.vis[0]<200,'그림 캔버스는 보기 창 크기 '+vr.w+'×'+vr.h+', 보이는 칸 '+(vr.vis[2]-vr.vis[0])+'×'+(vr.vis[3]-vr.vis[1]));
// 붓질: 보이는 곳 가운데에 선 긋기
await E(()=>{setTool('pen');setCur([255,0,128,255]);brush.size=1});
const box=await p.$eval('#vport',v=>{const r=v.getBoundingClientRect();return[r.left+r.width/2,r.top+r.height/2]});
const cell0=await E(([x,y])=>{const l=lcd.getBoundingClientRect();return[Math.floor((x-l.left)/l.width*N),Math.floor((y-l.top)/l.height*N)]},box);
const t1=Date.now();await p.mouse.move(box[0],box[1]);await p.mouse.down();for(let k=1;k<=20;k++)await p.mouse.move(box[0]+k*8,box[1]+k*3);await p.mouse.up();await p.waitForTimeout(200);const st=Date.now()-t1;
const painted=await E(([x,y])=>{const q=(y*N+x)*4;return[fin[q],fin[q+1],fin[q+2],fin[q+3]]},cell0);
ok('K7',painted.join()==='255,0,128,255','붓질한 칸 색: '+painted+' (칸 '+cell0+')');
ok('K8',st<6000,'20번 움직인 붓질 '+st+'ms');
const p1=await E(([x,y])=>Array.from($('p1').getContext('2d').getImageData(x,y,1,1).data),cell0);ok('K9',p1.join()==='255,0,128,255','숨은 그림 캔버스도 갱신');
await p.screenshot({path:'/tmp/big-zoom.png'});
// 되돌리기
await E(()=>undoNow());await p.waitForTimeout(300);const und=await E(([x,y])=>fin[(y*N+x)*4+3],cell0);ok('K10',und===0,'되돌리기로 지워짐');
// 맞춤 보기
await E(()=>setZoom(1));await p.waitForTimeout(300);await p.screenshot({path:'/tmp/big-fit.png'});
// PNG 크기
const png=await E(async()=>{const b=await png1Blob();const d=await decodePNG(await b.arrayBuffer());return[d.w,d.h]});ok('K11',png[0]===4160&&png[1]===3520,'PNG 4160×3520: '+png);
// 저장·다시 열기
await E(()=>saveNow());await p.waitForTimeout(1500);await p.reload();await p.waitForTimeout(2500);
const s2=await E(()=>({N,rect:ly.rect,nb:!!ly.nb}));ok('K12',s2.N===4160&&s2.rect&&s2.rect.h===3520&&s2.nb,'새로고침 후 4160×3520 그대로');
// 넓은 면: 전체 채우기 → 붓질 여러 번 → 되돌리기, 저장·다시 열기(되돌리기 기록 포함)
await E(()=>setN(4160));await p.waitForTimeout(300);
const fl=await E(()=>{setTool('fill');setCur([20,120,200,255]);const t=performance.now();pushUndo();flood({x:4000,y:3000});commit();return[performance.now()-t,edits.size]});
ok('K14',fl[0]<6000&&fl[1]>14e6,'4160×3520 전체 채우기 '+Math.round(fl[0])+'ms, '+fl[1]+'칸');
const mem0=await E(()=>performance.memory.usedJSHeapSize/1e6);
await E(()=>{setTool('pen');for(let k=0;k<10;k++){pushUndo();setCell(100*N+100+k,[255,255,0,255]);commit()}});
const mem1=await E(()=>performance.memory.usedJSHeapSize/1e6);ok('K15',mem1-mem0<150,'붓질 10번(되돌리기 10개) 메모리 +'+Math.round(mem1-mem0)+'MB');
const ts=Date.now();await E(()=>saveNow());await p.waitForTimeout(500);await p.reload();await p.waitForTimeout(3000);
const s4=await E(()=>({N,ed:edits.size,u:undoSt.length,c:fin[(100*N+105)*4],b:fin[(3000*N+4000)*4+2]}));
ok('K16',s4.N===4160&&s4.ed===fl[1]&&s4.u>=11&&s4.c===255&&s4.b===200,'저장·다시 열기 후 칸·되돌리기 기록 그대로 '+JSON.stringify(s4)+' ('+(Date.now()-ts)+'ms)');
for(let k=0;k<11;k++)await E(()=>undoNow());await p.waitForTimeout(300);
const s5=await E(()=>({a:fin[(3000*N+4000)*4+3],c:fin[(100*N+105)*4+3]}));ok('K17',s5.a===0&&s5.c===0,'되돌리기 11번으로 채우기 전으로');
await E(()=>redoNow());await p.waitForTimeout(200);ok('K18',(await E(()=>fin[(3000*N+4000)*4+2]))===200,'다시 실행으로 채우기 복구');
// 작은 크기로 돌아가도 그대로
await E(()=>setN(32));await p.waitForTimeout(300);const s3=await E(()=>({N,c:finFilled}));ok('K13',s3.N===32&&s3.c>0,'32×32 그림 그대로 ('+s3.c+'칸)');
ok('E0',errs.length===0,'콘솔 에러 없음 '+errs.join(' | '));
await br.close();const f=R.filter(r=>!r[1]).length;console.log(`${R.length-f}/${R.length} 통과`);process.exit(f?1:0)})();
