/* ---------- 애니메이션 그리기 도구 ----------
   그리기 화면 도구를 동작 장(frame)에도 써요. 칠하는 곳 = 지금 장 · 고른 애니메이션 레이어(alayers.js).
   모든 도구는 같은 길을 거쳐요: apGet(fr,l) → 칸 배열 A(N×N RGBA) → 고치기 → apPut(fr,l,A).
   - 캐릭터 레이어: A = 자세 잡은 캐릭터 + 이 장 고친 칸. 쓸 때는 자세만 잡은 그림(P0)과 다른 칸만 fr.px에 남겨요('' = 지움).
   - 다른 레이어: A = 그 레이어 칸. 칸이 있는 곳만 fr.ly[id](또는 공통이면 a.lyD[id])에 남겨요.
   - 벡터 레이어(kind:'vector'): 칸 대신 선(paths)을 장마다 저장하고 벡터 펜으로 고쳐요. 그릴 때마다 vRaster로 찍어요.
   선택(asel)은 그림 좌표 마스크 {x,y,w,h,m}, 떠 있는 조각(aflt)은 옮기는 동안만 살아 있어요. 복사한 조각(clip)은 그리기 화면과 같이 써요. */
const AP_TOOLS=['pen','erase','fill','line','rect','shade','sel','lasso','wand','grad','smudge','reduce','swap','vpen'];
const AP_NAME={pen:'연필',erase:'지우개',fill:'채우기',line:'직선',rect:'사각형',shade:'명암 붓',sel:'사각 선택',lasso:'올가미 선택',wand:'마술봉',grad:'그라데이션',smudge:'문지르기 붓',reduce:'색 줄이기 붓',swap:'색 바꾸기',vpen:'벡터 펜'};
let alSkip=false,asel=null,aflt=null,apS=null,avCur=null,avSel=null,aswAll=false,awCont=true;
const apIsSel=t=>t==='sel'||t==='lasso'||t==='wand';
const apMaskOf=s=>{const M=new Uint8Array(N*N);if(!s)return M;for(let y=0;y<s.h;y++)for(let x=0;x<s.w;x++){const X=s.x+x,Y=s.y+y;if(X<0||Y<0||X>=N||Y>=N||!s.m[y*s.w+x])continue;M[Y*N+X]=1}return M};
const apFromMask=M=>{let x0=N,y0=N,x1=-1,y1=-1;for(let i=0;i<N*N;i++)if(M[i]){const x=i%N,y=(i/N)|0;if(x<x0)x0=x;if(x>x1)x1=x;if(y<y0)y0=y;if(y>y1)y1=y}
 if(x1<0)return null;const w=x1-x0+1,h=y1-y0+1,m=new Uint8Array(w*h);for(let y=0;y<h;y++)for(let x=0;x<w;x++)m[y*w+x]=M[(y0+y)*N+x0+x];return{x:x0,y:y0,w,h,m}};
const apIsVec=l=>!!(l&&l.kind==='vector');

/* ----- 칠할 곳 읽기·쓰기 ----- */
function apGet(fr,l){const a=alOwner(fr);
 if(l.id==='char'){alSkip=true;try{const t={...fr};delete t.px;const P0=buildFrame(t).px;return{A:new Uint8ClampedArray(buildFrame(fr).px),P0}}finally{alSkip=false}}
 const A=new Uint8ClampedArray(N*N*4),m=apIsVec(l)?apVecRaster(a,fr,l):alScale(alData(a,fr,l));if(m)for(const [i,c] of m){const q=i*4;A[q]=c[0];A[q+1]=c[1];A[q+2]=c[2];A[q+3]=255}return{A}}
function apPut(fr,l,A,P0){const a=alOwner(fr);
 if(l.id==='char'){const d={};let n=0;for(let i=0;i<N*N;i++){const q=i*4;if(!A[q+3]){if(P0[q+3]){d[(i%N)+','+((i/N)|0)]='';n++}continue}
   if(P0[q+3]===A[q+3]&&P0[q]===A[q]&&P0[q+1]===A[q+1]&&P0[q+2]===A[q+2])continue;d[(i%N)+','+((i/N)|0)]=hex([A[q],A[q+1],A[q+2]]);n++}
  if(n)fr.px={n:N,d};else delete fr.px;return}
 const d={};let n=0;for(let i=0;i<N*N;i++){const q=i*4;if(!A[q+3])continue;d[(i%N)+','+((i/N)|0)]=hex([A[q],A[q+1],A[q+2]]);n++}
 if(l.sh){a.lyD=a.lyD||{};if(n)a.lyD[l.id]={n:N,d};else delete a.lyD[l.id]}
 else{if(n){fr.ly=fr.ly||{};fr.ly[l.id]={n:N,d}}else if(fr.ly){delete fr.ly[l.id];if(!Object.keys(fr.ly).length)delete fr.ly}}}
const apSig=(fr,l)=>JSON.stringify(l.id==='char'?fr.px||0:alData(alOwner(fr),fr,l)||0);
const apShow=()=>{render();drawStage();syncInspector()};

/* ----- 화면 좌표 → 그림 칸 ----- */
function apPt(e){const fr=curF(),C=composite(fr,false),s=sc(),rt=fr.root||[0,0],p=posG(e,C.V),ox=C.m+Math.round(rt[0]*s),oy=C.m+Math.round(rt[1]*s);
 return{fx:p.x-ox,fy:p.y-oy,x:Math.floor(p.x-ox),y:Math.floor(p.y-oy),cell:p.cell}}
