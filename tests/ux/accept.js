const {chromium}=require('playwright');const fs=require('fs');const {execSync}=require('child_process');
const R=[];const ok=(id,c,msg)=>{R.push([id,!!c,msg]);console.log((c?'PASS':'FAIL'),id,msg)};
const b64=f=>fs.readFileSync(f).toString('base64');
(async()=>{const br=await chromium.launch();const ctx=await br.newContext({viewport:{width:1366,height:768},acceptDownloads:true});let p=await ctx.newPage();
const errs=[];const hook=pg=>{pg.on('pageerror',e=>errs.push('PE '+e.message));pg.on('console',m=>{if(m.type()==='error')errs.push(m.text())})};hook(p);
await p.goto('http://localhost:8765/web/');await p.waitForTimeout(1200);
const W8=ms=>p.waitForTimeout(ms);
async function feed(file,how){const data=b64(file),name=file.split('/').pop(),type=name.endsWith('.jpg')?'image/jpeg':'image/png';
 if(how==='button'){const [fc]=await Promise.all([p.waitForEvent('filechooser'),p.click('#openImg')]);await fc.setFiles(file)}
 else await p.evaluate(([d,n,t,how])=>{const u=Uint8Array.from(atob(d),c=>c.charCodeAt(0)),f=new File([u],n,{type:t}),dt=new DataTransfer();dt.items.add(f);
  if(how==='drop')document.dispatchEvent(new DragEvent('drop',{dataTransfer:dt,bubbles:true,cancelable:true}));else window.dispatchEvent(new ClipboardEvent('paste',{clipboardData:dt,bubbles:true,cancelable:true}))},[data,name,type,how]);
 await p.waitForSelector('#imp:not([hidden])',{timeout:5000}).catch(()=>{});await W8(300)}
async function go(opts={}){await p.evaluate(o=>{if(o.mode)document.querySelector(`#impMode [data-v="${o.mode}"]`).click();if(o.n)document.querySelector(`#impN [data-n="${o.n}"]`).click();if(o.dest)document.querySelector(`#impDest [data-v="${o.dest}"]`).click()},opts);
 await p.click('#impGo');if(await p.isVisible('#imp'))await p.click('#impGo');await W8(900)}
const st=()=>p.evaluate(()=>({N,S:{...S},bg:S.bg,fin:Array.from(fin),base:Array.from(base),undo:undoSt.length,redo:redoSt.length,trans:srcInfo&&srcInfo.transparent,works:works.length,cur:curId}));
const eq=(a,b)=>a.length===b.length&&a.every((v,i)=>v===b[i]);

// ---------- T01 ----------
const t1=[];for(const how of ['button','drop','paste']){await feed('fx/char1254.png',how);
 const info=await p.evaluate(()=>({mode:imp.mode,n:imp.n,dest:imp.dest,txt:document.getElementById('impInfo').textContent}));
 await go({mode:'conv',n:128,dest:'new'});t1.push({how,info,s:await st()})}
ok('T01a',t1.every(x=>x.s.N===128&&!x.s.bg),'세 경로 모두 128칸, 배경 제거 생략: '+t1.map(x=>x.how+':'+x.s.N+'/bg='+x.s.bg).join(' '));
ok('T01b',eq(t1[0].s.fin,t1[1].s.fin)&&eq(t1[1].s.fin,t1[2].s.fin)&&JSON.stringify(t1[0].s.S)===JSON.stringify(t1[2].s.S),'같은 설정에서 결과 픽셀 일치');
ok('T01c',t1[0].s.S.sat===0&&t1[0].s.S.con===0&&t1[0].s.S.k===24,'새 변환 기본 = 기본 보정 끔 24색');
for(const [w,h] of [[1366,768],[1920,1080]]){await p.setViewportSize({width:w,height:h});await W8(400);
 const v=await p.evaluate(()=>{const c=document.getElementById('navC').getBoundingClientRect(),bx=document.getElementById('navC').closest('.pvbox').getBoundingClientRect(),l=lcd.getBoundingClientRect(),vp=vport.getBoundingClientRect();return{nav:[c.top,c.bottom,c.width],box:[bx.top,bx.bottom],lcd:[l.top,l.bottom],vp:[vp.top,vp.bottom],z:document.getElementById('navZV').textContent}});
 ok('UX03-'+w,v.nav[0]>=v.box[0]-.5&&v.nav[1]<=v.box[1]+.5&&v.lcd[0]>=v.vp[0]-1&&v.lcd[1]<=v.vp[1]+1,`${w}×${h}: 미리보기 ${Math.round(v.nav[2])}px (${v.z}) 상자 안, 캔버스 전체 보임`);
 await p.screenshot({path:`out/t01-${w}.png`})}
await p.setViewportSize({width:1366,height:768});
{const a=await p.evaluate(()=>Array.from(fin));await p.click('#navZ [data-z="fit"]');await p.click('#navZ [data-z="2"]');const b2=await p.evaluate(()=>Array.from(fin));ok('UX03b',eq(a,b2),'맞춤/2× 전환이 출력 픽셀에 영향 없음')}

// ---------- T03 ----------
await p.evaluate(()=>{setTool('pen');setCur([255,0,255,255])});
const cellXY=(x,y)=>p.evaluate(([x,y])=>{const r=lcd.getBoundingClientRect();return[r.left+(x+.5)/N*r.width,r.top+(y+.5)/N*r.height]},[x,y]);
let [cx,cy]=await cellXY(64,40);await p.mouse.click(cx,cy);await W8(100);
const before=await st();const pix=i=>before.fin.slice(i*4,i*4+4);ok('T03a',eq(pix(40*128+64),[255,0,255,255]),'눈 자리에 한 픽셀 찍음');
const setR=(id,v)=>p.evaluate(([id,v])=>{const e=document.getElementById(id);e.value=v;e.dispatchEvent(new Event('input',{bubbles:true}))},[id,v]);
await setR('sat',40);await W8(80);await setR('con',30);await W8(80);await setR('k','10');await W8(80);await setR('sat',-20);await W8(200);
const mid=await st();ok('T03b',await p.isVisible('#convBar')&&mid.undo===before.undo,'미리보기 중(기록 안 늘어남), 바: '+(await p.textContent('#convBarN')));
ok('T03c',eq(mid.fin.slice((40*128+64)*4,(40*128+64)*4+4),[255,0,255,255]),'미리보기 중에도 손본 픽셀 유지');
await p.click('#convCancel');await W8(300);const can=await st();
ok('T03d',eq(can.fin,before.fin)&&JSON.stringify(can.S)===JSON.stringify(before.S)&&can.undo===before.undo,'취소 → 픽셀·설정 원래대로, 기록 안 남음');
// determinism: same settings twice
await setR('sat',40);await W8(150);const s1=await st();await setR('sat',0);await W8(150);await setR('sat',40);await W8(150);const s2=await st();
ok('UX04a',eq(s1.fin,s2.fin),'같은 입력·설정 → 같은 결과(보정 누적 없음)');
await setR('k','10');await W8(150);await p.click('#convOk');await W8(300);const ap=await st();
ok('T03e',ap.undo===before.undo+1&&ap.S.sat===40,'적용 → 기록 1개 추가');
await p.keyboard.press('Control+z');await W8(300);const un=await st();
ok('T03f',eq(un.fin,before.fin)&&un.S.sat===before.S.sat&&un.S.k===before.S.k,'실행 취소 한 번 → 변환 직전 상태');
await p.keyboard.press('Control+y');await W8(300);const re=await st();ok('T03g',eq(re.fin,ap.fin)&&re.S.sat===40,'다시 실행 → 적용 상태');
// quick save during preview → ask
await setR('bri',10);await W8(150);await p.click('#qsBtn');ok('UX04b',await p.isVisible('#qsAsk'),'미리보기 중 빠른 저장 → 적용 후 저장/돌아가기 창');
await p.click('#qsAsk [data-close]');ok('UX04c',await p.isVisible('#convBar'),'돌아가기 → 미리보기 그대로');await p.click('#convCancel');await W8(200);

// ---------- T04 ----------
const t4=[];for(const f of ['fx/char1254.png','fx/char_opaque.jpg','fx/char1254.png','fx/char_opaque.jpg']){await feed(f,'drop');await go({mode:'conv',dest:'new'});t4.push(await p.evaluate(()=>({bg:S.bg,tr:srcInfo.transparent,det:document.getElementById('bgDet').open,state:document.getElementById('bgState').textContent,found:bgFound&&!bgFound.transparent})))}
ok('T04',t4[0].bg===false&&t4[1].bg===true&&t4[2].bg===false&&t4[3].bg===true&&t4[1].found&&!t4[0].det&&t4[1].det,'투명 PNG ↔ 불투명 JPG: '+t4.map(x=>`bg=${x.bg} 펼침=${x.det} [${x.state}]`).join(' / '));
await p.screenshot({path:'out/t04-jpg.png'});

// ---------- T05 ----------
for(const f of ['fx/dot32.png','fx/dot64.png','fx/dot128.png']){await feed(f,'button');await go({mode:'keep',dest:'new'});
 await p.evaluate(()=>{view.grid=true;view.orig=false;view.bg=1;render()});
 const [dl]=await Promise.all([p.waitForEvent('download'),p.click('#qsBtn')]);const fn='out/'+dl.suggestedFilename();await dl.saveAs(fn);
 const r=JSON.parse(execSync(`python3 -c "
from PIL import Image;import numpy as np,json
a=np.array(Image.open('${f}').convert('RGBA')).astype(int);b=np.array(Image.open('${fn}').convert('RGBA')).astype(int)
print(json.dumps([b.shape[0],b.shape[1],int((a[...,3]!=b[...,3]).sum()),int(((a!=b).any(-1)&(a[...,3]>0)).sum())]))"`).toString());
 ok('T05-'+f.split('/')[1],r[2]===0&&r[3]===0&&r[0]===r[1],`${dl.suggestedFilename()} → ${r[0]}×${r[1]}, 알파 차이 ${r[2]}, 보이는 RGBA 차이 ${r[3]}`)}

// ---------- T02 (색상만 정리) ----------
// dot128 open now. selection: left half
const t2=await p.evaluate(()=>{const A0=layerArr(null);const res={};
 openTidy();document.getElementById('ctStr').value=0;ctPreview();res.zero=ct.r.n;ctClose(false);
 sel=rectSel(0,0,64,128);openTidy();document.getElementById('ctStr').value=20;ctPreview();res.n=ct.r.n;res.from=ct.r.from;res.to=ct.r.to;ctClose(true);
 const A1=layerArr(null);let aDiff=0,outDiff=0;const before=new Set(),after=new Set();
 for(let i=0;i<N*N;i++){const q=i*4,x=i%N;if(A0[q+3]!==A1[q+3])aDiff++;if(x>=64&&(A0[q]!==A1[q]||A0[q+1]!==A1[q+1]||A0[q+2]!==A1[q+2]||A0[q+3]!==A1[q+3]))outDiff++;if(A0[q+3])before.add(A0[q]<<16|A0[q+1]<<8|A0[q+2]);if(A1[q+3])after.add(A1[q]<<16|A1[q+1]<<8|A1[q+2])}
 res.aDiff=aDiff;res.outDiff=outDiff;res.subset=[...after].every(c=>before.has(c));res.semi=[A1[(5*N+10)*4+3],A1[(5*N+20)*4+3],A1[(5*N+30)*4+3]];res.undo=undoSt.length;sel=null;
 undoEdit();const A2=layerArr(null);res.undone=A2.every((v,i)=>v===A0[i]);undoEdit(true);return res});
ok('T02a',t2.zero===0,'강도 0 → 변경 0');ok('T02b',t2.aDiff===0&&t2.outDiff===0,`강도 20(선택 왼쪽 절반): 알파 차이 ${t2.aDiff}, 선택 밖 변경 ${t2.outDiff}, 바뀐 칸 ${t2.n}, 색 ${t2.from}→${t2.to}`);
ok('T02c',t2.subset&&t2.semi.join()==='1,127,254','결과 색 ⊂ 처리 전 색, 반투명 알파 1·127·254 유지');ok('T02d',t2.undone,'되돌리기 한 번으로 원래대로');

// ---------- FX-05 + T09 ----------
const t9=await p.evaluate(()=>{const r={};
 // protect the 'red' block area 30..50 x 20..40, then strong tidy on everything
 sel=rectSel(30,20,20,20);SEL_ACTS.protect();sel=null;const A0=layerArr(null);
 openTidy();document.getElementById('ctStr').value=20;ctPreview();ctClose(true);const A1=layerArr(null);let d=0;for(let y=20;y<40;y++)for(let x=30;x<50;x++)for(let c=0;c<4;c++)if(A0[(y*N+x)*4+c]!==A1[(y*N+x)*4+c])d++;r.protDiff=d;
 let all=0;for(let i=0;i<A0.length;i++)if(A0[i]!==A1[i])all++;r.others=all;
 openIso();r.cands=iso.c.map(i=>[i%N,(i/N)|0]);
 // protect isolated pixel and check delete blocked
 sel=rectSel(5,120,1,1);SEL_ACTS.protect();sel=null;isoSync();r.blocked=document.getElementById('isoDel').disabled;
 sel=rectSel(5,120,1,1);SEL_ACTS.unprotect();sel=null;isoSync();const u0=undoSt.length;isoDel();r.after=iso.c.length;r.gone=!fin[(120*N+5)*4+3];r.diag=!!fin[(118*N+60)*4+3]&&!!fin[(119*N+61)*4+3];
 undoEdit();r.back=!!fin[(120*N+5)*4+3];document.getElementById('iso').hidden=true;return r});
ok('FX05',t9.protDiff===0&&t9.others>0,`보호 영역 픽셀 차이 ${t9.protDiff} (영역 밖은 ${t9.others}값 바뀜)`);
ok('T09a',t9.cands.length===1&&t9.cands[0].join()==='5,120',`후보 ${JSON.stringify(t9.cands)} (대각선 두 점은 후보 아님)`);
ok('T09b',t9.blocked&&t9.gone&&t9.diag&&t9.back&&t9.after===0,'보호 칸은 삭제 막힘 · 확정 후 삭제 · 대각선 유지 · 되돌리기로 복구');

// ---------- protection in other auto color tools ----------
{const r=await p.evaluate(()=>{protBy[N].clear();sel=rectSel(24,16,20,20);SEL_ACTS.protect();sel=null;const A0=layerArr(null);
 const cols=[...colorsOf(fin).keys()];pmMerge([[cols,cols[0]]]);
 applyReduce(new Uint8Array(N*N).fill(1),null);
 sel=rectSel(0,0,N,N);applyTone(-1);sel=null;
 const A1=layerArr(null);let d=0,o=0;for(let i=0;i<N*N;i++){const x=i%N,y=(i/N)|0,inP=x>=24&&x<44&&y>=16&&y<36;for(let c=0;c<4;c++)if(A0[i*4+c]!==A1[i*4+c]){if(inP)d++;else o++}}
 for(let k=0;k<3;k++)undoEdit();protBy[N].clear();render();return{d,o}});
 ok('FX05b',r.d===0&&r.o>0,`팔레트 합치기·색 줄이기·어둡게 뒤 보호 칸 차이 ${r.d} (밖은 ${r.o}값 바뀜)`)}
// ---------- FX-03 compare ----------
const t3=await p.evaluate(async()=>{const f0=Array.from(fin),u0=undoSt.length;cmpStart('src');const r=lcd.getBoundingClientRect();return{f0,u0,r:[r.left,r.top,r.width,r.height]}});
await p.click('#bCmp').catch(()=>{});await p.evaluate(()=>{if(!cmp)cmpStart('src')});
await p.evaluate(()=>setZoom(3));await W8(200);
const rr=await p.evaluate(()=>{const r=lcd.getBoundingClientRect(),v=vport.getBoundingClientRect();return[Math.max(r.left,v.left)+40,Math.max(r.top,v.top)+60,Math.min(r.right,v.right)-40]});
await p.mouse.move(rr[0],rr[1]);await p.mouse.down();for(let k=0;k<=10;k++){await p.mouse.move(rr[0]+(rr[2]-rr[0])*k/10,rr[1]);}for(let k=10;k>=0;k--){await p.mouse.move(rr[0]+(rr[2]-rr[0])*k/10,rr[1])}await p.mouse.up();
await p.screenshot({path:'out/fx03.png'});
const t3b=await p.evaluate(()=>({f:Array.from(fin),u:undoSt.length,x:cmp&&cmp.x}));await p.click('#cmpOff');const z=await p.evaluate(()=>zoom);
ok('FX03',eq(t3.f0,t3b.f)&&t3.u0===t3b.u&&z===1,`분할선 왕복 후 픽셀·기록 그대로, 끝내면 배율 복귀(zoom ${z})`);

// ---------- cancel leaves no stray edits ----------
{const r=await p.evaluate(()=>{const e0=edits.size,f0=Array.from(fin);openTidy();document.getElementById('ctStr').value=15;ctPreview();document.getElementById('ctStr').value=3;ctPreview();ctClose(false);const e1=edits.size;
 openAdjust();const h=document.getElementById('aj_hue');h.value=40;h.dispatchEvent(new Event('input'));h.value=-20;h.dispatchEvent(new Event('input'));adjCancel();return{e0,e1,e2:edits.size,same:fin.every((v,i)=>v===f0[i])}});
 ok('UX04d',r.e0===r.e1&&r.e1===r.e2&&r.same,`색상 정리·색 조정 취소 후 손본 칸 수 그대로(${r.e0}→${r.e1}→${r.e2})`)}
// ---------- T06 versions ----------
await feed('fx/char1254.png','button');await go({mode:'conv',n:128,dest:'new'});
await p.evaluate(()=>{showTab('c','hist')});await p.click('#verTri');await W8(800);
const v0=await p.evaluate(()=>vers.map(v=>({name:v.name,c:v.colors,S:[v.S.k,v.S.sat,v.S.con,v.S.bri],px:Array.from(v.px)})));
const wid=await p.evaluate(()=>curId);
await p.reload();await W8(1800);
const v1=await p.evaluate(()=>({cur:curId,v:vers.map(v=>({name:v.name,c:v.colors,S:[v.S.k,v.S.sat,v.S.con,v.S.bri],px:Array.from(v.px)}))}));
ok('T06a',v1.cur===wid&&v1.v.length===3&&v1.v.every((v,i)=>eq(v.px,v0[i].px)&&v.S.join()===v0[i].S.join()),'재접속 후 버전 3개 복구: '+v1.v.map(v=>v.name+' '+v.c+'색').join(' / '));
const t6=await p.evaluate(()=>{const r={};const v=vers[0];verRestore(v);r.match=fin.every((x,i)=>x===v.px[i]);r.S=[S.k,S.sat,S.con];
 setTool('pen');setCur([0,255,0,255]);pushUndo();setCell(10*N+10,[0,255,0,255]);commit();
 r.v0same=vers[0].px[(10*N+10)*4+1]!==255||vers[0].px[(10*N+10)*4]!==0;r.indep=vers.every(v=>!(v.px[(10*N+10)*4]===0&&v.px[(10*N+10)*4+1]===255&&v.px[(10*N+10)*4+3]===255));
 const v2=vers[2];verRestore(v2);r.m2=fin.every((x,i)=>x===v2.px[i]);undoEdit();r.undoBack=fin[(10*N+10)*4+1]===255;return r});
ok('T06b',t6.match&&t6.m2&&t6.indep&&t6.undoBack,`복원 시 버전 픽셀과 일치(${t6.S}), 복원 후 수정이 버전에 안 섞임, 복원도 되돌리기 가능`);

// ---------- size change → copy work ----------
{await p.evaluate(()=>{setTool('pen');pushUndo();setCell(5,[1,2,3,255]);commit()});const w0=await p.evaluate(()=>({id:curId,n:works.length,N}));
 await p.click('#resSeg [data-n="64"]');const asked=await p.isVisible('#nAsk');await p.click('#nAskCopy');await W8(1500);
 const w1=await p.evaluate(()=>({id:curId,n:works.length,N,name:workName,e128:editsBy[128].size}));
 const orig=await p.evaluate(async id=>{const d=await idbGet('w:'+id);return{N:d.N,e:d.e128.k?d.e128.k.length:d.e128.length}},w0.id);
 ok('UX04e',asked&&w1.id!==w0.id&&w1.N===64&&w1.n===w0.n+1&&orig.N===128&&orig.e>0,`크기 바꾸기 → 물어봄, 사본 '${w1.name}' 64칸, 원본 작업은 128칸 그대로`)}
// ---------- T08 ----------
const pre=await st();await feed('fx/broken.png','drop');const post=await st();const toastT=await p.textContent('#toast');
ok('T08a',!await p.isVisible('#imp')&&eq(pre.fin,post.fin)&&pre.cur===post.cur,'손상 파일 → 창 안 뜸, 작업 그대로: '+toastT);
await p.evaluate(()=>{document.getElementById('file').dispatchEvent(new Event('change'))});const post2=await st();ok('T08b',eq(pre.fin,post2.fin),'파일 선택 취소(빈 선택) → 변화 없음');
const q=await p.evaluate(async()=>{const nv=vers.length;const P=IDBObjectStore.prototype,orig=P.put;P.put=function(){throw new DOMException('full','QuotaExceededError')};
 document.getElementById('verSave').click();await saving;await new Promise(r=>setTimeout(r,50));const t=document.getElementById('toast').textContent;P.put=orig;return{t,nv,after:vers.length}});
ok('T08c',/저장 공간이 부족/.test(q.t)&&q.after===q.nv+1,'저장 공간 부족 → 안내, 기존·새 버전 유지: '+q.t);
await p.evaluate(()=>saveNow());await W8(300);

// ---------- T07 old project ----------
// simulate an old work: strip new keys
await feed('fx/char1254.png','button');await go({mode:'conv',n:64,dest:'new'});
await p.evaluate(()=>{S.k=12;S.sat=15;S.con=10;S.lineFix=true;run();setCur([10,20,200,255]);pushUndo();for(let i=0;i<8;i++)setCell(30*N+20+i,[10,20,200,255]);commit()});
await p.evaluate(()=>saveNow());await W8(300);
const oldId=await p.evaluate(async()=>{const id=curId,d=await idbGet('w:'+id);delete d.vers;delete d.qsVer;delete d.srcInfo;for(const n of SIZES)delete d['p'+n];delete d.S.exact;
 /* old works stored the 512px canvas PNG, not the original file */ const c=srcCanvas;d.src=await new Promise(r=>c.toBlob(r,'image/png'));await idbTx(s=>s.put(d,'w:'+id));window.__oldFin=Array.from(fin);return id});
const oldFin=await p.evaluate(()=>window.__oldFin);
await p.reload();await W8(1800);
const t7=await p.evaluate(()=>({id:curId,fin:Array.from(fin),N,S:[S.k,S.sat,S.con,S.exact]}));
ok('T07a',t7.id===oldId&&t7.N===64&&eq(t7.fin,oldFin)&&t7.S.join()==='12,15,10,false','예전 형식 작업이 이전 설정·픽셀 그대로 열림(재변환 안 함)');
await p.click('.sp[data-mode="rig"]');await W8(300);await p.click('.sp[data-mode="anim"]');await W8(500);
const dls=[];p.on('download',d=>dls.push(d.suggestedFilename()));
await p.keyboard.press('Control+e');await W8(300);for(const id of ['sv1','svJ','svR','svS','svSJ'])await p.click('#'+id);await W8(800);
ok('T07b',dls.length>=5&&errs.length===0,'골격 → 애니메이션 → 내보내기: '+dls.join(', '));
await p.screenshot({path:'out/t07.png'});
console.log('ERRORS',errs);
fs.writeFileSync('out/results.json',JSON.stringify(R,null,1));await br.close()})();
