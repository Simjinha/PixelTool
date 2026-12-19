/* ---------- 비파괴 모디파이어 (Phase 1) ----------
   원본 칸(l.d)은 그대로 두고, 합성할 때만 색 수정·외곽선을 얹어요.
   붙는 곳: 레이어 l.mods, 바탕 ly.bm, 묶음 ly.gm[g].mods — 모두 같은 배열 모양.
   { t:'color', on, h(-180~180°), s(-100~100), l(-100~100), c(-100~100), o(0~100), rec }
   { t:'outline', on, w(1~4), col:'#rrggbb', pos:'outer'|'center'|'inner', cn:4|8 }
   배열은 고칠 때마다 새로 만들어 끼워요(되돌리기 스냅샷이 얕은 복사라서 제자리 수정 금지). */
const MOD_DEF={color:{t:'color',on:true,h:0,s:0,l:0,c:0,o:100,rec:false},outline:{t:'outline',on:true,w:1,col:'#2a1a12',pos:'outer',cn:4}};
const MOD_NAME={color:'색 수정',outline:'외곽선'};
const modsOn=a=>Array.isArray(a)&&a.some(m=>m&&m.on);
const modOpacity=a=>(a||[]).reduce((k,m)=>m.on&&m.t==='color'?k*clamp(m.o??100,0,100)/100:k,1);
/* 색 하나 바꾸기(OKLCh). 같은 색은 캐시해요. */
function colorFn(m){const cache=new Map(),H=(m.h||0)*Math.PI/180,Sk=1+(m.s||0)/100,Lk=(m.l||0)/100,Ck=1+(m.c||0)/100;
 return c=>{const k=c[0]<<16|c[1]<<8|c[2];let v=cache.get(k);if(v)return v;
  const [L0,a,b]=lab(c);let L=L0,C=Math.hypot(a,b),h=Math.atan2(b,a)+H;C*=Math.max(0,Sk);
  L=Lk>0?L+(1-L)*Lk:L+L*Lk;L=clamp(.5+(L-.5)*Ck,0,1);v=labFit(L,C,h);cache.set(k,v);return v}}
