/* ---------- 벡터 쓰기 편하게: 벡터 붓 · 선 고르기 · 도형 · 속성 줄 ----------
   vbrush: 손으로 그은 자취를 점 몇 개짜리 매끈한 곡선으로 정리(더글러스-포이커 + 캣멀-롬 핸들, 꺾인 곳은 모서리로 남김). 끝이 처음 가까이 오면 닫혀요.
   vsel  : 선을 눌러 고르고(이어진·맞닿은 선까지 같이, Alt는 그 선만, Shift 더하기·빼기), 끌어 옮기고, 네 모서리로 키우고(Shift 비율 유지), 위 손잡이로 돌려요. 빈 곳을 끌면 상자 안 선을 골라요.
           Delete 지우기 · 화살표 1칸 · Ctrl+A 모두 · Ctrl+D 복제 · Esc 풀기. 팔레트·색 칸에서 주색을 고르면 고른 선 색이, 보조색은 채우기 색이 바뀌어요.
   vshape: 직선 · 사각형 · 원(Shift는 정사각형·정원·45°).
   속성 줄(#vecBar): 두께(0 = 선 없음) · 보조색으로 채우기 · 닫기는 고른 선이 있으면 그 선에, 없으면 새 선 기본값으로.
   좌표: 선은 레이어 자리(xf 적용 전)에 저장하고, 화면(칸) 좌표는 vMat(L).f / inv 로 오가요. */
let vPick=new Set(),vtD=null,vtFill=false,vtShape='rect',vtApplyT=0,vtLink=true;
try{const v=JSON.parse(ls.get('dot32:vt')||'null');if(v){vtFill=!!v.fill;if(['line','rect','ell'].includes(v.shape))vtShape=v.shape;if(v.link===false)vtLink=false}}catch(e){}
const vtPrefs=()=>ls.set('dot32:vt',JSON.stringify({fill:vtFill,shape:vtShape,link:vtLink}));
const VT=['vbrush','vsel','vshape'],isVT=t=>t==='vpen'||VT.includes(t);
const vtL=()=>{const L=actL();return isVec(L)?L:null};
const vtPicked=L=>[...vPick].filter(i=>L&&L.paths[i]);
/* 지금 속성을 바꿀 선들: 선 고르기면 고른 선들, 벡터 펜이면 고른 선 하나 */
function vtTargets(){const L=vtL();if(!L)return[];if(tool==='vsel')return vtPicked(L);if(vSel&&L.paths[vSel.pi])return[vSel.pi];return[]}
const vtSnap=(x,y)=>vecSnap?[Math.floor(x)+.5,Math.floor(y)+.5]:[Math.round(x*4)/4,Math.round(y*4)/4];
function vtPoly(L,p,M){M=M||vMat(L);return vFlat(p,M)}
function vtBox(L,ids){const M=vMat(L);let x0=1e9,y0=1e9,x1=-1e9,y1=-1e9;for(const i of ids)for(const q of vtPoly(L,L.paths[i],M)){x0=Math.min(x0,q[0]);x1=Math.max(x1,q[0]);y0=Math.min(y0,q[1]);y1=Math.max(y1,q[1])}
 return x1<x0?null:{x0:x0-.5,y0:y0-.5,x1:x1+.5,y1:y1+.5}}
const vtDist=(p,a,b)=>{const dx=b[0]-a[0],dy=b[1]-a[1],l=dx*dx+dy*dy;let t=l?((p[0]-a[0])*dx+(p[1]-a[1])*dy)/l:0;t=clamp(t,0,1);return Math.hypot(p[0]-a[0]-t*dx,p[1]-a[1]-t*dy)};
function vtInside(poly,X,Y){let ins=false;for(let i=0,j=poly.length-1;i<poly.length;j=i++){const a=poly[i],b=poly[j];if((a[1]>Y)!==(b[1]>Y)&&X<(b[0]-a[0])*(Y-a[1])/(b[1]-a[1])+a[0])ins=!ins}return ins}
/* 누른 자리의 맨 위 선 */
function vtHitPath(L,q){const M=vMat(L),r=Math.max(.6,8/q.cell);for(let i=L.paths.length-1;i>=0;i--){const p=L.paths[i],poly=vtPoly(L,p,M);if(!poly.length)continue;
  if(poly.length===1&&Math.hypot(poly[0][0]-q.x,poly[0][1]-q.y)<r)return i;
  for(let k=0;k<poly.length-1;k++)if(vtDist([q.x,q.y],poly[k],poly[k+1])<r)return i;if(p.closed&&vtDist([q.x,q.y],poly[poly.length-1],poly[0])<r)return i;
  if(p.closed&&p.fill&&vtInside(poly,q.x,q.y)&&!(p.holes||[]).some(h=>vtInside(vFlat({pts:h,closed:true},M),q.x,q.y)))return i}return-1}
