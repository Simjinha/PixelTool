/* ---------- 도트 크기 자유롭게 · 도트 → 벡터 ----------
   1) 크기 바꾸기 창(#dsz): 고른 곳 / 이 레이어 / 모든 레이어(애니메이션에서는 고른 곳 / 이 장 / 이 동작 모든 장)를 10~400% 또는 가로·세로 칸 수로.
      칸을 섞지 않아요: 키울 때는 가까운 칸 색, 줄일 때는 그 자리에 많은 색(빈 칸이 절반 넘으면 빈 칸). '선 살리기'를 켜면 가장 어두운 색이 있으면 그 색을 먼저 써서 선이 끊기지 않아요.
      가운데 자리를 지켜요. 모든 레이어는 같은 상자 기준이라 서로 어긋나지 않아요. 막대를 움직이면 바로 보이고, 취소하면 원래대로.
   2) 도트 → 벡터: 고른 칸(없으면 레이어 전체)을 같은 색으로 이어진 덩어리마다 채운 닫힌 벡터 선으로 바꿔 새 벡터 레이어에 넣어요.
      '모양 그대로'는 칸 테두리를 따라가서 찍으면 원래 도트와 똑같고, '매끈하게'는 계단 모서리를 줄여 키우거나 돌릴 때 매끈해요. */

/* ----- 크기 바꾸기 계산 ----- */
function dzResample(A,box,M,W2,H2,line,dk){const {x:bx,y:by,w,h}=box,out=new Uint8ClampedArray(W2*H2*4),inn=i=>!M||M[i];
 for(let y=0;y<H2;y++)for(let x=0;x<W2;x++){const sx0=Math.floor(x*w/W2),sx1=Math.max(sx0+1,Math.floor((x+1)*w/W2)),sy0=Math.floor(y*h/H2),sy1=Math.max(sy0+1,Math.floor((y+1)*h/H2));
  const cnt=new Map();let empty=0,tot=0,hasDk=false;
  for(let sy=sy0;sy<sy1;sy++)for(let sx=sx0;sx<sx1;sx++){const X=bx+sx,Y=by+sy;tot++;if(X<0||Y<0||X>=N||Y>=N){empty++;continue}const i=Y*N+X,q=i*4;if(!inn(i)||A[q+3]<128){empty++;continue}
   const k=A[q]<<16|A[q+1]<<8|A[q+2];cnt.set(k,(cnt.get(k)||0)+1);if(dk!=null&&k===dk)hasDk=true}
  if(!cnt.size||empty*2>tot)continue;let best=null,bn=0;if(line&&hasDk)best=dk;else for(const [k,n] of cnt)if(n>bn){bn=n;best=k}
  const o=(y*W2+x)*4;out[o]=best>>16&255;out[o+1]=best>>8&255;out[o+2]=best&255;out[o+3]=255}
 return out}
function dzDarkest(As,M){let dk=null,dl=1e9;for(const A of As)for(let i=0;i<N*N;i++){if(M&&!M[i])continue;const q=i*4;if(A[q+3]<128)continue;const l=luma([A[q],A[q+1],A[q+2]]);if(l<dl){dl=l;dk=A[q]<<16|A[q+1]<<8|A[q+2]}}return dk}
function dzBox(As,M,selBox){if(selBox)return selBox;let x0=N,y0=N,x1=-1,y1=-1;for(const A of As)for(let i=0;i<N*N;i++){if(M&&!M[i])continue;if(A[i*4+3]<128)continue;const x=i%N,y=(i/N)|0;if(x<x0)x0=x;if(x>x1)x1=x;if(y<y0)y0=y;if(y>y1)y1=y}
 return x1<0?null:{x:x0,y:y0,w:x1-x0+1,h:y1-y0+1}}
