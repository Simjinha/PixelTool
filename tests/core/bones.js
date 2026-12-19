/* 고개·몸통 기울이기 검수.  (cd ../.. && npx http-server -p 8765 -c-1 &) ; node bones.js */
const {chromium}=require('playwright');
const R=[];const ok=(id,c,msg)=>{R.push([id,!!c]);console.log((c?'PASS':'FAIL'),id,msg)};
(async()=>{const br=await chromium.launch();const p=await br.newPage({viewport:{width:1366,height:860}});
const errs=[];p.on('pageerror',e=>errs.push('PE '+e.message));p.on('console',m=>{if(m.type()==='error')errs.push(m.text())});
await p.goto('http://localhost:8765/web/');await p.waitForTimeout(1500);
const E=(f,a)=>p.evaluate(f,a);
await E(()=>{setMode('anim');pause();ensureRig();fi=0;refreshAnim();view.bones=true;render()});await p.waitForTimeout(300);
const defs=await E(()=>{const d=boneDefs();return{head:d.head,body:d.body}});
ok('B1',defs.head&&defs.body&&defs.head.j[1]>defs.head.e[1]&&defs.body.j[1]>defs.body.e[1],'머리·몸통 선: '+JSON.stringify(defs));
// 부위별 칸 비교
const parts=rot=>E(rot=>{const fr=JSON.parse(JSON.stringify(curF()));delete fr.rot;if(rot)fr.rot=rot;const B=buildFrame(fr),o={};PARTS.forEach((p,k)=>{const a=[];for(let i=0;i<N*N;i++)if(B.ids[i]===k+1)a.push(i+':'+B.px.slice(i*4,i*4+4).join('.'));o[p]=a.join()});return o},rot);
const base=await parts(null),hd=await parts({head:30}),bd=await parts({body:30});
/* 안 돈 부위는 앞 부위에 가려질 수만 있어요: 돌린 결과의 칸이 원래 칸의 부분집합이면 그대로인 것 */
const same=(a,b,k)=>{const A=new Set(a[k]?a[k].split(','):[]);return(b[k]?b[k].split(','):[]).every(x=>A.has(x))};
ok('B2',!same(base,hd,'head')&&['body','armL','armR','legL','legR'].every(k=>same(base,hd,k)),'고개 기울이기: 머리만 돌고 몸·팔·다리는 그대로');
ok('B3',(base.earL===''||hd.earL!==base.earL),'고개를 기울이면 귀도 따라 돌아요');
ok('B4',!same(base,bd,'body')&&!same(base,bd,'head')&&!same(base,bd,'armL')&&same(base,bd,'legL')&&same(base,bd,'legR'),'몸통 기울이기: 몸·머리·팔이 같이 돌고 다리는 그대로');
const cnt=o=>Object.values(o).reduce((a,s)=>a+(s?s.split(',').length:0),0);
ok('B5',Math.abs(cnt(bd)-cnt(base))<=cnt(base)*.15,`돌려도 구멍 없이 칸 수 비슷 (${cnt(base)} → ${cnt(bd)})`);
// 패널: 상체 고르고 +15°
await E(()=>{selK='upper';syncInspector()});await p.click('#rotR');
let r=await E(()=>JSON.stringify(curF().rot||{}));ok('B6',r==='{"body":15}','상체 선택 + 버튼 → 몸통 15°: '+r);
await E(()=>{selK='head';syncInspector()});await p.click('#rotL');r=await E(()=>JSON.stringify(curF().rot||{}));
ok('B7',r==='{"body":15,"head":-15}','머리 선택 − 버튼 → 머리 −15°: '+r);
const lab=await p.textContent('#rotV');ok('B8',/머리 -15°/.test(lab),'회전 표시: '+lab);
await E(()=>{undoNow();undoNow()});r=await E(()=>JSON.stringify(curF().rot||null));ok('B9',r==='null','되돌리기 두 번이면 원래대로: '+r);
// 화면에서 머리 선 끝을 끌어 기울이기
const sp=await E(()=>{const fr=curF(),C=composite(fr),d=boneDefs(),q=jointPos(fr,C.m,'head',d.head.e,d),j=jointPos(fr,C.m,'head',d.head.j,d),rc=lcd.getBoundingClientRect(),f=v=>[rc.left+v[0]/C.V*rc.width,rc.top+v[1]/C.V*rc.height];return[f(q),f(j)]});
const [e0,j0]=sp,L=Math.hypot(e0[0]-j0[0],e0[1]-j0[1]),a=Math.atan2(e0[1]-j0[1],e0[0]-j0[0])+Math.PI/6;
await p.mouse.move(e0[0],e0[1]);await p.mouse.down();for(let k=1;k<=8;k++){const t=Math.atan2(e0[1]-j0[1],e0[0]-j0[0])+Math.PI/6*k/8;await p.mouse.move(j0[0]+Math.cos(t)*L,j0[1]+Math.sin(t)*L)}await p.mouse.up();
r=await E(()=>curF().rot&&curF().rot.head);ok('B10',r===30,'머리 선 끝을 끌어 30° 기울이기: '+r);
// 몸통 선 끝도 끌기
const sb=await E(()=>{const fr=curF(),C=composite(fr),d=boneDefs(),q=jointPos(fr,C.m,'body',d.body.e,d),j=jointPos(fr,C.m,'body',d.body.j,d),rc=lcd.getBoundingClientRect(),f=v=>[rc.left+v[0]/C.V*rc.width,rc.top+v[1]/C.V*rc.height];return[f(q),f(j)]});
{const [e1,j1]=sb,L2=Math.hypot(e1[0]-j1[0],e1[1]-j1[1]),a0=Math.atan2(e1[1]-j1[1],e1[0]-j1[0]);await p.mouse.move(e1[0],e1[1]);await p.mouse.down();for(let k=1;k<=8;k++){const t=a0-Math.PI/12*k/8;await p.mouse.move(j1[0]+Math.cos(t)*L2,j1[1]+Math.sin(t)*L2)}await p.mouse.up()}
r=await E(()=>JSON.stringify(curF().rot));ok('B11',r==='{"head":30,"body":-15}','몸통 선 끝을 끌어 −15°: '+r);
await p.waitForTimeout(200);await p.screenshot({path:'/tmp/bones.png'});
// 사이 채우기: 머리 0 → 30 사이
await E(()=>{const A=curA();A.frames[1]=JSON.parse(JSON.stringify(A.frames[1]||A.frames[0]));const f0=A.frames[0],f1=A.frames[1];delete f0.rot;f1.rot={head:30};fi=0;refreshAnim()});
await E(()=>document.getElementById('fTween').click());
r=await E(()=>curA().frames[1].rot&&curA().frames[1].rot.head);ok('B12',r===15,'사이 채우기에서 머리 각도도 이어져요: '+r);
ok('B13',!errs.length,'오류 없음 '+errs.join(' | '));
console.log(`\n${R.filter(r=>r[1]).length}/${R.length} 통과`);await br.close()})();