/* 고른 선들 모양 바꾸기: 화면 좌표 함수 F로 점·핸들·구멍을 옮겨요 (처음 모양 S에서 매번 다시 계산) */
function vtXform(L,S,ids,F,push,label){const M=vMat(L),mv=a=>{const A=M.f(a.x,a.y),B=F(A),l=M.inv(B[0],B[1]),fv=v=>{if(!v[0]&&!v[1])return[0,0];const t=M.v(v[0],v[1]),E=F([A[0]+t[0],A[1]+t[1]]);return M.iv(E[0]-B[0],E[1]-B[1])};return{...a,x:l[0],y:l[1],in:fv(a.in),out:fv(a.out)}};
 vMut(P=>{for(const i of ids){const s=S[i];if(!s)continue;P[i]={...s,pts:s.pts.map(mv),...(s.holes?{holes:s.holes.map(h=>h.map(mv))}:{})}}},push,label)}
/* 이어 고르기: 누른 선과 맞닿은(끝이 이어지거나 겹치거나 0.75칸 안으로 붙은) 선을 꼬리 물듯 모두 모아요 */
function vtSegs(L,p,M){const out=[],add=(poly,cl)=>{if(poly.length===1)out.push([poly[0],poly[0]]);for(let k=0;k<poly.length-1;k++)out.push([poly[k],poly[k+1]]);if(cl&&poly.length>2)out.push([poly[poly.length-1],poly[0]])};
 add(vtPoly(L,p,M),p.closed);for(const h of p.holes||[])add(vFlat({pts:h,closed:true},M),true);return out}
const vtCross=(a,b,c,d)=>{const o=(p,q,r)=>Math.sign((q[0]-p[0])*(r[1]-p[1])-(q[1]-p[1])*(r[0]-p[0]));return o(a,b,c)!==o(a,b,d)&&o(c,d,a)!==o(c,d,b)};
const vtSegD=(a,b,c,d)=>vtCross(a,b,c,d)?0:Math.min(vtDist(a,c,d),vtDist(b,c,d),vtDist(c,a,b),vtDist(d,a,b));
function vtLinked(L,start,tol=.75){const M=vMat(L),n=L.paths.length,G=[];
 for(let i=0;i<n;i++){const sg=vtSegs(L,L.paths[i],M);let x0=1e9,y0=1e9,x1=-1e9,y1=-1e9;const sb=sg.map(([a,b])=>{const r=[Math.min(a[0],b[0]),Math.min(a[1],b[1]),Math.max(a[0],b[0]),Math.max(a[1],b[1])];x0=Math.min(x0,r[0]);y0=Math.min(y0,r[1]);x1=Math.max(x1,r[2]);y1=Math.max(y1,r[3]);return r});
  const P=L.paths[i],poly=P.closed&&P.fill?vtPoly(L,P,M):null;G.push({sg,sb,b:[x0,y0,x1,y1],poly})}
 const ov=(r,s)=>r[0]-tol<=s[2]&&s[0]-tol<=r[2]&&r[1]-tol<=s[3]&&s[1]-tol<=r[3];
 const touch=(A,B)=>{if(!A.sg.length||!B.sg.length||!ov(A.b,B.b))return false;
  for(let i=0;i<A.sg.length;i++){if(!ov(A.sb[i],B.b))continue;for(let j=0;j<B.sg.length;j++)if(ov(A.sb[i],B.sb[j])&&vtSegD(A.sg[i][0],A.sg[i][1],B.sg[j][0],B.sg[j][1])<=tol)return true}
  /* 채운 모양 안에 통째로 들어간 선(눈 속 점 같은 것)도 이어진 걸로 */
  const inA=(X,Y)=>X.poly&&vtInside(X.poly,Y.sg[0][0][0],Y.sg[0][0][1]);return inA(A,B)||inA(B,A)};
 const seen=new Set([start]),st=[start];while(st.length){const i=st.pop();for(let j=0;j<n;j++)if(!seen.has(j)&&touch(G[i],G[j])){seen.add(j);st.push(j)}}return seen}