const apIn=(x,y)=>x>=0&&y>=0&&x<N&&y<N;
function apLine(a,b,f){let x=a.x,y=a.y;const dx=Math.abs(b.x-x),dy=-Math.abs(b.y-y),sx=x<b.x?1:-1,sy=y<b.y?1:-1;let er=dx+dy;for(;;){f(x,y);if(x===b.x&&y===b.y)break;const e2=2*er;if(e2>=dy){er+=dy;x+=sx}if(e2<=dx){er+=dx;y+=sy}}}
/* 붓 한 번: 크기·무늬·좌우 대칭(그리기 화면 설정 그대로) */
function apDab(S,x,y,fn){const s=brush.size,o=(s-1)>>1,pf=PATS[brush.pat]||PATS.solid;
 for(let dy=0;dy<s;dy++)for(let dx=0;dx<s;dx++){const X=x-o+dx,Y=y-o+dy;if(!apIn(X,Y)||!pf(X,Y))continue;if(!S.M||S.M[Y*N+X])fn(Y*N+X);if(brush.mirror){const mx=N-1-X;if(mx!==X&&pf(mx,Y)&&(!S.M||S.M[Y*N+mx]))fn(Y*N+mx)}}}
const apSetPx=(A,i,c)=>{const q=i*4;A[q]=c[0];A[q+1]=c[1];A[q+2]=c[2];A[q+3]=c[3]??255};
/* 명암 한 단계: 휴 시프트 램프에서 바로 옆 단계(어둡게 = 왼쪽 버튼, 밝게 = 오른쪽 버튼) */
function apShadeAt(A,i,dark){const q=i*4;if(!A[q+3])return;const r=rampOf([A[q],A[q+1],A[q+2]]),m=(r.length-1)>>1,c=unhex(r[clamp(m+(dark?-1:1),0,r.length-1)]);A[q]=c[0];A[q+1]=c[1];A[q+2]=c[2]}
function apFlood(A,x,y,M){const i0=y*N+x,q0=i0*4,t=[A[q0],A[q0+1],A[q0+2],A[q0+3]],same=i=>{const q=i*4;return(!t[3]&&!A[q+3])||(A[q]===t[0]&&A[q+1]===t[1]&&A[q+2]===t[2]&&A[q+3]===t[3])},R=new Uint8Array(N*N),st=[i0];R[i0]=1;
 while(st.length){const i=st.pop(),cx=i%N,cy=(i-cx)/N;for(const [X,Y] of [[cx-1,cy],[cx+1,cy],[cx,cy-1],[cx,cy+1]]){if(!apIn(X,Y))continue;const j=Y*N+X;if(!R[j]&&(!M||M[j])&&same(j)){R[j]=1;st.push(j)}}}return R}
function apSameAll(A,x,y,M){const q0=(y*N+x)*4,t=[A[q0],A[q0+1],A[q0+2],A[q0+3]],R=new Uint8Array(N*N);for(let i=0;i<N*N;i++){if(M&&!M[i])continue;const q=i*4;if((!t[3]&&!A[q+3])||(t[3]&&A[q+3]&&A[q]===t[0]&&A[q+1]===t[1]&&A[q+2]===t[2]))R[i]=1}return R}

/* ----- 누르기 · 끌기 · 떼기 ----- */
function apDown(e){const fr=curF(),a=curA(),l=alCur(a),t=aTool,p=apPt(e);
 if(t==='vpen'){avDown(e,fr,a,l,p);return}
 if(apIsVec(l)){toast("벡터 레이어예요. 벡터 펜으로 고치거나 레이어를 '픽셀로 굽기'로 바꾸세요");return}
 if(aflt&&(aflt.fr!==fr||aflt.lid!==l.id||aflt.sig!==apSig(fr,l)))aflt=null;
 const M=asel?apMaskOf(asel):null;
 if(apIsSel(t)){
  if(apIn(p.x,p.y)&&!e.shiftKey&&!e.altKey&&(aflt?aflt.M[p.y*N+p.x]:M&&M[p.y*N+p.x])){apMoveStart(fr,l,p);return}
  const op=e.shiftKey?'add':e.altKey?'sub':'new';
  if(t==='wand'){if(!apIn(p.x,p.y))return;const {A}=apGet(fr,l),R=awCont?((wandLine&&wandLineMask(A,p.x,p.y,apIn))||apFlood(A,p.x,p.y,null)):apSameAll(A,p.x,p.y,null);apSelCombine(R,op);apShow();return}
  apS={t,op,fr,l,a:p,b:p,pts:[[p.fx,p.fy]]};aflt=null;return}
 if(!apIn(p.x,p.y)&&t!=='line'&&t!=='rect'&&t!=='grad')return;
 if(t==='swap'){apSwap(fr,l,p);return}
 const g=apGet(fr,l);pushA();
 apS={t,fr,l,A0:new Uint8ClampedArray(g.A),A:g.A,P0:g.P0,M,a:p,b:p,last:p,c2:e.button===2,fillRect:e.shiftKey,done:new Uint8Array(N*N),carry:new Map(),RM:t==='reduce'?new Uint8Array(N*N):null};
 aflt=null;apStroke(p,true)}
function apMove(e){if(!apS)return;const p=apPt(e),S=apS;
 if(S.t==='vpen'){avMove(e,p);return}
 if(apIsSel(S.t)&&!S.move){if(S.t==='lasso')S.pts.push([p.fx,p.fy]);S.b=p;render();return}
 if(S.move){const dx=p.x-S.a.x,dy=p.y-S.a.y;if(dx===S.dx&&dy===S.dy)return;S.dx=dx;S.dy=dy;apFltWrite(dx,dy);return}
 if(p.x===S.b.x&&p.y===S.b.y)return;S.b=p;apStroke(p,false)}
