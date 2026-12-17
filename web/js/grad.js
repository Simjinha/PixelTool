/* ---------- 그라데이션 도구 ----------
   끌어서 방향(선형) 또는 반지름(원형)을 정하고 손을 떼면 칠해요. 칠하는 곳: 선택한 곳이 있으면 그 안, 없으면 누른 칸과 같은 색으로 이어진 곳.
   색은 주색 → 보조색 사이를 단계 수만큼 나눠요(OKLab). '바둑판 섞기'를 켜면 단계 사이를 4×4 무늬로 섞어서 도트답게 부드러워져요. */
let gr={shape:'lin',steps:4,dither:true},grDrag=null;
try{const v=JSON.parse(ls.get('dot32:grad')||'null');if(v&&['lin','rad'].includes(v.shape)&&v.steps>=2&&v.steps<=12)gr={...gr,...v}}catch(e){}
function grArea(p){if(sel)return fullMask(sel);const A=layerArr(actL()),i0=p.y*N+p.x,t=[...A.slice(i0*4,i0*4+4)],M=new Uint8Array(N*N),same=i=>(!t[3]&&!A[i*4+3])||(A[i*4]===t[0]&&A[i*4+1]===t[1]&&A[i*4+2]===t[2]&&A[i*4+3]===t[3]),st=[i0];M[i0]=1;
 while(st.length){const i=st.pop(),x=i%N,y=(i-x)/N;for(const [X,Y] of [[x-1,y],[x+1,y],[x,y-1],[x,y+1]]){if(X<0||Y<0||X>=N||Y>=N)continue;const j=Y*N+X;if(!M[j]&&same(j)){M[j]=1;st.push(j)}}}return M}
function grColors(){const a=lab(cur),b=lab(cur2),n=gr.steps,out=[];for(let k=0;k<n;k++){const t=n===1?0:k/(n-1),L=a[0]+(b[0]-a[0])*t,A=a[1]+(b[1]-a[1])*t,B=a[2]+(b[2]-a[2])*t;out.push(labFit(L,Math.hypot(A,B),Math.atan2(B,A)))}return out}
function grFill(a,b){const M=grArea(a),cols=grColors(),n=cols.length,dx=b.x-a.x,dy=b.y-a.y,len2=dx*dx+dy*dy||1,R=Math.sqrt(len2)||1,L=actL(),A=layerArr(L),B=new Uint8ClampedArray(A);
 for(let i=0;i<N*N;i++){if(!M[i])continue;const x=i%N,y=(i-x)/N;let t=gr.shape==='rad'?Math.hypot(x-a.x,y-a.y)/R:((x-a.x)*dx+(y-a.y)*dy)/len2;t=clamp(t,0,1);
  let f=t*(n-1),k=Math.floor(f);if(gr.dither&&k<n-1){const th=(BAYER[(y&3)*4+(x&3)]+.5)/16;if(f-k>th)k++}else k=Math.round(f);const c=cols[clamp(k,0,n-1)];B[i*4]=c[0];B[i*4+1]=c[1];B[i*4+2]=c[2];B[i*4+3]=255}
 uLabel='그라데이션';pushUndo();const w=writeLayer(L,B,A);if(!w){undoSt.pop();toast('칠할 칸이 없어요');return}commit()}
function drawGrad(lx,e,lw){if(!grDrag||!grDrag.b)return;const k=W/N,a=grDrag.a,b=grDrag.b;lx.lineWidth=3*lw;lx.strokeStyle='#ffffff';lx.beginPath();lx.moveTo((a.x+.5)*k,(a.y+.5)*k);lx.lineTo((b.x+.5)*k,(b.y+.5)*k);lx.stroke();lx.lineWidth=1.5*lw;lx.strokeStyle='#d4145a';lx.stroke();
 if(gr.shape==='rad'){lx.beginPath();lx.arc((a.x+.5)*k,(a.y+.5)*k,Math.hypot(b.x-a.x,b.y-a.y)*k,0,Math.PI*2);lx.stroke()}}
function syncGrad(){for(const b of $('grShape').children)b.setAttribute('aria-pressed',String(b.dataset.v===gr.shape));$('grSteps').value=gr.steps;$('grStepsV').textContent=gr.steps+'단계';$('grDither').checked=gr.dither;
 const c=$('grPrev');if(!c)return;c.width=gr.steps*8;c.height=8;const x=c.getContext('2d');grColors().forEach((col,i)=>{x.fillStyle=hex(col);x.fillRect(i*8,0,8,8)})}
const grSave=()=>{ls.set('dot32:grad',JSON.stringify(gr));syncGrad()};
$('grShape').addEventListener('click',e=>{const b=e.target.closest('button');if(!b)return;gr.shape=b.dataset.v;grSave()});
$('grSteps').addEventListener('input',()=>{gr.steps=+$('grSteps').value;grSave()});
$('grDither').addEventListener('change',()=>{gr.dither=$('grDither').checked;grSave()});
syncGrad();
