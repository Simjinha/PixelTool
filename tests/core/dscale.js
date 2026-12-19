/* 도트 크기 자유롭게 · 도트 → 벡터 검수.  (cd ../.. && npx http-server -p 8765 -c-1 &) ; node dscale.js */
const {chromium}=require('playwright');
const R=[];const ok=(id,c,msg)=>{R.push([id,!!c]);console.log((c?'PASS':'FAIL'),id,msg)};
(async()=>{const br=await chromium.launch();const p=await br.newPage({viewport:{width:1366,height:860}});
const errs=[];p.on('pageerror',e=>errs.push('PE '+e.message));p.on('console',m=>{if(m.type()==='error')errs.push(m.text())});
await p.goto('http://localhost:8765/web/');await p.waitForTimeout(1500);
const E=(f,a)=>p.evaluate(f,a);
const finKey=()=>E(()=>{commit();return Array.from(fin).join()});
// 시험 그림: 새 레이어에 8×8 상자(테두리 검정, 안 빨강, 가운데 2×2 구멍)
await E(()=>{document.querySelector('[data-tab="layers"]').click();lyOp(()=>{ly.bv=false;const id=newLid();ly.L.push({id,name:'T',vis:true,d:new Map()});ly.act=id});
 const L=actL();for(let y=4;y<12;y++)for(let x=4;x<12;x++){if(x>=7&&x<=8&&y>=7&&y<=8)continue;const edge=x===4||x===11||y===4||y===11;L.d.set(y*N+x,edge?[20,20,30,255]:[220,40,40,255])}commit()});
const base=await finKey();
const cells=()=>E(()=>{const L=actL(),o={};for(const [i,c] of L.d)o[i]=c.slice(0,3).join();return o});
// 200% (고른 곳)
await E(()=>{sel=rectSel(4,4,8,8);openDsz('sel')});ok('D1',await E(()=>!$('dsz').hidden&&dz&&dz.box.w===8),'크기 창이 열려요 (고른 곳 8×8)');
await p.click('#dszPre [data-p="200"]');let c=await cells();let n=Object.keys(c).length;
ok('D2',n===(64-4)*4,'200% → 16×16, 칸 '+n+'개 (구멍 2×2 → 4×4)');
const at=(x,y)=>c[y*32+x];ok('D3',at(0,0)==='20,20,30'&&at(1,1)==='20,20,30'&&at(2,2)==='220,40,40'&&at(6,6)===undefined&&at(9,9)===undefined&&at(10,10)==='220,40,40'&&at(15,15)==='20,20,30'&&at(16,16)===undefined,'같은 가운데 기준 0~15칸, 테두리 2칸 두께, 구멍 4×4');
await p.click('#dszCancel');ok('D4',await finKey()===base&&await E(()=>$('dsz').hidden),'취소하면 그대로');
// 50% + 선 살리기
await E(()=>{sel=rectSel(4,4,8,8);openDsz('sel')});await p.click('#dszPre [data-p="50"]');c=await cells();
const ring=[[6,6],[7,6],[8,6],[9,6],[6,9],[9,9],[6,7],[6,8],[9,7],[9,8]].filter(([x,y])=>c[y*32+x]==='20,20,30').length;
ok('D5',Object.keys(c).length<=16&&ring>=10,`50% → 4×4 가운데 자리, 테두리 살아 있음 (검정 ${ring}/12 둘레 칸 중 10 확인): `+Object.keys(c).length+'칸');
await p.click('#dszOk');ok('D6',await finKey()!==base,'적용');await E(()=>undoNow());ok('D7',await finKey()===base,'되돌리기로 원래대로');
// 가로·세로 직접, 비율 풀기
await E(()=>{sel=rectSel(4,4,8,8);openDsz('sel');$('dszLock').checked=false});await p.fill('#dszW','12');await p.fill('#dszH','6');
const bb=await E(()=>{let x0=N,y0=N,x1=-1,y1=-1;for(const i of actL().d.keys()){const x=i%N,y=(i/N)|0;x0=Math.min(x0,x);x1=Math.max(x1,x);y0=Math.min(y0,y);y1=Math.max(y1,y)}return[x1-x0+1,y1-y0+1]});
ok('D8',bb.join()==='12,6','가로 12 · 세로 6 직접 지정 → '+bb.join('×'));await p.click('#dszCancel');
// 모든 레이어: 두 레이어가 같이
await E(()=>{lyOp(()=>{const id=newLid();ly.L.push({id,name:'T2',vis:true,d:new Map([[12*N+12,[0,0,255,255]]])})});sel=null;openDsz('all')});await p.click('#dszPre [data-p="200"]');
const two=await E(()=>ly.L.filter(l=>l.name==='T'||l.name==='T2').map(l=>l.d.size));ok('D9',two[0]>200&&two[1]===4,'모든 레이어 200% (같은 상자 기준, 캔버스 밖은 잘림): '+two.join(','));await p.click('#dszCancel');
await E(()=>{undoNow();const l=ly.L.find(l=>l.name==='T');ly.act=l.id;render()});
// 도트 → 벡터 (모양 그대로): 합성 결과가 똑같아야
ok('D10',await finKey()===base,'시험 그림 원래대로');
await E(()=>{sel=null;vecFromPx(false)});
let v=await E(()=>{const L=actL();return{k:L.kind,n:L.paths.length,holes:L.paths.filter(p=>p.holes).length,src:ly.L.find(l=>l.name==='T').d.size}});
ok('D11',v.k==='vector'&&v.n===2&&v.holes===2&&v.src===0,'벡터 레이어 (덩어리 2개, 각각 구멍 1개), 원래 칸은 비움: '+JSON.stringify(v));
ok('D12',await finKey()===base,'모양 그대로: 찍은 결과가 원래 도트와 똑같아요');
await E(()=>{vSetXf(x=>({...x,s:200}),true)});const big=await E(()=>actL().d.size);ok('D13',big>=200,'벡터라서 200%로 키워도 채워져요: '+big+'칸');await E(()=>{undoNow();undoNow()});ok('D14',await finKey()===base,'되돌리기 두 번 → 원래 도트');
// 캐릭터 전체(바탕)를 벡터로 — 정확한지
await E(()=>{const t=ly.L.find(l=>l.name==='T');lyOp(()=>{ly.L.splice(ly.L.indexOf(t),1);ly.bv=true;ly.act='base'})});const b2=await finKey();
await E(()=>vecFromPx(false));const n2=await E(()=>actL().paths.length);ok('D15',await finKey()===b2,`캐릭터 전체 벡터로(선 ${n2}개) → 똑같이 찍혀요`);
await E(()=>undoNow());await E(()=>{sel=rectSel(8,4,16,10);vecFromPx(true)});v=await E(()=>{const L=actL();return{n:L.paths.length,pts:L.paths.reduce((a,p)=>a+p.pts.length,0)}});
const exactPts=await E(()=>{undoNow();sel=rectSel(8,4,16,10);vecFromPx(false);const L=actL();const n=L.paths.reduce((a,p)=>a+p.pts.length,0);undoNow();return n});
ok('D16',v.pts<exactPts,`매끈하게: 점 ${exactPts} → ${v.pts}`);
// 애니메이션
await E(()=>{setMode('anim');pause();ensureRig();anim='idle';fi=0;refreshAnim();alAdd(false);const A=new Uint8ClampedArray(N*N*4);for(let y=2;y<6;y++)for(let x=2;x<6;x++)A.set([0,200,0,255],(y*N+x)*4);apPut(curF(),alCur(),A);asel={x:2,y:2,w:4,h:4,m:new Uint8Array(16).fill(1)};setATool('sel')});await p.waitForTimeout(200);
await p.click('#aScale');await p.click('#dszPre [data-p="200"]');await p.click('#dszOk');
v=await E(()=>Object.keys(curF().ly[alCur().id].d).length);ok('D17',v===64,'애니메이션 고른 곳 200% → '+v+'칸');
await E(()=>undoNow());v=await E(()=>Object.keys(curF().ly[alCur().id].d).length);ok('D18',v===16,'되돌리기 '+v);
await E(()=>{asel={x:2,y:2,w:4,h:4,m:new Uint8Array(16).fill(1)};syncCtx()});await p.click('#aVec');
v=await E(()=>{const l=alCur(),pd=curF().ly[l.id];const B=buildFrame(curF()).px;return{k:l.kind,n:pd.paths.length,c:[...B.slice((3*N+3)*4,(3*N+3)*4+4)].join()}});ok('D19',v.k==='vector'&&v.n===1&&v.c==='0,200,0,255','애니메이션 고른 곳 → 벡터 레이어(이 장): '+JSON.stringify(v));
await p.waitForTimeout(150);await p.screenshot({path:'/tmp/dscale.png'});
ok('D20',!errs.length,'오류 없음 '+errs.join(' | '));
console.log(`\n${R.filter(r=>r[1]).length}/${R.length} 통과`);await br.close()})();
