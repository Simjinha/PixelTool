/* 애니메이션 화면 그리기 도구 검수.  (cd ../.. && npx http-server -p 8765 -c-1 &) ; node atools.js */
const {chromium}=require('playwright');
const R=[];const ok=(id,c,msg)=>{R.push([id,!!c]);console.log((c?'PASS':'FAIL'),id,msg)};
(async()=>{const br=await chromium.launch();const p=await br.newPage({viewport:{width:1366,height:860}});
const errs=[];p.on('pageerror',e=>errs.push('PE '+e.message));p.on('console',m=>{if(m.type()==='error')errs.push(m.text())});
await p.goto('http://localhost:8765/web/');await p.waitForTimeout(1500);
const E=(f,a)=>p.evaluate(f,a);
await E(()=>{setMode('anim');pause();ensureRig();anim='idle';fi=0;refreshAnim();showTab('a','acol');brush.size=1;brush.pat='solid';brush.mirror=false});await p.waitForTimeout(200);
const pt=(x,y)=>E(([x,y])=>{const fr=curF(),C=composite(fr,false),s=sc(),rt=fr.root||[0,0],X=x+C.m+Math.round(rt[0]*s),Y=y+C.m+Math.round(rt[1]*s),rc=lcd.getBoundingClientRect();return[rc.left+(X+.5)/C.V*rc.width,rc.top+(Y+.5)/C.V*rc.height]},[x,y]);
const click=async(x,y,o={})=>{await p.waitForTimeout(60);const [a,b]=await pt(x,y);if(o.shift)await p.keyboard.down('Shift');await p.mouse.click(a,b,{button:o.button||'left'});if(o.shift)await p.keyboard.up('Shift')};
const drag=async(x0,y0,x1,y1,o={})=>{await p.waitForTimeout(60);const [a,b]=await pt(x0,y0),[c,d]=await pt(x1,y1);if(o.shift)await p.keyboard.down('Shift');await p.mouse.move(a,b);await p.mouse.down({button:o.button||'left'});for(let k=1;k<=8;k++)await p.mouse.move(a+(c-a)*k/8,b+(d-b)*k/8);await p.mouse.up({button:o.button||'left'});if(o.shift)await p.keyboard.up('Shift')};
const tool=async t=>{await E(t=>setATool(t),t);await p.waitForTimeout(150)};
const px=(x,y,f)=>E(([x,y,f])=>{const a=curA(),fr=f==null?curF():a.frames[f],B=buildFrame(fr).px,q=(y*N+x)*4;return[...B.slice(q,q+4)]},[x,y,f]);
const lyCells=(f)=>E(f=>{const a=curA(),l=alCur(),fr=f==null?curF():a.frames[f],pd=l.sh?a.lyD&&a.lyD[l.id]:fr.ly&&fr.ly[l.id];return pd&&pd.d?Object.keys(pd.d).sort():[]},f);
const pxN=()=>E(()=>curF().px?Object.keys(curF().px.d).length:0);
await E(()=>setCur([255,0,0]));
// 1 붓 크기 · 무늬 · 대칭 (캐릭터 레이어)
await tool('pen');await E(()=>{brush.size=3;syncBrush()});await click(3,3);
ok('T1',await pxN()===9,'붓 3 → 9칸 '+await pxN());
await E(()=>{undoNow();brush.size=1;brush.mirror=true;syncBrush()});await click(2,4);
let m=await E(()=>Object.keys(curF().px.d).sort().join(' '));ok('T2',m===`2,4 ${await E(()=>N-3)},4`,'좌우 대칭: '+m);
await E(()=>{undoNow();brush.mirror=false;brush.size=3;brush.pat='c50';syncBrush()});await click(4,4);
ok('T3',await pxN()===5,'무늬(체크 50%) 붓 3 → 5칸 '+await pxN());
await E(()=>{undoNow();brush.size=1;brush.pat='solid';syncBrush()});
// 레이어에 직선·사각형·채우기
await p.click('#alAdd');await p.waitForTimeout(150);await tool('line');await drag(2,28,10,28);let c=await lyCells();ok('T4',c.length===9,'직선 9칸 '+c.length);
await tool('rect');await drag(2,20,8,25);c=await lyCells();ok('T5',c.length===9+22,'사각형 테두리 22칸 더 '+(c.length-9));
await tool('fill');await E(()=>setCur([0,0,255]));await click(4,22);c=await lyCells();ok('T6',c.length===9+22+20,'안쪽 채우기 20칸 '+(c.length-31)+' '+c.filter(k=>+k.split(',')[1]<26).join(' '));
await E(()=>{undoNow();undoNow();undoNow()});await tool('rect');await drag(2,20,5,22,{shift:true});c=await lyCells();ok('T7',c.length===12,'Shift 사각형 = 속 채움 '+c.length);
// 선택 → 끌어 옮기기
await tool('sel');await drag(2,20,5,22);ok('T8',await E(()=>asel&&asel.w===4&&asel.h===3),'사각 선택 4×3');
await drag(3,21,6,21);c=await lyCells();ok('T9',c.length===12&&c.includes('8,20')&&!c.includes('2,20'),'고른 곳을 끌어 3칸 옮김 '+c.join(' '));
await E(()=>undoNow());c=await lyCells();ok('T10',c.includes('2,20')&&!c.includes('8,20'),'되돌리기로 원래 자리');
// 복사 → 다른 장 붙이기 · 모든 장 붙이기 · 뒤집기
await E(()=>{asel={x:2,y:20,w:4,h:3,m:new Uint8Array(12).fill(1)};render()});await p.keyboard.press('Control+c');
await E(()=>{fi=1;refreshAnim()});await p.keyboard.press('Control+v');c=await lyCells(1);ok('T11',c.length===12&&c.includes('2,20'),'다른 장에 같은 자리로 붙이기 '+c.length);
await p.click('#aPasteAll');ok('T12',(await E(()=>curA().frames.every(f=>f.ly&&f.ly.L1&&Object.keys(f.ly.L1.d).length>=12))),'모든 장에 붙이기');
await E(()=>{fi=0;refreshAnim();setCur([0,255,0])});await tool('pen');await click(2,20);await tool('sel');await E(()=>{asel={x:2,y:20,w:4,h:3,m:new Uint8Array(12).fill(1)}});await p.click('#aFlipH');
ok('T13',(await px(5,20)).join()==='0,255,0,255'&&(await px(2,20)).join()!=='0,255,0,255','좌우 뒤집기');
await p.keyboard.press('Delete');c=await lyCells();ok('T14',!c.some(k=>{const [x,y]=k.split(',').map(Number);return x>=2&&x<=5&&y>=20&&y<=22}),'Delete로 고른 곳 지우기');
await p.keyboard.press('Escape');
// 명암 붓 (캐릭터)
await E(()=>{aLy='char';syncInspector()});await tool('shade');
const skin=await E(()=>{const B=buildFrame(curF()).px;for(let y=12;y<20;y++)for(let x=8;x<24;x++){const q=(y*N+x)*4;if(B[q+3]&&B[q]>200&&B[q+1]>170)return[x,y]}return null});
const s0=await px(...skin);await click(...skin);const s1=await px(...skin);await click(...skin,{button:'right'});const s2=await px(...skin);
const Y=c=>c[0]*.3+c[1]*.59+c[2]*.11;ok('T15',Y(s1)<Y(s0)&&Math.abs(Y(s2)-Y(s0))<Y(s0)-Y(s1)+1,`명암 붓: 어둡게 ${s0}→${s1}, 오른쪽 버튼 밝게 → ${s2}`);
// 그라데이션 (레이어, 선택 안)
await E(()=>{aLy='L1';asel={x:0,y:26,w:12,h:4,m:new Uint8Array(48).fill(1)};setCur([255,255,0]);setCur2([0,0,128]);gr.steps=4;gr.dither=true;syncInspector()});await tool('grad');await drag(0,27,11,27);
const gc=await E(()=>{const B=buildFrame(curF()).px,s=new Set();for(let y=26;y<30;y++)for(let x=0;x<12;x++){const q=(y*N+x)*4;if(B[q+3])s.add(B[q]+','+B[q+1]+','+B[q+2])}return s.size});ok('T16',gc>=3,'선택 안 그라데이션 색 '+gc+'개');
await E(()=>{asel=null});
// 문지르기 · 색 줄이기
const before=JSON.stringify(await lyCells());await tool('smudge');await E(()=>{sm.size=3;sm.str=70});await drag(1,27,9,27);
const afterS=await E(()=>JSON.stringify(curF().ly.L1.d));ok('T17',afterS.length>0&&afterS!==before,'문지르기로 칸 색이 섞여요');
await tool('reduce');await E(()=>{rd.size=9;rd.tol=30});const nc0=await E(()=>new Set(Object.values(curF().ly.L1.d)).size);await drag(3,27,8,27);const nc1=await E(()=>new Set(Object.values(curF().ly.L1.d)).size);
ok('T18',nc1<nc0,`색 줄이기 붓: 색 ${nc0} → ${nc1}`);
// 색 바꾸기 (모든 장, 캐릭터)
await E(()=>{aLy='char';syncInspector();setCur([200,30,30])});await tool('swap');await E(()=>{$('swTol').value=0;aswAll=true;$('swKeep').checked=false});
const hair=await E(()=>{const B=buildFrame(curF()).px;for(let y=4;y<10;y++)for(let x=8;x<24;x++){const q=(y*N+x)*4;if(B[q+3]&&B[q]>120&&B[q]<170&&B[q+1]<110)return[x,y]}return null});
await click(...hair);const sw=await E(()=>curA().frames.map(f=>f.px?Object.values(f.px.d).filter(v=>v==='#c81e1e').length:0));ok('T19',sw.every(n=>n>10),'모든 장 머리색 바꾸기: '+sw.join(','));
await E(()=>undoNow());
// 색 조정 창 (이 장 · 캐릭터)
await p.click('#aAdj');ok('T20',await E(()=>!$('adj').hidden&&adj&&adj.anim),'색 조정 창이 애니메이션에서 열려요');
const a0=await px(...hair);await E(()=>{const r=$('aj_bri');r.value=40;r.dispatchEvent(new Event('input'))});const a1=await px(...hair);await p.click('#ajCancel');const a2=await px(...hair);
ok('T21',Y(a1)>Y(a0)&&a2.join()===a0.join(),`미리보기 밝게 ${a0}→${a1}, 취소하면 원래대로`);
await p.click('#aAdj');await E(()=>{const r=$('aj_hue');r.value=90;r.dispatchEvent(new Event('input'))});await p.click('#ajOk');ok('T22',(await px(...hair)).join()!==a0.join()&&(await E(()=>aUndo.length))>0,'적용하면 남고 되돌리기 가능');await E(()=>undoNow());
// 모디파이어: 캐릭터 레이어에 외곽선
const cnt=()=>E(()=>{const B=buildFrame(curF()).px;let n=0;for(let i=0;i<N*N;i++)if(B[i*4+3])n++;return n});const n0=await cnt();
await E(()=>{const b=$('modBox');b.open=true});await p.click('#modAddOutline');const n1=await cnt();ok('T23',n1>n0&&await E(()=>!!(curA().layers[0].mods||curA().layers.find(l=>l.id==='char').mods)),`캐릭터 레이어 외곽선 모디파이어: 칸 ${n0} → ${n1}`);
await E(()=>undoNow());ok('T24',await cnt()===n0,'모디파이어 되돌리기');
// 참고 이미지
const refd=await E(()=>new Promise(res=>{const c=document.createElement('canvas');c.width=c.height=8;c.getContext('2d').fillRect(0,0,8,8);const im=new Image();im.onload=()=>{refImg=im;vx.ref.on=true;let called=0;const d0=drawRef;drawRef=(...a)=>{if(a[2])called++;return d0(...a)};render();drawRef=d0;res(called)};im.src=c.toDataURL()}));ok('T25',refd===2,'참고 이미지가 애니메이션 그림 칸 자리에 깔려요(아래·위 호출 '+refd+')');
await E(()=>{refImg=null;render()});
// 벡터 레이어
await p.click('#alAddVec');await p.waitForTimeout(150);ok('T26',await E(()=>aTool==='vpen'&&alCur().kind==='vector'),'벡터 레이어 추가 → 벡터 펜');
await E(()=>setCur([0,0,0]));await click(2,10);await click(8,10);await drag(14,4,16,8);await p.keyboard.press('Enter');
let v=await E(()=>{const l=alCur(),pd=curF().ly[l.id];return{n:pd.paths.length,k:pd.paths[0].pts.length,h:pd.paths[0].pts[2].in}});ok('T27',v.n===1&&v.k===3&&(v.h[0]||v.h[1]),'점 3개(마지막은 끌어서 곡선) '+JSON.stringify(v));
const vc=await E(()=>{const B=buildFrame(curF()).px;let n=0;for(let x=2;x<=7;x++){const q=(10*N+x)*4;if(B[q+3]&&!B[q]&&!B[q+1]&&!B[q+2])n++}return n});ok('T28',vc===6,'선이 픽셀로 찍혀요 '+vc+'칸');
await drag(8,10,8,14);v=await E(()=>{const pd=curF().ly[alCur().id];return pd.paths[0].pts[1].y});ok('T29',v===14.5,'점을 끌어 옮겨요 → y '+v);
ok('T30',await E(()=>!curA().frames[1].ly||!curA().frames[1].ly[alCur().id]),'벡터 선은 장마다 따로');
await p.click('#alBake');v=await E(()=>{const l=alCur(),pd=curF().ly[l.id];return{k:l.kind,d:pd.d&&Object.keys(pd.d).length}});ok('T31',!v.k&&v.d>5,'픽셀로 굽기 '+JSON.stringify(v));
// 단축키
await p.keyboard.press('g');let t=await E(()=>aTool);await p.keyboard.press('n');t+=','+await E(()=>aTool);await p.keyboard.press('m');t+=','+await E(()=>aTool);await p.keyboard.press('k');t+=','+await E(()=>aTool);await p.keyboard.press('p');t+=','+await E(()=>aTool);
ok('T32',t==='fill,shade,sel,vpen,pose','단축키: '+t);
await E(()=>{setATool('pen');render()});await p.waitForTimeout(200);await p.screenshot({path:'/tmp/atools.png'});
ok('T33',!errs.length,'오류 없음 '+errs.join(' | '));
console.log(`\n${R.filter(r=>r[1]).length}/${R.length} 통과`);await br.close()})();
