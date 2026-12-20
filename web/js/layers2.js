/* ---------- 레이어 더 하기: 불투명도·섞기, 아래 모양 안에만(clip), 가리기(mask), 투명 칸 잠금(lock), 묶음(g) ----------
   레이어 l 에 붙는 값: op(0~100), blend('normal'|'multiply'|'screen'|'overlay'|'add'|'darken'|'lighten'),
   clip(true면 바로 아래 '보통' 레이어에 칠한 칸 안에서만 보여요), lock(칠한 칸만 칠해져요), mask(가린 칸 Set), g(묶음 id).
   바탕 잠금은 ly.bl, 묶음 정보는 ly.gm = {id:{name,vis}}. */
let maskEdit=false;
const BLENDS={normal:'보통',multiply:'곱하기(어둡게 겹침)',screen:'스크린(밝게 겹침)',overlay:'오버레이(대비)',add:'더하기(빛)',darken:'더 어두운 색만',lighten:'더 밝은 색만'};
const bl1=(m,s,d)=>m==='multiply'?s*d/255:m==='screen'?255-(255-s)*(255-d)/255:m==='overlay'?(d<128?2*s*d/255:255-2*(255-s)*(255-d)/255):m==='add'?Math.min(255,s+d):m==='darken'?Math.min(s,d):m==='lighten'?Math.max(s,d):s;
const grpVis=l=>!l.g||!ly.gm||!ly.gm[l.g]||ly.gm[l.g].vis!==false;
/* 합성. 모디파이어(mods.js): 바탕 ly.bm → 레이어마다 l.mods(+아래에서 물려받은 rec 색 수정) → 묶음에 모디파이어가 있으면 묶음을 빈 버퍼에 따로 합성해 묶음 모디파이어를 건 뒤 얹어요. */
let clipNeed=true;
function compositeLayers(F,skipAuto,skipVA){
 if(ly.bv&&modsOn(ly.bm)){const r=modCells(bufCells(F),null,ly.bm),op=modOpacity(ly.bm);F.fill(0);for(const [i,c] of r){F.set(c,i*4);F[i*4+3]=Math.round(c[3]*op)}}
 const L=ly.L;
 /* 아래 모양 안에만(clip) 레이어가 없으면 칠한 칸 지도를 만들지 않아요(큰 캔버스에서 빨라요). */
 clipNeed=L.some(l=>l.clip);let clipA=null;if(clipNeed){clipA=new Uint8Array(N*N);for(let i=0;i<N*N;i++)clipA[i]=F[i*4+3]?1:0}
 for(let k=0;k<L.length;k++){const l=L[k];
  if(l.auto&&skipAuto)continue;
  if(skipVA&&l.kind==='vector'&&l.vanim)continue;
  if(l.auto==='outline'){const od=outlineCells(F);if(!skipVA)l.d=od;if(!l.vis)continue;for(const [i,c] of od){if(i>=N*N||!c[3])continue;F[i*4]=c[0];F[i*4+1]=c[1];F[i*4+2]=c[2];F[i*4+3]=255}continue}
  const g=l.g&&ly.gm&&ly.gm[l.g];
  if(g&&modsOn(g.mods)&&grpVis(l)){/* 묶음 격리 합성 */
   const T=new Uint8ClampedArray(N*N*4);let ca=clipA&&clipA.slice(),j=k;for(;j<L.length&&L[j].g===l.g&&!L[j].auto;j++){if(skipVA&&L[j].kind==='vector'&&L[j].vanim)continue;ca=compLayer(T,L[j],ca,j)}
   const r=modCells(bufCells(T),null,g.mods),B=new Uint8ClampedArray(N*N*4);for(const [i,c] of r)B.set(c,i*4);
   overBuf(F,B,modOpacity(g.mods));if(clipNeed){clipA=new Uint8Array(N*N);for(let i=0;i<N*N;i++)clipA[i]=B[i*4+3]?1:0}k=j-1;continue}
  clipA=compLayer(F,l,clipA,k)}}
