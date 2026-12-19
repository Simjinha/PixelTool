/* ---------- 1단계: 변환 (pure pixel math) ---------- */
function removeBg(d,w,h){
 const cnt=new Map();let tr=0,tot=0;const border=[];
 for(let x=0;x<w;x++)border.push(x,(h-1)*w+x);
 for(let y=1;y<h-1;y++)border.push(y*w,y*w+w-1);
 for(const p of border){tot++;const i=p*4;if(d[i+3]<128){tr++;continue}const k=(d[i]>>3)<<10|(d[i+1]>>3)<<5|(d[i+2]>>3);let e=cnt.get(k);if(!e)cnt.set(k,e=[0,0,0,0]);e[0]++;e[1]+=d[i];e[2]+=d[i+1];e[3]+=d[i+2]}
 if(tr>tot*.5||!cnt.size)return{transparent:true};
 let best=null;for(const e of cnt.values())if(!best||e[0]>best[0])best=e;
 const bc=[best[1]/best[0],best[2]/best[0],best[3]/best[0]],t2=S.tol*S.tol;
 const near=p=>{const i=p*4;return d[i+3]>=128&&(d[i]-bc[0])**2+(d[i+1]-bc[1])**2+(d[i+2]-bc[2])**2<=t2};
 if(S.bgMode==='all'){for(let p=0;p<w*h;p++)if(near(p))d[p*4+3]=0}
 else{const seen=new Uint8Array(w*h),st=[];for(const p of border)if(!seen[p]&&near(p)){seen[p]=1;st.push(p)}
  while(st.length){const p=st.pop();d[p*4+3]=0;const x=p%w,y=(p-x)/w;
   if(x>0&&!seen[p-1]&&near(p-1)){seen[p-1]=1;st.push(p-1)}
   if(x<w-1&&!seen[p+1]&&near(p+1)){seen[p+1]=1;st.push(p+1)}
   if(y>0&&!seen[p-w]&&near(p-w)){seen[p-w]=1;st.push(p-w)}
   if(y<h-1&&!seen[p+w]&&near(p+w)){seen[p+w]=1;st.push(p+w)}}}
 if(S.tol>0){const t3=(S.tol*2)**2,rm=[],A=i=>d[i+3]===0;for(let p=0;p<w*h;p++){const i=p*4,x=p%w;if(d[i+3]<128)continue;if(!((x>0&&A(i-4))||(x<w-1&&A(i+4))||(p>=w&&A(i-w*4))||(p<w*h-w&&A(i+w*4))))continue;if((d[i]-bc[0])**2+(d[i+1]-bc[1])**2+(d[i+2]-bc[2])**2<=t3)rm.push(i)}rm.forEach(i=>{d[i+3]=0})}
 return{color:bc};
}
function bbox(d,w,h){let x0=w,y0=h,x1=-1,y1=-1;for(let y=0;y<h;y++)for(let x=0;x<w;x++)if(d[(y*w+x)*4+3]>=128){if(x<x0)x0=x;if(x>x1)x1=x;if(y<y0)y0=y;if(y>y1)y1=y}return x1<0?null:{x0,y0,x1:x1+1,y1:y1+1}}
function downscale(d,w,h,bb,out){
 const P=padN(),inner=N-2*P,bw=bb.x1-bb.x0,bh=bb.y1-bb.y0,k=Math.max(bw,bh)/inner;
 const cw=bw/k,ch=bh/k,ox=Math.round((N-cw)/2),oy=S.align==='bottom'?N-P-Math.ceil(ch):Math.round((N-ch)/2);
 for(let cy=0;cy<N;cy++)for(let cx=0;cx<N;cx++){
  const sx=bb.x0+(cx-ox)*k,sy=bb.y0+(cy-oy)*k;
  const ax0=Math.floor(sx+1e-6),ay0=Math.floor(sy+1e-6),ax1=Math.max(ax0+1,Math.ceil(sx+k-1e-6)),ay1=Math.max(ay0+1,Math.ceil(sy+k-1e-6));
  const x0=Math.max(0,ax0),y0=Math.max(0,ay0),x1=Math.min(w,ax1),y1=Math.min(h,ay1);
  if(x1<=x0||y1<=y0)continue;
  const tot=(ax1-ax0)*(ay1-ay0),B=new Map();let op=0,sr=0,sg=0,sb=0;
  for(let y=y0;y<y1;y++)for(let x=x0;x<x1;x++){const i=(y*w+x)*4;if(d[i+3]<128)continue;op++;const r=d[i],g=d[i+1],b=d[i+2];sr+=r;sg+=g;sb+=b;const q=(r>>4)<<8|(g>>4)<<4|(b>>4);let e=B.get(q);if(!e)B.set(q,e=[0,0,0,0]);e[0]++;e[1]+=r;e[2]+=g;e[3]+=b}
  if(!op||op/tot*100<S.thr)continue;
  let c=null;
  if(S.method==='avg')c=[sr/op,sg/op,sb/op];
  else if(S.method==='center'){const x=clamp(Math.floor(sx+k/2),0,w-1),y=clamp(Math.floor(sy+k/2),0,h-1),i=(y*w+x)*4;if(d[i+3]>=128)c=[d[i],d[i+1],d[i+2]]}
  if(!c){let best=null;for(const e of B.values())if(!best||e[0]>best[0])best=e;c=[best[1]/best[0],best[2]/best[0],best[3]/best[0]];
   if(S.method==='edge'&&luma(c)<225){const ml=luma(c);let dn=0,dr=0,dg=0,db=0;for(const e of B.values()){const l=luma([e[1]/e[0],e[2]/e[0],e[3]/e[0]]);if(l<ml*.6&&l<110){dn+=e[0];dr+=e[1];dg+=e[2];db+=e[3]}}if(dn>=op*.22)c=[dr/dn,dg/dn,db/dn]}}
  const o=(cy*N+cx)*4;out[o]=c[0];out[o+1]=c[1];out[o+2]=c[2];out[o+3]=255;
 }
}
/* 선 살려 줄이기(윤곽 우선 + S.lineFix): 원본의 어두운 선을 원본 크기에서 뼈대(1px)로 깎아 칸에 옮겨요.
   그래서 줄여도 선이 끊기지 않고 굵기가 1칸으로 고르게 나와요. 2칸 넘게 두꺼운 곳(눈동자 같은 면)은 덮은 비율로 채우고,
   어두운 면 안의 작은 밝은 구멍(눈 하이라이트)은 살려요. 선 색은 덩어리마다 한 색이고, 거의 같은 검정은 하나로 합쳐요. */