function apUp(){const S=apS;apS=null;if(!S)return;
 if(S.t==='vpen'){avUp();return}
 if(apIsSel(S.t)&&!S.move){let R;if(S.t==='lasso'){R=S.pts.length>2?polyMask(S.pts):null}else{const x0=clamp(Math.min(S.a.x,S.b.x),0,N-1),x1=clamp(Math.max(S.a.x,S.b.x),0,N-1),y0=clamp(Math.min(S.a.y,S.b.y),0,N-1),y1=clamp(Math.max(S.a.y,S.b.y),0,N-1);R=new Uint8Array(N*N);for(let y=y0;y<=y1;y++)for(let x=x0;x<=x1;x++)R[y*N+x]=1}
  if(!R||(S.a.x===S.b.x&&S.a.y===S.b.y&&S.t==='sel'&&S.op==='new')){asel=null;aflt=null}else apSelCombine(R,S.op);apShow();return}
 if(S.move){if(!S.pushed)aUndo.pop();saveA();refreshAnim();return}
 if(S.t==='reduce'){const A=S.A0,keep=protKeep;protKeep=B=>B;let r;try{r=reduceIn(A,S.RM)}finally{protKeep=keep}apPut(S.fr,S.l,r.B,S.P0);toast(r.from?`색 ${r.from}개 → ${r.to}개`:'색이 있는 칸이 없어요')}
 if(apSig(S.fr,S.l)===S.sig0){aUndo.pop()}saveA();refreshAnim()}
/* 도구별 한 걸음. 직선·사각형·그라데이션은 처음 그림(A0)에서 매번 다시 그려서 끄는 동안 바로 보여요. */
function apStroke(p,first){const S=apS,t=S.t;if(first)S.sig0=apSig(S.fr,S.l);
 const col=t==='erase'?[0,0,0,0]:(S.c2?cur2:cur).slice(0,3).concat(255);
 if(t==='pen'||t==='erase'){apLine(first?p:S.last,p,(x,y)=>apDab(S,x,y,i=>apSetPx(S.A,i,col)));S.last=p}
 else if(t==='shade'){apLine(first?p:S.last,p,(x,y)=>apDab(S,x,y,i=>{if(S.done[i])return;S.done[i]=1;apShadeAt(S.A,i,!S.c2)}));S.last=p}
 else if(t==='fill'){if(!first)return;const R=apFlood(S.A,p.x,p.y,S.M),pf=PATS[brush.pat]||PATS.solid;for(let i=0;i<N*N;i++)if(R[i]&&pf(i%N,(i/N)|0))apSetPx(S.A,i,col)}
 else if(t==='line'||t==='rect'){S.A=new Uint8ClampedArray(S.A0);const a=S.a,b=p,dab=(x,y)=>apDab(S,x,y,i=>apSetPx(S.A,i,col));
  if(t==='line')apLine(a,b,dab);else{const x0=Math.min(a.x,b.x),x1=Math.max(a.x,b.x),y0=Math.min(a.y,b.y),y1=Math.max(a.y,b.y);
   if(S.fillRect)for(let y=y0;y<=y1;y++)for(let x=x0;x<=x1;x++)dab(x,y);else{apLine({x:x0,y:y0},{x:x1,y:y0},dab);apLine({x:x1,y:y0},{x:x1,y:y1},dab);apLine({x:x1,y:y1},{x:x0,y:y1},dab);apLine({x:x0,y:y1},{x:x0,y:y0},dab)}}}
 else if(t==='grad'){S.A=new Uint8ClampedArray(S.A0);if(!apIn(S.a.x,S.a.y))return;const R=S.M||apFlood(S.A0,S.a.x,S.a.y,null),cols=grColors(),n=cols.length,dx=p.x-S.a.x,dy=p.y-S.a.y,len2=dx*dx+dy*dy||1,Rr=Math.sqrt(len2)||1;
  for(let i=0;i<N*N;i++){if(!R[i])continue;const x=i%N,y=(i-x)/N;let u=gr.shape==='rad'?Math.hypot(x-S.a.x,y-S.a.y)/Rr:((x-S.a.x)*dx+(y-S.a.y)*dy)/len2;u=clamp(u,0,1);let f=u*(n-1),k=Math.floor(f);if(gr.dither&&k<n-1){const th=(BAYER[(y&3)*4+(x&3)]+.5)/16;if(f-k>th)k++}else k=Math.round(f);const c=cols[clamp(k,0,n-1)];apSetPx(S.A,i,[c[0],c[1],c[2],255])}}
 else if(t==='smudge'){const step=q=>apSmudge(S,q,first&&q===p);if(first)step(p);else apLine(S.last,p,(x,y)=>{if(x===S.last.x&&y===S.last.y)return;step({x,y})});S.last=p}
 else if(t==='reduce'){const s=rd.size,o=(s-1)>>1,r2=(s/2)**2+.01;apLine(first?p:S.last,p,(x,y)=>{for(let dy=0;dy<s;dy++)for(let dx=0;dx<s;dx++){if(s>=5&&(dx-o)**2+(dy-o)**2>r2)continue;const X=x-o+dx,Y=y-o+dy;if(apIn(X,Y)&&(!S.M||S.M[Y*N+X]))S.RM[Y*N+X]=1}});S.last=p;render();return}
 apPut(S.fr,S.l,S.A,S.P0);apShow()}
/* 문지르기: 그리기 화면 문지르기 붓과 같은 셈법(묻은 색 비율 + 바둑 무늬), 고른 레이어 칸에서 묻혀 와요 */
function apSmudge(S,p,first){const s=sm.size,o=(s-1)>>1,t=sm.str/100,A=S.A;
 for(let dy=0;dy<s;dy++)for(let dx=0;dx<s;dx++){if(s===5&&Math.abs(dx-o)+Math.abs(dy-o)>3)continue;const x=p.x-o+dx,y=p.y-o+dy,key=dx+','+dy;if(!apIn(x,y))continue;
  const i=y*N+x,q=i*4,ck=A[q+3]?A[q]<<16|A[q+1]<<8|A[q+2]:-1,k=S.carry.get(key);
  if(first||(S.M&&!S.M[i])){S.carry.set(key,ck<0?null:[[ck,1]]);continue}
  if(!k){if(ck>=0)S.carry.set(key,[[ck,1]]);continue}
  let mix;if(ck>=0){const m=new Map();for(const [c,w] of k)m.set(c,(m.get(c)||0)+w*t);m.set(ck,(m.get(ck)||0)+(1-t));mix=[...m].filter(e=>e[1]>=.04).sort((a,b)=>b[1]-a[1]);const sum=mix.reduce((a,e)=>a+e[1],0);for(const e of mix)e[1]/=sum}
  else if(t>=.5)mix=k;else continue;
  const out=smPick(mix,x,y);A[q]=out[0];A[q+1]=out[1];A[q+2]=out[2];A[q+3]=255;S.carry.set(key,mix)}}
