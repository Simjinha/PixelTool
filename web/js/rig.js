/* ---------- 2단계: 2등신 골격 (pure pixel math) ---------- */
function segs(px,y,x0,x1){const r=[];let s0=-1;for(let x=x0;x<=x1;x++){const o=x<x1&&op(px,x,y);if(o&&s0<0)s0=x;else if(!o&&s0>=0){r.push([s0,x]);s0=-1}}return r}
function autoGuides(px){
 const s=sc();let top=-1,bot=-1,L=N,Rr=-1;
 for(let y=0;y<N;y++)for(let x=0;x<N;x++)if(op(px,x,y)){if(top<0)top=y;bot=y;if(x<L)L=x;if(x>Rr)Rr=x}
 if(top<0)return{neck:N>>1,hip:(N*3)>>2,armL:N>>2,armR:(N*3)>>2,split:N>>1};
 const H=bot-top+1,ext=y=>{const g=segs(px,y,0,N);return g.length?g[g.length-1][1]-g[0][0]:0},mid=top+H/2;
 let best=top+Math.round(H*.35),bw=1e9;
 for(let y=top+Math.round(H*.35);y<=top+Math.round(H*.65);y++){const w=ext(y);if(w<bw||(w===bw&&Math.abs(y-mid)<Math.abs(best-mid))){bw=w;best=y}}
 let hm=0;for(let y=top;y<best;y++)hm=Math.max(hm,ext(y));
 const neck=bw<hm*.85?best:top+Math.round(H*.5);
 const yB=neck+Math.max(1,Math.round((bot-neck)*.7)),Ls=[],Rs=[];let stub=false;
 for(let y=neck;y<=yB;y++){const g=segs(px,y,0,N);if(g.length>=3){Ls.push(g[1][0]);Rs.push(g[g.length-1][0])}}
 const med=a=>a.slice().sort((p,q)=>p-q)[a.length>>1];
 let armL,armR;
 if(Ls.length>=2*s){armL=med(Ls);armR=med(Rs)}
 else{let a=N,b=-1;for(let y=Math.max(neck,bot-Math.max(1,Math.round(H*.12)));y<=bot;y++)for(let x=0;x<N;x++)if(op(px,x,y)){if(x<a)a=x;if(x>b)b=x}
  armL=a;armR=b+1;let out=0;for(let y=neck;y<=bot;y++)for(let x=0;x<N;x++)if(op(px,x,y)&&(x<armL||x>=armR))out++;
  if(out<4*s*s){armL=L;armR=Rr+1}else stub=true}
 let split=Math.round((armL+armR)/2),hip=top+Math.round(H*.8);
 for(let y=bot;y>=bot-Math.round(H*.2);y--){const g=segs(px,y,armL,armR);if(g.length>=2){split=Math.round((g[0][1]+g[1][0])/2);let t=y;while(t-1>neck&&segs(px,t-1,armL,armR).length>=2)t--;hip=t;break}}
 hip=clamp(hip,neck+s,Math.max(neck+s,bot+1-2*s));
 let armT=neck,armB=N;
 if(stub){const A=stubArms(px,neck,bot,armL,armR,split);if(A)({armL,armR,armT,armB}=A)}
 return{neck,hip,armL,armR,split:clamp(split,armL,armR),armT,armB,...autoEars(px,top,neck)};
}
/* 몸에 붙은 짧은 팔: 몸 옆으로 살짝 튀어나온 줄들을 팔 높이로 잡고, 몸 안쪽에 그어진 어두운 선(팔과 몸 사이 외곽선)까지를 팔 폭으로 봐요.
   선이 없으면 튀어나온 폭 + 2칸(32 기준)까지. */
