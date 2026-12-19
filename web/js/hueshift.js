/* ---------- 휴 시프트 설정 + 캔버스 연동 (Phase 1) ----------
   램프 계산은 edit.js rampOf(c, HS). 여기서는 설정 패널과 '칠한 색과 연동'만 맡아요.
   연동: 슬라이더를 움직이기 시작할 때(되돌리기 한 칸) 바꾸기 전 램프와 같은 색을 쓴 칸을 모든 레이어에서 찾아 '몇 번째 단계인지'를 기억하고,
   움직이는 동안 그 칸들을 새 램프의 같은 단계 색으로 바꿔요. 기본색(가운데)·자동 외곽선·보호 칸은 그대로. */
const HS_UI=[['hsDh','dark','h',1,'°'],['hsDs','dark','s',1,'%'],['hsDl','dark','l',1,'%'],['hsDm','dark','m',100,'×'],['hsLh','light','h',1,'°'],['hsLs','light','s',1,'%'],['hsLl','light','l',1,'%']];
let hsSess=null;
function syncHS(){for(const [id,g,k,f,u] of HS_UI){$(id).value=Math.round(HS[g][k]*f);$(id+'V').textContent=(f===100?HS[g][k].toFixed(2):(HS[g][k]>0&&k==='s'?'+':'')+HS[g][k])+u}
 for(const b of $('hsN').children)b.setAttribute('aria-pressed',String(+b.dataset.v===HS.n))}
/* 지금 램프(P)와 같은 색을 쓴 칸 찾기 → [{l(null=바탕), i, off}] */
function hsScan(P){const r=rampOf(rampBase,P),m=(r.length-1)>>1,idx=new Map();r.forEach((h,k)=>{if(k!==m&&!idx.has(h)&&h!==hex(rampBase))idx.set(h,k-m)});
 const cells=[],PR=protBy[N];
 {const A=layerArr(null);for(let i=0;i<N*N;i++){const q=i*4;if(!A[q+3]||PR.has(i))continue;const o=idx.get(hex([A[q],A[q+1],A[q+2]]));if(o!==undefined)cells.push({l:null,i,off:o})}}
 for(const l of ly.L){if(l.auto)continue;for(const [i,c] of l.d){if(!c[3]||PR.has(i))continue;const o=idx.get(hex(c));if(o!==undefined)cells.push({l:l.id,i,off:o})}}
 return cells}
function hsApply(cells){const r=rampOf(rampBase),m=(r.length-1)>>1,cols=r.map(unhex);
 for(const x of cells){const c=cols[clamp(m+x.off,0,r.length-1)];
  if(x.l===null){const q=x.i*4,a=edits.get(x.i);edits.set(x.i,[c[0],c[1],c[2],a?a[3]:base[q+3]||255])}
  else{const l=ly.L.find(y=>y.id===x.l);if(!l)continue;const o=l.d.get(x.i);if(o)l.d.set(x.i,[c[0],c[1],c[2],o[3]])}}}
function hsCount(){const n=$('hsLink').checked?hsScan(HS).length:0;$('hsLinkN').textContent=$('hsLink').checked?(n?`지금 램프 색을 쓴 칸 ${n}개가 연동돼요`:'그림에 지금 램프 색을 쓴 칸이 없어요. 램프 색으로 칠하면 연동돼요'):''}
/* 값 바꾸기. 연동 중이면 바꾸기 전 램프 기준으로 칸을 찾아 두고(한 번만), 새 램프 색으로 바꿔요. */
function hsChange(fn){if($('hsLink').checked&&mode==='convert'&&!hsSess){const cells=hsScan(HS);hsSess={cells};if(cells.length){dropFloat();uLabel='휴 시프트 연동';pushUndo(true)}}
 fn();ls.set('dot32:hs',JSON.stringify(HS));syncHS();
 if(hsSess&&hsSess.cells.length){hsApply(hsSess.cells);commit()}else renderRamp()}
const hsEnd=()=>{if(hsSess){$('hsLinkN').textContent=hsSess.cells.length?`칸 ${hsSess.cells.length}개를 새 램프 색으로 바꿨어요. 되돌리기로 취소해요`:$('hsLinkN').textContent;hsSess=null;saveSoon()}};
for(const [id,g,k,f] of HS_UI){$(id).addEventListener('input',()=>hsChange(()=>{HS[g][k]=+$(id).value/f}));$(id).addEventListener('change',hsEnd)}
$('hsN').addEventListener('click',e=>{const b=e.target.closest('button');if(!b)return;hsChange(()=>{HS.n=+b.dataset.v});hsEnd()});
$('hsReset').onclick=()=>{hsChange(()=>{HS=clone(HS_DEF)});hsEnd()};
$('hsLink').addEventListener('change',hsCount);
/* 기본색이 바뀌면 연동 칸 수를 다시 세요(renderRamp에서 불러요). */
let hsBaseK='';function hsRelink(){const k=hex(rampBase)+N;if(k===hsBaseK)return;hsBaseK=k;if($('hsLink').checked&&!hsSess)hsCount()}
syncHS();
