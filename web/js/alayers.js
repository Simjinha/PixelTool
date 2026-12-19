/* ---------- 애니메이션 레이어 ----------
   동작마다 a.layers = [{id,name,vis,op,sh}] (아래 → 위). id 'char' = 캐릭터(골격으로 움직이는 그림 + 이 장 고친 칸 fr.px).
   캐릭터보다 아래에 있으면 뒤에, 위에 있으면 앞에 그려요.
   칸은 장마다 fr.ly[id] = {n, d:{"x,y":"#rrggbb"}}, '모든 장 공통'(sh)이면 a.lyD[id]. 크기가 다르면 배율에 맞춰 늘이거나 줄여요.
   전부 AN 안에 있어서 되돌리기(aUndo)·저장·내보내기(composite)가 그대로 따라와요. */
let aLy='char',alOpPushed=false,alKey='';
const AL_CHAR={id:'char',name:'캐릭터',vis:true,op:1};
const aLayers=(a=curA())=>a.layers&&a.layers.length?a.layers:[AL_CHAR];
function alEnsure(a=curA()){if(!a.layers||!a.layers.length)a.layers=[{...AL_CHAR}];return a.layers}
const alCur=(a=curA())=>{const L=aLayers(a);return L.find(l=>l.id===aLy)||L.find(l=>l.id==='char')||L[0]};
const alOwner=fr=>AN.find(a=>a.frames.includes(fr))||curA();
function alData(a,fr,l){return l.sh?(a.lyD&&a.lyD[l.id]):(fr.ly&&fr.ly[l.id])}
function alScale(pd){if(!pd||!pd.d)return null;const f=N/pd.n,u=Math.max(1,f),m=new Map();
 for(const k in pd.d){const c=pd.d[k];if(!c)continue;const [x0,y0]=k.split(',').map(Number),cc=unhex(c);
  for(let a=0;a<u;a++)for(let b=0;b<u;b++){const x=Math.floor(x0*f)+b,y=Math.floor(y0*f)+a;if(x<0||y<0||x>=N||y>=N)continue;m.set(y*N+x,cc)}}return m}
/* 캐릭터 그림(B)에 동작 레이어를 순서대로 겹쳐요(source-over). 레이어가 캐릭터 하나뿐이고 그대로면 B를 그대로 돌려줘요. */
function alCompose(fr,B){if(typeof alSkip!=='undefined'&&alSkip)return B;const a=alOwner(fr),L=aLayers(a);if(L.length===1&&L[0].vis!==false&&(L[0].op??1)>=1&&!modsOn(L[0].mods))return B;
 const out=new Uint8ClampedArray(N*N*4),ids=new Uint8Array(N*N);
 const over=(i,c,al,id)=>{if(al<=0)return;const q=i*4,da=out[q+3]/255,oa=al+da*(1-al);for(let k=0;k<3;k++)out[q+k]=Math.round((c[k]*al+out[q+k]*da*(1-al))/oa);out[q+3]=Math.round(oa*255);if(al>=.5||!ids[i])ids[i]=id};
 for(const l of L){if(l.vis===false)continue;const op=l.op??1;
  /* 모디파이어(외곽선·색 수정)는 레이어 칸에 바로 걸어요 */
  if(l.id==='char'){if(modsOn(l.mods)){const d=new Map();for(let i=0;i<N*N;i++){const q=i*4;if(B.px[q+3])d.set(i,[B.px[q],B.px[q+1],B.px[q+2],B.px[q+3]])}for(const [i,c] of modCells(d,null,l.mods))over(i,c,c[3]/255*op,B.ids[i])}
   else for(let i=0;i<N*N;i++){const A=B.px[i*4+3];if(A)over(i,B.px.subarray(i*4,i*4+3),A/255*op,B.ids[i])}continue}
  let m=l.kind==='vector'?apVecRaster(a,fr,l):alScale(alData(a,fr,l));if(m&&modsOn(l.mods))m=modCells(m,null,l.mods);if(m)for(const [i,c] of m)over(i,c,op*(c[3]??255)/255,0)}
 return{px:out,ids}}
/* 칠하기: 캐릭터면 예전처럼 fr.px, 아니면 고른 레이어 칸 */
function alPaint(fr,x,y,erase,col){const a=curA(),l=alCur(a);if(l.id==='char')return false;
 let box;if(l.sh){a.lyD=a.lyD||{};box=a.lyD}else{fr.ly=fr.ly||{};box=fr.ly}
 let pd=box[l.id];if(!pd||pd.n!==N){const m=alScale(pd),d={};if(m)for(const [i,c] of m)d[(i%N)+','+((i/N)|0)]=hex(c);pd=box[l.id]={n:N,d}}
 const k=x+','+y;if(erase){if(!(k in pd.d))return true;delete pd.d[k]}else{if(pd.d[k]===col)return true;pd.d[k]=col}
 render();drawStage();syncInspector();return true}