function stubArms(px,neck,bot,armL,armR,mid){
 const s=sc();let yT=N,yB=-1;
 for(let y=neck;y<=bot;y++)for(let x=0;x<N;x++)if(op(px,x,y)&&(x<armL||x>=armR)){yT=Math.min(yT,y);yB=Math.max(yB,y)}
 if(yB<0)return null;
 const armT=Math.max(neck,yT-1),armB=Math.min(bot+1,yB+2),thr=darkThr(px,neck),edgeC=(x,y)=>[[x-1,y],[x+1,y],[x,y-1],[x,y+1]].some(([X,Y])=>!op(px,X,Y));
 const inner=(x,y)=>op(px,x,y)&&!edgeC(x,y)&&luma(getC(px,x,y))<thr,lim=Math.max(2*s,Math.round((armR-armL)*.3));
 let l=-1,r=N+1,pl=0,pr=0;
 for(let y=armT;y<armB;y++){let a=N,b=-1;for(let x=0;x<N;x++)if(op(px,x,y)){a=Math.min(a,x);b=Math.max(b,x)}if(b<0)continue;pl=Math.max(pl,armL-a);pr=Math.max(pr,b+1-armR);
  for(let x=armL;x<Math.min(mid,armL+lim);x++)if(inner(x,y))l=Math.max(l,x+1);
  for(let x=armR-1;x>=Math.max(mid,armR-lim);x--)if(inner(x,y))r=Math.min(r,x)}
 return{armT,armB,armL:l>=0?l:Math.min(mid,armL+Math.max(2*s,pl)),armR:r<=N?r:Math.max(mid,armR-Math.max(2*s,pr))};
}
/* 귀: 머리 꼭대기에서 두 덩어리로 갈라진 줄이 2칸(32 기준) 이상 이어지면 귀로 봐요. ear = 귀 아래 경계 줄, earX = 두 귀 사이. */
function autoEars(px,top,neck){
 const s=sc();let y=top,gx=0,n=0;
 while(y<neck){const g=segs(px,y,0,N);if(g.length<2)break;gx+=(g[0][1]+g[g.length-1][0])/2;n++;y++}
 return n>=2*s&&y<neck?{ear:y,earX:Math.round(gx/n)}:{ear:0,earX:N>>1};
}
function darkThr(px,neck){const a=[];for(let y=0;y<Math.min(neck,N);y++)for(let x=0;x<N;x++)if(op(px,x,y))a.push(luma(getC(px,x,y)));if(!a.length)return 60;a.sort((p,q)=>p-q);return Math.min(a[a.length>>1]*.55,120)}
function autoFace(px,r){
 const s=sc(),thr=darkThr(px,r.neck),dark=(x,y)=>op(px,x,y)&&luma(getC(px,x,y))<thr;
 const seen=new Uint8Array(N*N),comps=[];
 for(let y=0;y<r.neck;y++)for(let x=0;x<N;x++){
  if(seen[y*N+x]||!dark(x,y))continue;
  const st=[[x,y]],cells=[];seen[y*N+x]=1;let edge=false;
  while(st.length){const c=st.pop();cells.push(c);for(const [X,Y] of [[c[0]-1,c[1]],[c[0]+1,c[1]],[c[0],c[1]-1],[c[0],c[1]+1]]){if(!op(px,X,Y)){edge=true;continue}if(Y>=r.neck)continue;const j=Y*N+X;if(!seen[j]&&dark(X,Y)){seen[j]=1;st.push([X,Y])}}}
  if(edge||cells.length>14*s*s)continue;
  let cx=0,cy=0,y1=0;for(const c of cells){cx+=c[0];cy+=c[1];y1=Math.max(y1,c[1])}cx/=cells.length;cy/=cells.length;
  comps.push({n:cells.length,cx,cy,y1,cells})}
 const seed=c=>{let b=c.cells[0],bd=1e9;for(const p of c.cells){const d=(p[0]-c.cx)**2+(p[1]-c.cy)**2;if(d<bd){bd=d;b=p}}return{x:b[0],y:b[1]}};
 let best=null,bs=-1e9;
 for(let i=0;i<comps.length;i++)for(let j=i+1;j<comps.length;j++){const a=comps[i],b=comps[j];if(Math.abs(a.cy-b.cy)>2*s||Math.abs(a.cx-b.cx)<3*s)continue;const v=a.n+b.n-Math.abs(a.n-b.n)*.5-Math.abs(a.cy-b.cy);if(v>bs){bs=v;best=a.cx<b.cx?[a,b]:[b,a]}}
 if(!best)return{eyes:[null,null],mouth:null,eyeR:[null,null],mouthR:null};
 const [eL,eR]=best,eb=Math.max(eL.y1,eR.y1);let mouth=null,md=1e9,mc=null;
 for(const c of comps){if(c===eL||c===eR||c.cy<=eb||c.cx<eL.cx-s||c.cx>eR.cx+s)continue;const d=(c.cx-(eL.cx+eR.cx)/2)**2+(c.cy-eb)**2;if(d<md){md=d;mouth=seed(c);mc=c}}
 if(!mouth){const mx=Math.round((eL.cx+eR.cx)/2),my=eb+2*s;if(my<r.neck&&op(px,mx,my))mouth={x:mx,y:my}}
 const eyes=[seed(eL),seed(eR)],eyeR=eyes.map(e=>eyeRectAt(px,e,thr));if(r.eyeLink!==false)linkEyes(eyeR);
 return{eyes,mouth,eyeR,mouthR:mouth?mouthRectFor(mouth,mc):null};
}
const armRows=r=>[Math.max(r.neck,r.armT??r.neck),r.armB??N];
/* 팔은 [팔 위, 팔 아래) 줄 안의 바깥쪽 칸만. 그 밖은 몸·다리. 귀는 귀 경계 줄 위쪽 머리. */
function partMap(r){const pm=new Uint8Array(N*N),[aT,aB]=armRows(r),eY=Math.min(r.ear||0,r.neck),eX=r.earX??(N>>1);
 for(let y=0;y<N;y++)for(let x=0;x<N;x++){const side=x<r.armL||x>=r.armR,p=y<r.neck?(y<eY?(x<eX?'earL':'earR'):'head'):side&&y>=aT&&y<aB?(x<r.armL?'armL':'armR'):y<r.hip?'body':x<r.split?'legL':'legR';pm[y*N+x]=PARTS.indexOf(p)+1}return pm}