/* 색 바꾸기: 누른 칸 색과 비슷한 색(비슷한 정도)을 주색으로. 명암 차이 살리기면 밝기 차이를 OKLab으로 옮겨요. '모든 장'이면 이 동작의 모든 장에 */
function apSwap(fr,l,p){const g=apGet(fr,l),q0=(p.y*N+p.x)*4;if(!g.A[q0+3]){toast('빈 칸이에요. 색이 있는 칸을 눌러요');return}
 const from=[g.A[q0],g.A[q0+1],g.A[q0+2]],L0=lab(from),to=lab(cur),tol=(+$('swTol').value)/400,keep=$('swKeep').checked,memo=new Map();
 const conv=c=>{const k=c[0]<<16|c[1]<<8|c[2];if(memo.has(k))return memo.get(k);const L=lab(c);let r=null;if(Math.sqrt(dist(L,L0))<=tol+1e-9){if(keep){const C=Math.hypot(to[1],to[2]),h=Math.atan2(to[2],to[1]);r=labFit(clamp(to[0]+(L[0]-L0[0]),0,1),C,h)}else r=cur.slice(0,3)}memo.set(k,r);return r};
 const a=curA(),frames=aswAll&&!l.sh?a.frames:[fr],M=asel?apMaskOf(asel):null;pushA();let n=0;
 for(const f of frames){const G=f===fr?g:apGet(f,l);for(let i=0;i<N*N;i++){if(M&&!M[i])continue;const q=i*4;if(!G.A[q+3])continue;const r=conv([G.A[q],G.A[q+1],G.A[q+2]]);if(!r)continue;G.A[q]=r[0];G.A[q+1]=r[1];G.A[q+2]=r[2];n++}apPut(f,l,G.A,G.P0)}
 if(!n){aUndo.pop();toast('바꿀 칸이 없어요');return}saveA();refreshAnim();toast(`${n}칸 색을 바꿨어요`+(frames.length>1?` (${frames.length}장)`:''))}

/* ----- 선택 ----- */
function apSelCombine(R,op){if(op==='new'){asel=apFromMask(R);aflt=null;return}const B=apMaskOf(asel);for(let i=0;i<N*N;i++)B[i]=op==='add'?(B[i]|R[i]):(B[i]&&!R[i]?1:0);asel=apFromMask(B);aflt=null}
/* 떠 있는 조각: 고른 칸을 들어 올려(under = 그 칸을 비운 그림) 끄는 만큼 옮겨 찍어요 */
function apLift(fr,l){if(aflt&&aflt.fr===fr&&aflt.lid===l.id&&aflt.sig===apSig(fr,l))return aflt;if(!asel)return null;const g=apGet(fr,l),M=apMaskOf(asel),under=new Uint8ClampedArray(g.A),px=new Uint8ClampedArray(N*N*4);
 for(let i=0;i<N*N;i++)if(M[i]){const q=i*4;px.set(g.A.subarray(q,q+4),q);under[q]=under[q+1]=under[q+2]=under[q+3]=0}
 aflt={fr,lid:l.id,l,under,px,M,P0:g.P0,ox:0,oy:0,sel0:{...asel}};return aflt}
function apFltWrite(dx,dy){const F=aflt;if(!F)return;F.ox=dx;F.oy=dy;const A=new Uint8ClampedArray(F.under),M2=new Uint8Array(N*N);
 for(let i=0;i<N*N;i++){if(!F.M[i])continue;const x=i%N+dx,y=((i/N)|0)+dy;if(!apIn(x,y))continue;const j=y*N+x,q=i*4;M2[j]=1;if(F.px[q+3])A.set(F.px.subarray(q,q+4),j*4)}
 apPut(F.fr,F.l,A,F.P0);F.sig=apSig(F.fr,F.l);asel={...F.sel0,x:F.sel0.x+dx,y:F.sel0.y+dy};if(apS)apS.pushed=true;apShow()}
function apMoveStart(fr,l,p){const F=apLift(fr,l);if(!F)return;pushA();apS={t:aTool,move:true,a:{x:p.x-F.ox,y:p.y-F.oy},dx:F.ox,dy:F.oy,pushed:false}}
function apNudge(dx,dy){const fr=curF(),l=alCur();if(!asel||apIsVec(l))return false;const F=apLift(fr,l);if(!F)return false;pushA();apFltWrite(F.ox+dx,F.oy+dy);saveA();return true}
function apCopy(cut){const fr=curF(),l=alCur();if(!asel){toast('먼저 고를 곳을 선택해요');return}const g=apGet(fr,l),s=asel,px=new Uint8ClampedArray(s.w*s.h*4);
 for(let y=0;y<s.h;y++)for(let x=0;x<s.w;x++){if(!s.m[y*s.w+x])continue;const X=s.x+x,Y=s.y+y;if(!apIn(X,Y))continue;px.set(g.A.subarray((Y*N+X)*4,(Y*N+X)*4+4),(y*s.w+x)*4)}
 clip={w:s.w,h:s.h,px,m:s.m.slice(),x:s.x,y:s.y,n:N};if(cut)apDelete();else toast('복사했어요. 다른 장에서 붙이기(Ctrl+V)하면 같은 자리에 들어가요')}
