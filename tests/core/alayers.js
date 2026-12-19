/* 애니메이션 레이어 검수.  (cd ../.. && npx http-server -p 8765 -c-1 &) ; node alayers.js */
const {chromium}=require('playwright');
const R=[];const ok=(id,c,msg)=>{R.push([id,!!c]);console.log((c?'PASS':'FAIL'),id,msg)};
(async()=>{const br=await chromium.launch();const p=await br.newPage({viewport:{width:1366,height:860}});
const errs=[];p.on('pageerror',e=>errs.push('PE '+e.message));p.on('console',m=>{if(m.type()==='error')errs.push(m.text())});
await p.goto('http://localhost:8765/web/');await p.waitForTimeout(1500);
const E=(f,a)=>p.evaluate(f,a);
await E(()=>{setMode('anim');pause();ensureRig();anim='idle';fi=0;refreshAnim();showTab('a','acol')});await p.waitForTimeout(200);
const base=await E(()=>Array.from(buildFrame(curF()).px).join());
ok('L1',await E(()=>document.querySelectorAll('#alList li').length===1&&!curA().layers),'처음엔 캐릭터 레이어 하나, 저장 데이터 그대로');
await p.click('#alAdd');
let st=await E(()=>({L:curA().layers.map(l=>l.id),aLy,tool:aTool}));ok('L2',st.L.join()==='char,L1'&&st.aLy==='L1'&&st.tool==='pen','레이어 추가 → 캐릭터 위(앞), 연필로: '+JSON.stringify(st));
// 화면 칸 (x,y)에 칠하기 (그림 좌표)
const cellPt=(x,y)=>E(([x,y])=>{const fr=curF(),C=composite(fr,false),s=sc(),rt=fr.root||[0,0],X=x+C.m+Math.round(rt[0]*s),Y=y+C.m+Math.round(rt[1]*s),rc=lcd.getBoundingClientRect();return[rc.left+(X+.5)/C.V*rc.width,rc.top+(Y+.5)/C.V*rc.height]},[x,y]);
await E(()=>{setCur([255,0,0])});
for(const [x,y] of [[16,10],[17,10],[1,1]]){const [a,b]=await cellPt(x,y);await p.mouse.click(a,b)}
st=await E(()=>({ly:curF().ly,px:curF().px,c:(()=>{const B=buildFrame(curF());return[...B.px.slice((10*N+16)*4,(10*N+16)*4+4)].join()})()}));
ok('L3',st.ly&&st.ly.L1&&Object.keys(st.ly.L1.d).length===3&&!st.px&&st.c==='255,0,0,255','레이어에 칠함(캐릭터 칸은 그대로), 캐릭터 앞에 보여요: '+st.c);
ok('L4',await E(()=>{const a=curA();return!a.frames[1].ly}),'다른 장에는 영향 없음');
await p.click('#alDn');st=await E(()=>{const B=buildFrame(curF());return{L:curA().layers.map(l=>l.id).join(),c:[...B.px.slice((10*N+16)*4,(10*N+16)*4+4)].join(),e:[...B.px.slice((1*N+1)*4,(1*N+1)*4+4)].join()}});
ok('L5',st.L==='L1,char'&&st.c!=='255,0,0,255'&&st.e==='255,0,0,255','아래로 → 캐릭터 뒤: 겹친 칸은 캐릭터, 빈 칸엔 레이어 '+JSON.stringify(st));
await E(()=>{const r=document.querySelector('#alList li[data-id="L1"] .eye');r.click()});st=await E(()=>Array.from(buildFrame(curF()).px).join());ok('L6',st===base,'레이어 숨기면 원래 그림 그대로');
await E(()=>document.querySelector('#alList li[data-id="L1"] .eye').click());
await p.click('#alUp');await E(()=>{const r=$('alOp');r.value=50;r.dispatchEvent(new Event('input'));r.dispatchEvent(new Event('change'))});
st=await E(()=>{const B=buildFrame(curF());return[...B.px.slice((1*N+1)*4,(1*N+1)*4+4)]});ok('L7',Math.abs(st[3]-128)<=1&&st[0]===255,'불투명도 50% → '+st.join());
await p.click('#alCopy');st=await E(()=>curA().frames.every(f=>f.ly&&f.ly.L1&&Object.keys(f.ly.L1.d).length===3));ok('L8',st,'이 장 그림을 모든 장에 복사');
await p.click('#alSh');st=await E(()=>({sh:curA().layers[1].sh,D:curA().lyD&&Object.keys(curA().lyD.L1.d).length,f:curA().frames.some(f=>f.ly)}));ok('L9',st.sh&&st.D===3&&!st.f,'모든 장 공통으로: '+JSON.stringify(st));
await E(()=>{fi=2;refreshAnim()});{const [a,b]=await cellPt(2,2);await p.mouse.click(a,b)}
st=await E(()=>Object.keys(curA().lyD.L1.d).length);ok('L10',st===4,'공통 레이어는 어느 장에서 칠해도 모든 장에: '+st);
// 크기 바꾸면 배율 맞춤
st=await E(()=>{const fr=curA().frames[0];setN(64);const B=buildFrame(fr),c=[...B.px.slice((2*N+2)*4,(2*N+2)*4+4)].join(),c2=[...B.px.slice((3*N+3)*4,(3*N+3)*4+4)].join();setN(32);return c+' / '+c2});
ok('L11',/^255,0,0/.test(st.split(' / ')[0])&&/^255,0,0/.test(st.split(' / ')[1]),'64칸에서는 2배로: '+st);
// 내보내기 시트에 들어가는지 (composite)
st=await E(()=>{const C=composite(curF());let n=0;for(let j=0;j<C.V*C.V;j++)if(C.px[j*4]===255&&C.px[j*4+1]===0&&C.px[j*4+3]===128)n++;return n});ok('L12',st>=2,'composite(미리보기·GIF·시트)에 레이어 포함: '+st+'칸');
// 되돌리기
const nL=await E(()=>curA().layers.length);await p.click('#alAdd');await E(()=>undoNow());st=await E(()=>curA().layers.length);ok('L13',st===nL,'레이어 추가 되돌리기');
await E(()=>{aLy='L1';syncInspector()});await p.click('#alDel');st=await E(()=>({L:curA().layers.map(l=>l.id).join(),D:curA().lyD&&curA().lyD.L1}));ok('L14',st.L==='char'&&!st.D,'레이어 지우기: '+st.L);
await E(()=>undoNow());st=await E(()=>curA().layers.map(l=>l.id).join());ok('L15',st==='char,L1','지우기 되돌리기: '+st);
// 저장 후 다시 열기
await E(()=>{aLy='L1';syncInspector();saveA()});await p.waitForTimeout(900);await E(()=>quickSave&&0).catch(()=>{});
await p.screenshot({path:'/tmp/alayers.png'});
ok('L16',!errs.length,'오류 없음 '+errs.join(' | '));
console.log(`\n${R.filter(r=>r[1]).length}/${R.length} 통과`);await br.close()})();