/* 팔 밑에 가려진 몸: 팔 바로 위·아래 줄의 몸 가장자리를 이어서, 그 안쪽 팔 칸을 같은 줄 몸 색으로 채워 둬요.
   팔을 움직이면 빈 구멍 대신 몸이 보여요. 가장자리 칸은 외곽선 색. */
function underArms(px,r,pm,dk,thr){
 const out=[],[aT,aB]=armRows(r),bi=PARTS.indexOf('body')+1;
 for(const [k,dir] of [['armL',1],['armR',-1]]){const ai=PARTS.indexOf(k)+1;
  const edge=y=>{if(y<r.neck||y>=N)return null;if(dir>0){for(let x=0;x<N;x++)if(op(px,x,y))return x}else{for(let x=N-1;x>=0;x--)if(op(px,x,y))return x}return null};
  const e0=edge(aT-1),e1=edge(aB);if(e0==null&&e1==null)continue;
  for(let y=aT;y<aB;y++){const t=aB-aT>1?(y-aT)/(aB-1-aT):0,e=Math.round(e0==null?e1:e1==null?e0:e0+(e1-e0)*t);
   let fill=null;for(let x=dir>0?r.armL:r.armR-1;x>=0&&x<N;x+=dir){if(op(px,x,y)&&pm[y*N+x]===bi&&luma(getC(px,x,y))>=thr){fill=getC(px,x,y);break}}
   if(!fill)continue;
   for(let x=0;x<N;x++){const i=y*N+x;if(pm[i]!==ai||!op(px,x,y))continue;const d=(x-e)*dir;if(d<0)continue;out.push([i,d===0?dk:fill])}}}
 return out}