const vtHandles=b=>({nw:[b.x0,b.y0],ne:[b.x1,b.y0],sw:[b.x0,b.y1],se:[b.x1,b.y1],rot:[(b.x0+b.x1)/2,b.y0-Math.max(1.2,(b.y1-b.y0)*.18)]});

/* ----- 누르기 ----- */
lcd.addEventListener('pointerdown',e=>{if(mode!=='convert'||!VT.includes(tool)||e.button===1||spaceDown||view.orig)return;
 e.stopImmediatePropagation();e.preventDefault();const q=posF(e);try{lcd.setPointerCapture(e.pointerId)}catch(err){}
 if(tool==='vsel'){const L=vtL();if(!L){toast('벡터 레이어를 고른 뒤 써요. 벡터 붓(Y)·도형(O)으로 그리면 벡터 레이어가 생겨요');return}
  const ids=vtPicked(L),b=ids.length?vtBox(L,ids):null,S=JSON.parse(JSON.stringify(L.paths)),hr=Math.max(.5,7/q.cell);
  if(b){const H=vtHandles(b);for(const k in H)if(Math.hypot(H[k][0]-q.x,H[k][1]-q.y)<hr){vtD={k:k==='rot'?'rot':'scale',h:k,b,S,ids,q0:q,pushed:false};return}}
  const hi=vtHitPath(L,q);
  if(hi>=0){const grp=vtLink&&!e.altKey?vtLinked(L,hi):new Set([hi]);
   if(e.shiftKey){if(vPick.has(hi))for(const i of grp)vPick.delete(i);else for(const i of grp)vPick.add(i)}else if(!vPick.has(hi)||e.altKey)vPick=grp;vSel={pi:hi,k:0};vtD={k:'move',S,ids:vtPicked(L),q0:q,pushed:false};render();renderVec(true);return}
  vtD={k:'box',q0:q,q1:q,add:e.shiftKey};if(!e.shiftKey)vPick=new Set();render();renderVec(true);return}
 let L=vtL();if(!L){L=vNewLayer();renderVec(true)}
 if(tool==='vbrush'){vtD={k:'brush',L,pts:[[q.x,q.y]]};render();return}
 if(tool==='vshape'){vtD={k:'shape',L,a:[q.x,q.y],made:false};return}},true);

