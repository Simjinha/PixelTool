/* Phase 2 검수: 벡터 픽셀 드로잉 + 벡터 파츠 애니메이션.  (cd ../.. && npx http-server -p 8765 -c-1 &) ; node phase2.js */
const {chromium}=require('playwright');
const R=[];const ok=(id,c,msg)=>{R.push([id,!!c]);console.log((c?'PASS':'FAIL'),id,msg)};
(async()=>{const br=await chromium.launch();const p=await br.newPage({viewport:{width:1366,height:860}});
const errs=[];p.on('pageerror',e=>errs.push('PE '+e.message));p.on('console',m=>{if(m.type()==='error')errs.push(m.text())});
await p.goto('http://localhost:8765/web/');await p.waitForTimeout(1500);
const E=(f,a)=>p.evaluate(f,a);
await E(()=>{document.querySelector('[data-tab="layers"]').click();lyOp(()=>{ly.bv=false});setTool('vpen')});
const at=(x,y)=>E(([x,y])=>{const r=lcd.getBoundingClientRect();return[r.left+x/N*r.width,r.top+y/N*r.height]},[x,y]);
const click=async(x,y)=>{const [a,b]=await at(x,y);await p.mouse.click(a,b)};
const drag=async(x0,y0,x1,y1)=>{const [a,b]=await at(x0,y0),[c,d]=await at(x1,y1);await p.mouse.move(a,b);await p.mouse.down();for(let k=1;k<=8;k++)await p.mouse.move(a+(c-a)*k/8,b+(d-b)*k/8);await p.mouse.up()};
const L=()=>E(()=>{const l=actL();return l&&{kind:l.kind,n:l.paths&&l.paths.length,pts:l.paths&&l.paths.map(p=>p.pts.length),cells:[...l.d.keys()],paths:JSON.stringify(l.paths)}});
// 연결성: 8-이웃 한 덩어리, ㄱ자 꺾임 없음
const check=cells=>E(c=>{const S=new Set(c),seen=new Set([c[0]]),st=[c[0]];while(st.length){const i=st.pop(),x=i%N,y=(i/N)|0;for(let dy=-1;dy<=1;dy++)for(let dx=-1;dx<=1;dx++){const j=(y+dy)*N+x+dx;if(S.has(j)&&!seen.has(j)){seen.add(j);st.push(j)}}}
 let L=0;for(const i of c){const x=i%N,y=(i/N)|0,h=S.has(i-1)||S.has(i+1),v=S.has(i-N)||S.has(i+N);if(h&&v&&!(S.has(i-1)&&S.has(i+1))&&!(S.has(i-N)&&S.has(i+N)))L++}return{one:seen.size===c.length,L}},cells);
await click(3.5,3.5);await click(20.5,12.5);await p.keyboard.press('Enter');
let l=await L();ok('V1',l.kind==='vector'&&l.n===1&&l.pts[0]===2,'벡터 레이어 자동 생성, 점 2개');
let ck=await check(l.cells);ok('V2',ck.one&&ck.L===0&&l.cells.length===18,`직선: 한 덩어리, ㄱ자 꺾임 ${ck.L}, ${l.cells.length}칸`);
// 곡선: 새 선을 끌어서
await drag(4.5,24.5,10.5,18.5);await drag(26.5,24.5,30.5,30.5);await p.keyboard.press('Enter');
l=await L();ck=await check(l.cells.filter(i=>Math.floor(i/32)>=16));ok('V3',l.n===2&&ck.one&&ck.L===0,`곡선: 끌어서 핸들, 한 덩어리, ㄱ자 꺾임 ${ck.L}`);
// 비파괴: 핸들 끌어서 곡률 바꾸기
const before=l.cells.join();await E(()=>{vSel={pi:1,k:0};render()});
const h=await E(()=>{const a=actL().paths[1].pts[0];return[a.x+a.out[0],a.y+a.out[1]]});await drag(h[0],h[1],h[0]+4,h[1]-6);
l=await L();ok('V4',l.cells.join()!==before&&l.pts[1]===2,'핸들 끌기로 곡률 수정(점 수 그대로)');
// 앵커 옮기기
await drag(20.5,12.5,24.5,8.5);l=await L();ok('V5',JSON.parse(l.paths)[0].pts[1].x===24.5,'앵커 옮기기');
// 회전·크기: 다시 찍기
const n0=(await L()).cells.length;
for(const r of [15,30,45,60,90,135]){await E(r=>{vSetXf(x=>({...x,rot:r}),false)},r);const c=await L();const k=await check(c.cells.filter(i=>{return true}));if(r===45)ok('V6',Math.abs(c.cells.length-n0)<=n0*.35,`회전 ${r}°: ${c.cells.length}칸 (원래 ${n0})`)}
await E(()=>{vSetXf(()=>({tx:0,ty:0,rot:0,s:100}),false)});
const orig=await L();await E(()=>{vSetXf(x=>({...x,rot:37,s:180}),false)});await E(()=>{vSetXf(()=>({tx:0,ty:0,rot:0,s:100}),false)});
ok('V7',(await L()).cells.join()===orig.cells.join(),'돌리고 키웠다 되돌려도 원래 픽셀 그대로(뭉개짐 없음)');
// 픽셀 도구 막기
await E(()=>setTool('pen'));const c0=(await L()).cells.length;await click(1.5,30.5);ok('V8',(await L()).cells.length===c0,'벡터 레이어에 연필 막힘');await E(()=>setTool('vpen'));
// 되돌리기
await E(()=>{vSetXf(x=>({...x,rot:30}),true)});const rotd=(await L()).cells.join();await E(()=>undoNow());ok('V9',(await L()).cells.join()===orig.cells.join()&&rotd!==orig.cells.join(),'되돌리기로 변형 전 픽셀');
// 닫힌 선 + 채우기
await click(8.5,26.5);await click(14.5,26.5);await click(11.5,30.5);await click(8.5,26.5);
l=await L();const P=JSON.parse(l.paths);ok('V10',P[2]&&P[2].closed,'첫 점 눌러 닫기');
await E(()=>{vSel={pi:2,k:0};renderVec(true);$('vpFill').click()});l=await L();ok('V11',l.cells.length>(await E(()=>0))&&(await E(()=>{const p=actL().paths[2];return !!p.fill})),'속 채우기');
// 저장 왕복
const rt=await E(()=>{const s=serLy(ly),d=deLy(JSON.parse(JSON.stringify(s))),l=d.L.find(x=>x.id===ly.act);return l.kind==='vector'&&JSON.stringify(l.paths)===JSON.stringify(actL().paths)});ok('V12',rt,'저장/불러오기 후 벡터 경로 유지');
// 동작 파츠
await E(()=>{lyOp(()=>{ly.bv=true;const l=actL();l.paths=[{id:'w',col:'#ff0000',w:1,closed:false,fill:null,pp:true,pts:[{x:2.5,y:12.5,in:[0,0],out:[0,0]},{x:8.5,y:12.5,in:[0,0],out:[0,0]}]}];vSync(l);l.vanim=true;l.vpart='armL'})});
const fa=await E(()=>{let a=0,b=0;for(let i=3;i<fin.length;i+=4){if(fin[i])a++;if(finA[i])b++}return[a,b]});ok('A1',fa[1]<fa[0],`골격용 그림(finA)에서 벡터 파츠 빠짐 ${fa}`);
await E(()=>{setMode('anim');pause();anim='walk';fi=0;refreshAnim()});await p.waitForTimeout(300);
ok('A2',await p.isVisible('#vaBox'),'동작 공간에 벡터 파츠 패널');
await E(()=>{fi=0;vaSet('rot',0);vaPushed=false;fi=2;vaSet('rot',40);vaPushed=false});
const vx=await E(()=>curA().frames.map(f=>f.vx&&f.vx[vaId]));ok('A3',vx[1]&&vx[1].auto&&Math.abs(vx[1].rot-20)<.01&&vx[3].rot===40,'키 사이 자동 채우기: 2번 장 '+JSON.stringify(vx[1]));
const diff=await E(()=>{const a=composite(curA().frames[0]).px,b=composite(curA().frames[2]).px;let n=0;for(let i=0;i<a.length;i+=4)if(a[i]!==b[i]||a[i+3]!==b[i+3])n++;return n});ok('A4',diff>0,'장마다 벡터 파츠가 다르게 찍힘 ('+diff+'칸 차이)');
await E(()=>{pushA();undoAnim&&undoAnim()});
await p.screenshot({path:'/tmp/p2-anim.png'});
await E(()=>{setMode('convert');setTool('vpen');vSel={pi:0,k:0};render()});await p.waitForTimeout(200);await p.screenshot({path:'/tmp/p2-draw.png'});
// 굽기
await E(()=>$('vecBake').click());ok('V13',!(await E(()=>actL().kind)),'픽셀로 굽기');
ok('E0',errs.length===0,'콘솔 에러 없음 '+errs.join(' | '));
await br.close();const f=R.filter(r=>!r[1]).length;console.log(`${R.length-f}/${R.length} pass`);process.exit(f?1:0)})();
