/* Phase 1 검수: 비파괴 모디파이어 + 휴 시프트.  (cd ../.. && npx http-server -p 8765 -c-1 &) ; node phase1.js */
const {chromium}=require('playwright');
const R=[];const ok=(id,c,msg)=>{R.push([id,!!c]);console.log((c?'PASS':'FAIL'),id,msg)};
(async()=>{const br=await chromium.launch();const p=await br.newPage({viewport:{width:1366,height:800}});
const errs=[];p.on('pageerror',e=>errs.push('PE '+e.message));p.on('console',m=>{if(m.type()==='error')errs.push(m.text())});
await p.goto('http://localhost:8765/web/');await p.waitForTimeout(1500);
const E=(f,a)=>p.evaluate(f,a);
await p.evaluate(()=>{const f=modEdit;window.modEdit=(fn,live)=>{f(fn,live);modDone()}});
// 깨끗한 레이어에 4×4 사각형
await E(()=>{document.querySelector('[data-tab="layers"]').click();lyOp(()=>{const l={id:'Ltest',name:'테스트',vis:true,d:new Map()};for(let y=10;y<14;y++)for(let x=10;x<14;x++)l.d.set(y*N+x,[200,60,60,255]);ly.L.splice(ly.L.length,0,l);ly.act='Ltest';ly.bv=false})});
const cnt=()=>E(()=>{let k=0;for(let i=3;i<fin.length;i+=4)if(fin[i])k++;return k});
const px=(x,y)=>E(([x,y])=>Array.from(fin.slice((y*N+x)*4,(y*N+x)*4+4)),[x,y]);
ok('M0',await cnt()===16,'사각형 16칸');
const orig=await E(()=>JSON.stringify([...actL().d]));
await p.click('#modAddOutline');ok('M1',await cnt()===16+16,'바깥 외곽선 1칸(모서리 없이) = 16칸 추가: '+await cnt());
await E(()=>modEdit(a=>{a[0].cn=8;return a}));ok('M2',await cnt()===36,'모서리까지 = 20칸 추가: '+await cnt());
await E(()=>modEdit(a=>{a[0].pos='inner';return a}));const pin=await px(10,10);ok('M3',await cnt()===16&&pin[0]!==200,'안쪽: 칸 수 그대로, 가장자리 색 바뀜');
await E(()=>modEdit(a=>{a[0].pos='center';a[0].w=2;a[0].cn=4;return a}));ok('M4',await cnt()===32&&(await px(11,11))[0]===200,'가운데 2칸: 안 1 + 밖 1');
ok('M5',orig===await E(()=>JSON.stringify([...actL().d])),'원본 칸 지도 그대로');
await p.click('#modAddColor');await E(()=>modEdit(a=>{a[1].h=120;return a}));const c1=await px(11,11);ok('M6',c1[1]>c1[0],'색조 120° → 초록 쪽: '+c1);
await E(()=>modEdit(a=>{a[1].on=false;return a}));ok('M7',(await px(11,11))[0]===200,'끄면 원래 색');
await E(()=>modEdit(a=>{a[1].on=true;a[1].o=50;return a}));ok('M8',(await px(11,11))[3]===128,'불투명도 50%: '+(await px(11,11))[3]);
// 순서: 외곽선 다음 색 수정 → 외곽선 색도 바뀜
const olCol=await E(()=>hex(unhex(actL().mods[0].col)));await E(()=>modEdit(a=>{a[1].o=100;return a}));
const ring=await px(9,11);ok('M9',hex4(ring)!==olCol,'외곽선 → 색 수정 순서면 외곽선 색도 바뀜');function hex4(c){return '#'+c.slice(0,3).map(v=>v.toString(16).padStart(2,'0')).join('')}
// 되돌리기
const u0=await E(()=>undoSt.length);await E(()=>{undoNow()});ok('M10',(await E(()=>actL().mods[1].o))===50,'되돌리기로 이전 값');await E(()=>{redoNow&&redoNow()});
// rec: clip 레이어
await E(()=>lyOp(()=>{const l={id:'Lclip',name:'클립',vis:true,clip:true,d:new Map([[11*N+11,[60,60,200,255]]])};ly.L.push(l);ly.act='Ltest'}));
const before=await px(11,11);await E(()=>modEdit(a=>{a[1].rec=true;a[1].h=60;return a}));const after=await px(11,11);ok('M11',hex4(before)!==hex4(after)&&after[2]!==200,'하위에도 적용: 클립 레이어 색도 바뀜 '+before+' → '+after);
// 묶음 외곽선: 두 레이어 묶어 묶음 외곽선 → 실루엣 하나
await E(()=>lyOp(()=>{ly.L=ly.L.filter(l=>l.id!=='Lclip');const A=ly.L.find(l=>l.id==='Ltest');A.mods=[];const B={id:'Lb',name:'B',vis:true,d:new Map()};for(let y=10;y<14;y++)for(let x=14;x<18;x++)B.d.set(y*N+x,[60,200,60,255]);ly.L.push(B);ly.gm={G1:{name:'g',vis:true,mods:[{...MOD_DEF.outline}]}};A.g='G1';B.g='G1';ly.act='Lb'}));
ok('M12',await cnt()===32+2*8+2*4,'묶음 외곽선 = 4×8 실루엣 둘레 24칸: '+await cnt());
// 저장 형식
const ser=await E(()=>{const s=serLy(ly),d=deLy(JSON.parse(JSON.stringify(s)));return JSON.stringify(d.gm)===JSON.stringify(ly.gm)});ok('M13',ser,'저장/불러오기 후 묶음 모디파이어 유지');
// 굽기
await E(()=>lyOp(()=>{ly.gm={};for(const l of ly.L)delete l.g;ly.act='Ltest';actL().mods=[{...MOD_DEF.outline}]}));await E(()=>renderMods(true));
await p.click('#modBake');ok('M14',(await E(()=>actL().d.size))===32&&(await E(()=>actL().mods.length))===0,'굽기: 칸에 써 넣고 모디파이어 비움');
// 속도
const ms=await E(()=>{setN&&N!==128&&setN(128);lyOp(()=>{for(let k=0;k<4;k++){const d=new Map();for(let i=0;i<128*128;i+=3)d.set(i,[i%255,(i>>3)%255,90,255]);ly.L.push({id:'Lp'+k,name:'p',vis:true,d,mods:[{...MOD_DEF.color,h:30,s:20},{...MOD_DEF.outline}]})}});const t=performance.now();for(let k=0;k<10;k++)commit();return (performance.now()-t)/10});
const base=await E(()=>{for(const l of ly.L)if(/^Lp/.test(l.id))l.mods=[];const t=performance.now();for(let k=0;k<10;k++)commit();for(const l of ly.L)if(/^Lp/.test(l.id))l.mods=[{...MOD_DEF.color,h:30,s:20},{...MOD_DEF.outline}];return (performance.now()-t)/10});console.log('모디파이어 없이:',base.toFixed(1),'ms');
console.log('commit 128×128, 4 레이어 × 모디파이어 2개:',ms.toFixed(1),'ms');
// ---------- 휴 시프트 ----------
const r3=await E(()=>rampOf([180,90,60]));ok('H1',r3.length===7,'단계 3 → 7색 '+r3.join(' '));
const lumOk=await E(()=>{const r=rampOf([180,90,60]).map(h=>lab(unhex(h))[0]);return r.every((v,i)=>!i||v>r[i-1])});ok('H2',lumOk,'어두운→밝은 순서로 명도 증가');
const r5=await E(()=>{HS.n=5;const r=rampOf([180,90,60]);HS.n=3;return r});ok('H3',r5.length===11,'단계 5 → 11색');
const hueOk=await E(()=>{const h=c=>{const [,a,b]=lab(unhex(c));return Math.atan2(b,a)*180/Math.PI};const r=rampOf([180,90,60]);return [h(r[0]),h(r[3]),h(r[6])]});console.log('   hue dark/base/light',hueOk.map(v=>v.toFixed(1)));
ok('H4',hueOk[0]<hueOk[1]||hueOk[0]>200,'어두운 쪽은 푸른빛 쪽으로 색조 이동');
const m2=await E(()=>{const a=rampOf([180,90,60],{...HS,dark:{...HS.dark,m:1}}),b=rampOf([180,90,60],{...HS,dark:{...HS.dark,m:2}});return [lab(unhex(a[0]))[0],lab(unhex(b[0]))[0]]});ok('H5',m2[1]<m2[0],'가중치 2 → 가장 어두운 단계 더 어두움');
// 연동
await E(()=>{lyOp(()=>{ly.L=ly.L.filter(l=>!/^Lp/.test(l.id))});setN(32)});await p.waitForTimeout(200);
await E(()=>{document.querySelector('[data-tab="color"]').click();setCur([180,90,60,255]);renderRamp();const r=rampOf(rampBase);lyOp(()=>{const l={id:'Lh',name:'h',vis:true,d:new Map([[0,[...unhex(r[0])]],[1,[...unhex(r[2])]],[2,[...unhex(r[3])]],[3,[...unhex(r[5])]]])};ly.L.push(l);ly.act='Lh'})});
await p.evaluate(()=>document.getElementById('hsBox').open=true);
await p.check('#hsLink');const ln=await p.textContent('#hsLinkN');ok('H6',/3개/.test(ln),'연동 칸 수: '+ln);
const u1=await E(()=>undoSt.length);
await E(()=>{const e=$('hsDl');e.value=25;e.dispatchEvent(new Event('input'));e.value=28;e.dispatchEvent(new Event('input'));e.dispatchEvent(new Event('change'))});
const res=await E(()=>{const r=rampOf(rampBase),l=ly.L.find(x=>x.id==='Lh');return {ok:hex(l.d.get(0))===r[0]&&hex(l.d.get(1))===r[2]&&hex(l.d.get(2))===r[3]&&hex(l.d.get(3))===r[5],u:undoSt.length}});
ok('H7',res.ok,'값을 바꾸면 칠한 칸이 새 램프 같은 단계 색으로');ok('H8',res.u===u1+1,'슬라이더 한 번 = 되돌리기 한 칸');
await E(()=>{$('hsReset').click()});
ok('E0',errs.length===0,'콘솔 에러 없음 '+errs.join(' | '));
await p.screenshot({path:'/tmp/p1.png'});
await br.close();const f=R.filter(r=>!r[1]).length;console.log(`${R.length-f}/${R.length} pass`);process.exit(f?1:0)})();