/* 레이어 하나를 F에 얹고, 다음 레이어의 clip 기준(칠한 칸)을 돌려줘요. */
function compLayer(F,l,clipA,k){const shown=l.vis&&grpVis(l),m=l.blend||'normal';let d=l.d,mk=l.mask,op=(l.op??100)/100;
 const mods=[...(l.mods||[]),...inheritedMods(k)];if(modsOn(mods)){d=modCells(d,mk,mods);mk=null;op*=modOpacity(mods)}
 let next=null;if(!l.clip&&clipNeed)next=new Uint8Array(N*N);
 const NN=N*N,a255=Math.round(255*op);
 eachCell(d,(i,c,o)=>{if(i>=NN||!c[o+3]||(mk&&mk.has(i)))return;if(next&&shown)next[i]=1;if(!shown||op<=0)return;if(l.clip&&clipA&&!clipA[i])return;const q=i*4,da=F[q+3];
  if(!da){F[q]=c[o];F[q+1]=c[o+1];F[q+2]=c[o+2];F[q+3]=a255;return}
  for(let k=0;k<3;k++){const dd=F[q+k];F[q+k]=Math.round(dd+(bl1(m,c[o+k],dd)-dd)*op)}F[q+3]=Math.round(da+(255-da)*op)});
 return next||clipA}
/* 레이어 목록(바꿔 그림): 묶음 머리줄, 아래 모양 안에만 칠하는 레이어는 들여쓰기, 표시 딱지 */
function renderLayers(){const ul=$('lyList'),rows=[...ly.L.map((l,i)=>({l,i})).reverse(),{l:null}],
  key=N+'|'+ly.act+'|'+ly.bv+'|'+ly.bl+'|'+JSON.stringify(ly.bm||0)+'|'+maskEdit+'|'+JSON.stringify(ly.gm||{})+'|'+ly.L.map(l=>[l.id,l.vis,l.op,l.blend,l.clip,l.lock,l.g,l.mask?l.mask.size:0,JSON.stringify(l.mods||0),l.kind,l.vanim].join(':')).join();
 if(key!==lyKey){lyKey=key;ul.textContent='';const seenG=new Set();
  for(const {l} of rows){
   if(l&&l.g&&ly.gm&&ly.gm[l.g]&&!seenG.has(l.g)){seenG.add(l.g);const g=ly.gm[l.g],gid=l.g,h=document.createElement('li');h.className='ly grp';
    const eye=document.createElement('button');eye.type='button';eye.className='eye';eye.textContent=g.vis!==false?'보임':'숨김';eye.setAttribute('aria-pressed',String(g.vis!==false));eye.onclick=ev=>{ev.stopPropagation();g.vis=g.vis===false;commit();saveSoon()};
    const nm=document.createElement('input');nm.className='txt';nm.value=g.name;nm.maxLength=24;nm.setAttribute('aria-label','묶음 이름');nm.addEventListener('keydown',ev=>{ev.stopPropagation();if(ev.key==='Enter')nm.blur()});nm.addEventListener('change',()=>{g.name=nm.value.trim().slice(0,24)||g.name;saveSoon()});
    const ub=document.createElement('button');ub.type='button';ub.className='sb';ub.textContent='묶음 풀기';ub.onclick=ev=>{ev.stopPropagation();lyOp(()=>{for(const x of ly.L)if(x.g===gid)delete x.g;delete ly.gm[gid]})};
    const tag=document.createElement('span');tag.className='lname';tag.textContent='📁';h.append(eye,tag,nm,ub);ul.appendChild(h)}
   const li=document.createElement('li'),id=l?l.id:'base',on=ly.act===id;li.className='ly'+(on?' on':'')+(l&&l.g?' ing':'')+(l&&l.clip?' clip':'');li.dataset.id=id;
   const eye=document.createElement('button');eye.type='button';eye.className='eye';const vis=l?l.vis:ly.bv;eye.textContent=vis?'보임':'숨김';eye.setAttribute('aria-pressed',String(vis));eye.setAttribute('aria-label',(l?l.name:'바탕')+(vis?' 숨기기':' 보이기'));
   eye.onclick=ev=>{ev.stopPropagation();dropFloat();if(l)l.vis=!l.vis;else ly.bv=!ly.bv;commit();saveSoon()};
   const c=document.createElement('canvas');c.width=c.height=Math.min(N,64);
   let nm;if(l&&l.auto){nm=document.createElement('span');nm.className='lname';nm.textContent='외곽선 (자동)';const mb=document.createElement('button');mb.type='button';mb.className='sb olmerge';mb.textContent='그림에 합치기';mb.onclick=ev=>{ev.stopPropagation();mergeOutline()};li.append(mb)}
   else if(l){nm=document.createElement('input');nm.className='txt';nm.value=l.name;nm.maxLength=24;nm.setAttribute('aria-label','레이어 이름');nm.addEventListener('click',ev=>{ev.stopPropagation();selectLayer(id)});nm.addEventListener('keydown',ev=>{ev.stopPropagation();if(ev.key==='Enter')nm.blur()});nm.addEventListener('change',()=>{l.name=nm.value.trim().slice(0,24)||l.name;nm.value=l.name;sideLyNow();saveSoon()})}
   else{nm=document.createElement('span');nm.className='lname';nm.textContent='바탕 (변환 결과 + 손본 칸)'}
   const tags=document.createElement('span');tags.className='ltags';const t=[];if(l){if(l.clip)t.push('↳아래 안에만');if((l.op??100)<100)t.push((l.op??100)+'%');if(l.blend&&l.blend!=='normal')t.push(BLENDS[l.blend].split('(')[0]);if(l.kind==='vector')t.push(l.vanim?'벡터·동작':'벡터');if(l.lock)t.push('🔒');if(l.mask&&l.mask.size)t.push('가림 '+l.mask.size);if(modsOn(l.mods))t.push('✨'+l.mods.filter(m=>m.on).map(m=>MOD_NAME[m.t]).join('+'))}else{if(ly.bl)t.push('🔒');if(modsOn(ly.bm))t.push('✨'+ly.bm.filter(m=>m.on).map(m=>MOD_NAME[m.t]).join('+'))}tags.textContent=t.join(' · ');
   const cn=document.createElement('span');cn.className='cnt';
   li.prepend(eye,c,nm,tags,cn);li.onclick=()=>selectLayer(id);ul.appendChild(li)}}
 lyThumbs(ul);
 const i=lyIdx();$('lyUp').disabled=i<0||i>=ly.L.length-1;$('lyDown').disabled=i<0;$('lyMerge').disabled=i<0;$('lyDel').disabled=i<0;
 syncLyProps();sideLyNow();if(typeof renderMods==='function')renderMods();if(typeof renderVec==='function')renderVec()}