/* ----- 끌기 ----- */
lcd.addEventListener('pointermove',e=>{if(!vtD||mode!=='convert')return;const q=posF(e),D=vtD;
 if(D.k==='brush'){const t=D.pts[D.pts.length-1];if(Math.hypot(q.x-t[0],q.y-t[1])>=.25){D.pts.push([q.x,q.y]);render()}return}
 if(D.k==='box'){D.q1=q;render();return}
 const L=vtL();if(!L)return;
 if(D.k==='move'){let dx=q.x-D.q0.x,dy=q.y-D.q0.y;if(vecSnap){dx=Math.round(dx);dy=Math.round(dy)}if(D.dx===dx&&D.dy===dy)return;D.dx=dx;D.dy=dy;vtXform(L,D.S,D.ids,A=>[A[0]+dx,A[1]+dy],!D.pushed,'벡터 옮기기');D.pushed=true;return}
 if(D.k==='scale'){const b=D.b,ax=D.h.includes('w')?b.x1:b.x0,ay=D.h[0]==='n'?b.y1:b.y0,w0=(D.h.includes('w')?b.x0:b.x1)-ax,h0=(D.h[0]==='n'?b.y0:b.y1)-ay;let sx=(q.x-ax)/(w0||1),sy=(q.y-ay)/(h0||1);
  if(e.shiftKey){const s=Math.max(Math.abs(sx),Math.abs(sy));sx=Math.sign(sx||1)*s;sy=Math.sign(sy||1)*s}
  if(Math.abs(sx)<.05)sx=.05*Math.sign(sx||1);if(Math.abs(sy)<.05)sy=.05*Math.sign(sy||1);vtXform(L,D.S,D.ids,A=>[ax+(A[0]-ax)*sx,ay+(A[1]-ay)*sy],!D.pushed,'벡터 크기');D.pushed=true;return}
 if(D.k==='rot'){const b=D.b,cx=(b.x0+b.x1)/2,cy=(b.y0+b.y1)/2;let a=Math.atan2(q.y-cy,q.x-cx)-Math.atan2(D.q0.y-cy,D.q0.x-cx);if(e.shiftKey)a=Math.round(a/(Math.PI/12))*(Math.PI/12);const c=Math.cos(a),s=Math.sin(a);
  vtXform(L,D.S,D.ids,A=>[cx+(A[0]-cx)*c-(A[1]-cy)*s,cy+(A[0]-cx)*s+(A[1]-cy)*c],!D.pushed,'벡터 돌리기');D.pushed=true;D.ang=a;return}
 if(D.k==='shape'){let [ax,ay]=D.a,bx=q.x,by=q.y;
  if(e.shiftKey){if(vtShape==='line'){const an=Math.round(Math.atan2(by-ay,bx-ax)/(Math.PI/4))*(Math.PI/4),r=Math.hypot(bx-ax,by-ay);bx=ax+Math.cos(an)*r;by=ay+Math.sin(an)*r}else{const s=Math.max(Math.abs(bx-ax),Math.abs(by-ay));bx=ax+Math.sign(bx-ax||1)*s;by=ay+Math.sign(by-ay||1)*s}}
  [ax,ay]=vtSnap(ax,ay);[bx,by]=vtSnap(bx,by);if(ax===bx&&ay===by&&!D.made)return;
  const M=vMat(D.L),loc=(x,y)=>{const l=M.inv(x,y);return{x:l[0],y:l[1],in:[0,0],out:[0,0]}},lv=(dx,dy)=>M.iv(dx,dy);let pts,closed=true;
  if(vtShape==='line'){pts=[loc(ax,ay),loc(bx,by)];closed=false}
  else if(vtShape==='rect'){const x0=Math.min(ax,bx),x1=Math.max(ax,bx),y0=Math.min(ay,by),y1=Math.max(ay,by);pts=[loc(x0,y0),loc(x1,y0),loc(x1,y1),loc(x0,y1)]}
  else{const cx=(ax+bx)/2,cy=(ay+by)/2,rx=Math.abs(bx-ax)/2,ry=Math.abs(by-ay)/2,K=.5523;
   pts=[[cx,cy-ry,K*rx,0],[cx+rx,cy,0,K*ry],[cx,cy+ry,-K*rx,0],[cx-rx,cy,0,-K*ry]].map(([x,y,hx,hy])=>{const p=loc(x,y);p.out=lv(hx,hy);p.in=lv(-hx,-hy);return p})}
  const w=vecW,path={id:D.id||('p'+Date.now().toString(36)),col:hex(cur),w:closed?w:Math.max(1,w),closed,fill:closed&&vtFill?hex(cur2):null,pp:true,pts};if(!closed||!vtFill)path.w=Math.max(1,w);D.id=path.id;
  vMut(P=>{if(D.made)P[P.length-1]=path;else P.push(path)},!D.made,'벡터 도형');D.made=true;return}},true);

/* ----- 떼기 ----- */
const vtUp=e=>{const D=vtD;if(!D)return;vtD=null;const L=vtL();
 if(D.k==='brush'&&L){vtBrushEnd(L,D.pts);return}
 if(D.k==='box'&&L){const x0=Math.min(D.q0.x,D.q1.x),x1=Math.max(D.q0.x,D.q1.x),y0=Math.min(D.q0.y,D.q1.y),y1=Math.max(D.q0.y,D.q1.y);
  if(x1-x0>.3||y1-y0>.3)L.paths.forEach((p,i)=>{const b=vtBox(L,[i]);if(b&&b.x1>=x0&&b.x0<=x1&&b.y1>=y0&&b.y0<=y1)vPick.add(i)});vSel=vPick.size?{pi:[...vPick].pop(),k:0}:null}
 if(D.k==='shape'&&D.made){vPick=new Set([L.paths.length-1]);vSel={pi:L.paths.length-1,k:0}}
 render();renderVec(true);saveSoon()};
lcd.addEventListener('pointerup',vtUp,true);lcd.addEventListener('pointercancel',vtUp,true);