/* A0 → 상자 안을 비우고 W2×H2로 바꾼 조각을 같은 가운데에 찍은 새 배열, 그리고 찍힌 자리 마스크 */
function dzApply(A0,box,M,W2,H2,line,dk){const B=new Uint8ClampedArray(A0),R=dzResample(A0,box,M,W2,H2,line,dk),nx=box.x+Math.floor((box.w-W2)/2),ny=box.y+Math.floor((box.h-H2)/2),NM=new Uint8Array(N*N);
 for(let y=box.y;y<box.y+box.h;y++)for(let x=box.x;x<box.x+box.w;x++){if(x<0||y<0||x>=N||y>=N)continue;const i=y*N+x;if(!M||M[i])B[i*4+3]=0}
 for(let y=0;y<H2;y++)for(let x=0;x<W2;x++){const X=nx+x,Y=ny+y;if(X<0||Y<0||X>=N||Y>=N)continue;const i=Y*N+X;NM[i]=1;const o=(y*W2+x)*4;if(R[o+3])B.set(R.subarray(o,o+4),i*4)}
 return{B,NM}}

/* ----- 크기 바꾸기 창 ----- */
let dz=null;
function dzTargets(tg){
 if(mode==='anim'){const a=curA(),l=alCur(a),frs=tg==='all'&&!l.sh?a.frames:[curF()];return frs.map(fr=>{const g=apGet(fr,l);return{A0:g.A,put:B=>apPut(fr,l,B,g.P0)}})}
 const Ls=tg==='all'?[...(ly.bv?[null]:[]),...ly.L.filter(l=>!l.auto&&!isVec(l)&&l.vis)]:[actL()];
 return Ls.map(l=>{const A0=layerArr(l),m=l?new Map(l.d):new Map(edits);return{l,A0,m,put:B=>{if(l)l.d=new Map(m);else edits=editsBy[N]=new Map(m);writeLayer(l,B,A0)},restore:()=>{if(l)l.d=new Map(m);else edits=editsBy[N]=new Map(m)}}})}
function dzSel(){return mode==='anim'?asel:sel}
function openDsz(tg){const an=mode==='anim';if(!an){dropFloat();hideSelMenu();if(isVec(actL())&&tg!=='all'){toast('벡터 레이어는 레이어 탭의 크기 막대로 바꿔요');return}}
 else if(apIsVec(alCur())){toast('벡터 레이어는 그대로 크기를 바꿀 수 없어요. 고른 곳을 벡터로 만든 뒤 크기를 바꿔 보세요');return}
 if(dz)dzCancel(true);tg=tg||(dzSel()?'sel':'layer');if(tg==='sel'&&!dzSel())tg='layer';
 const S=dzSel(),M=tg==='sel'?(an?apMaskOf(S):fullMask(S)):null,T=dzTargets(tg),box=dzBox(T.map(t=>t.A0),M,tg==='sel'?{x:S.x,y:S.y,w:S.w,h:S.h}:null);
 if(!box){toast('바꿀 그림이 없어요');return}
 if(an){pause();pushA()}else{uLabel='도트 크기';pushUndo(true)}
 dz={an,tg,M,T,box,dk:dzDarkest(T.map(t=>t.A0),M),W:box.w,H:box.h};
 for(const b of $('dszTgt').children){b.setAttribute('aria-pressed',String(b.dataset.v===tg));b.disabled=b.dataset.v==='sel'&&!S}
 $('dszTgt').querySelector('[data-v="all"]').textContent=an?'이 동작 모든 장':'모든 레이어';$('dszTgt').querySelector('[data-v="layer"]').textContent=an?'이 장':'이 레이어';
 $('dszP').value=100;$('dszW').value=box.w;$('dszH').value=box.h;$('dsz').hidden=false;dzOut()}