let lineFitOn=false;
function lineFit(d,w,h,bb,out){
 const P=padN(),inner=N-2*P,bw=bb.x1-bb.x0,bh=bb.y1-bb.y0,k=Math.max(bw,bh)/inner;
 const cw=bw/k,ch=bh/k,ox=Math.round((N-cw)/2),oy=S.align==='bottom'?N-P-Math.ceil(ch):Math.round((N-ch)/2);
 const WH=w*h,DK=110,opq=i=>d[i*4+3]>=128,lu=i=>.299*d[i*4]+.587*d[i*4+1]+.114*d[i*4+2];
 const X0=Math.max(0,bb.x0-1),Y0=Math.max(0,bb.y0-1),X1=Math.min(w,bb.x1+1),Y1=Math.min(h,bb.y1+1);
 const M=new Uint8Array(WH);for(let y=Y0;y<Y1;y++)for(let x=X0;x<X1;x++){const i=y*w+x;if(opq(i)&&lu(i)<DK)M[i]=1}
 /* 어두운 덩어리(8방향). 칸 넓이의 35%보다 작은 건 잡티로 봐요. */
 const comp=new Int32Array(WH).fill(-1),cA=[],cS=[];const minA=Math.max(2,.35*k*k);
 for(let y=Y0;y<Y1;y++)for(let x=X0;x<X1;x++){const i0=y*w+x;if(!M[i0]||comp[i0]>=0)continue;const id=cA.length,st=[i0],px=[];comp[i0]=id;
  while(st.length){const i=st.pop();px.push(i);const ix=i%w,iy=(i-ix)/w;for(let dy=-1;dy<=1;dy++)for(let dx=-1;dx<=1;dx++){const X=ix+dx,Y=iy+dy;if(X<0||Y<0||X>=w||Y>=h)continue;const j=Y*w+X;if(M[j]&&comp[j]<0){comp[j]=id;st.push(j)}}}
  cA.push(px.length);if(px.length<minA)for(const i of px){M[i]=0;comp[i]=-1}}
 /* 선 굵기 재기(어두운 칸에서 밝은 곳까지 거리) */
 const DT=new Float32Array(WH);
 for(let y=Y0;y<Y1;y++)for(let x=X0;x<X1;x++){const i=y*w+x;if(!M[i])continue;let v=1e9;if(x>0)v=Math.min(v,DT[i-1]+1);if(y>0){v=Math.min(v,DT[i-w]+1);if(x>0)v=Math.min(v,DT[i-w-1]+1.414);if(x<w-1)v=Math.min(v,DT[i-w+1]+1.414)}DT[i]=Math.min(v,x>0&&y>0?v:1)}
 for(let y=Y1-1;y>=Y0;y--)for(let x=X1-1;x>=X0;x--){const i=y*w+x;if(!M[i])continue;let v=DT[i];if(x<w-1)v=Math.min(v,DT[i+1]+1);if(y<h-1){v=Math.min(v,DT[i+w]+1);if(x<w-1)v=Math.min(v,DT[i+w+1]+1.414);if(x>0)v=Math.min(v,DT[i+w-1]+1.414)}DT[i]=v}
 /* 덩어리마다 선 색: 가장자리(번진 회색)를 빼고 속 칸만 평균 */
 for(let c=0;c<cA.length;c++)cS.push([0,0,0,0,0,0,0,0]);
 for(let y=Y0;y<Y1;y++)for(let x=X0;x<X1;x++){const i=y*w+x;if(!M[i])continue;const s=cS[comp[i]],q=i*4,o=DT[i]>=2?0:4;s[o]+=d[q];s[o+1]+=d[q+1];s[o+2]+=d[q+2];s[o+3]++}
 const cCol=cS.map(s=>s[3]?[s[0]/s[3],s[1]/s[3],s[2]/s[3]]:s[7]?[s[4]/s[7],s[5]/s[7],s[6]/s[7]]:null);
 {let big=-1;for(let c=0;c<cA.length;c++)if(cCol[c]&&(big<0||cA[c]>cA[big]))big=c;if(big>=0){const BL=lab(cCol[big]);for(let c=0;c<cA.length;c++)if(cCol[c]&&(dist(lab(cCol[c]),BL)<=.08*.08))cCol[c]=cCol[big]}}
 /* 뼈대(Zhang–Suen) */
 const SK=new Uint8Array(M);let pts=[];for(let y=Y0;y<Y1;y++)for(let x=X0;x<X1;x++)if(SK[y*w+x])pts.push(y*w+x);
 const g=(x,y)=>x>=0&&y>=0&&x<w&&y<h?SK[y*w+x]:0;
 for(let ch2=true,it=0;ch2&&it<200;it++){ch2=false;for(const pass of [0,1]){const del=[];
  for(const i of pts){if(!SK[i])continue;const x=i%w,y=(i-x)/w,P2=g(x,y-1),P3=g(x+1,y-1),P4=g(x+1,y),P5=g(x+1,y+1),P6=g(x,y+1),P7=g(x-1,y+1),P8=g(x-1,y),P9=g(x-1,y-1),B=P2+P3+P4+P5+P6+P7+P8+P9;if(B<2||B>6)continue;
   const sq=[P2,P3,P4,P5,P6,P7,P8,P9,P2];let a=0;for(let t=0;t<8;t++)if(!sq[t]&&sq[t+1])a++;if(a!==1)continue;
   if(pass===0?(P2&&P4&&P6)||(P4&&P6&&P8):(P2&&P4&&P8)||(P2&&P6&&P8))continue;del.push(i)}
  for(const i of del)SK[i]=0;if(del.length)ch2=true}pts=pts.filter(i=>SK[i])}
 /* 뼈대 잔가지 다듬기: 끝점에서 갈림길까지가 짧은 가지만 지워요(짧은 선 자체는 남겨요). */
 {const np=Math.max(2,Math.round(k*.6)),nb=i=>{const x=i%w,y=(i-x)/w,r=[];for(let dy=-1;dy<=1;dy++)for(let dx=-1;dx<=1;dx++)if((dx||dy)&&g(x+dx,y+dy))r.push((y+dy)*w+x+dx);return r};
  for(const e of pts){if(!SK[e]||nb(e).length!==1)continue;const path=[e];let cur=e,prev=-1,junc=false;
   while(path.length<=np){const n=nb(cur).filter(j=>j!==prev&&!path.includes(j));if(nb(cur).length>=3&&cur!==e){junc=true;path.pop();break}if(n.length!==1){if(n.length>1){junc=true;path.pop()}break}prev=cur;cur=n[0];path.push(cur)}
   if(junc)for(const i of path)SK[i]=0}
  pts=pts.filter(i=>SK[i])}
 /* 칸이 선 굵기보다 훨씬 크면(작은 크기로 줄일 때) 선이 그림을 뒤덮으니 원래 방식으로 돌려요. */
 {const ws=pts.filter(i=>SK[i]).map(i=>DT[i]*2).sort((a,b)=>a-b);lineFitOn=ws.length>0&&ws[ws.length>>1]>=k*.8;if(!lineFitOn)return false}
 /* 어두운 면 안의 작은 밝은 구멍(4방향 덩어리, 투명·바깥과 안 닿음, 칸 넓이 8배 이하) */
 const HO=new Uint8Array(WH);{const seen=new Uint8Array(WH),maxA=8*k*k;
  for(let y=Y0;y<Y1;y++)for(let x=X0;x<X1;x++){const i0=y*w+x;if(seen[i0]||M[i0]||!opq(i0))continue;const st=[i0],px=[];seen[i0]=1;let open=false;
   while(st.length){const i=st.pop();px.push(i);const ix=i%w,iy=(i-ix)/w;for(const [X,Y] of [[ix-1,iy],[ix+1,iy],[ix,iy-1],[ix,iy+1]]){if(X<X0||Y<Y0||X>=X1||Y>=Y1){open=true;continue}const j=Y*w+X;if(M[j]||seen[j])continue;if(!opq(j)){open=true;continue}seen[j]=1;st.push(j)}}
   if(!open&&px.length<=maxA)for(const i of px)HO[i]=1}}
 /* 선 둘레 2px의 번진 회색(안티에일리어싱)은 칸 색을 고를 때 되도록 빼요. */
 const HL=new Uint8Array(WH);for(let y=Y0;y<Y1;y++)for(let x=X0;x<X1;x++){const i=y*w+x;if(!M[i])continue;for(let dy=-2;dy<=2;dy++)for(let dx=-2;dx<=2;dx++){const X=x+dx,Y=y+dy;if(X>=0&&Y>=0&&X<w&&Y<h)HL[Y*w+X]=1}}
 /* 칸마다 셈 */
 const C=N*N,dcol=new Array(C).fill(null),weak=new Uint8Array(C),line=new Uint8Array(C),thick=new Uint8Array(C),hole=new Uint8Array(C),lc=new Int32Array(C).fill(-1),fill=new Array(C).fill(null);
 const cellOf=(x,y)=>{const cx=Math.floor((x-bb.x0)/k+ox+1e-6),cy=Math.floor((y-bb.y0)/k+oy+1e-6);return cx>=0&&cy>=0&&cx<N&&cy<N?cy*N+cx:-1};
 for(let cy=0;cy<N;cy++)for(let cx=0;cx<N;cx++){
  const sx=bb.x0+(cx-ox)*k,sy=bb.y0+(cy-oy)*k;
  const ax0=Math.floor(sx+1e-6),ay0=Math.floor(sy+1e-6),ax1=Math.max(ax0+1,Math.ceil(sx+k-1e-6)),ay1=Math.max(ay0+1,Math.ceil(sy+k-1e-6));
  const x0=Math.max(0,ax0),y0=Math.max(0,ay0),x1=Math.min(w,ax1),y1=Math.min(h,ay1);if(x1<=x0||y1<=y0)continue;
  const tot=(ax1-ax0)*(ay1-ay0),DB=new Map(),B=new Map(),B2=new Map(),HB=new Map(),cv=new Map();let opc=0,dk=0,mx=0,hn=0;
  const add=(m,i)=>{const q=i*4,r=d[q],g2=d[q+1],b=d[q+2],key=(r>>4)<<8|(g2>>4)<<4|(b>>4);let e=m.get(key);if(!e)m.set(key,e=[0,0,0,0]);e[0]++;e[1]+=r;e[2]+=g2;e[3]+=b};
  for(let y=y0;y<y1;y++)for(let x=x0;x<x1;x++){const i=y*w+x;if(!opq(i))continue;opc++;
   if(M[i]){dk++;add(DB,i);if(DT[i]>mx)mx=DT[i];cv.set(comp[i],(cv.get(comp[i])||0)+1)}else{add(HL[i]?B2:B,i);if(HO[i]){hn++;add(HB,i)}}}
  const ci=cy*N+cx,mode=m=>{let b=null;for(const e of m.values())if(!b||e[0]>b[0])b=e;return b?[b[1]/b[0],b[2]/b[0],b[3]/b[0]]:null};
  let bc=-1,bn=0;for(const [c,n] of cv)if(n>bn){bn=n;bc=c}lc[ci]=bc;dcol[ci]=mode(DB);
  if(!opc||opc/tot*100<S.thr)continue;
  if(hn>=tot*.4){hole[ci]=1;fill[ci]=mode(HB)}else{fill[ci]=mode(B);if(!fill[ci]){fill[ci]=mode(B2);if(fill[ci])weak[ci]=1}}
  if(!hole[ci]&&dk>=opc*.5&&mx>=k*.9)thick[ci]=1;
  /* 짧은 획(볼 터치, 움직임 표시)은 뼈대가 짧아 점만 남기 쉬워요: 칸의 30% 이상 덮으면 채워서 길이를 살려요. */
  if(!hole[ci]&&bc>=0&&cA[bc]<3*k*k&&bn>=tot*.3)thick[ci]=1;
  if(!fill[ci]&&!thick[ci]){/* 어두운 것만 있는데 선도 면도 아님: 그대로 어둡게 */thick[ci]=bc>=0?1:0;if(!thick[ci])continue}
  if(thick[ci])line[ci]=1;out[ci*4+3]=255}
 for(const i of pts){if(!SK[i])continue;const x=i%w,y=(i-x)/w,ci=cellOf(x,y);if(ci<0||hole[ci])continue;/* 선은 칸 채움 기준(thr)과 상관없이 넣어요 */line[ci]=1;if(lc[ci]<0)lc[ci]=comp[i];out[ci*4+3]=255}
 /* ㄱ자 계단 빼기(얇은 선만) */
 const L=(x,y)=>x>=0&&y>=0&&x<N&&y<N?line[y*N+x]:0;
 for(let y=0;y<N;y++)for(let x=0;x<N;x++){const i=y*N+x;if(!line[i]||thick[i]||!fill[i])continue;const l=L(x-1,y),r=L(x+1,y),u=L(x,y-1),dn=L(x,y+1),n8=l+r+u+dn+L(x-1,y-1)+L(x+1,y-1)+L(x-1,y+1)+L(x+1,y+1);if(n8===2&&l+r===1&&u+dn===1)line[i]=0}
 /* 번진 회색만 있는 칸: 선이 아니면 이웃 칸 색(선 아닌 칸 중 가장 많은 색)을 따르고, 이웃이 투명뿐이면 비워요. */
 for(let pass=0;pass<3;pass++)for(let i=0;i<C;i++){if(!weak[i]||line[i]||!out[i*4+3])continue;const x=i%N,y=(i-x)/N,cnt=new Map();let tr=0,best=null,bn=0;
  for(const [X,Y] of [[x-1,y],[x+1,y],[x,y-1],[x,y+1]]){if(X<0||Y<0||X>=N||Y>=N){tr++;continue}const j=Y*N+X;if(!out[j*4+3]){tr++;continue}if(line[j]||weak[j]||!fill[j])continue;const kk=fill[j].map(Math.round).join(),v=(cnt.get(kk)||0)+1;cnt.set(kk,v);if(v>bn){bn=v;best=fill[j]}}
  if(best){fill[i]=best;weak[i]=0}else if(tr&&pass===2){out[i*4+3]=0;weak[i]=0}}
 /* 선 색: 칸 안 어두운 픽셀의 대표색. 가장 많이 쓴 선 색과 거의 같은 색, 또는 둘 다 색 기운 없는 검정·짙은 회색이면 그 색 하나로 합쳐요. */
 {const cnt=new Map();for(let i=0;i<C;i++){if(!line[i])continue;if(!dcol[i])dcol[i]=lc[i]>=0?cCol[lc[i]]:null;const c=dcol[i];if(!c)continue;const kk=c.map(v=>v>>3).join();const e=cnt.get(kk)||{n:0,c};e.n++;cnt.set(kk,e)}
  let top=null;for(const e of cnt.values())if(!top||e.n>top.n)top=e;
  if(top){const TL=lab(top.c),gray=L=>Math.hypot(L[1],L[2])<.04,tg=gray(TL)&&luma(top.c)<90;const memo=new Map();
   for(let i=0;i<C;i++){const c=dcol[i];if(!line[i]||!c)continue;const kk=c.join();let r=memo.get(kk);if(r===undefined){const L=lab(c);r=dist(L,TL)<=.08*.08||tg&&gray(L)&&luma(c)<90;memo.set(kk,r)}if(r)dcol[i]=top.c}}}
 for(let i=0;i<C;i++){if(!out[i*4+3])continue;const c=line[i]&&dcol[i]?dcol[i]:fill[i];if(!c){out[i*4+3]=0;continue}out[i*4]=c[0];out[i*4+1]=c[1];out[i*4+2]=c[2]}
 return true}