function eyeBox(px,e,thr){const R4=4*sc(),b={x0:e.x,y0:e.y,x1:e.x,y1:e.y},dark=(x,y)=>op(px,x,y)&&luma(getC(px,x,y))<thr;
 if(!dark(e.x,e.y))return b;
 const seen=new Set([e.y*N+e.x]),st=[[e.x,e.y]];
 while(st.length){const [x,y]=st.pop();b.x0=Math.min(b.x0,x);b.x1=Math.max(b.x1,x);b.y0=Math.min(b.y0,y);b.y1=Math.max(b.y1,y);
  for(const [X,Y] of [[x-1,y],[x+1,y],[x,y-1],[x,y+1],[x-1,y-1],[x+1,y-1],[x-1,y+1],[x+1,y+1]]){const j=Y*N+X;if(Math.abs(X-e.x)>R4||Math.abs(Y-e.y)>R4||seen.has(j)||!dark(X,Y))continue;seen.add(j);st.push([X,Y])}}
 return b}
/* 눈 영역 = 어두운 덩어리(대각선 연결 포함) + 바로 붙은 하이라이트(피부보다 확실히 밝은 칸)·어두운 칸. 두 눈 크기는 기본으로 큰 쪽에 맞추고, 높이 차가 1칸 이내면 두 눈을 모두 덮는 같은 줄 범위로 맞춤. */
function eyeRectAt(px,e,thr){const b=eyeBox(px,e,thr),s=sc(),hi=Math.max(luma(skinAround(px,b,thr))+18,200);
 for(let pass=0;pass<2;pass++){const X0=b.x0,X1=b.x1,Y0=b.y0,Y1=b.y1;let g=false;
  for(let y=Y0-1;y<=Y1+1;y++)for(let x=X0-1;x<=X1+1;x++){if(x>=X0&&x<=X1&&y>=Y0&&y<=Y1)continue;if(!op(px,x,y))continue;const l=luma(getC(px,x,y));if(l<hi&&l>=thr)continue;
   if((x<X0||x>X1)&&X1-X0+1>=6*s)continue;if((y<Y0||y>Y1)&&Y1-Y0+1>=6*s)continue;b.x0=Math.min(b.x0,x);b.x1=Math.max(b.x1,x);b.y0=Math.min(b.y0,y);b.y1=Math.max(b.y1,y);g=true}
  if(!g)break}
 return{x0:b.x0,y0:b.y0,w:b.x1-b.x0+1,h:b.y1-b.y0+1}}
/* 눈 크기 손잡이: 바깥쪽 아래 모서리(왼쪽 눈은 왼쪽 아래, 오른쪽 눈은 오른쪽 아래). 안쪽 위 모서리는 고정. */
const eyeHandle=(rc,k)=>k===0?[rc.x0,rc.y0+rc.h]:[rc.x0+rc.w,rc.y0+rc.h];
function resizeEyeTo(r,k,px,py){const mx=9*sc(),rc=r.eyeR[k];
 if(k===0){const x1=rc.x0+rc.w,x0=clamp(Math.round(px),Math.max(0,x1-mx),x1-1);rc.x0=x0;rc.w=x1-x0}else{const x1=clamp(Math.round(px),rc.x0+1,Math.min(N,rc.x0+mx));rc.w=x1-rc.x0}
 const y1=clamp(Math.round(py),rc.y0+1,Math.min(N,rc.y0+mx,r.neck));rc.h=y1-rc.y0;
 const o=r.eyeR[1-k];if(r.eyeLink!==false&&o){if(k===1){const ox1=o.x0+o.w;o.w=rc.w;o.x0=ox1-o.w}else o.w=rc.w;o.h=rc.h;clampRect(o)}}