function apPasteInto(fr,l,x0,y0){const g=apGet(fr,l);for(let y=0;y<clip.h;y++)for(let x=0;x<clip.w;x++){if(!clip.m[y*clip.w+x])continue;const X=x0+x,Y=y0+y,q=(y*clip.w+x)*4;if(!apIn(X,Y)||!clip.px[q+3])continue;g.A.set(clip.px.subarray(q,q+4),(Y*N+X)*4)}apPut(fr,l,g.A,g.P0)}
function apPaste(all){const l=alCur();if(!clip){toast('복사한 조각이 없어요');return}if(apIsVec(l)){toast('벡터 레이어에는 붙일 수 없어요');return}
 const x0=clip.x!=null&&clip.n===N?clip.x:Math.max(0,(N-clip.w)>>1),y0=clip.y!=null&&clip.n===N?clip.y:Math.max(0,(N-clip.h)>>1),a=curA(),fr=curF();
 if(all&&!l.sh){editA(()=>{for(const f of a.frames)apPasteInto(f,l,x0,y0)});toast(`모든 장(${a.frames.length}장)에 붙였어요`);return}
 /* 지금 장: 붙인 조각을 떠 있는 상태로 둬서 바로 끌어 옮길 수 있어요 */
 if(!AP_TOOLS.includes(aTool)||!apIsSel(aTool))setATool('sel');
 const g=apGet(fr,l),px=new Uint8ClampedArray(N*N*4),M=new Uint8Array(N*N);
 for(let y=0;y<clip.h;y++)for(let x=0;x<clip.w;x++){if(!clip.m[y*clip.w+x])continue;const X=x0+x,Y=y0+y;if(!apIn(X,Y))continue;const i=Y*N+X;M[i]=1;px.set(clip.px.subarray((y*clip.w+x)*4,(y*clip.w+x)*4+4),i*4)}
 asel=apFromMask(M);if(!asel)return;pushA();aflt={fr,lid:l.id,l,under:g.A,px,M,P0:g.P0,ox:0,oy:0,sel0:{...asel}};apFltWrite(0,0);saveA();refreshAnim();toast('붙였어요. 끌어서 옮길 수 있어요')}
function apDelete(){const fr=curF(),l=alCur();if(!asel)return;const g=apGet(fr,l),M=apMaskOf(asel);pushA();for(let i=0;i<N*N;i++)if(M[i])g.A[i*4+3]=0;apPut(fr,l,g.A,g.P0);aflt=null;saveA();refreshAnim()}
function apFlip(h){const fr=curF(),l=alCur();if(!asel)return;const s=asel,g=apGet(fr,l),B=new Uint8ClampedArray(g.A),M=apMaskOf(s),nm=new Uint8Array(s.w*s.h);
 for(let i=0;i<N*N;i++)if(M[i])B[i*4+3]=0;
 for(let y=0;y<s.h;y++)for(let x=0;x<s.w;x++){if(!s.m[y*s.w+x])continue;const tx=h?s.w-1-x:x,ty=h?y:s.h-1-y;nm[ty*s.w+tx]=1;const X=s.x+x,Y=s.y+y,TX=s.x+tx,TY=s.y+ty;if(!apIn(X,Y)||!apIn(TX,TY))continue;B.set(g.A.subarray((Y*N+X)*4,(Y*N+X)*4+4),(TY*N+TX)*4)}
 pushA();apPut(fr,l,B,g.P0);asel={...s,m:nm};aflt=null;saveA();refreshAnim()}
function apSelAll(){asel={x:0,y:0,w:N,h:N,m:new Uint8Array(N*N).fill(1)};aflt=null;if(!apIsSel(aTool))setATool('sel');else apShow()}
function apSelNone(){asel=null;aflt=null;apShow()}

/* ----- 벡터 레이어 (장마다 선) ----- */
function apVecData(a,fr,l){const pd=alData(a,fr,l);if(!pd||!pd.paths)return[];const f=N/(pd.n||N);if(f===1)return pd.paths;
 return pd.paths.map(p=>({...p,pts:p.pts.map(q=>({x:q.x*f,y:q.y*f,in:[q.in[0]*f,q.in[1]*f],out:[q.out[0]*f,q.out[1]*f]}))}))}
const apVecRaster=(a,fr,l)=>vRaster({paths:apVecData(a,fr,l)});
function avSetPaths(fr,l,P){const a=alOwner(fr),pd={n:N,paths:P};if(l.sh){a.lyD=a.lyD||{};if(P.length)a.lyD[l.id]=pd;else delete a.lyD[l.id]}else{if(P.length){fr.ly=fr.ly||{};fr.ly[l.id]=pd}else if(fr.ly){delete fr.ly[l.id];if(!Object.keys(fr.ly).length)delete fr.ly}}}
function avMut(fn,push){const fr=curF(),a=curA(),l=alCur(a);if(push)pushA();const P=JSON.parse(JSON.stringify(apVecData(a,fr,l)));fn(P);avSetPaths(fr,l,P);apShow();return P}
const avSnap=(x,y)=>vecSnap?[Math.floor(x)+.5,Math.floor(y)+.5]:[Math.round(x*4)/4,Math.round(y*4)/4];
function avHit(P,p){const r=Math.max(.6,9/p.cell);let best=null,bd=r;
 P.forEach((path,pi)=>path.pts.forEach((q,k)=>{const sel=avSel&&avSel.pi===pi;if(sel)for(const part of ['in','out']){const v=q[part];if(!v[0]&&!v[1])continue;const d=Math.hypot(q.x+v[0]-p.fx,q.y+v[1]-p.fy);if(d<bd){bd=d;best={pi,k,part}}}
  const d=Math.hypot(q.x-p.fx,q.y-p.fy);if(d<bd){bd=d;best={pi,k,part:'anchor'}}}));return best}