/* 이미 도트인 그림: 섞거나 색을 줄이지 않고 픽셀을 그대로 옮김.
   크게 키워 저장한 도트(한 점이 f×f 덩어리)는 같은 색이 이어지는 길이의 최대공약수로 f를 찾아 1/f로 되돌림. */
const gcd=(a,b)=>{while(b){[a,b]=[b,a%b]}return a};
function pixelScale(d,w,h,bb){
 const key=i=>d[i+3]<128?-1:(d[i]<<16|d[i+1]<<8|d[i+2]);let g=0;
 for(let y=bb.y0;y<bb.y1;y++){let run=1;for(let x=bb.x0+1;x<=bb.x1;x++){if(x<bb.x1&&key((y*w+x)*4)===key((y*w+x-1)*4))run++;else{g=gcd(g,run);if(g===1)return 1;run=1}}}
 for(let x=bb.x0;x<bb.x1;x++){let run=1;for(let y=bb.y0+1;y<=bb.y1;y++){if(y<bb.y1&&key((y*w+x)*4)===key(((y-1)*w+x)*4))run++;else{g=gcd(g,run);if(g===1)return 1;run=1}}}
 return Math.max(1,g);
}
function rawFit(d,w,h,bb,out){
 const f=pixelScale(d,w,h,bb),cw=Math.ceil((bb.x1-bb.x0)/f),ch=Math.ceil((bb.y1-bb.y0)/f);
 /* 여백 때문에만 안 들어가면 줄이지 않고 여백을 줄여요(줄이면 도트가 빠져요). */
 const P0=padN(),mx=Math.max(cw,ch),P=mx>N-2*P0&&mx<=N?Math.floor((N-mx)/2):P0,inner=Math.max(1,N-2*P),k=Math.max(1,mx/inner);
 const tw=Math.min(N,Math.round(cw/k)),th=Math.min(N,Math.round(ch/k));
 const ox=Math.floor((N-tw)/2),oy=S.align==='bottom'?Math.max(0,N-P-th):Math.floor((N-th)/2);
 for(let ty=0;ty<th;ty++)for(let tx=0;tx<tw;tx++){
  const lx=Math.min(cw-1,Math.floor((tx+.5)*k)),ly=Math.min(ch-1,Math.floor((ty+.5)*k));
  const sx=Math.min(w-1,bb.x0+lx*f+(f>>1)),sy=Math.min(h-1,bb.y0+ly*f+(f>>1)),i=(sy*w+sx)*4;
  if(d[i+3]<128)continue;const o=((oy+ty)*N+ox+tx)*4;out[o]=d[i];out[o+1]=d[i+1];out[o+2]=d[i+2];out[o+3]=255}
 return{f,cw,ch,shrunk:k>1,tight:P<P0,k,ox,oy};
}
/* 줄여 맞출 때(downscale·lineFit)와 같은 칸 ↔ 원본 대응 */
function xfFor(bb){const P=padN(),inner=N-2*P,bw=bb.x1-bb.x0,bh=bb.y1-bb.y0,k=Math.max(bw,bh)/inner,cw=bw/k,ch=bh/k;
 return{bb,k,ox:Math.round((N-cw)/2),oy:S.align==='bottom'?N-P-Math.ceil(ch):Math.round((N-ch)/2)}}
