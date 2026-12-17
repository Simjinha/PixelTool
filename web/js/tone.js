/* ---------- 선택 영역 밝게·어둡게 ----------
   예전엔 HSL로 밝기만 낮춰서, 크림색처럼 흰빛 도는 색이 어두워지면 진한 노랑처럼 쨍해졌어요(HSL 채도가 그대로라서).
   이제 OKLab(사람 눈 기준 밝기)으로 밝기를 바꾸고, 색 진하기(채도)는 밝기에 맞춰 같이 줄여요.
   방식: natural 자연스럽게(어두워지면 살짝 푸른 쪽, 밝아지면 살짝 노란 쪽) · keep 색 그대로 · soft 차분하게(채도를 더 빼요).
   세기 1~5(한 단계 = 밝기 0.06). pal: 그림에 이미 있는 색 중 목표와 가장 가까운 더 어두운(밝은) 색으로 바꿔요. */
let tone={str:2,mode:'natural',pal:false};
try{const v=JSON.parse(ls.get('dot32:tone')||'null');if(v&&v.str>=1&&v.str<=5&&['natural','keep','soft'].includes(v.mode))tone={...tone,...v}}catch(e){}
const unlin=v=>Math.round(255*clamp(v<=.0031308?12.92*v:1.055*v**(1/2.4)-.055,0,1));
function labRgb([L,a,b]){const l=(L+.3963377774*a+.2158037573*b)**3,m=(L-.1055613458*a-.0638541728*b)**3,s=(L-.0894841775*a-1.291485548*b)**3;
 return[unlin(4.0767416621*l-3.3077115913*m+.2309699292*s),unlin(-1.2684380046*l+2.6097574011*m-.3413193965*s),unlin(-.0041960863*l-.7034186147*m+1.707614701*s)]}
function toneColor(c,dir){const [L,a,b]=lab(c),C=Math.hypot(a,b);let h=Math.atan2(b,a);const st=tone.str,nL=clamp(L+dir*.06*st,0,1);
 let nC=C*(L>0?Math.min(1,nL/Math.max(L,.05)):1)**(dir<0?.8:0);if(dir>0)nC=C*(1-.08*st);
 if(tone.mode==='soft')nC*=1-.12*st;
 if(tone.mode==='natural'&&C>.02){const tg=dir<0?4.6:1.75,dh=Math.atan2(Math.sin(tg-h),Math.cos(tg-h));h+=Math.sign(dh)*Math.min(Math.abs(dh),.07*st)}
 return labRgb([nL,nC*Math.cos(h),nC*Math.sin(h)])}
let tonePal=null;
function toneMap(cols,dir){const out=new Map();
 if(tone.pal&&!tonePal){const s=new Map();for(let i=0;i<N*N;i++){const q=i*4;if(fin[q+3]){const k=fin[q]<<16|fin[q+1]<<8|fin[q+2];if(!s.has(k))s.set(k,lab([fin[q],fin[q+1],fin[q+2]]))}}tonePal=[...s]}
 for(const k of cols){const c=[k>>16&255,k>>8&255,k&255];let r=toneColor(c,dir);
  if(tone.pal){const L0=lab(c)[0],T=lab(r);let best=null,bd=1e9;for(const [pk,pl] of tonePal){if(dir<0?pl[0]>=L0-.015:pl[0]<=L0+.015)continue;const d=((pl[0]-T[0])*.5)**2+((pl[1]-T[1])*2)**2+((pl[2]-T[2])*2)**2;/* 밝기보다 색 기운이 닮은 색을 먼저 */if(d<bd){bd=d;best=pk}}r=best===null?c:[best>>16&255,best>>8&255,best&255]}
  out.set(k,r)}
 return out}
function selCols(){const L=actL(),A=layerArr(L),M=fullMask(sel),cnt=new Map();for(let i=0;i<N*N;i++){if(!M[i])continue;const q=i*4;if(!A[q+3])continue;const k=A[q]<<16|A[q+1]<<8|A[q+2];cnt.set(k,(cnt.get(k)||0)+1)}return[...cnt].sort((a,b)=>b[1]-a[1]).map(e=>e[0])}
function applyTone(dir){if(!sel)return;dropFloat();tonePal=null;const L=actL(),A=layerArr(L),B=new Uint8ClampedArray(A),M=fullMask(sel),m=toneMap(selCols(),dir);
 for(let i=0;i<N*N;i++){if(!M[i])continue;const q=i*4;if(!B[q+3])continue;const r=m.get(B[q]<<16|B[q+1]<<8|B[q+2]);if(r){B[q]=r[0];B[q+1]=r[1];B[q+2]=r[2]}}
 pushUndo();const n=writeLayer(L,B,A);if(!n){undoSt.pop();toast(tone.pal?'그림에 더 '+(dir<0?'어두운':'밝은')+' 색이 없어요':'바뀐 칸이 없어요');return}commit();syncTone()}
/* 메뉴 안 미리보기: 고른 곳에서 많이 쓴 색 6개와, 어둡게·밝게 했을 때 색 */
function syncTone(){for(const b of $('toneStr').children)b.setAttribute('aria-pressed',String(+b.dataset.v===tone.str));for(const b of $('toneMode').children)b.setAttribute('aria-pressed',String(b.dataset.v===tone.mode));$('tonePal').checked=tone.pal;
 const pv=$('tonePrev');pv.textContent='';if(!sel||$('selMenu').hidden)return;tonePal=null;const cols=selCols().slice(0,6);if(!cols.length)return;const dk=toneMap(cols,-1),lt=toneMap(cols,1);
 for(const [lab2,m] of [['어둡게',dk],['원래',null],['밝게',lt]]){const row=document.createElement('div');row.className='tprow';const s=document.createElement('span');s.textContent=lab2;row.appendChild(s);
  for(const k of cols){const i=document.createElement('i');const c=m?m.get(k):[k>>16&255,k>>8&255,k&255];i.style.background=hex(c);row.appendChild(i)}pv.appendChild(row)}}
const toneSave=()=>{ls.set('dot32:tone',JSON.stringify(tone));syncTone()};
$('toneStr').addEventListener('click',e=>{const b=e.target.closest('button');if(!b)return;e.stopPropagation();tone.str=+b.dataset.v;toneSave()});
$('toneMode').addEventListener('click',e=>{const b=e.target.closest('button');if(!b)return;e.stopPropagation();tone.mode=b.dataset.v;toneSave()});
$('tonePal').addEventListener('change',()=>{tone.pal=$('tonePal').checked;toneSave()});
SEL_ACTS.dark=()=>applyTone(-1);SEL_ACTS.light=()=>applyTone(1);
syncTone();