/* 입 상자 = 벌린 입 크기. 기본은 2칸×2칸(32 기준), 다문 입 선이 더 넓으면 그 폭(최대 6칸)에 맞춤. 손잡이는 오른쪽 아래. */
function mouthRectFor(m,c){const s=sc();let rc;if(c){let a=N,b=-1;for(const q of c.cells){a=Math.min(a,q[0]);b=Math.max(b,q[0])}const w=clamp(b-a+1,2*s,6*s);rc={x0:Math.round((a+b+1)/2-w/2),y0:m.y-(s>>1),w,h:2*s}}else rc={x0:m.x-s,y0:m.y-(s>>1),w:2*s,h:2*s};clampRect(rc);return rc}
function resizeMouthTo(r,px,py){const mx=9*sc(),rc=r.mouthR;rc.w=clamp(Math.round(px),rc.x0+1,Math.min(N,rc.x0+mx))-rc.x0;rc.h=clamp(Math.round(py),rc.y0+1,Math.min(N,rc.y0+mx,r.neck))-rc.y0}
const faceRect=(r,k)=>!r?null:k==='m'?r.mouthR:(r.eyeR||[])[k];
const handlePos=(rc,k)=>k==='m'?[rc.x0+rc.w,rc.y0+rc.h]:eyeHandle(rc,k);
function clampRect(rc){rc.x0=clamp(rc.x0,0,N-rc.w);rc.y0=clamp(rc.y0,0,N-rc.h)}
function growRect(rc,dw,dh){const mx=9*sc();if(dw>0&&rc.w<mx){if(rc.w%2)rc.x0--;rc.w++}if(dw<0&&rc.w>1){if(rc.w%2===0)rc.x0++;rc.w--}if(dh>0&&rc.h<mx){if(rc.h%2)rc.y0--;rc.h++}if(dh<0&&rc.h>1){if(rc.h%2===0)rc.y0++;rc.h--}clampRect(rc)}
function linkEyes(rs){if(!rs[0]||!rs[1])return;const w=Math.max(rs[0].w,rs[1].w);for(const rc of rs)for(let i=0;i<20&&rc.w<w;i++)growRect(rc,1,0);
 if(Math.abs(rs[0].y0-rs[1].y0)<=sc()){const y0=Math.min(rs[0].y0,rs[1].y0),y1=Math.max(rs[0].y0+rs[0].h,rs[1].y0+rs[1].h);for(const rc of rs){rc.y0=y0;rc.h=Math.min(y1-y0,9*sc());clampRect(rc)}}
 else{const h=Math.max(rs[0].h,rs[1].h);for(const rc of rs)for(let i=0;i<20&&rc.h<h;i++)growRect(rc,0,1)}}
function skinAround(px,b,thr){const m=new Map();for(let y=b.y0-1;y<=b.y1+1;y++)for(let x=b.x0-1;x<=b.x1+1;x++){if(x>=b.x0&&x<=b.x1&&y>=b.y0&&y<=b.y1)continue;if(!op(px,x,y))continue;const c=getC(px,x,y);if(luma(c)<thr)continue;const h=hex(c);m.set(h,(m.get(h)||0)+1)}let best=null,bn=0;for(const [h,n] of m)if(n>bn){bn=n;best=h}return best?unhex(best):[255,214,180,255]}
function prep(px,r){
 const pm=partMap(r),thr=darkThr(px,r.neck),dk=darkest(px),eyes=(r.eyeR||[null,null]).map(rc=>rc?{x0:rc.x0,y0:rc.y0,x1:rc.x0+rc.w-1,y1:rc.y0+rc.h-1}:null),skins=eyes.map(b=>b?skinAround(px,b,thr):null);
 /* 감은 눈 채우기: 열마다 눈 위쪽 절반은 바로 위 칸, 아래쪽 절반은 바로 아래 칸 피부색을 써서 얼굴 음영이 이어지게 */
 const fills=eyes.map((b,k)=>{if(!b)return null;const sl=luma(skins[k]),ok=(x,y)=>{if(!op(px,x,y))return null;const c=getC(px,x,y),l=luma(c);return l>=thr&&Math.abs(l-sl)<=40?c:null};
  return Array.from({length:b.x1-b.x0+1},(_,i)=>{const x=b.x0+i,u=ok(x,b.y0-1),d=ok(x,b.y1+1);return{up:u||d||skins[k],dn:d||u||skins[k]}})});
 let hx1=-1,hy0=N,fy=-1,fx0=N,fx1=-1;const cnt=PARTS.map(()=>0),hd=new Set(['head','earL','earR'].map(p=>PARTS.indexOf(p)+1));
 for(let y=0;y<N;y++)for(let x=0;x<N;x++){if(!op(px,x,y))continue;const p=pm[y*N+x];cnt[p-1]++;if(hd.has(p)){hx1=Math.max(hx1,x);hy0=Math.min(hy0,y)}fy=y}
 if(fy>=0)for(let x=0;x<N;x++)if(op(px,x,fy)){fx0=Math.min(fx0,x);fx1=Math.max(fx1,x)}
 const mr=r.mouthR,mskin=mr?skinAround(px,{x0:mr.x0,y0:mr.y0,x1:mr.x0+mr.w-1,y1:mr.y0+mr.h-1},thr):null;
 return{pm,dk,eyes,skins,fills,hx1,hy0,fy,fx0,fx1,cnt,mskin,under:underArms(px,r,pm,dk,thr)};
}