/* 그대로 열기(S.exact): 원본이 지금 크기와 꼭 같거나(또는 f배로 키운 도트라 f로 나누면 같으면) 칸에 1:1로 옮겨요.
   여백·정렬·배경 지우기·알파 문턱을 안 거쳐서 반투명 칸의 RGBA까지 그대로예요. 맞지 않으면 0(→ 예전 방식). */
/* 원본이 (W×H)를 f배로 키운 도트인지(같은 색 f×f 덩어리). 맞으면 f, 아니면 0. 기본 W×H = 지금 쓸 영역. */
function exactF(P,W,H){if(!P)return 0;if(W===undefined)[W,H]=cwh();if(P.w===W&&P.h===H)return 1;if(P.w%W||P.h%H||P.w/W!==P.h/H)return 0;const f=P.w/W;
 const d=P.data;for(let y=0;y<P.h;y+=f)for(let x=0;x<P.w;x+=f){const o=(y*P.w+x)*4;for(let dy=0;dy<f;dy++)for(let dx=0;dx<f;dx++){const q=((y+dy)*P.w+x+dx)*4;if(d[q]!==d[o]||d[q+1]!==d[o+1]||d[q+2]!==d[o+2]||d[q+3]!==d[o+3])return 0}}return f}
/* 크기와 상관없이 f배로 키운 도트인지: 가로·세로를 나누는 가장 큰 f(8~2). 아니면 1. */
function dotF(P){if(!P)return 1;for(let f=8;f>=2;f--){if(P.w%f||P.h%f)continue;if(exactF(P,P.w/f,P.h/f))return f}return 1}
/* 그대로 옮기기. 쓸 영역과 딱 맞으면(또는 그 f배) 1:1, S.exPlace면 크기가 달라도 기준점(S.exA)에 맞춰 1:1로 놓고 넘치는 곳은 잘라요. */
function exactCopy(out){const P=srcPx&&srcPx.im===srcIm?srcPx:src,[W,H]=cwh();let f=exactF(P,W,H),ox=0,oy=0,pw=W,ph=H;
 if(!f){if(!S.exPlace||!P)return 0;f=dotF(P);pw=P.w/f;ph=P.h/f;const a=S.exA||[1,1];ox=Math.round((W-pw)*a[0]/2);oy=Math.round((H-ph)*a[1]/2)}
 for(let y=0;y<ph;y++)for(let x=0;x<pw;x++){const X=x+ox,Y=y+oy;if(X<0||Y<0||X>=W||Y>=H)continue;const q=(y*f*P.w+x*f)*4,o=(Y*N+X)*4;out[o]=P.data[q];out[o+1]=P.data[q+1];out[o+2]=P.data[q+2];out[o+3]=P.data[q+3]}return f}