/* 레이어 작은 그림·칠한 칸 수: 그림(fin)이 바뀌었거나 목록을 새로 만들었을 때만. 큰 캔버스는 64칸으로 골라 뽑아 그려요. */
let lyThumbFin=null,lyThumbKey='';
function lyThumbs(ul){if(lyThumbFin===fin&&lyThumbKey===lyKey)return;lyThumbFin=fin;lyThumbKey=lyKey;const t=Math.min(N,64),NN=N*N,hasB=base.length===NN*4;
 let bc=-1;
 for(const li of ul.querySelectorAll('li[data-id]')){const id=li.dataset.id,l=id==='base'?null:ly.L.find(x=>x.id===id),c=li.querySelector('canvas');if(id!=='base'&&!l)continue;if(c.width!==t)c.width=c.height=t;
  const im=new ImageData(t,t),o=im.data;
  for(let y=0;y<t;y++){const sy=Math.floor((y+.5)*N/t);for(let x=0;x<t;x++){const i=sy*N+Math.floor((x+.5)*N/t),q=(y*t+x)*4,v=l?l.d.get(i):edits.get(i);
   if(v){o[q]=v[0];o[q+1]=v[1];o[q+2]=v[2];o[q+3]=v[3]}else if(!l&&hasB){const p=i*4;o[q]=base[p];o[q+1]=base[p+1];o[q+2]=base[p+2];o[q+3]=base[p+3]}}}
  c.getContext('2d').putImageData(im,0,0);
  let k=0;if(l){eachCell(l.d,(i,v,o)=>{if(i<NN&&v[o+3])k++})}
  else{if(bc<0){bc=0;if(hasB)for(let i=3;i<base.length;i+=4)if(base[i])bc++;eachCell(edits,(i,v,o)=>{if(i>=NN)return;const was=hasB&&base[i*4+3]>0;if(v[o+3]&&!was)bc++;else if(!v[o+3]&&was)bc--})}k=bc}
  li.querySelector('.cnt').textContent=k+'칸'}}
/* 고른 레이어 설정 */
function syncLyProps(){const L=actL(),base0=!L;$('lpOpRow').hidden=base0;$('lpBlendRow').hidden=base0;$('lpClipRow').hidden=base0;$('lpMaskRow').hidden=base0;$('lpGrpRow').hidden=base0;
 $('lpLock').checked=L?!!L.lock:!!ly.bl;if(L){$('lpOp').value=L.op??100;$('lpOpV').textContent=(L.op??100)+'%';$('lpBlend').value=L.blend||'normal';$('lpClip').checked=!!L.clip;$('lpMaskEd').checked=maskEdit;$('lpMaskN').textContent=L.mask&&L.mask.size?`가린 칸 ${L.mask.size}개`:'';$('lpUngroup').disabled=!L.g;$('lpGroup').disabled=lyIdx()<=0}
 if(base0&&maskEdit){maskEdit=false}}