function alCount(fr){const a=curA(),l=alCur(a);if(l.kind==='vector'){const pd=alData(a,fr,l);return pd&&pd.paths?pd.paths.length:0}if(l.id==='char')return fr.px&&fr.px.d?Object.keys(fr.px.d).length:0;const pd=alData(a,fr,l);return pd&&pd.d?Object.keys(pd.d).length:0}
function alClear(){const a=curA(),l=alCur(a),fr=curF();if(l.id==='char'){if(fr.px)editA(()=>{delete fr.px});return}
 editA(()=>{if(l.sh){if(a.lyD)delete a.lyD[l.id]}else if(fr.ly){delete fr.ly[l.id];if(!Object.keys(fr.ly).length)delete fr.ly}})}
function alNewId(a){let k=1;while(aLayers(a).some(l=>l.id==='L'+k))k++;return'L'+k}
function alAdd(vec){editA(()=>{const a=curA(),L=alEnsure(a),id=alNewId(a),i=L.findIndex(l=>l.id===alCur(a).id);L.splice(i+1,0,{id,name:(vec?'벡터 ':'레이어 ')+id.slice(1),vis:true,op:1,...(vec?{kind:'vector'}:{})});aLy=id});if(vec)setATool('vpen');else if(aTool==='pose'||aTool==='vpen')setATool('pen')}
/* 벡터 레이어 → 픽셀 레이어: 장마다(공통이면 한 번) 선을 찍어 칸으로 바꿔요 */
function alBake(){const a=curA(),l=alCur(a);if(l.kind!=='vector')return;editA(()=>{const t=alEnsure(a).find(x=>x.id===l.id),conv=pd=>{if(!pd||!pd.paths)return null;const m=vRaster({paths:pd.paths}),d={};const n=pd.n||N;for(const [i,c] of m)d[(i%n)+','+((i/n)|0)]=hex(c);return{n,d}};
 const N0=N;try{if(t.sh){if(a.lyD&&a.lyD[l.id]){const pd=a.lyD[l.id];N=pd.n||N0;a.lyD[l.id]=conv(pd)}}else for(const f of a.frames)if(f.ly&&f.ly[l.id]){const pd=f.ly[l.id];N=pd.n||N0;f.ly[l.id]=conv(pd)}}finally{N=N0}delete t.kind});toast('픽셀 레이어로 바꿨어요. 되돌리기로 벡터로 돌아갈 수 있어요')}
function alDel(){const a=curA(),l=alCur(a);if(l.id==='char')return;editA(()=>{const L=alEnsure(a),i=L.indexOf(l);L.splice(i,1);if(a.lyD)delete a.lyD[l.id];for(const f of a.frames)if(f.ly){delete f.ly[l.id];if(!Object.keys(f.ly).length)delete f.ly}aLy=(L[Math.max(0,i-1)]||L[0]).id});toast('레이어를 지웠어요. 되돌리기로 살릴 수 있어요')}
function alMove(d){const a=curA(),L=aLayers(a),i=L.indexOf(alCur(a)),j=i+d;if(j<0||j>=L.length)return;editA(()=>{const M=alEnsure(a),t=M[i];M[i]=M[j];M[j]=t})}
/* 모든 장 공통 켜기: 지금 장 그림을 공통으로 / 끄기: 공통 그림을 모든 장에 나눠 넣기 */
function alShare(on){const a=curA(),l=alCur(a);if(l.id==='char'||!!l.sh===on)return;
 editA(()=>{const fr=curF();if(on){a.lyD=a.lyD||{};const pd=fr.ly&&fr.ly[l.id];if(pd)a.lyD[l.id]=clone(pd);else delete a.lyD[l.id];for(const f of a.frames)if(f.ly){delete f.ly[l.id];if(!Object.keys(f.ly).length)delete f.ly}l.sh=true}
  else{const pd=a.lyD&&a.lyD[l.id];if(pd)for(const f of a.frames){f.ly=f.ly||{};f.ly[l.id]=clone(pd)}if(a.lyD)delete a.lyD[l.id];delete l.sh}})}
function alCopyAll(){const a=curA(),l=alCur(a),fr=curF();if(l.id==='char'||l.sh)return;const pd=fr.ly&&fr.ly[l.id];
 editA(()=>{for(const f of a.frames){if(f===fr)continue;if(pd){f.ly=f.ly||{};f.ly[l.id]=clone(pd)}else if(f.ly){delete f.ly[l.id];if(!Object.keys(f.ly).length)delete f.ly}}});toast(`이 장의 '${l.name}' 그림을 모든 장에 넣었어요`)}