/* 외곽선: 칸 지도 d(칠한 칸)의 바깥 w칸 / 안쪽 가장자리 w칸 */
function outlineFn(d,m){const w=clamp(m.w|0||1,1,4),col=unhex(/^#[0-9a-f]{6}$/i.test(m.col||'')?m.col:'#2a1a12'),d8=m.cn==8;
 const inN=m.pos==='inner'?w:m.pos==='center'?w>>1:0,outN=w-inN,A=new Uint8Array(N*N),out=new Map(d),C=[col[0],col[1],col[2],255];for(const i of d.keys())if(i<N*N)A[i]=1;
 /* 한 겹 찾기: want=0이면 칠한 칸 옆 빈 칸(바깥), want=1이면 빈 칸(또는 캔버스 끝) 옆 칠한 칸(안쪽) */
 const ring=(cur,want)=>{const e=[];for(let y=0;y<N;y++)for(let x=0;x<N;x++){const i=y*N+x;if(cur[i]!==want)continue;let hit=false;
   for(let dy=-1;dy<=1&&!hit;dy++)for(let dx=-1;dx<=1;dx++){if(!dx&&!dy||(!d8&&dx&&dy))continue;const X=x+dx,Y=y+dy,inb=X>=0&&Y>=0&&X<N&&Y<N;if(want?(!inb||!cur[Y*N+X]):(inb&&cur[Y*N+X])){hit=true;break}}
   if(hit)e.push(i)}return e};
 if(outN){const cur=A.slice();for(let p=0;p<outN;p++)for(const i of ring(cur,0)){cur[i]=1;out.set(i,C)}}
 if(inN){const cur=A.slice();for(let p=0;p<inN;p++)for(const i of ring(cur,1)){cur[i]=0;out.set(i,C)}}
 return out}
/* 칸 지도에 모디파이어 스택을 순서대로. mk = 가린 칸(먼저 빼요). 결과는 새 Map. */
function modCells(d,mk,mods){let r=new Map();for(const [i,c] of d)if(c[3]&&!(mk&&mk.has(i))&&i<N*N)r.set(i,c);
 for(const m of mods||[]){if(!m||!m.on)continue;
  if(m.t==='color'){if(!(m.h||m.s||m.l||m.c))continue;const f=colorFn(m),n=new Map();for(const [i,c] of r){const v=f(c);n.set(i,[v[0],v[1],v[2],c[3]])}r=n}
  else if(m.t==='outline')r=outlineFn(r,m)}
 return r}
/* 하위에도 적용(rec): clip으로 이어진 위 레이어는 아래 기준 레이어(또는 바탕)의 rec 색 수정을 물려받아요. */
function inheritedMods(k){const L=ly.L;if(!L[k]||!L[k].clip)return [];let j=k-1;while(j>=0&&L[j].clip&&!L[j].auto)j--;
 const src=j<0?ly.bm:L[j].mods;return (src||[]).filter(m=>m&&m.on&&m.t==='color'&&m.rec)}
/* 버퍼(N×N RGBA) ↔ 칸 지도 */
const bufCells=B=>{const d=new Map();for(let i=0;i<N*N;i++)if(B[i*4+3])d.set(i,[B[i*4],B[i*4+1],B[i*4+2],B[i*4+3]]);return d};
/* 버퍼 T를 F 위에 '보통'으로 얹기(알파 합성), 불투명도 op(0~1) */
function overBuf(F,T,op){for(let i=0;i<N*N;i++){const q=i*4,sa=T[q+3]/255*op;if(!sa)continue;const da=F[q+3]/255,oa=sa+da*(1-sa);
 for(let k=0;k<3;k++)F[q+k]=Math.round((T[q+k]*sa+F[q+k]*da*(1-sa))/oa);F[q+3]=Math.round(oa*255)}}
/* 지금 모디파이어 결과를 레이어(또는 바탕) 칸에 굽고 모디파이어를 비워요. */
function bakeMods(){const L=actL();const mods=L?L.mods:ly.bm;if(!modsOn(mods)){toast('켜진 모디파이어가 없어요');return}
 uLabel='모디파이어 굽기';pushUndo(true);
 if(L){const r=modCells(L.d,L.mask,mods),op=modOpacity(mods);L.d=r;delete L.mask;L.mods=[];if(op<1)L.op=Math.round((L.op??100)*op)}
 else{const A=layerArr(null),r=modCells(bufCells(A),null,ly.bm),B=new Uint8ClampedArray(N*N*4);for(const [i,c] of r)B.set(c,i*4);writeLayer(null,protKeep(B,A),A);ly.bm=[]}
 lyKey='';commit();renderMods();saveSoon();toast('모디파이어를 그림에 구웠어요. 되돌리기로 취소해요')}

/* ---------- 패널 ---------- */
let modTgt='layer',modPushed=false,modLive=false,modKey='';
/* 지금 고치는 모디파이어 배열이 붙은 곳 */
function modHost(){const L=actL();if(modTgt==='group'&&L&&L.g&&ly.gm&&ly.gm[L.g])return{kind:'group',o:ly.gm[L.g],name:'묶음 '+ly.gm[L.g].name};
 return L?{kind:'layer',o:L,name:L.name}:{kind:'base',o:ly,name:'바탕'}}
const getMods=h=>(h.kind==='base'?h.o.bm:h.o.mods)||[];
const setMods=(h,a)=>{if(h.kind==='base')h.o.bm=a;else h.o.mods=a};
/* 고치기: 한 번 끄는 동안(슬라이더 끌기) 되돌리기는 한 칸 */
function modEdit(fn,live){modLive=!!live;const h=modHost();if(!modPushed){uLabel='모디파이어';pushUndo(true);modPushed=true}setMods(h,fn(getMods(h).map(m=>({...m}))));lyKey='';commit();if(!live)renderMods(true)}
const modDone=()=>{modPushed=false;modLive=false;saveSoon()};
function renderMods(force){const box=$('modList');if(!box||(modLive&&!force))return;const L=actL(),h=modHost(),mods=getMods(h),key=N+'|'+modTgt+'|'+ly.act+'|'+(L&&L.g)+'|'+JSON.stringify(mods)+'|'+JSON.stringify(ly.gm||0);if(key===modKey&&!force)return;modKey=key;
 const inG=!!(L&&L.g&&ly.gm&&ly.gm[L.g]);$('modTgtRow').hidden=!inG;if(!inG&&modTgt==='group')modTgt='layer';
 for(const b of $('modTgt').children)b.setAttribute('aria-pressed',String(b.dataset.v===modTgt));
 $('modFor').textContent=h.kind==='group'?`묶음 「${ly.gm[L.g].name}」 전체에 걸려요`:`「${h.name}」에 걸려요`;
 $('modBake').disabled=h.kind==='group'||!modsOn(mods);$('modBake').hidden=h.kind==='group';
 $('modSum').textContent=mods.length?`${mods.filter(m=>m.on).length}/${mods.length}개 켜짐`:'';
 box.textContent='';
 mods.forEach((m,k)=>{const card=document.createElement('div');card.className='modc'+(m.on?'':' off');
  const head=document.createElement('div');head.className='modh';
  const on=document.createElement('input');on.type='checkbox';on.checked=!!m.on;on.setAttribute('aria-label',MOD_NAME[m.t]+' 켜기');on.onchange=()=>{modEdit(a=>{a[k].on=on.checked;return a});modDone()};
  const t=document.createElement('b');t.textContent=MOD_NAME[m.t]||m.t;
  const btn=(txt,lab,fn,dis)=>{const b=document.createElement('button');b.type='button';b.className='sb';b.textContent=txt;b.setAttribute('aria-label',lab);b.disabled=!!dis;b.onclick=()=>{modEdit(fn);modDone()};return b};
  head.append(on,t,btn('▲','위로(먼저 적용)',a=>{[a[k-1],a[k]]=[a[k],a[k-1]];return a},k===0),btn('▼','아래로(나중에 적용)',a=>{[a[k+1],a[k]]=[a[k],a[k+1]];return a},k===mods.length-1),btn('빼기',MOD_NAME[m.t]+' 빼기',a=>{a.splice(k,1);return a}));card.appendChild(head);
  const slider=(key,lab,min,max,unit)=>{const f=document.createElement('div');f.className='f';const l=document.createElement('div');l.className='lab';const s=document.createElement('span');s.textContent=lab;const o=document.createElement('output');o.textContent=(m[key]??0)+unit;l.append(s,o);
   const r=document.createElement('input');r.type='range';r.min=min;r.max=max;r.step=1;r.value=m[key]??0;r.dataset.k=key;r.setAttribute('aria-label',MOD_NAME[m.t]+' '+lab);
   r.addEventListener('input',()=>{o.textContent=r.value+unit;modEdit(a=>{a[k][key]=+r.value;return a},true)});r.addEventListener('change',()=>{modDone();renderMods(true)});
   r.addEventListener('dblclick',()=>{const d=MOD_DEF[m.t][key];r.value=d;o.textContent=d+unit;modEdit(a=>{a[k][key]=d;return a});modDone()});f.append(l,r);card.appendChild(f)};
  if(m.t==='color'){slider('h','색조 Hue',-180,180,'°');slider('s','채도 Saturation',-100,100,'');slider('l','명도 Lightness',-100,100,'');slider('c','대비 Contrast',-100,100,'');slider('o','불투명도 Opacity',0,100,'%');
   if(h.kind!=='group'){const c=document.createElement('label');c.className='ck';const i=document.createElement('input');i.type='checkbox';i.checked=!!m.rec;i.onchange=()=>{modEdit(a=>{a[k].rec=i.checked;return a});modDone()};c.append(i,'하위에도 적용 (위에 \'아래 모양 안에만\'으로 붙은 레이어까지)');card.appendChild(c)}}
  else if(m.t==='outline'){slider('w','두께 Thickness',1,4,'칸');
   const row=document.createElement('div');row.className='row';
   const ci=document.createElement('input');ci.type='color';ci.value=m.col||'#2a1a12';ci.setAttribute('aria-label','외곽선 색');ci.addEventListener('input',()=>modEdit(a=>{a[k].col=ci.value;return a},true));ci.addEventListener('change',()=>{modDone();renderMods(true)});
   const cb=document.createElement('button');cb.type='button';cb.className='sb';cb.textContent='주색 쓰기';cb.onclick=()=>{modEdit(a=>{a[k].col=hex(cur);return a});modDone()};
   const sel=(opts,key,lab)=>{const s=document.createElement('select');s.setAttribute('aria-label',lab);for(const [v,t] of opts){const o=document.createElement('option');o.value=v;o.textContent=t;o.selected=String(m[key])===String(v);s.appendChild(o)}s.onchange=()=>{modEdit(a=>{a[k][key]=key==='cn'?+s.value:s.value;return a});modDone()};return s};
   row.append(ci,cb,sel([['outer','바깥 Outer'],['center','가운데 Center'],['inner','안쪽 Inner']],'pos','외곽선 위치'),sel([[4,'모서리 없이'],[8,'모서리까지']],'cn','외곽선 모서리'));card.appendChild(row)}
  box.appendChild(card)});
 $('modEmpty').hidden=mods.length>0}
$('modTgt').addEventListener('click',e=>{const b=e.target.closest('button');if(!b)return;modTgt=b.dataset.v;renderMods(true)});
$('modAddColor').onclick=()=>{modEdit(a=>[...a,{...MOD_DEF.color}]);modDone()};
$('modAddOutline').onclick=()=>{modEdit(a=>[...a,{...MOD_DEF.outline,col:hex(cur)}]);modDone()};
$('modBake').onclick=bakeMods;