/* 지금보다 큰 크기 중 도트가 줄지 않고 들어가는 가장 작은 크기. 없으면 0. */
const fitN=(cw,ch)=>STD.find(n=>n>N&&Math.max(cw,ch)<=n)||0;
function showRawInfo(){const el=$('rawHint');
 if(!S.raw||!rawInfo){el.textContent='켜면 색을 줄이거나 섞지 않고 픽셀을 그대로 칸에 옮겨요. 크게 키워 저장한 도트도 원래 크기로 알아서 되돌려요.';return}
 if(rawInfo.exact){el.textContent=`원본을 ${N}×${N} 칸에 1:1로 그대로 옮겼어요`+(rawInfo.f>1?` (${rawInfo.f}배로 키운 도트라 원래 크기로 되돌렸어요)`:'')+'. 여백·배경 지우기·반투명 처리를 하지 않아요. 색 정리·선 다듬기는 돼요.';return}
 const {f,cw,ch,shrunk,tight}=rawInfo;
 el.textContent=`도트 ${cw}×${ch}`+(f>1?` (${f}배로 키운 그림이라 원래 크기로 되돌렸어요)`:'')+(shrunk?(fitN(cw,ch)?` · ${N}칸보다 커서 줄였어요. ${fitN(cw,ch)}×${fitN(cw,ch)}로 바꾸면 그대로 들어가요.`:` · ${N}칸보다 커서 가까운 점만 골라 줄였어요.`):tight?' · 여백만 줄여서 픽셀 그대로 넣었어요.':' · 픽셀 그대로 넣었어요.');
}
function adjust(o){const k=1+S.con/100,s=1+S.sat/100,br=S.bri*2.55;for(let p=0;p<N*N*4;p+=4){if(!o[p+3])continue;const r=(o[p]-128)*k+128+br,g=(o[p+1]-128)*k+128+br,b=(o[p+2]-128)*k+128+br;const L=.299*r+.587*g+.114*b;o[p]=L+(r-L)*s;o[p+1]=L+(g-L)*s;o[p+2]=L+(b-L)*s}}
function kmeans(U,k){
 const pts=U.map(([key,n])=>{const c=[key>>16&255,key>>8&255,key&255];return{c,n,L:lab(c)}});
 k=Math.min(k,pts.length);
 const first=pts.reduce((a,b)=>b.n>a.n?b:a),cen=[first.L.slice()],md=pts.map(p=>dist(p.L,first.L));
 while(cen.length<k){let bi=0,bv=-1;pts.forEach((p,i)=>{const v=md[i]*Math.sqrt(p.n);if(v>bv){bv=v;bi=i}});const L=pts[bi].L.slice();cen.push(L);pts.forEach((p,i)=>{md[i]=Math.min(md[i],dist(p.L,L))})}
 const asg=new Int32Array(pts.length);
 for(let it=0;it<12;it++){
  pts.forEach((p,i)=>{let bd=1e9,bj=0;cen.forEach((c,j)=>{const D=dist(p.L,c);if(D<bd){bd=D;bj=j}});asg[i]=bj});
  const acc=cen.map(()=>[0,0,0,0]);pts.forEach((p,i)=>{const a=acc[asg[i]];a[0]+=p.L[0]*p.n;a[1]+=p.L[1]*p.n;a[2]+=p.L[2]*p.n;a[3]+=p.n});
  acc.forEach((a,j)=>{if(a[3])cen[j]=[a[0]/a[3],a[1]/a[3],a[2]/a[3]]});
 }
 const rgb=cen.map(()=>[0,0,0,0]);pts.forEach((p,i)=>{const a=rgb[asg[i]];a[0]+=p.c[0]*p.n;a[1]+=p.c[1]*p.n;a[2]+=p.c[2]*p.n;a[3]+=p.n});
 return rgb.filter(a=>a[3]).map(a=>[Math.round(a[0]/a[3]),Math.round(a[1]/a[3]),Math.round(a[2]/a[3])]);
}
function quantize(o){
 if(S.pal==='none')return;
 const idx=[];for(let i=0;i<N*N;i++)if(o[i*4+3])idx.push(i);
 if(!idx.length)return;
 let pal,outP;
 if(S.pal==='auto'||S.pal==='mono'){const U=new Map();for(const i of idx){const p=i*4,key=o[p]<<16|o[p+1]<<8|o[p+2];U.set(key,(U.get(key)||0)+1)}
  pal=kmeans([...U],S.pal==='mono'?2:S.k);
  if(S.pal==='mono'){pal.sort((a,b)=>luma(a)-luma(b));outP=pal.length>1?[INK,PAPER]:[INK]}else outP=pal}
 else{pal=PAL[S.pal].map(unhex);outP=pal}
 const labs=pal.map(lab),cache=new Map();
 for(const i of idx){const p=i*4,key=o[p]<<16|o[p+1]<<8|o[p+2];let j=cache.get(key);
  if(j===undefined){const L=lab([o[p],o[p+1],o[p+2]]);let bd=1e9;j=0;for(let q=0;q<labs.length;q++){const D=dist(L,labs[q]);if(D<bd){bd=D;j=q}}cache.set(key,j)}
  const c=outP[j];o[p]=c[0];o[p+1]=c[1];o[p+2]=c[2]}
}
const op=(px,x,y)=>x>=0&&y>=0&&x<N&&y<N&&px[(y*N+x)*4+3]>0;
const getC=(px,x,y)=>{const p=(y*N+x)*4;return[px[p],px[p+1],px[p+2]]};
function cleanUp(o){const rm=[];for(let y=0;y<N;y++)for(let x=0;x<N;x++){if(!op(o,x,y))continue;let nb=0;for(let dy=-1;dy<=1;dy++)for(let dx=-1;dx<=1;dx++)if((dx||dy)&&op(o,x+dx,y+dy))nb++;if(!nb)rm.push(y*N+x)}rm.forEach(i=>{o[i*4+3]=0})}
function darkest(o){let b=null,bl=1e9;for(let p=0;p<N*N*4;p+=4){if(!o[p+3])continue;const l=luma([o[p],o[p+1],o[p+2]]);if(l<bl){bl=l;b=[o[p],o[p+1],o[p+2]]}}return b||[0,0,0]}
/* 외곽선 넣기: 바깥(outer)·안쪽(inner), 굵기 1~2칸, 모서리 4방향(둥글게)·8방향(각지게), 색은 한 가지 또는 닿은 색을 어둡게(shade). 넣은 칸 지도를 돌려줘요. */
/* 옆 색을 어둡게: OKLab 밝기를 olDark 단계(1~5)만큼 낮추고, 색 진하기는 olSat %로(100 = 원래 색만큼, 0 = 회색), 색조는 olHue 쪽(cool 푸른 쪽 · warm 붉은 쪽 · none 그대로)으로 살짝 돌려요.
   예전 HSL 방식은 채도를 더 올려서 외곽선이 쨍했어요. */