/* ---------- 3단계: 프레임 합성 (pure pixel math) ---------- */
function off(fr,part){let dx=0,dy=0;const add=v=>{if(v){dx+=v[0];dy+=v[1]}};if(UPPER.has(part))add(fr.upper);if(part==='armL'||part==='armR')add(fr.arms);if(part==='earL'||part==='earR'){add(fr.head);add(fr.ears)}add(fr[part]);return[Math.round(dx*sc()),Math.round(dy*sc())]}
function buildFrame(fr){
 const r=rigBy[N],s=sc(),srcPx=new Uint8ClampedArray(finR()),dk=fr.fcol?unhex(fr.fcol):R.dk,mdk=fr.mcol?unhex(fr.mcol):R.dk,idk=fr.icol?unhex(fr.icol):[232,101,126],bl=fr.bcol?unhex(fr.bcol):[255,138,160];
 const put=(x,y,c)=>{if(x<0||y<0||x>=N||y>=N)return;const p=(y*N+x)*4;srcPx[p]=c[0];srcPx[p+1]=c[1];srcPx[p+2]=c[2];srcPx[p+3]=255};
 /* 눈 표정: closed 감은 눈 · happy 웃는 눈(∩) · wink 오른쪽 눈만 감기 · sad 슬픈 눈(바깥쪽이 처진 선) · angry 화난 눈(뜬 눈 위에 안쪽이 내려간 눈썹) */
 if(fr.eyes)R.eyes.forEach((b,k)=>{if(!b)return;const fl=R.fills[k],ev=fr.eyes;if(ev==='wink'&&k===0)return;
  const w=b.x1-b.x0+1,h=b.y1-b.y0+1,yb=b.y0+Math.min(h-1,Math.floor(h*.6)),cw=(w-1)/2,inner=i=>w>1?(k===0?i/(w-1):(w-1-i)/(w-1)):0;
  if(ev==='angry'){for(let i=0;i<w;i++){const yy=b.y0-s-Math.round((1-inner(i))*s);for(let t=0;t<s;t++)put(b.x0+i,yy+t,dk)}return}
  for(let y=b.y0;y<=b.y1;y++)for(let x=b.x0;x<=b.x1;x++)if(op(finR(),x,y))put(x,y,y<yb?fl[x-b.x0].up:fl[x-b.x0].dn);
  for(let i=0;i<w;i++){const lift=ev==='happy'&&cw>0?Math.round((1-Math.abs(i-cw)/cw)*s):ev==='sad'?Math.round(inner(i)*s):0;for(let t=0;t<s;t++)put(b.x0+i,yb-lift+t,dk)}});
 if(fr.blush)R.eyes.forEach((b,k)=>{if(!b)return;const x0=k===0?b.x0-s:b.x1+1-s,y0=b.y1+1+s;for(let y=y0;y<y0+s;y++)for(let x=x0;x<x0+2*s;x++)if(op(finR(),x,y))put(x,y,bl)});
 const mr=r.mouthR;
 /* 입 표정: open 벌린 입 · smile 웃는 입(∪) · frown 삐죽 입(∩). 원래 입은 둘레 피부색으로 지우고 그려요. */
 if((fr.mouth==='smile'||fr.mouth==='frown')&&mr){const sk=R.mskin||R.dk;for(let y=0;y<mr.h;y++)for(let x=0;x<mr.w;x++)if(op(finR(),mr.x0+x,mr.y0+y)&&luma(getC(finR(),mr.x0+x,mr.y0+y))<luma(sk)-30)put(mr.x0+x,mr.y0+y,sk);
  const w=Math.max(mr.w,3*s),x0=mr.x0+((mr.w-w)>>1),cw=(w-1)/2,ym=mr.y0+((mr.h-1)>>1);for(let i=0;i<w;i++){const e=cw>0?Math.abs(i-cw)/cw:0,d=e>.6?s:0,yy=fr.mouth==='smile'?ym-d:ym-s+d;for(let t=0;t<s;t++)put(x0+i,yy+t,mdk)}}
 else if(fr.mouth&&mr){for(let y=0;y<mr.h;y++)for(let x=0;x<mr.w;x++)put(mr.x0+x,mr.y0+y,mr.w>2&&mr.h>2&&x>0&&x<mr.w-1&&y>0&&y<mr.h-1?idk:mdk)}
 const out=new Uint8ClampedArray(N*N*4),ids=new Uint8Array(N*N);
 const rotJ=fr.rot&&Object.keys(fr.rot).length?boneDefs():null,underM=rotJ?new Map(R.under):null;
 for(const part of ORDER){const pi=PARTS.indexOf(part)+1,o=off(fr,part);
  /* 회전: 관절을 축으로 돌려요. 몸통→머리→귀처럼 부모 회전도 같이 받아요(PARENT). 도착 칸마다 거꾸로(부모 먼저) 돌려 원래 칸을 찾아 구멍이 안 생기게 하고, 위치 옮김(o)은 돌린 뒤에 더해요. 각도는 시계 방향이 + */
  const ch=[];if(rotJ)for(let p=part;p;p=PARENT[p])if(fr.rot[p]&&rotJ[p])ch.push(p);
  if(ch.length){const R2=ch.reverse().map(p=>{const th=-fr.rot[p]*Math.PI/180;return[Math.cos(th),Math.sin(th),rotJ[p].j[0],rotJ[p].j[1]]});
   for(let y=0;y<N;y++)for(let x=0;x<N;x++){let px=x-o[0]+.5,py=y-o[1]+.5;for(const [cs,sn,jx,jy] of R2){const dx=px-jx,dy=py-jy;px=jx+dx*cs-dy*sn;py=jy+dx*sn+dy*cs}
    const sx=Math.floor(px),sy=Math.floor(py);if(sx<0||sy<0||sx>=N||sy>=N)continue;const i=sy*N+sx;
    if(part==='body'&&underM.has(i)){const c=underM.get(i),q=(y*N+x)*4;out[q]=c[0];out[q+1]=c[1];out[q+2]=c[2];out[q+3]=255;ids[y*N+x]=pi;continue}
    if(R.pm[i]!==pi||!srcPx[i*4+3])continue;out.set(srcPx.subarray(i*4,i*4+4),(y*N+x)*4);ids[y*N+x]=pi}
   continue}
  if(part==='body')for(const [i,c] of R.under){const x=i%N+o[0],y=((i/N)|0)+o[1];if(x<0||y<0||x>=N||y>=N)continue;const q=(y*N+x)*4;out[q]=c[0];out[q+1]=c[1];out[q+2]=c[2];out[q+3]=255;ids[y*N+x]=pi}
  for(let i=0;i<N*N;i++){if(R.pm[i]!==pi||!srcPx[i*4+3])continue;const x=i%N+o[0],y=((i/N)|0)+o[1];if(x<0||y<0||x>=N||y>=N)continue;out.set(srcPx.subarray(i*4,i*4+4),(y*N+x)*4);ids[y*N+x]=pi}}
 /* 장마다 손본 칸(fr.px = {n: 손본 크기, d: {"x,y": "#rrggbb" 또는 "" (지움)}}). 다른 크기에서는 배율에 맞춰 늘이거나 줄여요. */
 if(fr.px&&fr.px.d){const f=N/fr.px.n,u=Math.max(1,f);for(const key in fr.px.d){const [x0,y0]=key.split(',').map(Number),c=fr.px.d[key],cc=c?unhex(c):null;
  for(let a=0;a<u;a++)for(let bb=0;bb<u;bb++){const x=Math.floor(x0*f)+bb,y=Math.floor(y0*f)+a;if(x<0||y<0||x>=N||y>=N)continue;const q=(y*N+x)*4;if(cc){out[q]=cc[0];out[q+1]=cc[1];out[q+2]=cc[2];out[q+3]=255;if(!ids[y*N+x])ids[y*N+x]=PARTS.indexOf('body')+1}else{out[q+3]=0;ids[y*N+x]=0}}}}
 if(typeof vecFrame==='function')vecFrame(fr,out,ids);
 return typeof alCompose==='function'?alCompose(fr,{px:out,ids}):{px:out,ids};
}
function composite(fr,withFx=true){
 const s=sc(),m=6*s,V=N+2*m,B=buildFrame(fr),rt=fr.root||[0,0],ox=m+Math.round(rt[0]*s),oy=m+Math.round(rt[1]*s),out=new Uint8ClampedArray(V*V*4),oid=new Uint8Array(V*V);
 for(let i=0;i<N*N;i++){if(!B.px[i*4+3])continue;const X=ox+i%N,Y=oy+((i/N)|0);if(X<0||Y<0||X>=V||Y>=V)continue;const j=Y*V+X;out.set(B.px.subarray(i*4,i*4+4),j*4);oid[j]=B.ids[i]}
 const f=withFx&&fr.fx&&FX[fr.fx];
 if(f&&R.hx1>=0){const u=f.k*s,c=unhex(f.c),x0=ox+R.hx1+f.at[0]*s,y0=oy+R.hy0+f.at[1]*s;
  f.p.forEach((row,yy)=>{for(let xx=0;xx<row.length;xx++){if(row[xx]!=='X')continue;for(let a=0;a<u;a++)for(let b=0;b<u;b++){const X=x0+xx*u+b,Y=y0+yy*u+a;if(X<0||Y<0||X>=V||Y>=V)continue;const j=Y*V+X;out[j*4]=c[0];out[j*4+1]=c[1];out[j*4+2]=c[2];out[j*4+3]=255;oid[j]=FXID}}})}
 return{px:out,ids:oid,V,m};
}
function shadowRect(fr,m){if(!R||R.fy<0)return null;const s=sc(),rt=fr.root||[0,0],sh=Math.max(0,Math.floor(-rt[1]*s/2)),w=R.fx1-R.fx0+1-2*sh;return w>0?{x:m+R.fx0+sh+Math.round(rt[0]*s),y:m+R.fy+1,w,h:s}:null}
function ensureRig(){
 let r=rigBy[N];
 if(!r){r=rigBy[N]={mg:false,mf:false,eyeLink:true,eyes:[null,null],eyeR:[null,null],mouth:null,mouthR:null};rigDirty=true}
 if(rigDirty||!R){if(!r.mg)Object.assign(r,autoGuides(finR()));if(r.armT==null){r.armT=r.neck;r.armB=N}if(r.ear==null){r.ear=0;r.earX=N>>1}if(!r.mf)Object.assign(r,autoFace(finR(),r));else{if(!r.eyeR){const t=darkThr(finR(),r.neck);r.eyeR=r.eyes.map(e=>e?eyeRectAt(finR(),e,t):null)}if(!r.mouthR&&r.mouth)r.mouthR=mouthRectFor(r.mouth,null)}R=prep(finR(),r);rigDirty=false}
 return r;
}
/* 눈·입 상자는 머리 줄(목 위) 안에만: 넘치면 위로 밀어 올림. 그래야 고개를 움직일 때 얼굴이 같이 움직임. */
function fitHead(r){for(const rc of [...(r.eyeR||[]),r.mouthR]){if(!rc)continue;rc.h=Math.min(rc.h,Math.max(1,r.neck));if(rc.y0+rc.h>r.neck)rc.y0=Math.max(0,r.neck-rc.h)}}
function rigChanged(){const r=rigBy[N];if(!r.mf)Object.assign(r,autoFace(finR(),r));fitHead(r);if(r.mouthR)r.mouth={x:r.mouthR.x0+((r.mouthR.w-1)>>1),y:r.mouthR.y0+((r.mouthR.h-1)>>1)};R=prep(finR(),r);render();drawStage()}
