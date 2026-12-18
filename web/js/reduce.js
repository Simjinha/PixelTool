/* ---------- 색 줄이기 붓 ----------
   붓으로 문지른 칸(분홍으로 보여요)의 색을 손을 뗄 때 비슷한 색끼리 합쳐요.
   그 안에서 많이 쓴 색부터 대표로 삼고, 대표와 OKLab 거리 rd.tol/100 안의 색을 대표색으로 바꿔요(새 색은 만들지 않아요).
   고른 레이어에만, 선택 영역이 있으면 그 안에서만 바꿔요. 선택 메뉴의 '색 줄이기'는 선택 영역 전체에 같은 일을 해요. */
let rd={size:3,tol:8},rdStroke=null;
try{const v=JSON.parse(ls.get('dot32:reduce')||'null');if(v&&[1,3,5,9].includes(v.size)&&v.tol>=1&&v.tol<=30)rd={...rd,...v}}catch(e){}
/* M(N*N 지도) 안의 칸 색을 합친 새 픽셀 배열과 색 수 변화를 돌려줘요. */
function reduceIn(A,M){const cnt=new Map();
 for(let i=0;i<N*N;i++){if(!M[i])continue;const q=i*4;if(!A[q+3])continue;const k=A[q]<<16|A[q+1]<<8|A[q+2];cnt.set(k,(cnt.get(k)||0)+1)}
 const cs=[...cnt].sort((a,b)=>b[1]-a[1]).map(([k])=>({k,L:lab([k>>16&255,k>>8&255,k&255])})),th=(rd.tol/100)**2,reps=[],to=new Map();
 for(const c of cs){let best=null,bd=th;for(const r of reps){const d=dist(c.L,r.L);if(d<=bd){bd=d;best=r}}if(best)to.set(c.k,best.k);else reps.push(c)}
 const B=new Uint8ClampedArray(A);
 for(let i=0;i<N*N;i++){if(!M[i])continue;const q=i*4;if(!B[q+3])continue;const t=to.get(B[q]<<16|B[q+1]<<8|B[q+2]);if(t!==undefined){B[q]=t>>16&255;B[q+1]=t>>8&255;B[q+2]=t&255}}
 return{B:protKeep(B,A),from:cs.length,to:reps.length}}
function applyReduce(M,L){const A=layerArr(L),r=reduceIn(A,M);pushUndo();const n=writeLayer(L,r.B,A);
 if(!n){undoSt.pop();toast(r.from?`색 ${r.from}개가 서로 달라서 합칠 게 없어요. 비슷한 정도를 올려 봐요`:'색이 있는 칸이 없어요');return}
 commit();toast(`색 ${r.from}개 → ${r.to}개 (${n}칸 바뀜)`)}
function rdStart(p){dropFloat();const L=actL();rdStroke={M:new Uint8Array(N*N),L,last:p,inS:inSelFn()};rdMark(p);render()}
function rdMark(p){const s=rd.size,o=(s-1)>>1,r2=(s/2)**2+.01,S=rdStroke;
 for(let dy=0;dy<s;dy++)for(let dx=0;dx<s;dx++){if(s>=5&&(dx-o)**2+(dy-o)**2>r2)continue;const x=p.x-o+dx,y=p.y-o+dy;if(x<0||y<0||x>=N||y>=N)continue;const i=y*N+x;if(S.inS(i))S.M[i]=1}}
function rdMove(p){const S=rdStroke;if(!S||(p.x===S.last.x&&p.y===S.last.y))return;let x=S.last.x,y=S.last.y;const dx=Math.abs(p.x-x),dy=-Math.abs(p.y-y),sx=x<p.x?1:-1,sy=y<p.y?1:-1;let er=dx+dy;
 for(;;){rdMark({x,y});if(x===p.x&&y===p.y)break;const e2=2*er;if(e2>=dy){er+=dy;x+=sx}if(e2<=dx){er+=dx;y+=sy}}S.last=p;render()}
function rdEnd(){const S=rdStroke;rdStroke=null;if(!S)return;if(S.M.some(v=>v))applyReduce(S.M,S.L);else render()}
function syncReduce(){for(const b of $('rdSize').children)b.setAttribute('aria-pressed',String(+b.dataset.v===rd.size));$('rdTol').value=rd.tol;$('rdTolV').textContent=rd.tol}
$('rdSize').addEventListener('click',e=>{const b=e.target.closest('button');if(!b)return;rd.size=+b.dataset.v;ls.set('dot32:reduce',JSON.stringify(rd));syncReduce()});
$('rdTol').addEventListener('input',()=>{rd.tol=+$('rdTol').value;ls.set('dot32:reduce',JSON.stringify(rd));syncReduce()});
SEL_ACTS.reduce=()=>{if(!sel)return;dropFloat();applyReduce(fullMask(sel),actL())};
syncReduce();