function shadeOf(c){const [L,a,b]=lab(c),C=Math.hypot(a,b),d=S.olDark||4,nL=L*(1-.12*d);let h=Math.atan2(b,a);const nC=C*Math.sqrt(nL/Math.max(L,.05))*(S.olSat??50)/100;
 if(S.olHue!=='none'&&C>.02){const tg=S.olHue==='warm'?.6:4.6,dh=Math.atan2(Math.sin(tg-h),Math.cos(tg-h));h+=Math.sign(dh)*Math.min(Math.abs(dh),.05*d)}
 return labFit(nL,nC,h)}
function outline(o){
 if(S.outline==='none')return null;
 const one=S.olAuto?darkest(o):unhex(S.olColor),shade=S.olTone==='shade',d8=S.olCorner==='8',added=new Uint8Array(N*N),cache=new Map();
 const sh=c=>{const k=c[0]<<16|c[1]<<8|c[2];let v=cache.get(k);if(!v){v=shadeOf(c);cache.set(k,v)}return v};
 const D4=[[-1,0],[1,0],[0,-1],[0,1]],D=d8?[...D4,[-1,-1],[1,-1],[-1,1],[1,1]]:D4;
 for(let pass=0;pass<(S.olW==='2'?2:1);pass++){const a=new Uint8Array(N*N),src=new Uint8ClampedArray(o);for(let i=0;i<N*N;i++)a[i]=src[i*4+3]&&!(S.outline==='inner'&&added[i])?1:0;
  const at=(x,y)=>x>=0&&y>=0&&x<N&&y<N?a[y*N+x]:0;
  for(let y=0;y<N;y++)for(let x=0;x<N;x++){const i=y*N+x;let col=null;
   if(S.outline==='outer'){if(src[i*4+3])continue;for(const [dx,dy] of D)if(at(x+dx,y+dy)){const j=(y+dy)*N+x+dx;col=!shade?one:added[j]?getC(src,x+dx,y+dy):sh(getC(src,x+dx,y+dy));break}}
   else{if(!a[i]||!D.some(([dx,dy])=>!at(x+dx,y+dy)))continue;col=shade?sh(getC(src,x,y)):one}
   if(col){o[i*4]=col[0];o[i*4+1]=col[1];o[i*4+2]=col[2];o[i*4+3]=255;added[i]=1}}}
 return added}