function dzOut(){if(!dz)return;const p=Math.round(dz.W/dz.box.w*100);$('dszPV').textContent=p+'%';
 $('dszTarget').textContent=({sel:'고른 곳',layer:dz.an?'이 장':(actL()?actL().name:'바탕'),all:dz.an?'이 동작 모든 장':'보이는 모든 레이어'})[dz.tg]+(dz.an?` · ${alCur().id==='char'?'캐릭터':alCur().name}`:'');
 $('dszOut').textContent=`${dz.box.w}×${dz.box.h}칸 → ${dz.W}×${dz.H}칸`+(dz.W>N||dz.H>N?' · 캔버스 밖은 잘려요':'')}
function dzPreview(){if(!dz)return;const line=$('dszLine').checked;let NM=null;
 for(const t of dz.T){const r=dzApply(t.A0,dz.box,dz.M,dz.W,dz.H,line,dz.dk);t.put(r.B);NM=r.NM}
 if(dz.tg==='sel'&&NM){if(dz.an)asel=apFromMask(NM);else sel=fromMask(NM)}
 if(dz.an){render();drawStage()}else{lyKey='';commit()}dzOut()}
function dzSet(W,H,from){if(!dz)return;const b=dz.box,lock=$('dszLock').checked;W=clamp(Math.round(W)||1,1,N*4);H=clamp(Math.round(H)||1,1,N*4);
 if(lock){if(from==='h')W=Math.max(1,Math.round(H*b.w/b.h));else H=Math.max(1,Math.round(W*b.h/b.w))}
 dz.W=W;dz.H=H;if(from!=='w')$('dszW').value=W;if(from!=='h')$('dszH').value=H;if(from!=='p')$('dszP').value=clamp(Math.round(W/b.w*100),10,400);dzPreview()}
function dzCancel(keep){if(!dz)return;const d=dz;dz=null;if(d.an){undoAnim();aRedo.pop()}else{for(const t of d.T)t.restore();undoSt.pop();lyKey='';commit()}if(!keep)$('dsz').hidden=true}
function dzOk(){if(!dz)return;const d=dz;dz=null;$('dsz').hidden=true;
 if(d.W===d.box.w&&d.H===d.box.h){if(d.an){aUndo.pop()}else undoSt.pop();return}
 if(d.an){saveA();refreshAnim()}else{lyKey='';commit();saveSoon()}toast(`${d.box.w}×${d.box.h} → ${d.W}×${d.H}칸으로 바꿨어요. 되돌리기로 돌아갈 수 있어요`)}
$('dszP').addEventListener('input',()=>{if(!dz)return;const k=+$('dszP').value/100;dzSet(dz.box.w*k,dz.box.h*k,'p')});
$('dszW').addEventListener('input',()=>{if(dz&&+$('dszW').value>0)dzSet(+$('dszW').value,dz.H,'w')});
$('dszH').addEventListener('input',()=>{if(dz&&+$('dszH').value>0)dzSet(dz.W,+$('dszH').value,'h')});
for(const el of [$('dszW'),$('dszH')])el.addEventListener('keydown',e=>{e.stopPropagation();if(e.key==='Enter')dzOk()});
$('dszPre').addEventListener('click',e=>{const b=e.target.closest('[data-p]');if(!b||!dz)return;const k=+b.dataset.p/100;dzSet(dz.box.w*k,dz.box.h*k)});
$('dszLine').addEventListener('change',dzPreview);
$('dszTgt').addEventListener('click',e=>{const b=e.target.closest('[data-v]');if(!b||b.disabled||!dz||b.dataset.v===dz.tg)return;const k=dz.W/dz.box.w;dzCancel(true);openDsz(b.dataset.v);if(dz&&k!==1)dzSet(dz.box.w*k,dz.box.h*k)});
$('dszOk').onclick=dzOk;$('dszCancel').onclick=()=>dzCancel();
$('dsz').addEventListener('click',e=>{if(e.target.closest('[data-close]')){e.stopPropagation();dzCancel()}},true);
lcd.addEventListener('pointerdown',e=>{if(!$('dsz').hidden&&e.button!==1&&!spaceDown){e.stopImmediatePropagation();toast('크기 창을 닫으면 다시 그릴 수 있어요')}},true);