const lpSet=(fn,label)=>{const L=actL();if(!L)return;uLabel=label;pushUndo(true);fn(L);lyKey='';commit();saveSoon()};
$('lpOp').addEventListener('change',()=>lpSet(L=>{L.op=+$('lpOp').value},'불투명도'));
$('lpOp').addEventListener('input',()=>{const L=actL();if(!L)return;L.op=+$('lpOp').value;$('lpOpV').textContent=L.op+'%';commit()});
$('lpBlend').addEventListener('change',()=>lpSet(L=>{L.blend=$('lpBlend').value},'섞기 방식'));
$('lpClip').addEventListener('change',()=>lpSet(L=>{L.clip=$('lpClip').checked},'아래 모양 안에만'));
$('lpLock').addEventListener('change',()=>{const L=actL();if(L)L.lock=$('lpLock').checked;else ly.bl=$('lpLock').checked;lyKey='';renderLayers();saveSoon();toast($('lpLock').checked?'이미 칠한 칸에만 칠해져요':'잠금을 풀었어요')});
$('lpMaskEd').addEventListener('change',()=>{maskEdit=$('lpMaskEd').checked;lyKey='';renderLayers();render();toast(maskEdit?'가리기 편집: 지우개로 가리고 연필로 다시 보여요. 칸은 지워지지 않아요':'가리기 편집을 껐어요')});
$('lpMaskClear').onclick=()=>lpSet(L=>{delete L.mask},'가리기 지우기');
$('lpMaskApply').onclick=()=>lpSet(L=>{if(L.mask){for(const i of L.mask)L.d.delete(i);delete L.mask}},'가리기 적용');
$('lpGroup').onclick=()=>{const i=lyIdx();if(i<=0)return;lyOp(()=>{const L=ly.L[i],B=ly.L[i-1];ly.gm=ly.gm||{};let g=B.g||L.g;if(!g){g='G'+Date.now().toString(36);ly.gm[g]={name:'묶음 '+(Object.keys(ly.gm).length+1),vis:true}}L.g=g;B.g=g});toast('아래 레이어와 묶었어요')};
$('lpUngroup').onclick=()=>{const L=actL();if(!L||!L.g)return;lyOp(()=>{const g=L.g;delete L.g;if(!ly.L.some(x=>x.g===g))delete ly.gm[g]})};
/* 가리기 편집 중엔 가린 칸을 빗금으로 보여 줘요 */
function drawMask(lx,cell,lw){const L=actL();if(!maskEdit||!L||!L.mask||mode!=='convert')return;lx.fillStyle='rgba(30,120,255,.35)';for(const i of L.mask)lx.fillRect(...cell(i%N,(i/N)|0))}
/* 다른 크기로 옮기기: 지금 보이는 그림(외곽선 자동 레이어 빼고)을 늘리지 않고 다른 크기 캔버스 가운데(또는 바닥)에 새 레이어로 넣어요. 그 크기의 바탕은 숨겨요. */
$('mvGo').onclick=()=>{const n=+$('mvN').value,an=$('mvAnchor').value;if(n===N){toast('지금과 같은 크기예요');return}
 const A=visibleNoAuto(),n0=N;let x0=n0,y0=n0,x1=-1,y1=-1;for(let i=0;i<n0*n0;i++)if(A[i*4+3]){const x=i%n0,y=(i/n0)|0;x0=Math.min(x0,x);x1=Math.max(x1,x);y0=Math.min(y0,y);y1=Math.max(y1,y)}
 if(x1<0){toast('옮길 그림이 없어요');return}const w=x1-x0+1,h=y1-y0+1;if(w>n||h>n){toast(`그림이 ${w}×${h}라 ${n}칸에 다 안 들어가요. 넘치는 곳은 잘려요`)}
 const ox=Math.floor((n-w)/2),oy=an==='bottom'?n-h-Math.max(1,Math.round(n/32)):Math.floor((n-h)/2),d=CM();
 for(let y=0;y<h;y++)for(let x=0;x<w;x++){const X=ox+x,Y=oy+y;if(X<0||Y<0||X>=n||Y>=n)continue;const q=((y0+y)*n0+x0+x)*4;if(A[q+3])d.set(Y*n+X,[A[q],A[q+1],A[q+2],255])}
 setN(n);lyOp(()=>{const l={id:newLid(),name:`${n0}에서 옮겨 온 그림`,vis:true,d};ly.L.splice(Math.max(0,ly.L.findIndex(x=>x.auto)>=0?ly.L.findIndex(x=>x.auto):ly.L.length),0,l);ly.act=l.id;ly.bv=false});toast(`${n}×${n}로 옮겼어요. 원래 바탕은 숨겨 뒀어요`)};