function avDown(e,fr,a,l,p){if(!apIsVec(l)){toast("벡터 펜은 벡터 레이어에 그려요. '칸·레이어' 탭에서 '+ 벡터 레이어'를 눌러요");return}
 if(e.button===2){avCur=null;apShow();return}
 const P=apVecData(a,fr,l),h=avHit(P,p);
 if(h){if(h.part==='anchor'&&avCur===h.pi&&h.k===0&&P[h.pi].pts.length>2&&!P[h.pi].closed){avMut(Q=>{Q[h.pi].closed=true},true);saveA();avCur=null;toast('선을 닫았어요');return}
  if(h.part==='anchor'&&e.altKey){avMut(Q=>{const q=Q[h.pi].pts[h.k];q.in=[0,0];q.out=[0,0]},true);saveA();return}
  avSel={pi:h.pi,k:h.k};const q=P[h.pi].pts[h.k];apS={t:'vpen',h,gx:p.fx-q.x,gy:p.fy-q.y,pushed:false};apShow();return}
 const [x,y]=avSnap(p.fx,p.fy);let pi=avCur;
 avMut(Q=>{if(pi===null||!Q[pi]||Q[pi].closed){Q.push({id:'p'+Date.now().toString(36),col:hex(cur),w:vecW,closed:false,fill:null,pp:true,pts:[]});pi=Q.length-1}Q[pi].pts.push({x,y,in:[0,0],out:[0,0]})},true);
 avCur=pi;const k=apVecData(a,fr,l)[pi].pts.length-1;avSel={pi,k};apS={t:'vpen',h:{pi,k,part:'new'},ax:x,ay:y,pushed:true};apShow()}
function avMove(e,p){const S=apS,h=S.h,push=!S.pushed;
 if(h.part==='anchor'){const [x,y]=avSnap(p.fx-S.gx,p.fy-S.gy);avMut(Q=>{const q=Q[h.pi].pts[h.k];q.x=x;q.y=y},push)}
 else{const a=curA(),q0=apVecData(a,curF(),alCur(a))[h.pi].pts[h.k],dv=[p.fx-q0.x,p.fy-q0.y];if(h.part==='new'&&Math.hypot(...dv)<.3)return;
  avMut(Q=>{const q=Q[h.pi].pts[h.k];if(h.part==='in'){q.in=dv;if(!e.altKey)q.out=[-dv[0],-dv[1]]}else{q.out=dv;if(!e.altKey)q.in=[-dv[0],-dv[1]]}},push)}
 S.pushed=true}
function avUp(){saveA();refreshAnim()}
function avEnd(){if(avCur===null)return false;avCur=null;apShow();toast('선을 끝냈어요');return true}
function avDelPoint(){if(!avSel)return false;const {pi,k}=avSel;avMut(Q=>{if(!Q[pi])return;Q[pi].pts.splice(k,1);if(!Q[pi].pts.length)Q.splice(pi,1)},true);saveA();if(avCur===pi)avCur=null;avSel=null;return true}
function apVecColor(){const fr=curF(),a=curA(),l=alCur(a);if(!apIsVec(l)||!avSel)return;avMut(Q=>{if(Q[avSel.pi])Q[avSel.pi].col=hex(cur)},true);saveA()}

/* ----- 화면 위 표시: 선택 테두리, 떠 있는 조각, 색 줄이기 붓 자국, 선택 중 사각형·올가미, 벡터 선 ----- */
function apOverlay(e,lw,m,fr){if(mode!=='anim')return;const s=sc(),rt=fr.root||[0,0],ox=m+Math.round(rt[0]*s),oy=m+Math.round(rt[1]*s),X=x=>e(ox+x),Y=y=>e(oy+y);
 const l=alCur();
 if(apS&&apS.t==='reduce'&&apS.RM){lx.fillStyle='rgba(255,92,168,.45)';for(let i=0;i<N*N;i++)if(apS.RM[i]){const x=i%N,y=(i/N)|0;lx.fillRect(X(x),Y(y),X(x+1)-X(x),Y(y+1)-Y(y))}}
 if(asel&&(!aflt||aflt.fr===fr)){const M=apMaskOf(asel);lx.lineWidth=2*lw;lx.strokeStyle='#ffffff';const edges=()=>{lx.beginPath();for(let i=0;i<N*N;i++){if(!M[i])continue;const x=i%N,y=(i/N)|0;
   if(y===0||!M[i-N]){lx.moveTo(X(x),Y(y));lx.lineTo(X(x+1),Y(y))}if(y===N-1||!M[i+N]){lx.moveTo(X(x),Y(y+1));lx.lineTo(X(x+1),Y(y+1))}if(x===0||!M[i-1]){lx.moveTo(X(x),Y(y));lx.lineTo(X(x),Y(y+1))}if(x===N-1||!M[i+1]){lx.moveTo(X(x+1),Y(y));lx.lineTo(X(x+1),Y(y+1))}}lx.stroke()};
  edges();lx.setLineDash([4*lw,4*lw]);lx.strokeStyle='#d4145a';edges();lx.setLineDash([])}
 if(apS&&apIsSel(apS.t)&&!apS.move){lx.lineWidth=1.5*lw;lx.strokeStyle='#d4145a';lx.setLineDash([4*lw,3*lw]);
  if(apS.t==='lasso'){lx.beginPath();apS.pts.forEach(([x,y],i)=>i?lx.lineTo(X(x),Y(y)):lx.moveTo(X(x),Y(y)));lx.stroke()}
  else{const x0=Math.min(apS.a.x,apS.b.x),x1=Math.max(apS.a.x,apS.b.x)+1,y0=Math.min(apS.a.y,apS.b.y),y1=Math.max(apS.a.y,apS.b.y)+1;lx.strokeRect(X(x0),Y(y0),X(x1)-X(x0),Y(y1)-Y(y0))}lx.setLineDash([])}
 if(apIsVec(l)){const P=apVecData(curA(),fr,l),on=aTool==='vpen',k=X(1)-X(0),PX=x=>X(0)+x*k,PY=y=>Y(0)+y*k;lx.save();
  P.forEach((path,pi)=>{const poly=vFlat(path,vMat({paths:[]}));if(!poly.length)return;lx.beginPath();poly.forEach((q,i)=>i?lx.lineTo(PX(q[0]),PY(q[1])):lx.moveTo(PX(q[0]),PY(q[1])));lx.lineWidth=(on?2:1)*lw;lx.strokeStyle=on?'rgba(212,20,90,.85)':'rgba(212,20,90,.35)';lx.stroke();if(!on)return;
   path.pts.forEach((q,ki)=>{const x=PX(q.x),y=PY(q.y),sp=avSel&&avSel.pi===pi;
    if(sp)for(const hv of [q.in,q.out]){if(!hv[0]&&!hv[1])continue;const H=[x+hv[0]*k,y+hv[1]*k];lx.beginPath();lx.moveTo(x,y);lx.lineTo(...H);lx.lineWidth=lw;lx.strokeStyle='#1b0f17';lx.stroke();lx.beginPath();lx.arc(H[0],H[1],4*lw,0,7);lx.fillStyle='#ffffff';lx.fill();lx.stroke()}
    const on2=sp&&avSel.k===ki,r=(on2?5:4)*lw;lx.fillStyle=on2?'#d4145a':avCur===pi&&ki===0&&path.pts.length>2?'#ffd400':'#ffffff';lx.fillRect(x-r,y-r,2*r,2*r);lx.lineWidth=1.5*lw;lx.strokeStyle='#1b0f17';lx.strokeRect(x-r,y-r,2*r,2*r)})});lx.restore()}}