/* 선 다듬기(순수 계산). M = 선 칸 지도(1 = 선). thin: 두께 2칸 이하인 곳을 한 줄로(Zhang–Suen). jag: ㄱ자로 꺾인 점 빼기.
   3×3이 꽉 찬 두꺼운 면과 작은 덩어리는 그대로. 뺀 칸은 바깥쪽 이웃 색(없으면 투명)으로 채워요. 바뀐 칸 수를 돌려줘요. */
function tidyLines(o,M,thin,jag){
 const A=new Uint8ClampedArray(o),m=(x,y)=>x>=0&&y>=0&&x<N&&y<N?M[y*N+x]:0,keep=new Uint8Array(N*N);
 for(let y=1;y<N-1;y++)for(let x=1;x<N-1;x++){let full=true;for(let dy=-1;dy<=1&&full;dy++)for(let dx=-1;dx<=1;dx++)if(!m(x+dx,y+dy)){full=false;break}
  if(full)for(let dy=-1;dy<=1;dy++)for(let dx=-1;dx<=1;dx++)keep[(y+dy)*N+x+dx]=1}
 {const seen=new Uint8Array(N*N),s=sc();for(let i0=0;i0<N*N;i0++){if(!M[i0]||seen[i0])continue;const st=[i0],cs=[];seen[i0]=1;let x0=N,y0=N,x1=-1,y1=-1;
  while(st.length){const i=st.pop();cs.push(i);const x=i%N,y=(i/N)|0;x0=Math.min(x0,x);x1=Math.max(x1,x);y0=Math.min(y0,y);y1=Math.max(y1,y);
   for(let dy=-1;dy<=1;dy++)for(let dx=-1;dx<=1;dx++){const X=x+dx,Y=y+dy;if(X<0||Y<0||X>=N||Y>=N)continue;const j=Y*N+X;if(M[j]&&!seen[j]){seen[j]=1;st.push(j)}}}
  if(cs.length<8*s||Math.max(x1-x0,y1-y0)+1<5*s)for(const i of cs)keep[i]=1}}
 const rm=[];
 if(thin){for(let ch=true,it=0;ch&&it<20;it++){ch=false;for(const pass of [0,1]){const del=[];
  for(let y=0;y<N;y++)for(let x=0;x<N;x++){const i=y*N+x;if(!M[i]||keep[i])continue;
   const P2=m(x,y-1),P3=m(x+1,y-1),P4=m(x+1,y),P5=m(x+1,y+1),P6=m(x,y+1),P7=m(x-1,y+1),P8=m(x-1,y),P9=m(x-1,y-1),B=P2+P3+P4+P5+P6+P7+P8+P9;if(B<2||B>6)continue;
   const sq=[P2,P3,P4,P5,P6,P7,P8,P9,P2];let a=0;for(let k=0;k<8;k++)if(!sq[k]&&sq[k+1])a++;if(a!==1)continue;
   if(pass===0?(P2&&P4&&P6)||(P4&&P6&&P8):(P2&&P4&&P8)||(P2&&P6&&P8))continue;del.push(i)}
  for(const i of del){M[i]=0;rm.push(i)}if(del.length)ch=true}}}
 if(jag)for(let y=0;y<N;y++)for(let x=0;x<N;x++){const i=y*N+x;if(!M[i]||keep[i])continue;const l=m(x-1,y),r=m(x+1,y),u=m(x,y-1),d=m(x,y+1),n8=l+r+u+d+m(x-1,y-1)+m(x+1,y-1)+m(x-1,y+1)+m(x+1,y+1);
  if(n8===2&&l+r===1&&u+d===1){M[i]=0;rm.push(i)}}
 const pend=new Set(rm);let left=rm;
 for(let pass=0;pass<4&&left.length;pass++){const next=[];
  for(const i of left){const x=i%N,y=(i/N)|0,cnt=new Map();let best=null,bn=0;
   for(const [X,Y] of [[x-1,y],[x+1,y],[x,y-1],[x,y+1]]){let k;if(X<0||Y<0||X>=N||Y>=N)k='t';else{const j=Y*N+X;if(M[j]||pend.has(j))continue;k=o[j*4+3]?hex([o[j*4],o[j*4+1],o[j*4+2]]):'t'}const v=(cnt.get(k)||0)+1;cnt.set(k,v);if(v>bn||(v===bn&&best==='t')){bn=v;best=k}}
   if(!best){next.push(i);continue}
   if(best==='t')o[i*4+3]=0;else{const c=unhex(best);o[i*4]=c[0];o[i*4+1]=c[1];o[i*4+2]=c[2];o[i*4+3]=255}pend.delete(i)}
  left=next}
 for(const i of left)o.set(A.subarray(i*4,i*4+4),i*4);
 return rm.length-left.length}
const lineMask=(o,lc,inS)=>{const M=new Uint8Array(N*N);for(let i=0;i<N*N;i++){const q=i*4;if(o[q+3]&&(!inS||inS(i))&&(o[q]-lc[0])**2+(o[q+1]-lc[1])**2+(o[q+2]-lc[2])**2<=2500)M[i]=1}return M};
/* 외곽 정리(순수 계산). 그림 둘레 칸(투명과 맞닿은 칸) 중에서
   color: 둘레를 따라 이어진 이웃 둘레 칸과 비슷한 색이 하나도 없는 칸 = 튀는 색 → 이웃 둘레 칸에 가장 많은 색으로 바꿔요(배경 지우고 남은 테두리 얼룩, 섞인 색 등).
   spike: 가로·세로 이웃이 1칸 이하인 둘레 칸 = 삐죽 튀어나온 점 → 지워요. 바뀐 칸 수를 돌려줘요. */