function renderAL(){const ul=$('alList');if(!ul)return;const a=curA(),L=aLayers(a),cur=alCur(a),ci=L.findIndex(l=>l.id==='char'),fr=curF();
 const key=a.id+'|'+cur.id+'|'+JSON.stringify(L)+'|'+L.map(l=>l.id==='char'?0:(alData(a,fr,l)?1:0)).join('');
 if(key!==alKey){alKey=key;ul.textContent='';if(typeof renderMods==='function')renderMods(true);
  L.map((l,i)=>({l,i})).reverse().forEach(({l,i})=>{const li=document.createElement('li'),on=l===cur;li.className='ly'+(on?' on':'');li.dataset.id=l.id;
   const eye=document.createElement('button');eye.type='button';eye.className='eye';const vis=l.vis!==false;eye.textContent=vis?'보임':'숨김';eye.setAttribute('aria-pressed',String(vis));eye.setAttribute('aria-label',l.name+(vis?' 숨기기':' 보이기'));
   eye.onclick=ev=>{ev.stopPropagation();editA(()=>{const M=alEnsure(a),t=M.find(x=>x.id===l.id);t.vis=t.vis===false})};
   let nm;if(l.id==='char'){nm=document.createElement('span');nm.className='lname';nm.textContent=l.name}
   else{nm=document.createElement('input');nm.className='txt';nm.value=l.name;nm.maxLength=20;nm.setAttribute('aria-label','레이어 이름');nm.addEventListener('keydown',ev=>{ev.stopPropagation();if(ev.key==='Enter')nm.blur()});nm.addEventListener('click',ev=>ev.stopPropagation());
    nm.addEventListener('focus',()=>{if(aLy!==l.id){aLy=l.id;syncInspector()}});nm.addEventListener('change',()=>{const v=nm.value.trim().slice(0,20);if(!v||v===l.name){nm.value=l.name;return}editA(()=>{alEnsure(a).find(x=>x.id===l.id).name=v})})}
   const tag=document.createElement('span');tag.className='note';tag.textContent=l.id==='char'?'골격':(l.kind==='vector'?'벡터 · ':'')+(l.sh?'공통 · ':'')+(i<ci?'뒤':'앞');
   li.append(eye,nm,tag);li.onclick=()=>{if(aLy===l.id)return;aLy=l.id;if(aTool==='pose'&&l.id!=='char')setATool('pen');else{render();syncInspector()}};ul.appendChild(li)})}
 const isC=cur.id==='char',i=L.indexOf(cur);
 $('alUp').disabled=i>=L.length-1;$('alDn').disabled=i<=0;$('alDel').disabled=isC;$('alSh').disabled=isC;$('alSh').checked=!!cur.sh;$('alCopy').disabled=isC||!!cur.sh;$('alBake').hidden=cur.kind!=='vector';
 const op=Math.round((cur.op??1)*100);if(document.activeElement!==$('alOp'))$('alOp').value=op;$('alOpV').textContent=op+'%';
 const n=alCount(fr);$('fpInfo').textContent=(isC?'캐릭터 · ':`${cur.name} · `)+(cur.kind==='vector'?(cur.sh?`모든 장 공통 선 ${n}개`:`이 장 선 ${n}개`):cur.sh?(n?`모든 장 공통 칸 ${n}개`:'모든 장 공통 칸 없음'):(n?`이 장에서 칠한 칸 ${n}개`:'이 장에서 칠한 칸 없음'));$('fpClear').disabled=!n;
 if(typeof apSyncCtx==='function'&&mode==='anim')apSyncCtx();$('fpClear').textContent=isC?'이 장 고친 칸 지우기':cur.sh?'이 레이어 지우기':'이 장 이 레이어 지우기'}
$('alAdd').onclick=()=>alAdd(false);$('alAddVec').onclick=()=>alAdd(true);$('alBake').onclick=alBake;$('alDel').onclick=alDel;$('alUp').onclick=()=>alMove(1);$('alDn').onclick=()=>alMove(-1);
$('alSh').addEventListener('change',e=>alShare(e.target.checked));$('alCopy').onclick=alCopyAll;
$('alOp').addEventListener('input',e=>{const a=curA(),l=alCur(a);if(!alOpPushed){pause();pushA();alOpPushed=true}const t=alEnsure(a).find(x=>x.id===l.id);t.op=+e.target.value/100;$('alOpV').textContent=e.target.value+'%';render();drawStage()});
$('alOp').addEventListener('change',()=>{if(!alOpPushed)return;alOpPushed=false;saveA();refreshAnim()});
