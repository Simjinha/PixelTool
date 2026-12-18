/* ---------- 팔레트 합치기 ----------
   그림에 쓴 색(보이는 레이어를 합친 그림 기준)을 모아 보여 주고, 고른 색들을 남길 색(대표색) 하나로 합쳐요.
   합치기는 모든 레이어(바탕 포함, 숨긴 레이어도)에 적용되고 되돌리기가 돼요. 비슷한 색 추천은 OKLab 거리로 묶어요. */
let pmSel=[],pmRep=null,pmSort='lum',pmTol=6,pmKey='';
const pmShown=()=>mode==='convert'&&tabSel.c==='pm';
/* 바뀔 색(대표색 빼고 고른 색) — 캔버스에 분홍으로 미리 보여요 */
const pmPreview=()=>pmShown()&&pmSel.length>1?new Set(pmSel.filter(h=>h!==pmRep)):null;
function pmSorted(cols){const a=[...cols.keys()];
 if(pmSort==='cnt')return a.sort((x,y)=>cols.get(y)-cols.get(x));
 if(pmSort==='hue')return a.sort((x,y)=>{const p=rgb2hsl(unhex(x)),q=rgb2hsl(unhex(y)),gp=p[1]<.12?-1:Math.floor(p[0]/15),gq=q[1]<.12?-1:Math.floor(q[0]/15);return gp-gq||p[2]-q[2]});
 return a.sort((x,y)=>luma(unhex(x))-luma(unhex(y)))}
/* 비슷한 색 묶음: 많이 쓴 색부터 대표로 삼고, 대표와 거리 pmTol/100 안의 색을 그 묶음에 넣어요. 색이 2개 이상인 묶음만. */
function pmGroups(cols){const cs=[...cols].sort((a,b)=>b[1]-a[1]).map(([h,n])=>({h,n,L:lab(unhex(h))})),th=(pmTol/100)**2,reps=[];
 for(const c of cs){let best=null,bd=th;for(const r of reps){const d=dist(c.L,r.L);if(d<=bd){bd=d;best=r}}if(best)best.g.push(c.h);else reps.push({...c,g:[c.h]})}
 return reps.filter(r=>r.g.length>1).map(r=>r.g)}
function pmSw(h,cols,cls,click){const b=document.createElement('button');b.type='button';b.className='sw '+(cls||'');b.style.background=h;b.title=`${h} · ${cols.get(h)||0}칸`;b.setAttribute('aria-label',`색 ${h}, ${cols.get(h)||0}칸`);b.onclick=click;return b}
function renderPal(cols,force){if(!pmShown())return;pmSel=pmSel.filter(h=>cols.has(h));if(pmRep&&!pmSel.includes(pmRep))pmRep=null;if(!pmRep&&pmSel.length)pmRep=pmSel.reduce((a,b)=>(cols.get(b)>cols.get(a)?b:a));
 const key=[...cols].join()+'|'+pmSel.join()+'|'+pmRep+'|'+pmSort+'|'+pmTol;if(key===pmKey&&!force)return;pmKey=key;
 $('pmN').textContent=cols.size+'색';for(const b of $('pmSort').children)b.setAttribute('aria-pressed',String(b.dataset.v===pmSort));
 /* 색이 많을 수 있어서 격자는 색 목록·정렬이 바뀔 때만 새로 만들고, 고를 때는 표시만 바꿔요. */
 const g=$('pmGrid'),on=new Set(pmSel),gk=[...cols.keys()].join()+pmSort;
 if(g.dataset.k!==gk){g.dataset.k=gk;g.textContent='';for(const h of pmSorted(cols)){const b=pmSw(h,cols,'',()=>{if(pmSel.includes(h))pmSel=pmSel.filter(x=>x!==h);else pmSel.push(h);render()});b.dataset.h=h;g.appendChild(b)}}
 for(const b of g.children)b.classList.toggle('pick',on.has(b.dataset.h));
 const sb=$('pmSel');sb.textContent='';for(const h of pmSel)sb.appendChild(pmSw(h,cols,h===pmRep?'rep':'',()=>{pmRep=h;render()}));
 const n=pmSel.length,moved=pmSel.filter(h=>h!==pmRep).reduce((s,h)=>s+(cols.get(h)||0),0);
 $('pmSelN').textContent=n?`${n}색 · 바뀔 칸 ${moved}개`:'';$('pmSelBox').hidden=!n;$('pmGo').disabled=n<2;$('pmGo').textContent=n<2?'색을 2개 이상 골라요':`${n}색을 대표색 하나로 합치기`;
 $('pmTolV').textContent=pmTol;const gb=$('pmGroups'),gk2=[...cols.keys()].join()+pmTol;if(gb.dataset.k===gk2)return;gb.dataset.k=gk2;const gs=pmGroups(cols);gb.textContent='';
 gs.slice(0,40).forEach(gr=>{const row=document.createElement('div');row.className='pmrow';for(const h of gr)row.appendChild(pmSw(h,cols,h===gr[0]?'rep':'',()=>{pmSel=gr.slice();pmRep=h;render()}));
  const go=document.createElement('button');go.type='button';go.className='sb';go.textContent='합치기';go.onclick=()=>pmMerge([[gr,gr[0]]]);row.appendChild(go);gb.appendChild(row)});
 $('pmGroupN').textContent=gs.length?`묶음 ${gs.length}개 · ${cols.size}색 → ${cols.size-gs.reduce((s,g)=>s+g.length-1,0)}색`+(gs.length>40?' (40개까지 보여요)':''):'비슷한 색 묶음이 없어요';$('pmAll').disabled=!gs.length}
/* 합치기: [[색들, 대표색], ...] 을 모든 레이어에 한 번에 적용 */
function pmMerge(list){const to=new Map();for(const [g,rep] of list){const c=unhex(rep);for(const h of g)if(h!==rep)to.set(h,c)}if(!to.size)return;
 dropFloat();pushUndo(true);let n=0;
 for(const l of [null,...ly.L]){const A=layerArr(l),B=new Uint8ClampedArray(A);for(let i=0;i<N*N;i++){const q=i*4;if(!A[q+3])continue;const c=to.get(hex([A[q],A[q+1],A[q+2]]));if(c){B[q]=c[0];B[q+1]=c[1];B[q+2]=c[2]}}n+=writeLayer(l,protKeep(B,A),A)}
 if(!n){undoSt.pop();toast('바뀐 칸이 없어요');return}
 pmSel=[];pmRep=null;lyKey='';commit();saveSoon();toast(`${to.size}색을 합쳤어요 (${n}칸). 되돌리기로 취소해요`)}
$('pmGo').onclick=()=>{if(pmSel.length>1)pmMerge([[pmSel,pmRep]])};
$('pmClear').onclick=()=>{pmSel=[];pmRep=null;render()};
$('pmAll').onclick=()=>pmMerge(pmGroups(colorsOf(fin)).map(g=>[g,g[0]]));
$('pmSort').addEventListener('click',e=>{const b=e.target.closest('button');if(b){pmSort=b.dataset.v;render()}});
$('pmTol').addEventListener('input',e=>{pmTol=+e.target.value;render()});