/* ----- 도트 → 벡터 ----- */
/* 칸 덩어리(같은 색, 4방향으로 이어짐)의 테두리를 칸 모서리를 따라 고리로 이어요. 바깥 고리 하나 + 구멍 고리들. */
function dtLoops(S){const E=new Map(),add=(ax,ay,bx,by)=>{const k=ax+','+ay;let l=E.get(k);if(!l)E.set(k,l=[]);l.push([bx,by])};
 for(const i of S){const x=i%N,y=(i/N)|0;
  if(y===0||!S.has(i-N))add(x,y,x+1,y);if(x===N-1||!S.has(i+1))add(x+1,y,x+1,y+1);if(y===N-1||!S.has(i+N))add(x+1,y+1,x,y+1);if(x===0||!S.has(i-1))add(x,y+1,x,y)}
 const loops=[];for(const [k0,l0] of E){while(l0.length){const [sx,sy]=k0.split(',').map(Number),pts=[[sx,sy]];let [cx,cy]=l0.pop();
   while(!(cx===sx&&cy===sy)){pts.push([cx,cy]);const l=E.get(cx+','+cy);if(!l||!l.length)break;[cx,cy]=l.pop()}loops.push(pts)}}
 /* 곧게 이어진 점은 빼고 모서리만 */
 return loops.map(L=>L.filter((p,i)=>{const a=L[(i-1+L.length)%L.length],b=L[(i+1)%L.length];return!((a[0]===p[0]&&p[0]===b[0])||(a[1]===p[1]&&p[1]===b[1]))})).filter(L=>L.length>=3)}
const dtArea=L=>{let s=0;for(let i=0;i<L.length;i++){const a=L[i],b=L[(i+1)%L.length];s+=a[0]*b[1]-b[0]*a[1]}return s/2};
/* 매끈하게: 닫힌 고리를 더글러스-포이커로 줄여요(허용 0.75칸) */
function dtSimplify(L,tol){if(L.length<=4)return L;const dp=(P)=>{if(P.length<3)return P;const a=P[0],b=P[P.length-1],dx=b[0]-a[0],dy=b[1]-a[1],len=Math.hypot(dx,dy)||1;let mi=0,md=0;
  for(let i=1;i<P.length-1;i++){const d=Math.abs(dy*P[i][0]-dx*P[i][1]+b[0]*a[1]-b[1]*a[0])/len;if(d>md){md=d;mi=i}}return md>tol?[...dp(P.slice(0,mi+1)).slice(0,-1),...dp(P.slice(mi))]:[a,b]};
 let far=0,fd=-1;for(let i=1;i<L.length;i++){const d=Math.hypot(L[i][0]-L[0][0],L[i][1]-L[0][1]);if(d>fd){fd=d;far=i}}
 const r=[...dp(L.slice(0,far+1)).slice(0,-1),...dp([...L.slice(far),L[0]]).slice(0,-1)];return r.length>=3?r:L}