/* 붓 자취 → 매끈한 곡선 */
function vtSimplify(P,tol){if(P.length<3)return P;const a=P[0],b=P[P.length-1],dx=b[0]-a[0],dy=b[1]-a[1],len=Math.hypot(dx,dy);let mi=0,md=0;
 for(let i=1;i<P.length-1;i++){const d=len?Math.abs(dy*P[i][0]-dx*P[i][1]+b[0]*a[1]-b[1]*a[0])/len:Math.hypot(P[i][0]-a[0],P[i][1]-a[1]);if(d>md){md=d;mi=i}}
 return md>tol?[...vtSimplify(P.slice(0,mi+1),tol).slice(0,-1),...vtSimplify(P.slice(mi),tol)]:[a,b]}
function vtFit(raw,closed){let P=vtSimplify(raw,.55);if(closed&&P.length>3)P=P.slice(0,-1);const n=P.length;
 return P.map((p,i)=>{const pr=P[closed?(i-1+n)%n:Math.max(0,i-1)],nx=P[closed?(i+1)%n:Math.min(n-1,i+1)];let tin=[0,0],tout=[0,0];
  if(closed||(i>0&&i<n-1)){const v1=[p[0]-pr[0],p[1]-pr[1]],v2=[nx[0]-p[0],nx[1]-p[1]],l1=Math.hypot(...v1),l2=Math.hypot(...v2),cos=l1&&l2?(v1[0]*v2[0]+v1[1]*v2[1])/(l1*l2):1;
   /* 많이 꺾인 곳(약 70° 넘게)은 모서리로 둬요 */
   if(cos>.34){const t=[(nx[0]-pr[0])/(l1+l2||1),(nx[1]-pr[1])/(l1+l2||1)];tin=[-t[0]*l1/3,-t[1]*l1/3];tout=[t[0]*l2/3,t[1]*l2/3]}}
  return{x:p[0],y:p[1],in:tin,out:tout}})}
function vtBrushEnd(L,raw){if(!raw.length)return;const M=vMat(L),loc=raw.map(([x,y])=>M.inv(x,y));let len=0;for(let i=1;i<raw.length;i++)len+=Math.hypot(raw[i][0]-raw[i-1][0],raw[i][1]-raw[i-1][1]);
 const closed=raw.length>8&&len>4&&Math.hypot(raw[0][0]-raw[raw.length-1][0],raw[0][1]-raw[raw.length-1][1])<1.5;
 let pts=len<.5?[{x:loc[0][0],y:loc[0][1],in:[0,0],out:[0,0]}]:vtFit(loc,closed);
 if(vecSnap)pts=pts.map(p=>{const [x,y]=vtSnap(p.x,p.y);return{...p,x,y}});
 vMut(P=>{P.push({id:'p'+Date.now().toString(36),col:hex(cur),w:Math.max(1,vecW),closed,fill:closed&&vtFill?hex(cur2):null,pp:true,pts})},true,'벡터 붓');
 vSel={pi:L.paths.length-1,k:0};vPick=new Set([L.paths.length-1]);render();renderVec(true);saveSoon()}

/* ----- 화면 표시 ----- */
function vtOverlay(lx,k,M,lw,L){lx.save();
 if(vtD&&vtD.k==='brush'){lx.beginPath();vtD.pts.forEach((q,i)=>i?lx.lineTo(q[0]*k,q[1]*k):lx.moveTo(q[0]*k,q[1]*k));lx.lineWidth=2*lw;lx.strokeStyle='rgba(212,20,90,.8)';lx.lineCap='round';lx.stroke()}
 if(vtD&&vtD.k==='box'){const x0=Math.min(vtD.q0.x,vtD.q1.x),y0=Math.min(vtD.q0.y,vtD.q1.y);lx.setLineDash([4*lw,3*lw]);lx.lineWidth=1.5*lw;lx.strokeStyle='#d4145a';lx.strokeRect(x0*k,y0*k,Math.abs(vtD.q1.x-vtD.q0.x)*k,Math.abs(vtD.q1.y-vtD.q0.y)*k);lx.setLineDash([])}
 if(tool==='vsel'&&L){const ids=vtPicked(L);for(const i of ids){const poly=vtPoly(L,L.paths[i],M);lx.beginPath();poly.forEach((q,j)=>j?lx.lineTo(q[0]*k,q[1]*k):lx.moveTo(q[0]*k,q[1]*k));if(L.paths[i].closed)lx.closePath();lx.lineWidth=3*lw;lx.strokeStyle='rgba(212,20,90,.9)';lx.stroke()}
  const b=ids.length?vtBox(L,ids):null;if(b){lx.setLineDash([5*lw,3*lw]);lx.lineWidth=1.5*lw;lx.strokeStyle='#1b0f17';lx.strokeRect(b.x0*k,b.y0*k,(b.x1-b.x0)*k,(b.y1-b.y0)*k);lx.setLineDash([]);
   const H=vtHandles(b);lx.beginPath();lx.moveTo((b.x0+b.x1)/2*k,b.y0*k);lx.lineTo(H.rot[0]*k,H.rot[1]*k);lx.stroke();
   for(const h in H){const [x,y]=H[h],s=5*lw;lx.fillStyle=h==='rot'?'#d4145a':'#ffffff';lx.beginPath();if(h==='rot')lx.arc(x*k,y*k,s,0,7);else lx.rect(x*k-s,y*k-s,2*s,2*s);lx.fill();lx.lineWidth=1.5*lw;lx.strokeStyle='#1b0f17';lx.stroke()}}}
 lx.restore()}