function edgeTidy(o,color,spike,inS){let n=0;const ok=i=>!inS||inS(i),opq=(a,x,y)=>x>=0&&y>=0&&x<N&&y<N&&a[(y*N+x)*4+3]>0;
 const edge=(a,x,y)=>opq(a,x,y)&&(!opq(a,x-1,y)||!opq(a,x+1,y)||!opq(a,x,y-1)||!opq(a,x,y+1));
 if(spike)for(let pass=0;pass<2;pass++){const A=new Uint8ClampedArray(o),rm=[];
  for(let y=0;y<N;y++)for(let x=0;x<N;x++){const i=y*N+x;if(!ok(i)||!opq(A,x,y))continue;const k=opq(A,x-1,y)+opq(A,x+1,y)+opq(A,x,y-1)+opq(A,x,y+1);if(k<=1)rm.push(i)}
  for(const i of rm)o[i*4+3]=0;n+=rm.length;if(!rm.length)break}
 if(color){const A=new Uint8ClampedArray(o),near=(p,q)=>(A[p]-A[q])**2+(A[p+1]-A[q+1])**2+(A[p+2]-A[q+2])**2<=900;
  for(let y=0;y<N;y++)for(let x=0;x<N;x++){const i=y*N+x,p=i*4;if(!ok(i)||!edge(A,x,y))continue;const nb=[];
   for(let dy=-1;dy<=1;dy++)for(let dx=-1;dx<=1;dx++)if((dx||dy)&&edge(A,x+dx,y+dy))nb.push(((y+dy)*N+x+dx)*4);
   if(nb.length<2||nb.some(q=>near(p,q)))continue;
   const cnt=new Map();let best=null,bn=0;for(const q of nb){const h=hex([A[q],A[q+1],A[q+2]]),v=(cnt.get(h)||0)+1;cnt.set(h,v);if(v>bn){bn=v;best=h}}
   const c=unhex(best);o[p]=c[0];o[p+1]=c[1];o[p+2]=c[2];n++}}
 return n}
/* 마무리 단계: 외곽 정리 → 두 겹 선 → 외곽선 넣기 → 계단 정리. */
/* 가장 어두운 색 강조: 가장 어두운 색과 비슷한 칸(선)을 한 색으로 맞추고(darkUni), 더 진하게(darkBoost %, 색 기운은 남기고 밝기만 낮춰요). */
function darkEmph(o){let lo=1e9,hi=-1;const L=new Float32Array(N*N);for(let i=0;i<N*N;i++){if(!o[i*4+3])continue;L[i]=luma([o[i*4],o[i*4+1],o[i*4+2]]);lo=Math.min(lo,L[i]);hi=Math.max(hi,L[i])}if(hi<0)return;
 const th=lo+(hi-lo)*.2,k=S.darkBoost/100,dk=c=>{if(!k)return c;const [h,s,l]=rgb2hsl(c);return hsl2rgb(h,clamp(s+.1*k,0,1),l*(1-.85*k)).map(Math.round)},one=dk(darkest(o));
 for(let i=0;i<N*N;i++){if(!o[i*4+3]||L[i]>th)continue;const q=i*4,c=S.darkUni?one:dk([o[q],o[q+1],o[q+2]]);o[q]=c[0];o[q+1]=c[1];o[q+2]=c[2]}}
/* 비슷한 색 합치기: 많이 쓴 색부터 대표로 삼고, 대표와 OKLab 거리 S.merge/100 안의 색을 모두 그 대표색으로 바꿔요(평균을 내지 않아서 그림에 있던 색만 남아요). */
let mergeInfo=null;
const showMerge=()=>{for(const el of document.querySelectorAll('.mergeOut'))el.textContent=S.merge?S.merge+(mergeInfo?` · 색 ${mergeInfo.from}개 → ${mergeInfo.to}개`:''):'끔'};
function mergeColors(o){const cnt=new Map();for(let p=0;p<N*N*4;p+=4){if(!o[p+3])continue;const k=o[p]<<16|o[p+1]<<8|o[p+2];cnt.set(k,(cnt.get(k)||0)+1)}
 const cs=[...cnt].sort((a,b)=>b[1]-a[1]).map(([k])=>({k,L:lab([k>>16&255,k>>8&255,k&255])})),th=(S.merge/100)**2,reps=[],to=new Map();
 for(const c of cs){let best=null,bd=th;for(const r of reps){const d=dist(c.L,r.L);if(d<=bd){bd=d;best=r}}if(best)to.set(c.k,best.k);else reps.push(c)}
 for(let p=0;p<N*N*4;p+=4){if(!o[p+3])continue;const t=to.get(o[p]<<16|o[p+1]<<8|o[p+2]);if(t!==undefined){o[p]=t>>16&255;o[p+1]=t>>8&255;o[p+2]=t&255}}
 mergeInfo={from:cs.length,to:reps.length}}
function finishLines(o){
 mergeInfo=null;if(S.merge>0)mergeColors(o);
 if(S.darkUni||S.darkBoost>0)darkEmph(o);
 if(S.edgeCol||S.spike)edgeTidy(o,S.edgeCol,S.spike);
 if(S.olThin)tidyLines(o,lineMask(o,S.olAuto?darkest(o):unhex(S.olColor)),true,false);
}
/* 외곽선 레이어(auto:'outline'): 지금 보이는 그림(바탕 + 손본 칸 + 다른 레이어, 옮긴 것까지)을 기준으로 commit 때마다 새로 그려요.
   pic = 외곽선 빼고 합친 그림. 외곽선 칸 지도와 색이 담긴 새 Map을 돌려줘요. 계단 정리(olJag)는 외곽선 칸에만 적용해요. */
function outlineCells(pic){const o=new Uint8ClampedArray(pic),added=outline(o),d=new Map();if(!added)return d;
 if(S.olJag){const M=lineMask(o,S.olAuto?darkest(o):unhex(S.olColor));for(let i=0;i<N*N;i++)if(added[i])M[i]=1;tidyLines(o,M,false,true)}
 for(let i=0;i<N*N;i++){if(!added[i])continue;const p=i*4;if(!o[p+3])continue;if(o[p]===pic[p]&&o[p+1]===pic[p+1]&&o[p+2]===pic[p+2]&&pic[p+3])continue;d.set(i,[o[p],o[p+1],o[p+2],255])}
 return d}
