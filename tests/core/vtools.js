/* 벡터 붓 · 선 고르기 · 도형 · 속성 줄 검수.  (cd ../.. && npx http-server -p 8765 -c-1 &) ; node vtools.js */
const {chromium}=require('playwright');
const R=[];const ok=(id,c,msg)=>{R.push([id,!!c]);console.log((c?'PASS':'FAIL'),id,msg)};
(async()=>{const br=await chromium.launch();const p=await br.newPage({viewport:{width:1366,height:860}});
const errs=[];p.on('pageerror',e=>errs.push('PE '+e.message));p.on('console',m=>{if(m.type()==='error')errs.push(m.text())});
await p.goto('http://localhost:8765/web/');await p.waitForTimeout(1500);
const E=(f,a)=>p.evaluate(f,a);
await E(()=>{document.querySelector('[data-tab="layers"]').click();lyOp(()=>{ly.bv=false});vecW=1;vecSnap=true;vtFill=false});
const tool=async t=>{await E(t=>setTool(t),t);await p.waitForTimeout(150)};
const at=(x,y)=>E(([x,y])=>{const r=lcd.getBoundingClientRect();return[r.left+x/N*r.width,r.top+y/N*r.height]},[x,y]);
const drag=async(pts,o={})=>{const P=[];for(const [x,y] of pts)P.push(await at(x,y));if(o.shift)await p.keyboard.down('Shift');await p.mouse.move(...P[0]);await p.mouse.down();for(let i=1;i<P.length;i++){const [a,b]=P[i-1],[c,d]=P[i];for(let k=1;k<=6;k++)await p.mouse.move(a+(c-a)*k/6,b+(d-b)*k/6)}await p.mouse.up();if(o.shift)await p.keyboard.up('Shift')};
const L=()=>E(()=>{const l=actL();return l&&l.kind==='vector'?{n:l.paths.length,paths:l.paths,cells:l.d.size}:null});
// 1 벡터 붓: 출렁이는 자취 → 점 몇 개
await tool('vbrush');const wave=[];for(let i=0;i<=40;i++)wave.push([3+i*0.6,10+Math.sin(i/5)*4]);await drag(wave);
let v=await L();ok('B1',v&&v.n===1&&v.paths[0].pts.length<=10&&v.paths[0].pts.length>=3,`붓 자취 41점 → 점 ${v&&v.paths[0].pts.length}개, 벡터 레이어 자동 생성`);
ok('B2',v&&v.paths[0].pts.some(a=>a.in[0]||a.in[1]),'점마다 매끈한 곡선 핸들');
const conn=await E(()=>{const S=new Set(actL().d.keys()),c=[...S],seen=new Set([c[0]]),st=[c[0]];while(st.length){const i=st.pop(),x=i%N,y=(i/N)|0;for(let dy=-1;dy<=1;dy++)for(let dx=-1;dx<=1;dx++){const j=(y+dy)*N+x+dx;if(S.has(j)&&!seen.has(j)){seen.add(j);st.push(j)}}}return seen.size===c.length});ok('B3',conn,'찍힌 선이 끊기지 않아요');
// 닫힌 자취
const circ=[];for(let i=0;i<=36;i++)circ.push([20+Math.cos(i/36*6.283)*5,22+Math.sin(i/36*6.283)*5]);await drag(circ);v=await L();ok('B4',v.n===2&&v.paths[1].closed,'처음 자리로 돌아오면 닫혀요');
// 4 도형
await tool('vshape');await E(()=>{vtShape='rect';vtFill=true;setCur([0,0,0]);setCur2([0,180,255])});await drag([[2,24],[9,30]]);v=await L();
ok('S1',v.n===3&&v.paths[2].pts.length===4&&v.paths[2].closed&&v.paths[2].fill==='#00b4ff','사각형(채우기=보조색)');
await E(()=>{vtShape='ell';vtFill=false});await drag([[12,24],[18,28]],{shift:true});v=await L();const e=v.paths[3];
ok('S2',e.pts.length===4&&e.closed&&Math.abs((e.pts[1].x-e.pts[3].x)-(e.pts[2].y-e.pts[0].y))<.01,'Shift 원은 정원');
await E(()=>{vtShape='line'});await drag([[24,4],[30,7]],{shift:true});v=await L();const ln=v.paths[4];ok('S3',ln.pts.length===2&&!ln.closed&&Math.abs(Math.abs(ln.pts[1].x-ln.pts[0].x)-Math.abs(ln.pts[1].y-ln.pts[0].y))<1.01,'Shift 직선은 45°');
// 2 선 고르기
await tool('vsel');const c0=await E(()=>actL().paths[2].pts.map(a=>a.x+','+a.y).join());
await drag([[5,27],[8,29]]);let c1=await E(()=>actL().paths[2].pts.map(a=>a.x+','+a.y).join());ok('G1',c1!==c0&&await E(()=>vPick.has(2)&&vPick.size===1),'사각형 안을 눌러 고르고 끌어 옮겨요');
ok('G2',await E(()=>{const p=actL().paths[2].pts;return p[0].x===5.5&&p[0].y===26.5}),'칸 단위로 3칸·2칸 옮김');
await E(()=>undoNow());ok('G3',(await E(()=>actL().paths[2].pts.map(a=>a.x+','+a.y).join()))===c0,'되돌리기');
// 모서리로 키우기
const h=await E(()=>{vPick=new Set([2]);render();const b=vtBox(actL(),[2]);return[b.x1,b.y1,b.x0,b.y0]});await drag([[h[0],h[1]],[h[0]+4,h[1]]],{shift:true});
const sz=await E(()=>{const b=vtBox(actL(),[2]);return[b.x1-b.x0,b.y1-b.y0]});ok('G4',sz[0]>(h[0]-h[2])+3&&Math.abs(sz[0]/sz[1]-(h[0]-h[2])/(h[1]-h[3]))<.15,'Shift 모서리 끌기 = 비율 유지 크기 '+sz.map(v=>v.toFixed(1)).join('×'));
// 돌리기
const r0=await E(()=>{const b=vtBox(actL(),[2]),H=vtHandles(b);return{H:H.rot,c:[(b.x0+b.x1)/2,(b.y0+b.y1)/2]}});
await drag([[r0.H[0],r0.H[1]],[r0.c[0]+8,r0.c[1]]],{shift:true});const ang=await E(()=>{const p=actL().paths[2].pts;return Math.round(Math.atan2(p[1].y-p[0].y,p[1].x-p[0].x)*180/Math.PI)});ok('G5',Math.abs(Math.abs(ang)-90)<=1,'위 손잡이로 90° 돌리기: '+ang+'°');
// 상자 끌어 여러 개 고르기
await drag([[0.3,0.3],[31.7,15]]);ok('G6',await E(()=>vPick.has(0)&&vPick.has(4)&&!vPick.has(2)),'빈 곳을 끌어 상자 안 선 고르기: '+await E(()=>[...vPick].join()));
// Shift 클릭 더하기, Delete, 복제
const n0=(await L()).n;await p.keyboard.press('Control+d');ok('G7',(await L()).n===n0+2,'Ctrl+D 복제 2개');await p.keyboard.press('Delete');ok('G8',(await L()).n===n0,'Delete 지우기');
await p.keyboard.press('Control+a');ok('G9',await E(()=>vPick.size===actL().paths.length),'Ctrl+A 모두');await p.keyboard.press('Escape');
// 3 속성 줄: 고른 선에만
await E(()=>{vPick=new Set([1]);renderVec(true);render()});await p.click('#vecW [data-v="3"]');v=await L();ok('P1',v.paths[1].w===3&&v.paths[0].w===1,'두께 3은 고른 선에만');
await p.check('#vtFill');v=await L();ok('P2',!!v.paths[1].fill&&v.paths[1].closed,'채우기 켜기');
await p.click('#vecW [data-v="0"]');v=await L();ok('P3',v.paths[1].w===0&&v.paths[1].fill,'두께 없음 = 채우기만');
await E(()=>setCur([200,0,0]));v=await L();ok('P4',v.paths[1].col==='#c80000'&&v.paths[0].col!=='#c80000','주색을 고르면 고른 선 색이 바뀌어요');
await p.click('#vtFront');v=await L();ok('P5',await E(()=>vPick.has(actL().paths.length-1))&&v.paths[v.n-1].col==='#c80000','맨 앞으로');
// 고른 선만 점 표시 (vpen)
await tool('vpen');const shown=await E(()=>{let n=0;const f=lx.fillRect;lx.fillRect=function(...a){n++;return f.apply(this,a)};vSel={pi:0,k:0};render();const n1=n;n=0;vSel=null;render();lx.fillRect=f;return[n1,n]});
ok('P6',shown[0]>shown[1],'벡터 펜: 고른 선만 점이 보여요 ('+shown.join(' vs ')+' 칠하기)');
// 4 이어 고르기: 맞닿은 선이 같이 골라져요
await tool('vsel');await E(()=>{vNewLayer();const A=(x,y)=>({x,y,in:[0,0],out:[0,0]}),P=(pts,o={})=>({id:'t'+Math.random(),pts:pts.map(q=>A(...q)),closed:false,col:'#000000',w:1,...o});
 vMut(Q=>{Q.length=0;Q.push(P([[3,3],[10,3]]),P([[10,3],[10,10]]),P([[10.4,10.4],[14,14]]),P([[20,3],[27,3]]),P([[18,18],[28,18],[28,28],[18,28]],{closed:true,fill:'#ffcc00'}),P([[23,23]]));},true,'t');vPick=new Set();render();renderVec(true)});
await p.waitForTimeout(200);const clickAt=async(x,y,mod)=>{if(mod)await p.keyboard.down(mod);await p.mouse.click(...await at(x,y));if(mod)await p.keyboard.up(mod);await p.waitForTimeout(60)};
const pk=()=>E(()=>[...vPick].sort((a,b)=>a-b).join());
await clickAt(6,3);ok('K1',await pk()==='0,1,2','선 하나 누르면 끝이 이어진·붙은 선까지 같이: '+await pk());
await clickAt(24,3);ok('K2',await pk()==='3','떨어진 선은 안 따라와요: '+await pk());
await clickAt(6,3,'Alt');ok('K3',await pk()==='0','Alt+클릭은 그 선만: '+await pk());
await clickAt(20,20);ok('K4',await pk()==='4,5','채운 모양 안에 든 점도 같이: '+await pk());
await clickAt(24,3,'Shift');ok('K5',await pk()==='3,4,5','Shift는 무리째 더하기: '+await pk());
await E(()=>{$('vtLinkL').hidden||$('vtLink').click()});await clickAt(6,3);ok('K6',await pk()==='0'&&await E(()=>!$('vtLinkL').hidden),'끄면 하나만: '+await pk());await E(()=>$('vtLink').click());
await p.keyboard.press('Escape');await clickAt(6,3);await drag([[6,3],[6,5]]);const k7=await E(()=>{const P=actL().paths;return[P[0].pts[0].y,P[2].pts[1].y,P[3].pts[0].y,[...vPick].join()]});ok('K7',k7[0]===5&&k7[1]===16&&k7[2]===3,'무리째 끌어 옮기기 '+k7.join(' '));
await E(()=>{vPick=new Set([0,1,2]);render()});await p.waitForTimeout(150);await p.screenshot({path:'/tmp/vlink.png'});
// 점 그림 → 벡터(따라 그리기)로 만든 조각들: 한 번 누르면 붙은 조각 모두
const tr=await E(()=>{vNewLayer();const M=new Uint8Array(N*N),A=new Uint8ClampedArray(N*N*4),put=(x,y,c)=>{const i=y*N+x;A.set([...c,255],i*4);M[i]=1};
 for(let y=2;y<8;y++)for(let x=2;x<8;x++)put(x,y,(x===2||y===2||x===7||y===7)?[0,0,0]:[255,200,0]);put(4,4,[255,255,255]);for(let y=12;y<15;y++)for(let x=12;x<15;x++)put(x,y,[0,0,255]);
 const paths=dtTrace(A,M,false);vMut(Q=>{Q.length=0;Q.push(...paths)},true,'t');render();return paths.length});
await clickAt(2.5,4.5);ok('K8',tr===4&&await E(()=>vPick.size===3),`따라 그린 조각 ${tr}개 중 붙은 ${await E(()=>vPick.size)}개를 한 번에`);
await p.waitForTimeout(100);await E(()=>{setTool('vsel');vPick=new Set([2]);renderVec(true);render()});await p.waitForTimeout(200);await p.screenshot({path:'/tmp/vtools.png'});
ok('Z',!errs.length,'오류 없음 '+errs.join(' | '));
console.log(`\n${R.filter(r=>r[1]).length}/${R.length} 통과`);await br.close()})();