/* ----- 속성 줄 ----- */
function vtApply(fn,label){if(mode!=='convert')return false;const L=vtL(),ids=vtTargets();if(!L||!ids.length)return false;vMut(P=>{for(const i of ids)if(P[i])fn(P[i])},true,label);render();renderVec(true);saveSoon();return true}
function vtSync(){const bar=$('vecBar');if(!bar)return;const L=vtL(),ids=vtTargets(),p=ids.length&&L?L.paths[ids[0]]:null;
 for(const b of $('vecW').children)b.setAttribute('aria-pressed',String(+b.dataset.v===(p?(p.w??1):vecW)));
 $('vtFill').checked=p?!!p.fill:vtFill;$('vtClosed').checked=p?!!p.closed:false;$('vtClosed').disabled=!p;
 for(const b of $('vtShape').children)b.setAttribute('aria-pressed',String(b.dataset.v===vtShape));$('vtShapeG').hidden=tool!=='vshape';$('vtLinkL').hidden=tool!=='vsel';
 for(const id of ['vtDel','vtDup','vtFront','vtBack','vtCol'])$(id).disabled=!ids.length;$('vecEnd').hidden=mode==='convert'&&tool!=='vpen';
 $('vtInfo').textContent=ids.length?`고른 선 ${ids.length}개`:'';
 const note={vbrush:'끌어서 그으면 매끈한 곡선으로 정리돼요. 처음 자리로 돌아오면 닫혀요.',vsel:'선을 눌러 고르면 이어진 선도 같이 골라져요(Alt+클릭은 그 선만). 끌어 옮겨요. 모서리로 크기, 위 손잡이로 회전(Shift는 비율·15°). 빈 곳을 끌면 여러 개, Delete 지우기, Ctrl+D 복제.',vshape:'끌어서 그려요. Shift는 정사각형·정원·45°. 채우기를 켜면 보조색으로 채워요.'}[tool];if(note)$('vecNote').textContent=note}
$('vecW').addEventListener('click',e=>{const b=e.target.closest('button');if(!b)return;const w=+b.dataset.v;if(!vtApply(p=>{p.w=w;if(!w&&!p.fill)p.fill=p.col,p.closed=true},'벡터 두께')){vecW=w;vecPrefs()}vtSync()});
$('vtFill').addEventListener('change',()=>{const on=$('vtFill').checked;if(!vtApply(p=>{p.fill=on?(p.fill||hex(cur2)):null;if(on)p.closed=true;if(!on&&!p.w)p.w=1},'벡터 채우기')){vtFill=on;vtPrefs()}vtSync()});
$('vtClosed').addEventListener('change',()=>{const on=$('vtClosed').checked;vtApply(p=>{p.closed=on;if(!on&&!p.w)p.w=1},'벡터 닫기');vtSync()});
$('vtCol').onclick=()=>vtApply(p=>{p.col=hex(cur);if(p.fill)p.fill=hex(cur2)},'벡터 색');
$('vtLink').checked=vtLink;$('vtLink').addEventListener('change',()=>{vtLink=$('vtLink').checked;vtPrefs()});
$('vtShape').addEventListener('click',e=>{const b=e.target.closest('button');if(!b)return;vtShape=b.dataset.v;vtPrefs();vtSync()});
function vtDelete(){const L=vtL(),ids=vtTargets().sort((a,b)=>b-a);if(!ids.length)return;vMut(P=>{for(const i of ids)P.splice(i,1)},true,'벡터 선 지우기');vPick=new Set();vSel=null;vCur=null;render();renderVec(true);saveSoon()}
function vtDup(){const L=vtL(),ids=vtTargets().sort((a,b)=>a-b);if(!ids.length)return;const M=vMat(L),d=M.iv(1,1),n0=L.paths.length;
 vMut(P=>{for(const i of ids){const c=JSON.parse(JSON.stringify(P[i]));c.id='p'+Date.now().toString(36)+i;const mv=a=>({...a,x:a.x+d[0],y:a.y+d[1]});c.pts=c.pts.map(mv);if(c.holes)c.holes=c.holes.map(h=>h.map(mv));P.push(c)}},true,'벡터 복제');
 vPick=new Set(ids.map((_,k)=>n0+k));render();renderVec(true);saveSoon()}