/* ----- 도구 고르기·옵션 줄 ----- */
const AP_NOTE={sel:'끌어서 고르고, 고른 곳을 끌면 옮겨요. Shift 더하기 · Alt 빼기 · Ctrl+C/X/V 복사·잘라내기·붙이기',lasso:'모양을 따라 그리고 손을 떼요. 고른 곳을 끌면 옮겨요',wand:'같은 색 칸을 눌러 골라요. 선을 누르면 대각선·비슷한 색까지 이어진 선 전체를 골라요',fill:'같은 색으로 이어진 곳을 채워요',line:'끌어서 직선',rect:'끌어서 사각형 (Shift는 속 채우기)',shade:'문지른 칸을 명암 램프 한 단계 어둡게, 오른쪽 버튼은 밝게',grad:'끌어서 주색 → 보조색 그라데이션. 선택한 곳이 있으면 그 안, 없으면 누른 칸과 이어진 같은 색',smudge:'끄는 방향으로 색을 밀어 섞어요',reduce:'문지른 곳의 비슷한 색을 손을 뗄 때 합쳐요',swap:'누른 칸 색(과 비슷한 색)을 주색으로 바꿔요',vpen:'눌러 점, 끌어 곡선. 첫 점을 누르면 닫혀요. Enter·오른쪽 버튼으로 선 끝내기, Delete로 점 지우기'};
function apNote(){const l=alCur(),where=l.id==='char'?'이 장의 캐릭터':`'${l.name}' 레이어${l.sh?'(모든 장 공통)':''}`;return AP_NOTE[aTool]?`${where} · ${AP_NOTE[aTool]}`:null}
function apSyncCtx(){for(const g of document.querySelectorAll('.ctx [data-afor]'))if(mode==='anim')g.hidden=!g.dataset.afor.split(' ').includes(aTool);$('aswAll').checked=aswAll;$('awCont').checked=awCont;
 const s=$('aSelInfo');if(s)s.textContent=asel?`${asel.m.reduce((a,b)=>a+b,0)}칸 고름`:'';for(const id of ['aCopy','aCut','aSelDel','aFlipH','aFlipV','aSelNone'])$(id).disabled=!asel;for(const id of ['aPaste','aPasteAll'])$(id).disabled=!clip}
$('aCopy').onclick=()=>apCopy(false);$('aCut').onclick=()=>apCopy(true);$('aPaste').onclick=()=>apPaste(false);$('aPasteAll').onclick=()=>apPaste(true);$('aSelDel').onclick=apDelete;
$('aFlipH').onclick=()=>apFlip(true);$('aFlipV').onclick=()=>apFlip(false);$('aSelAll').onclick=apSelAll;$('aSelNone').onclick=apSelNone;
$('aswAll').addEventListener('change',e=>{aswAll=e.target.checked});$('awCont').addEventListener('change',e=>{awCont=e.target.checked});
/* 그리기 화면과 같이 쓰는 함수에 애니메이션 갈래를 붙여요 */
{const sc0=syncCtx;syncCtx=function(){sc0();if(mode==='anim')apSyncCtx()}}
{const u0=undoAnim;undoAnim=function(r){aflt=null;avCur=null;return u0(r)}}
{const ve=$('vecEnd');if(ve)ve.addEventListener('click',e=>{if(mode==='anim'){e.stopImmediatePropagation();avEnd()}},true)}
document.addEventListener('keydown',e=>{if(mode!=='anim'||typing(e)||[...document.querySelectorAll('.ov')].some(o=>!o.hidden))return;const k=e.key.toLowerCase(),mod=e.ctrlKey||e.metaKey;
 if(aTool==='vpen'){if((e.key==='Enter'||e.key==='Escape')&&avEnd()){e.preventDefault();e.stopImmediatePropagation();return}if((e.key==='Delete'||e.key==='Backspace')&&avDelPoint()){e.preventDefault();e.stopImmediatePropagation();return}}
 if(mod&&k==='c'&&asel){e.preventDefault();e.stopImmediatePropagation();apCopy(false);return}
 if(mod&&k==='x'&&asel){e.preventDefault();e.stopImmediatePropagation();apCopy(true);return}
 if(mod&&k==='v'&&clip){e.preventDefault();e.stopImmediatePropagation();apPaste(e.shiftKey);return}
 if(mod&&k==='a'){e.preventDefault();e.stopImmediatePropagation();apSelAll();return}
 if((e.key==='Delete'||e.key==='Backspace')&&asel){e.preventDefault();e.stopImmediatePropagation();apDelete();return}
 if(e.key==='Escape'&&asel){e.stopImmediatePropagation();apSelNone();return}
 const d={ArrowUp:[0,-1],ArrowDown:[0,1],ArrowLeft:[-1,0],ArrowRight:[1,0]}[e.key];if(d&&asel&&apIsSel(aTool)){e.preventDefault();e.stopImmediatePropagation();apNudge(...d);return}
 if(!mod&&!e.altKey){const t={b:'pen',e:'erase',p:'pose',i:'pick',n:'shade',k:'vpen'}[k]||keyTool(k);if(t&&(AP_TOOLS.includes(t)||t==='pose'||t==='pick')&&t!=='vpen'||t==='vpen'&&k==='k'){e.stopImmediatePropagation();setATool(t)}}},true);