function dtTrace(A,M,smooth){const seen=new Uint8Array(N*N),out=[],inn=i=>(!M||M[i])&&A[i*4+3]>=128,key=i=>A[i*4]<<16|A[i*4+1]<<8|A[i*4+2];
 for(let i0=0;i0<N*N;i0++){if(seen[i0]||!inn(i0))continue;const k=key(i0),S=new Set([i0]),st=[i0];seen[i0]=1;
  while(st.length){const i=st.pop(),x=i%N,y=(i/N)|0;for(const [X,Y] of [[x-1,y],[x+1,y],[x,y-1],[x,y+1]]){if(X<0||Y<0||X>=N||Y>=N)continue;const j=Y*N+X;if(!seen[j]&&inn(j)&&key(j)===k){seen[j]=1;S.add(j);st.push(j)}}}
  const P=l=>l.map(([x,y])=>({x,y,in:[0,0],out:[0,0]})),col=hex([k>>16&255,k>>8&255,k&255]),mk=L=>{L=[...L].sort((a,b)=>Math.abs(dtArea(b))-Math.abs(dtArea(a)));return{id:'p'+Date.now().toString(36)+out.length,col,w:0,closed:true,fill:col,pp:true,pts:P(L[0]),...(L.length>1?{holes:L.slice(1).map(P)}:{})}};
  const L=dtLoops(S);if(!L.length)continue;let path=mk(L);
  /* 매끈하게: 줄인 모양을 찍어 보고 원래 칸과 많이 다르면(8% 넘게, 작은 덩어리는 1칸 넘게) 그 덩어리는 모양 그대로 둬요 */
  if(smooth){const sp=mk(L.map(l=>dtSimplify(l,.6))),d=vRaster({paths:[sp]});let diff=0;for(const i of S)if(!d.has(i))diff++;for(const i of d.keys())if(!S.has(i))diff++;if(diff<=Math.max(1,S.size*.08))path=sp}
  out.push({n:S.size,p:path})}
 return out.sort((a,b)=>b.n-a.n).map(o=>o.p)}
function vecFromPx(smooth){
 if(mode==='anim'){const a=curA(),l=alCur(a),fr=curF();if(apIsVec(l)){toast('이미 벡터 레이어예요');return}const g=apGet(fr,l),M=asel?apMaskOf(asel):null,P=dtTrace(g.A,M,smooth);if(!P.length){toast('벡터로 바꿀 칸이 없어요');return}
  pause();pushA();const B=new Uint8ClampedArray(g.A);for(let i=0;i<N*N;i++)if((!M||M[i])&&B[i*4+3]>=128)B[i*4+3]=0;apPut(fr,l,B,g.P0);
  const L=alEnsure(a),id=alNewId(a),idx=L.findIndex(x=>x.id===l.id);L.splice(idx+1,0,{id,name:'벡터 '+id.slice(1),vis:true,op:1,kind:'vector'});fr.ly=fr.ly||{};fr.ly[id]={n:N,paths:P};aLy=id;asel=null;aflt=null;saveA();refreshAnim();
  toast(`벡터 선 ${P.length}개로 바꿨어요(이 장). 벡터 펜(K)으로 점을 고칠 수 있어요`);return}
 const L0=actL();if(isVec(L0)){toast('이미 벡터 레이어예요');return}dropFloat();hideSelMenu();const A=layerArr(L0),M=sel?fullMask(sel):null,P=dtTrace(A,M,smooth);if(!P.length){toast('벡터로 바꿀 칸이 없어요');return}
 uLabel='도트 → 벡터';lyOp(()=>{const B=new Uint8ClampedArray(A);for(let i=0;i<N*N;i++)if((!M||M[i])&&B[i*4+3]>=128)B[i*4+3]=0;writeLayer(L0,B,A);
  const id=newLid(),nl={id,name:'벡터 '+(ly.L.filter(isVec).length+1),vis:true,kind:'vector',paths:P,xf:{tx:0,ty:0,rot:0,s:100},d:new Map()};vSync(nl);const idx=L0?ly.L.indexOf(L0)+1:0;ly.L.splice(idx,0,nl);ly.act=id});
 sel=null;vCur=null;vSel=null;renderVec(true);toast(`벡터 선 ${P.length}개로 바꿨어요. 레이어 탭에서 크기·회전을 바꿔도 도트가 깨지지 않아요`)}
Object.assign(SEL_ACTS,{scaleFree:()=>openDsz('sel'),vecExact:()=>vecFromPx(false),vecSmooth:()=>vecFromPx(true)});
$('dszOpen').onclick=()=>openDsz();$('lyVec').onclick=()=>vecFromPx(false);
$('aScale').onclick=()=>openDsz();$('aDsz').onclick=()=>openDsz();$('aVec').onclick=()=>vecFromPx(false);$('aVecS').onclick=()=>vecFromPx(true);