function vtOrder(front){const L=vtL(),ids=vtTargets();if(!ids.length)return;const set=new Set(ids);let moved;
 vMut(P=>{const a=P.filter((_,i)=>set.has(i)),r=P.filter((_,i)=>!set.has(i));const out=front?[...r,...a]:[...a,...r];P.length=0;P.push(...out);moved=front?a.map((_,k)=>r.length+k):a.map((_,k)=>k)},true,front?'맨 앞으로':'맨 뒤로');
 vPick=new Set(moved);vSel={pi:moved[moved.length-1],k:0};render();renderVec(true);saveSoon()}
$('vtDel').onclick=vtDelete;$('vtDup').onclick=vtDup;$('vtFront').onclick=()=>vtOrder(true);$('vtBack').onclick=()=>vtOrder(false);
document.addEventListener('keydown',e=>{if(mode!=='convert'||tool!=='vsel'||typing(e))return;const L=vtL(),mod=e.ctrlKey||e.metaKey,k=e.key.toLowerCase();
 if((e.key==='Delete'||e.key==='Backspace')&&vtTargets().length){e.preventDefault();e.stopImmediatePropagation();vtDelete();return}
 if(mod&&k==='a'&&L){e.preventDefault();e.stopImmediatePropagation();vPick=new Set(L.paths.map((_,i)=>i));render();renderVec(true);return}
 if(mod&&k==='d'){e.preventDefault();e.stopImmediatePropagation();vtDup();return}
 if(e.key==='Escape'&&vPick.size){e.stopImmediatePropagation();vPick=new Set();render();renderVec(true);return}
 const d={ArrowUp:[0,-1],ArrowDown:[0,1],ArrowLeft:[-1,0],ArrowRight:[1,0]}[e.key];if(d&&L&&vtPicked(L).length){e.preventDefault();e.stopImmediatePropagation();const S=JSON.parse(JSON.stringify(L.paths));vtXform(L,S,vtPicked(L),A=>[A[0]+d[0],A[1]+d[1]],true,'벡터 옮기기');renderVec(true);saveSoon()}},true);
/* 주색·보조색을 고르면 고른 선 색이 바뀌어요(선 고르기 도구에서만) */
{const c0=setCur,c2=setCur2,now=()=>Date.now();
 setCur=function(c,keep){c0(c,keep);if(mode==='convert'&&tool==='vsel'&&vtTargets().length){const L=vtL(),ids=vtTargets(),push=now()-vtApplyT>700;vtApplyT=now();vMut(P=>{for(const i of ids)if(P[i])P[i].col=hex(cur)},push,'벡터 색');saveSoon()}};
 setCur2=function(c){c2(c);if(mode==='convert'&&tool==='vsel'&&vtTargets().some(i=>vtL().paths[i].fill)){const ids=vtTargets(),push=now()-vtApplyT>700;vtApplyT=now();vMut(P=>{for(const i of ids)if(P[i]&&P[i].fill)P[i].fill=hex(cur2)},push,'벡터 채우기 색');saveSoon()}}}
{const r0=renderVec;renderVec=function(f){r0(f);vtSync()}}
{const st0=setTool;setTool=function(t){if(t!=='vsel')vPick=new Set();vtD=null;st0(t);renderVec(true)}}