/* ----- 색 조정 창: 애니메이션에서는 지금 장(또는 이 동작 모든 장)의 고른 레이어에 ----- */
{const open0=openAdjust,start0=adjStart,prev0=adjPreview,cancel0=adjCancel;
 const lab0=$('aj_all').parentElement,txt0=lab0.lastChild.textContent;
 openAdjust=function(){if(mode!=='anim')return open0();const l=alCur();if(apIsVec(l)){toast('벡터 레이어는 색 조정 대신 선 색을 바꿔요');return}
  for(const k of ADJ_KEYS)$('aj_'+k).value=0;$('aj_all').checked=false;lab0.lastChild.textContent='이 동작의 모든 장에 같이 적용';adjStart();$('adj').hidden=false;adjOut()};
 adjStart=function(){if(mode!=='anim')return start0();const a=curA(),l=alCur(a),fr=curF(),all=$('aj_all').checked&&!l.sh,M=asel?apMaskOf(asel):null;
  pause();pushA();adj={anim:true,pushed:true,l,M,snap:(all?a.frames:[fr]).map(f=>({fr:f,...apGet(f,l)}))};
  $('ajTarget').textContent=(asel?`고른 곳 ${asel.m.reduce((x,y)=>x+y,0)}칸`:'전체')+' · '+(l.id==='char'?'캐릭터':l.name)+' · '+(all?`모든 장(${a.frames.length})`:'이 장')};
 adjPreview=function(){if(!adj||!adj.anim)return prev0();const v=adjVals(),memo=new Map(),nz=ADJ_KEYS.some(k=>v[k]);
  for(const t of adj.snap){const B=new Uint8ClampedArray(t.A);if(nz)for(let i=0;i<N*N;i++){if(adj.M&&!adj.M[i])continue;const q=i*4;if(!B[q+3])continue;const k=B[q]<<16|B[q+1]<<8|B[q+2];let r=memo.get(k);if(!r){r=adjColor([B[q],B[q+1],B[q+2]],v);memo.set(k,r)}B[q]=r[0];B[q+1]=r[1];B[q+2]=r[2]}apPut(t.fr,adj.l,B,t.P0)}
  render();drawStage()};
 adjCancel=function(keepOpen){if(!adj||!adj.anim){if(mode==='anim'&&!keepOpen)$('adj').hidden=true;return cancel0(keepOpen)}adj=null;undoAnim();aRedo.pop();if(!keepOpen){$('adj').hidden=true;lab0.lastChild.textContent=txt0}};
 $('ajOk').onclick=()=>{if(adj&&adj.anim){adj=null;$('adj').hidden=true;lab0.lastChild.textContent=txt0;saveA();refreshAnim();toast('색을 조정했어요. 되돌리기로 돌아갈 수 있어요');return}adj=null;$('adj').hidden=true;lyKey='';commit();saveSoon();toast('색을 조정했어요. 되돌리기로 돌아갈 수 있어요')};
 $('ajCancel').onclick=()=>adjCancel();$('aAdj').onclick=()=>openAdjust()}

/* ----- 모디파이어: 애니메이션에서는 고른 애니메이션 레이어에 걸어요(캐릭터 레이어도 돼요) ----- */
{const host0=modHost,edit0=modEdit,render0=renderMods;
 modHost=function(){if(mode!=='anim')return host0();const a=curA(),L=aLayers(a),o=L.find(x=>x.id===alCur(a).id)||L[0];return{kind:'alayer',o,name:o.id==='char'?'캐릭터':o.name}};
 modEdit=function(fn,live){if(mode!=='anim')return edit0(fn,live);modLive=!!live;if(!modPushed){pause();pushA();modPushed=true}alEnsure(curA());const h=modHost();setMods(h,fn(getMods(h).map(m=>({...m}))));saveA();render();drawStage();if(!live)renderMods(true)};
 renderMods=function(force){render0(force);if(mode==='anim'){const r=$('modTgtRow');if(r)r.hidden=true;$('modBake').hidden=true}}}
/* 모디파이어 상자를 지금 화면 쪽 패널로 옮겨요(상자 하나를 두 화면이 같이 써요) */
let apModHome=null;
function apPlaceMods(){const box=$('modBox'),slot=$('aModSlot');if(!box||!slot)return;if(!apModHome)apModHome={p:box.parentElement,n:box.nextSibling};
 if(mode==='anim'){if(box.parentElement!==slot)slot.appendChild(box);renderMods(true)}else if(box.parentElement===slot){apModHome.p.insertBefore(box,apModHome.n);renderMods(true)}}
{const sm0=setMode;setMode=function(m){sm0(m);apPlaceMods();if(m!=='anim'){aflt=null;apS=null}syncCtx()}}
{const sa0=setATool;setATool=function(t){if(t!=='vpen')avCur=null;if(!apIsSel(t))aflt=null;sa0(t);syncCtx()}}
