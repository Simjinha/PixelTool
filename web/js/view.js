/* ---------- pipeline ---------- */
/* 변환 한 번(지금 N·S·src 기준). out에 결과를 쓰고, 그림 상자(bb)와 그대로 옮긴 배율(ex)을 돌려줘요. 불러오기 창의 미리보기도 이걸 써요. */
function convertInto(out){const [cw0,ch0]=cwh();if((cw0<N||ch0<N)&&!(S.raw&&S.exact&&!S.rawFx))return convertRect(out,cw0,ch0);return convertSq(out)}
/* 정사각 칸 전체(N×N)에 변환 */
function convertSq(out){
 const d=new Uint8ClampedArray(src.data);
 bgFound=S.bg?removeBg(d,src.w,src.h):null;
 const bb=bbox(d,src.w,src.h);
 rawInfo=null;convXf=null;
 const ex=S.raw&&S.exact&&!S.rawFx?exactCopy(out):0;
 if(ex){rawInfo={exact:true,f:ex,cw:N,ch:N};convXf={bb:{x0:0,y0:0},k:ex*src.w/(srcPx&&srcPx.im===srcIm?srcPx.w:src.w),ox:0,oy:0};if(S.rawClean)cleanUp(out);finishLines(out)}
 else if(bb){if(S.raw){rawInfo=rawFit(d,src.w,src.h,bb,out);convXf={bb,k:rawInfo.k*rawInfo.f,ox:rawInfo.ox,oy:rawInfo.oy};lineFitOn=false;
  /* 도트에도 색 줄이기·보정(S.rawFx): 칸보다 커서 줄여야 하면 칸 색 고르기·채우는 기준·선 잇기로 다시 줄이고, 색 보정·색 줄이기를 거쳐요. */
  if(S.rawFx){if(rawInfo.shrunk){out.fill(0);convXf=xfFor(bb);if(!(S.method==='edge'&&S.lineFix&&lineFit(d,src.w,src.h,bb,out)))downscale(d,src.w,src.h,bb,out)}adjust(out);quantize(out)}
  if(S.rawClean)cleanUp(out)}else{convXf=xfFor(bb);lineFitOn=false;if(!(S.method==='edge'&&S.lineFix&&lineFit(d,src.w,src.h,bb,out)))downscale(d,src.w,src.h,bb,out);adjust(out);quantize(out);if(S.clean)cleanUp(out)}finishLines(out)}
 return{bb,ex}}
/* ly.nb: 캔버스 크기를 바꿔서 그림을 손본 칸으로 굳힌 크기. 변환 결과(바탕)를 쓰지 않아요. */
let baseNb=false;
function run(){
 baseNb=!!ly.nb;
 if(ly.nb){base=new Uint8ClampedArray(N*N*4);convColors=0;rawInfo=null;convXf=null;$('empty').hidden=true;commit();if(typeof syncFlow==='function')syncFlow();return}
 if(!src)return;
 base=new Uint8ClampedArray(N*N*4);
 const {bb,ex}=convertInto(base);
 {const PR=protBy[N];if(PR&&PR.size)for(const [i,c] of PR)if(i<N*N)base.set(c,i*4)}
 convColors=colorsOf(base).size;
 $('empty').hidden=!!bb||!!ex;
 showBgInfo();showRawInfo();showMerge();commit();
 ls.set('dot32:set',JSON.stringify(S));
 if(typeof syncFlow==='function')syncFlow();
}
/* 가로·세로가 다른 캔버스: 쓸 영역(w×h)에 들어가는 가장 큰 정사각 크기로 변환한 뒤, 그림을 영역 가운데(바닥 맞춤이면 아래)에 놓아요. */
function convertRect(out,w,h){const N0=N,ro=rectOverride;let n=Math.max(w,h),res=null,tmp=null,bb=null;
 try{rectOverride=null;for(let k=0;k<5;k++){N=n;tmp=new Uint8ClampedArray(n*n*4);res=convertSq(tmp);bb=null;let x0=n,y0=n,x1=-1,y1=-1;for(let i=0;i<n*n;i++)if(tmp[i*4+3]){const x=i%n,y=(i/n)|0;x0=Math.min(x0,x);x1=Math.max(x1,x);y0=Math.min(y0,y);y1=Math.max(y1,y)}
  if(x1<0)break;bb={x0,y0,w:x1-x0+1,h:y1-y0+1};if(bb.w<=w&&bb.h<=h)break;const nn=Math.max(4,Math.floor(n*Math.min(w/bb.w,h/bb.h)));if(nn>=n)break;n=nn}}
 finally{N=N0;rectOverride=ro}
 convXf=null;if(!bb)return res;const pad=Math.min(padN(),Math.max(0,h-bb.h)),ox=Math.floor((w-bb.w)/2),oy=S.align==='bottom'?Math.max(0,h-bb.h-pad):Math.floor((h-bb.h)/2);
 for(let y=0;y<bb.h;y++)for(let x=0;x<bb.w;x++){const X=ox+x,Y=oy+y;if(X>=w||Y>=h)continue;const q=((bb.y0+y)*n+bb.x0+x)*4;out.set(tmp.subarray(q,q+4),(Y*N+X)*4)}
 return res}
let raf=0;const schedule=()=>{cancelAnimationFrame(raf);raf=requestAnimationFrame(run)};
function commit(){
 if(!!ly.nb!==baseNb&&(src||ly.nb)){run();return}
 fin=new Uint8ClampedArray(N*N*4);
 if(ly.bv){if(base.length===fin.length)fin.set(base);const NN=N*N;eachCell(edits,(i,c,o)=>{if(i>=NN)return;const q=i*4;fin[q]=c[o];fin[q+1]=c[o+1];fin[q+2]=c[o+2];fin[q+3]=c[o+3]})}
 /* 외곽선 레이어는 늘 맨 위. 나머지를 다 합친 뒤 그 그림을 기준으로 다시 만들어요. */
 let oi=ly.L.findIndex(l=>l.auto==='outline');
 if(S.outline==='none'||!src){if(oi>=0){if(ly.act===ly.L[oi].id)ly.act='base';ly.L.splice(oi,1);lyKey=''}}
 else{if(oi<0){ly.L.push({id:'Lol'+N,name:'외곽선',vis:true,auto:'outline',d:CM()});lyKey=''}else if(oi!==ly.L.length-1){ly.L.push(ly.L.splice(oi,1)[0]);lyKey=''}
  if(ly.act===ly.L[ly.L.length-1].id)ly.act='base'}
 const va=ly.L.some(l=>l.kind==='vector'&&l.vanim),F0=va?fin.slice():null;compositeLayers(fin);
 {const [w,h]=cwh();if(w<N||h<N)for(let y=0;y<N;y++){const x0=y<h?w:0;for(let x=x0;x<N;x++)fin[(y*N+x)*4+3]=0}}
 if(typeof finBy!=='undefined')finBy[N]=fin;
 finA=null;if(va){finA=F0;compositeLayers(finA,false,true)}
 rigDirty=true;
 if(mode==='anim')refreshAnim();else{render();if(mode==='rig')drawStage()}
 /* 예전 자동 저장 사본: 큰 캔버스는 너무 커서(브라우저 저장 공간 한도) 건너뛰어요 */
 if(N<=256)ls.set('dot32:sprite'+N,spriteJSON());
 if(typeof renderSizes==='function')renderSizes();
}

/* 붓질 중 빠른 합치기(큰 캔버스): 붓이 지나간 칸만 다시 합쳐요. 모디파이어·외곽선 레이어·아래 모양 안에만·벡터 파츠가 있으면 전체를 합쳐요.
   색 수·칠한 칸 수는 손을 뗄 때 commit()으로 다시 세요. */
let cellDirty=null;
function fastOk(){if(modsOn(ly.bm))return false;const g=ly.gm||{};return ly.L.every(l=>!l.auto&&!l.clip&&!(l.kind==='vector'&&l.vanim)&&!modsOn(l.mods)&&!(l.g&&g[l.g]&&modsOn(g[l.g].mods)))}
function commitCells(){const D=cellDirty;if(!D||!D.length)return;cellDirty=[];if(fin.length!==N*N*4||ly.nb!==undefined&&!!ly.nb!==baseNb||!fastOk()){commit();return}
 const [w,h]=cwh(),hasB=base.length===N*N*4,L=ly.L;let x0=N,y0=N,x1=-1,y1=-1;
 for(const i of D){const x=i%N,y=(i-x)/N,q=i*4;let r=0,g=0,b=0,a=0;
  if(ly.bv){const e=edits.get(i);if(e){r=e[0];g=e[1];b=e[2];a=e[3]}else if(hasB){r=base[q];g=base[q+1];b=base[q+2];a=base[q+3]}}
  for(const l of L){if(!l.vis||!grpVis(l))continue;const c=l.d.get(i);if(!c||!c[3]||(l.mask&&l.mask.has(i)))continue;const op=(l.op??100)/100;if(op<=0)continue;
   if(!a){r=c[0];g=c[1];b=c[2];a=Math.round(255*op);continue}const m=l.blend||'normal',f=(s,d)=>clamp(Math.round(d+(bl1(m,s,d)-d)*op),0,255);r=f(c[0],r);g=f(c[1],g);b=f(c[2],b);a=Math.round(a+(255-a)*op)}
  if(x>=w||y>=h)a=0;fin[q]=r;fin[q+1]=g;fin[q+2]=b;fin[q+3]=a;if(x<x0)x0=x;if(x>x1)x1=x;if(y<y0)y0=y;if(y>y1)y1=y}
 if(x1>=0){$('p1').getContext('2d').putImageData(new ImageData(fin,N,N),0,0,x0,y0,x1-x0+1,y1-y0+1);drawNav()}
 rigDirty=true;render()}

/* ---------- drawing ---------- */
/* 색 → 칸 수. 같은 색이 이어지는 동안은 한 번에 세서 큰 캔버스에서도 빨라요. */
const colorsOf=px=>{const t=new Map(),n=Math.min(px.length>>2,N*N);let k=-1,c=0;
 for(let i=0;i<n;i++){const p=i*4;if(!px[p+3])continue;const v=px[p]<<16|px[p+1]<<8|px[p+2];if(v===k){c++;continue}if(c)t.set(k,(t.get(k)||0)+c);k=v;c=1}
 if(c)t.set(k,(t.get(k)||0)+c);const m=new Map();for(const [v,n] of t)m.set('#'+v.toString(16).padStart(6,'0'),n);return m};
/* ---------- 큰 캔버스 그리기 ----------
   lcd는 자리·입력(좌표)만 맡고, 그림은 그 위에 겹친 lcdV(보기 창에 보이는 부분 크기)에 그려요.
   W는 lcd 전체를 기기 픽셀로 잰 크기라 많이 확대하면 아주 커져요. lx는 W 좌표 그대로 쓰도록 보이는 부분만큼 옮겨 둬요.
   VR = 보이는 부분 [x,y,w,h] (W 좌표). 칸마다 fillRect 하던 큰 그림(바탕 무늬·그림·부위 색)은 보이는 칸만 이미지로 한 번에 그려요. */
let VR=[0,0,1,1];
function vwSync(){const c=$('lcdV'),vp=c.parentElement,lr=lcd.getBoundingClientRect();
 if(!lr.width||!W){VR=[0,0,1,1];lx.setTransform(1,0,0,1,0,0);return}
 const vr=vp.getBoundingClientRect(),cl=vr.left+vp.clientLeft,ct=vr.top+vp.clientTop,k=W/lr.width;
 const L=Math.max(lr.left,cl),T=Math.max(lr.top,ct),R=Math.min(lr.right,cl+vp.clientWidth),B=Math.min(lr.bottom,ct+vp.clientHeight);
 const x=clamp(Math.floor((L-lr.left)*k),0,W-1),y=clamp(Math.floor((T-lr.top)*k),0,W-1),w=clamp(Math.ceil((R-lr.left)*k)-x,1,W-x),h=clamp(Math.ceil((B-lr.top)*k)-y,1,W-y);
 if(c.width!==w)c.width=w;if(c.height!==h)c.height=h;
 c.style.left=(lr.left-cl+vp.scrollLeft+x/k)+'px';c.style.top=(lr.top-ct+vp.scrollTop+y/k)+'px';c.style.width=w/k+'px';c.style.height=h/k+'px';
 VR=[x,y,w,h];lx.setTransform(1,0,0,1,-x,-y);lx.imageSmoothingEnabled=false}
/* n×n 칸 중 보이는 칸 [x0,y0,x1,y1) */
function visCells(n){const k=n/W;return[clamp(Math.floor(VR[0]*k),0,n),clamp(Math.floor(VR[1]*k),0,n),clamp(Math.ceil((VR[0]+VR[2])*k),0,n),clamp(Math.ceil((VR[1]+VR[3])*k),0,n)]}
const blC=document.createElement('canvas'),blX=blC.getContext('2d');
/* 칸 [x0,y0)부터 w×h를 fn(i,x,y,out,q)로 채운 이미지를 칸 자리에 그려요(가장 가까운 점, 칸 경계는 e()와 같아요). */
function blitCells(n,x0,y0,w,h,fn){if(w<=0||h<=0)return;if(blC.width<w)blC.width=w;if(blC.height<h)blC.height=h;
 const id=blX.createImageData(w,h),o=id.data;for(let y=0;y<h;y++)for(let x=0;x<w;x++)fn((y0+y)*n+x0+x,x0+x,y0+y,o,(y*w+x)*4);
 blX.putImageData(id,0,0);const s=W/n;lx.imageSmoothingEnabled=false;lx.drawImage(blC,0,0,w,h,x0*s,y0*s,w*s,h*s)}
/* 바탕 무늬(체크). 칸이 2픽셀보다 작으면 무늬가 안 보이니 한 색으로 칠해요. */
function drawChecker(B,n,xMax){let [x0,y0,x1,y1]=visCells(n);if(xMax!=null)x1=Math.min(x1,xMax);if(x1<=x0||y1<=y0)return;const s=W/n;
 if(s<2||B.a===B.b){lx.fillStyle=B.a;lx.fillRect(x0*s,y0*s,(x1-x0)*s,(y1-y0)*s);return}
 const a=unhex(B.a),b=unhex(B.b);blitCells(n,x0,y0,x1-x0,y1-y0,(i,x,y,o,q)=>{const c=(x+y)&1?b:a;o[q]=c[0];o[q+1]=c[1];o[q+2]=c[2];o[q+3]=255})}
/* n×n RGBA 그림 P의 보이는 칸. opaque면 반투명 칸도 불투명하게(어니언 스킨처럼 globalAlpha로 흐리게 할 때). */
function drawPxArr(P,n,opaque){const [x0,y0,x1,y1]=visCells(n);blitCells(n,x0,y0,x1-x0,y1-y0,(i,x,y,o,q)=>{const p=i*4;if(!P[p+3])return;o[q]=P[p];o[q+1]=P[p+1];o[q+2]=P[p+2];o[q+3]=opaque?255:P[p+3]})}
/* 칸 i에 칠할 색(RGBA 배열 또는 null)을 col(i)로 받아 보이는 칸만 칠해요 */
function drawCellsBy(n,col){const [x0,y0,x1,y1]=visCells(n);blitCells(n,x0,y0,x1-x0,y1-y0,(i,x,y,o,q)=>{const c=col(i);if(!c)return;o[q]=c[0];o[q+1]=c[1];o[q+2]=c[2];o[q+3]=c[3]})}
/* fin이 바뀔 때만 다시 계산하는 것들(색 수·칠한 칸 수·숨은 그림 캔버스 p1) */
let finSeen=null,finCols=new Map(),finFilled=0;
function finSync(){if(finSeen===fin)return;finSeen=fin;const p1=$('p1');if(p1.width!==N||p1.height!==N){p1.width=p1.height=N}
 p1.getContext('2d').putImageData(new ImageData(fin.length===N*N*4?fin:new Uint8ClampedArray(N*N*4),N,N),0,0);
 finCols=colorsOf(fin);let f=0;for(let i=3;i<fin.length;i+=4)if(fin[i])f++;finFilled=f;drawNav()}
const hexRgba=(h,a)=>{const c=unhex(h);c[3]=Math.round(a*255);return c};
/* 격자: 보이는 줄만. 칸이 3픽셀보다 작으면 격자가 그림을 덮으니 그리지 않아요. */
function drawGrid(n,e,lw,B,major){if(W/n<3)return;const [x0,y0,x1,y1]=visCells(n),[vx,vy,vw,vh]=VR;
 for(let k=Math.max(1,x0);k<=Math.min(n-1,x1);k++){lx.fillStyle=major(k)?B.g8:B.g;lx.fillRect(e(k),vy,lw,vh)}
 for(let k=Math.max(1,y0);k<=Math.min(n-1,y1);k++){lx.fillStyle=major(k)?B.g8:B.g;lx.fillRect(vx,e(k),vw,lw)}}
const curA=()=>AN.find(a=>a.id===anim)||AN[0];
function render(){
 const B=BGS[view.bg],lw=Math.max(1,Math.floor(window.devicePixelRatio||1));
 const r=mode!=='convert'?ensureRig():null;
 vwSync();finSync();
 if(mode==='anim'){renderAnim(B,lw)}
 else{
 const e=k=>Math.round(k*W/N),cell=(x,y)=>[e(x),e(y),e(x+1)-e(x),e(y+1)-e(y)];
 drawChecker(B,N);
 if(typeof drawRef==='function')drawRef(lx,'under');
 if(mode==='convert'&&view.orig&&src){const s=Math.min(W/src.w,W/src.h),w=src.w*s,h=src.h*s;lx.imageSmoothingEnabled=!S.raw;lx.drawImage(srcCanvas,(W-w)/2,(W-h)/2,w,h)}
 else{const [x0,y0,x1,y1]=visCells(N),s=W/N;lx.imageSmoothingEnabled=false;lx.drawImage($('p1'),x0,y0,x1-x0,y1-y0,x0*s,y0*s,(x1-x0)*s,(y1-y0)*s)}
 if(typeof drawCmp==='function')drawCmp(lx,cell,lw,B);
 if(typeof drawRef==='function')drawRef(lx,'over');
 if(r&&view.parts){const pc=PARTS.map(p=>hexRgba(PCOL[p],1));lx.globalAlpha=.42;drawCellsBy(N,i=>fin[i*4+3]&&pc[R.pm[i]-1]||null);lx.globalAlpha=1}
 if(r&&rsel&&!/^(eye|mouth)/.test(rsel)){const pi=PARTS.indexOf(rsel)+1,wc=[255,255,255,140];drawCellsBy(N,i=>fin[i*4+3]&&R.pm[i]!==pi?wc:null)}
 if(view.grid)drawGrid(N,e,lw,B,k=>{const st=(typeof vx!=='undefined'?vx.step:8);return st&&k%st===0});
 if(typeof drawGuides==='function')drawGuides(lx,e,lw);
 {const [rw,rh]=cwh();if(rw<N||rh<N){lx.fillStyle='rgba(27,15,23,.55)';lx.fillRect(e(rw),0,W-e(rw),W);lx.fillRect(0,e(rh),e(rw),W-e(rh));lx.strokeStyle='#d4145a';lx.lineWidth=2*lw;lx.strokeRect(0,0,e(rw),e(rh))}}
 if(mode==='convert'&&tool==='swap'&&swapHover&&swapHover.pl.show&&!view.orig){const m=swapHover.pl.show.m;const pk=[212,20,90,128];drawCellsBy(N,i=>m[i]?pk:null);lx.strokeStyle='#d4145a';lx.lineWidth=2*lw;const [hx,hy,hw,hh]=cell(swapHover.p.x,swapHover.p.y);lx.strokeRect(hx,hy,hw,hh)}
 if(typeof drawMask==='function')drawMask(lx,cell,lw);
 if(typeof drawFxOver==='function')drawFxOver(lx,cell,lw);
 if(typeof drawGrad==='function'&&mode==='convert')drawGrad(lx,e,lw);
 if(typeof drawVec==='function'&&mode==='convert')drawVec(lx,e,lw);
 if(typeof drawFoot==='function')drawFoot(lx,e,cell,lw);
 if(rdStroke&&mode==='convert'){const M=rdStroke.M,pk=[212,20,90,115];drawCellsBy(N,i=>M[i]?pk:null)}
 {const pv=mode==='convert'&&!view.orig&&pmPreview();if(pv&&pv.size){const pk=[212,20,90,140];drawCellsBy(N,i=>{const q=i*4;return fin[q+3]&&pv.has(hex([fin[q],fin[q+1],fin[q+2]]))?pk:null})}}
 if(mode==='convert'&&sel&&!view.orig){/* 선택 테두리: 고른 칸과 안 고른 칸 사이 변만 그어요 */
  const [vx0,vy0,vx1,vy1]=visCells(N);lx.beginPath();for(let y=Math.max(0,vy0-sel.y);y<Math.min(sel.h,vy1-sel.y);y++)for(let x=Math.max(0,vx0-sel.x);x<Math.min(sel.w,vx1-sel.x);x++){if(!sel.m[y*sel.w+x])continue;const X=sel.x+x,Y=sel.y+y,on=(a,b)=>a>=0&&b>=0&&a<sel.w&&b<sel.h&&sel.m[b*sel.w+a];
   if(!on(x,y-1)){lx.moveTo(e(X),e(Y));lx.lineTo(e(X+1),e(Y))}if(!on(x,y+1)){lx.moveTo(e(X),e(Y+1));lx.lineTo(e(X+1),e(Y+1))}if(!on(x-1,y)){lx.moveTo(e(X),e(Y));lx.lineTo(e(X),e(Y+1))}if(!on(x+1,y)){lx.moveTo(e(X+1),e(Y));lx.lineTo(e(X+1),e(Y+1))}}
  lx.lineWidth=2*lw;lx.strokeStyle='#ffffff';lx.stroke();lx.strokeStyle=flt?'#d4145a':'#1b0f17';lx.setLineDash([4*lw,3*lw]);lx.stroke();lx.setLineDash([])}
 if(mode==='convert'&&selDrag&&selDrag.kind==='lasso'&&selDrag.pts.length>1){const k=W/N;lx.beginPath();selDrag.pts.forEach(([x,y],i)=>i?lx.lineTo(x*k,y*k):lx.moveTo(x*k,y*k));lx.closePath();lx.lineWidth=2*lw;lx.strokeStyle='#ffffff';lx.stroke();lx.strokeStyle='#d4145a';lx.setLineDash([5*lw,4*lw]);lx.stroke();lx.setLineDash([]);lx.fillStyle='rgba(212,20,90,.12)';lx.fill()}
 if(r){
  const G=(x0,y0,x1,y1)=>{lx.fillStyle='#ffffff';lx.fillRect(x0-2*lw,y0-2*lw,x1-x0+4*lw,y1-y0+4*lw);lx.fillStyle='#1b0f17';lx.fillRect(x0-lw,y0-lw,x1-x0+2*lw,y1-y0+2*lw)};
  const [aT,aB]=armRows(r),sh=k=>!rsel||(GUIDES_OF[rsel]||[]).includes(k)||dragG===k;
  if(sh('neck'))G(0,e(r.neck),W,e(r.neck));if(sh('hip'))G(e(r.armL),e(r.hip),e(r.armR),e(r.hip));if(sh('armL'))G(e(r.armL),e(aT),e(r.armL),e(aB));if(sh('armR'))G(e(r.armR),e(aT),e(r.armR),e(aB));if(sh('split'))G(e(r.split),e(r.hip),e(r.split),W);
  if(aT>r.neck&&sh('armT')){if(!rsel||rsel!=='armR')G(0,e(aT),e(r.armL),e(aT));if(!rsel||rsel!=='armL')G(e(r.armR),e(aT),W,e(aT))}if(aB<N&&sh('armB')){if(!rsel||rsel!=='armR')G(0,e(aB),e(r.armL),e(aB));if(!rsel||rsel!=='armL')G(e(r.armR),e(aB),W,e(aB))}
  if(r.ear>0){if(sh('ear'))G(0,e(r.ear),W,e(r.ear));if(sh('earX'))G(e(r.earX),0,e(r.earX),e(r.ear))}
  const rk=Math.max(6*lw,W/N*.6),knob=(x,y,a)=>{lx.beginPath();lx.arc(x,y,rk,0,Math.PI*2);lx.fillStyle=a?'#ff3d7f':'#ffffff';lx.fill();lx.lineWidth=2*lw;lx.strokeStyle='#1b0f17';lx.stroke()};
  const kp=knobPos(r);for(const k in kp)if(sh(k))knob(kp[k][0]*W/N,kp[k][1]*W/N,dragG===k);
  const ring=(b,col)=>{lx.lineWidth=3*lw;lx.strokeStyle='#ffffff';lx.strokeRect(e(b.x0)-2*lw,e(b.y0)-2*lw,e(b.x1+1)-e(b.x0)+4*lw,e(b.y1+1)-e(b.y0)+4*lw);lx.lineWidth=1.5*lw;lx.strokeStyle=col;lx.strokeRect(e(b.x0)-2*lw,e(b.y0)-2*lw,e(b.x1+1)-e(b.x0)+4*lw,e(b.y1+1)-e(b.y0)+4*lw)};
  R.eyes.forEach(b=>{if(b)ring(b,'#d4145a')});
  (r.eyeR||[]).forEach((rc,k)=>{if(!rc)return;const [hx,hy]=eyeHandle(rc,k),on=dragE&&dragE.size&&(dragE.k===k||r.eyeLink!==false);lx.beginPath();lx.arc(hx*W/N,hy*W/N,Math.max(5*lw,W/N*.45),0,Math.PI*2);lx.fillStyle=on?'#d4145a':'#ffffff';lx.fill();lx.lineWidth=2*lw;lx.strokeStyle='#d4145a';lx.stroke()});if(r.mouthR){const m=r.mouthR;ring({x0:m.x0,y0:m.y0,x1:m.x0+m.w-1,y1:m.y0+m.h-1},'#2f7bff');const on=dragE&&dragE.size&&dragE.k==='m';lx.beginPath();lx.arc((m.x0+m.w)*W/N,(m.y0+m.h)*W/N,Math.max(5*lw,W/N*.45),0,Math.PI*2);lx.fillStyle=on?'#2f7bff':'#ffffff';lx.fill();lx.lineWidth=2*lw;lx.strokeStyle='#2f7bff';lx.stroke()}
 }}
 const cols=finCols,filled=finFilled;
 if(mode==='anim'){const a=curA(),f=fi%a.frames.length;$('stat').textContent=`${a.name} ${f+1}/${a.frames.length} · ${a.frames[f].d}ms · ${PNAME[selK]} 고름`}
 else if(r){$('stat').textContent=`${szL(N)} · 부위 ${R.cnt.filter(Boolean).length}개 · 칠한 칸 ${filled}/${N*N}`;sideRig()}
 else{$('stat').textContent=`${view.orig?'원본 보는 중':'배경 '+B.n} · 격자 ${view.grid?'켬':'끔'} · 색 ${cols.size}개 · 칠한 칸 ${filled}/${N*N}`;sideConvert(cols)}
 if(typeof afterRender==='function')afterRender(cols.size);
}
function selIds(){const g=[...(GROUP[selK]||[selK]),...(KIDS[selK]||[])];return new Set(g.map(p=>PARTS.indexOf(p)+1))}
/* ---------- 골격 선 (팔·다리·귀): 부위 도트의 바깥 상자에서 관절(시작점)과 끝점을 뽑아요. 좌표는 칸 단위, 칸의 가운데 기준. ---------- */
/* 머리·몸통 선: 머리는 목(아래 가운데)이, 몸통은 엉덩이(아래 가운데)가 관절이에요. 몸통을 기울이면 머리·팔·귀가, 머리를 기울이면 귀가 같이 돌아요(PARENT). */
const BONE_PARTS=['body','head','armL','armR','legL','legR','earL','earR'];
const PARENT={head:'body',armL:'body',armR:'body',earL:'head',earR:'head'};
/* 부위 원래 좌표 pt를 자기 회전 → 부모 회전 순서로 돌린 자리 */
function chainPt(fr,defs,part,pt){let x=pt[0],y=pt[1];for(let p=part;p;p=PARENT[p]){const dg=fr.rot&&fr.rot[p],d=defs[p];if(!dg||!d)continue;const a=dg*Math.PI/180,c=Math.cos(a),n=Math.sin(a),dx=x-d.j[0],dy=y-d.j[1];x=d.j[0]+dx*c-dy*n;y=d.j[1]+dx*n+dy*c}return[x,y]}
function boneDefs(){
 const out={};if(!R)return out;
 for(const part of BONE_PARTS){const pi=PARTS.indexOf(part)+1;let x0=N,y0=N,x1=-1,y1=-1;
  for(let i=0;i<N*N;i++){if(R.pm[i]!==pi||!fin[i*4+3])continue;const x=i%N,y=(i/N)|0;if(x<x0)x0=x;if(x>x1)x1=x;if(y<y0)y0=y;if(y>y1)y1=y}
  if(x1<0)continue;const cx=(x0+x1+1)/2;
  /* 팔: 위 가운데가 어깨, 아래 가운데가 끝 / 다리: 위 가운데가 엉덩이, 아래 가운데가 끝 / 귀: 머리에 붙은 아래 가운데가 뿌리, 위 가운데가 끝 */
  if(part[0]==='a'||part[0]==='l')out[part]={j:[cx,y0],e:[cx,y1+1]};
  else if(part==='body')out[part]={j:[cx,y1+1],e:[cx,y1+1-(y1+1-y0)*.7]};
  else out[part]={j:[cx,y1+1],e:[cx,y0]};
  const jo=rigBy[N]&&rigBy[N].joints&&rigBy[N].joints[part];if(jo){out[part].j=jo.slice();out[part].moved=true}}
 return out;
}
const ROT_STEP=15,ROT_MAX=120;
/* 상체를 고르면 몸통을 기울이고, 전체 위치는 예전처럼 팔·다리·귀를 같이 돌려요 */
const ROTG={upper:['body'],root:['armL','armR','legL','legR','earL','earR']};
function setRot(fr,k,deg){deg=clamp(Math.round(deg/ROT_STEP)*ROT_STEP,-ROT_MAX,ROT_MAX);const ks=rotKeys(k);for(const p of ks){fr.rot=fr.rot||{};if(deg)fr.rot[p]=deg;else delete fr.rot[p]}if(fr.rot&&!Object.keys(fr.rot).length)delete fr.rot}
function rotKeys(k){return(ROTG[k]||GROUP[k]||[k]).filter(p=>BONE_PARTS.includes(p))}
const jointPos=(fr,m,part,pt0,defs)=>{const s=sc(),rt=fr.root||[0,0],o=off(fr,part),pt=chainPt(fr,defs||boneDefs(),part,pt0);return[m+Math.round(rt[0]*s)+o[0]+pt[0],m+Math.round(rt[1]*s)+o[1]+pt[1]]};
function drawBones(fr,m,e,lw){
 const s=sc(),rt=fr.root||[0,0],ox=m+Math.round(rt[0]*s),oy=m+Math.round(rt[1]*s),defs=boneDefs(),sel=new Set(GROUP[selK]||[selK]);
 const P=(part,pt)=>{const o=off(fr,part);return[e(ox+o[0]+pt[0]),e(oy+o[1]+pt[1])]};
 lx.lineCap='round';
 for(const part of BONE_PARTS){const d=defs[part];if(!d)continue;const a=P(part,chainPt(fr,defs,part,d.j)),b=P(part,chainPt(fr,defs,part,d.e)),on=sel.has(part)||selK==='root',col=PCOL[part];
  lx.globalAlpha=on?1:.55;
  lx.strokeStyle='#ffffff';lx.lineWidth=(on?7:5)*lw;lx.beginPath();lx.moveTo(a[0],a[1]);lx.lineTo(b[0],b[1]);lx.stroke();
  lx.strokeStyle=col;lx.lineWidth=(on?4:3)*lw;lx.beginPath();lx.moveTo(a[0],a[1]);lx.lineTo(b[0],b[1]);lx.stroke();
  lx.fillStyle=col;lx.beginPath();lx.arc(b[0],b[1],2.5*lw,0,7);lx.fill();
  lx.fillStyle='#ffffff';lx.beginPath();lx.arc(a[0],a[1],(on?6:5)*lw,0,7);lx.fill();
  lx.fillStyle=col;lx.beginPath();lx.arc(a[0],a[1],(on?4:3)*lw,0,7);lx.fill();
  if(d.moved){lx.strokeStyle='#1b0f17';lx.lineWidth=1.5*lw;lx.beginPath();lx.arc(a[0],a[1],(on?8.5:7.5)*lw,0,7);lx.stroke()}}
 lx.globalAlpha=1;lx.lineCap='butt';
}
function renderAnim(B,lw){
 const a=curA(),f=fi%a.frames.length,fr=a.frames[f],C=composite(fr),V=C.V,m=C.m,e=k=>Math.round(k*W/V),cell=(x,y)=>[e(x),e(y),e(x+1)-e(x),e(y+1)-e(y)];
 drawChecker(B,V);
 const rr=[e(m),e(m),e(m+N)-e(m)];if(typeof drawRef==='function')drawRef(lx,'under',rr);
 const sh=shadowRect(fr,m);if(sh){lx.fillStyle='rgba(41,51,31,.22)';for(let x=sh.x;x<sh.x+sh.w;x++)for(let y=sh.y;y<sh.y+sh.h;y++)lx.fillRect(...cell(x,y))}
 if(view.onion&&a.frames.length>1){const P=composite(a.frames[(f-1+a.frames.length)%a.frames.length],false).px;lx.globalAlpha=.3;drawPxArr(P,V,true);lx.globalAlpha=1}
 drawPxArr(C.px,V,true);
 if(typeof drawRef==='function')drawRef(lx,'over',rr);
 const want=paintMode()?new Set():selIds();if(want.size){const pc=PARTS.map(p=>selK==='root'?[255,255,255,255]:hexRgba(PCOL[p],1));lx.globalAlpha=.4;drawCellsBy(V,j=>want.has(C.ids[j])?pc[C.ids[j]-1]:null);lx.globalAlpha=1}
 if(view.grid)drawGrid(V,e,lw,B,k=>!((k-m)%8));
 lx.setLineDash([4*lw,3*lw]);lx.lineWidth=1.5*lw;lx.strokeStyle=view.bg===3?'rgba(255,255,255,.6)':'rgba(41,51,31,.65)';lx.strokeRect(e(m),e(m),e(m+N)-e(m),e(m+N)-e(m));lx.setLineDash([]);
 if(typeof apOverlay==='function')apOverlay(e,lw,m,fr);
 if(view.bones&&!paintMode())drawBones(fr,m,e,lw);
}
/* 색 견본 줄: 왼쪽 클릭 = 주색, 오른쪽 클릭 = 보조색 */
function palButtons(box,list,key){const ch=hex(cur),c2=hex(cur2),k=list.join()+ch+c2;if(box.dataset.k===k)return;box.dataset.k=k;box.textContent='';
 for(const h of list){const b=document.createElement('button');b.type='button';b.className='sw'+(h===c2&&h!==ch?' s2':'');b.style.background=h;b.title=h+' (왼쪽: 주색 · 오른쪽: 보조색)';b.setAttribute('aria-label','색 '+h);b.setAttribute('aria-pressed',String(h===ch));
  b.onclick=()=>pickColor(unhex(h));b.oncontextmenu=e=>{e.preventDefault();setCur2(unhex(h));render()};box.appendChild(b)}}
/* 견본에서 주색을 고르면 그리는 도구로 바꿔요(색 바꾸기·채우기·직선·사각형은 그대로). */
function pickColor(c,keepBase){setCur(c,keepBase);if(mode==='anim'){if(aTool!=='pen')setATool('pen');else syncInspector();return}if(!['pen','fill','swap','line','rect'].includes(tool))setTool('pen');else render()}
function sideConvert(cols){
 const list=[...cols.keys()].sort((a,b)=>luma(unhex(a))-luma(unhex(b)));palButtons($('pal'),list);$('palN').textContent=list.length+'색';
 $('edNote').textContent=(tool==='view'?'끌어서 화면을 옮겨요. 다른 도구에서도 Space를 누른 채 끌면 돼요.':isSelTool(tool)?'손을 떼면 메뉴가 떠요. 고른 곳 안쪽을 끌면 옮겨요. 두 손가락으로 화면을 옮기고 확대해요. 화살표 1칸 · Ctrl+C/V · Delete · Esc.':tool==='swap'?(swapHover&&swapHover.pl.show?`누르면 분홍으로 표시된 ${swapHover.pl.show.n}칸이 주색으로 바뀌어요.`:'주색(새 색)을 고르고, 그림에서 바꿀 색을 눌러요. 올리면 바뀔 칸이 분홍으로 보여요.'):tool==='grad'?`주색에서 보조색으로 끌어서 칠해요. 선택한 곳이 있으면 그 안, 없으면 누른 칸과 같은 색으로 이어진 곳을 칠해요.`:tool==='smudge'?`끄는 방향으로 색을 밀어 섞어요. 세기가 높을수록 멀리 밀려요.${sm.pal?' 그림에 이미 있는 색으로만 칠해서 새 색이 생기지 않아요.':''}`:tool==='reduce'?`문지른 곳이 분홍으로 보이고, 손을 떼면 그 안의 비슷한 색(비슷한 정도 ${rd.tol})을 많이 쓴 색으로 합쳐요. 선택 영역이 있으면 그 안에서만 바꿔요.`:tool==='pick'?'누르면 그 색을 주색으로, 오른쪽 버튼은 보조색으로 골라요.':tool==='line'||tool==='rect'?'끌어서 그려요. 오른쪽 버튼은 보조색이에요.':'')+(edits.size?` 손본 칸 ${edits.size}개는 변환 설정을 바꿔도 남아요.`:'');
 syncUndo();$('clearEd').disabled=!edits.size;
 renderRamp();renderLayers();sideSel();renderPal(cols);
}
function knobPos(r){const b=N,[aT,aB]=armRows(r),k={neck:[b-1.2,r.neck],hip:[r.armL+(r.armR-r.armL)*.22,r.hip],armL:[r.armL,(aT+aB)/2],armR:[r.armR,(aT+aB)/2],split:[r.split,(r.hip+b)/2],armT:[Math.max(.8,r.armL*.4),aT],armB:[Math.max(.8,r.armL*.4),aB]};
 if(aB>=N)k.armB[1]=N-.8;if(r.ear>0){k.ear=[1.2,r.ear];k.earX=[r.earX,r.ear/2]}return k}
/* 화살표마다 하는 일: [위, 아래, 왼쪽, 오른쪽]. 빈 칸은 이 칸에서 안 쓰는 화살표. */
const PAD={head:['머리 작게','머리 크게','',''],body:['몸 위로','몸 아래로','',''],armL:['팔 위로','팔 아래로','팔 좁게','팔 넓게'],armR:['팔 위로','팔 아래로','팔 넓게','팔 좁게'],
 legL:['다리 길게','다리 짧게','가운데 선 ←','가운데 선 →'],legR:['다리 길게','다리 짧게','가운데 선 ←','가운데 선 →'],earL:['귀 작게','귀 크게','귀 사이 ←','귀 사이 →'],earR:['귀 작게','귀 크게','귀 사이 ←','귀 사이 →'],
 eye0:['위로','아래로','왼쪽','오른쪽'],eye1:['위로','아래로','왼쪽','오른쪽'],mouth:['위로','아래로','왼쪽','오른쪽']};
const SELHELP={head:'목 경계(머리와 몸 사이 선)를 옮겨요.',body:'목과 다리 시작 선을 함께 옮겨요.',armL:'팔 높이와 팔·몸 사이 선을 옮겨요.',armR:'팔 높이와 팔·몸 사이 선을 옮겨요.',legL:'다리 시작 선과 두 다리 사이 선을 옮겨요.',legR:'다리 시작 선과 두 다리 사이 선을 옮겨요.',earL:'귀 아래 선과 두 귀 사이 선을 옮겨요.',earR:'귀 아래 선과 두 귀 사이 선을 옮겨요.',eye0:'깜빡임·웃는 눈이 그려질 상자예요.',eye1:'깜빡임·웃는 눈이 그려질 상자예요.',mouth:'먹기·기쁨에서 벌어지는 입 상자예요.'};
/* 고른 칸과 관련된 경계선만 화면에 보여요. */
const GUIDES_OF={head:['neck'],body:['neck','hip'],armL:['armL','armT','armB'],armR:['armR','armT','armB'],legL:['hip','split'],legR:['hip','split'],earL:['ear','earX'],earR:['ear','earX'],eye0:[],eye1:[],mouth:[]};
const selName=k=>k==='eye0'?'왼쪽 눈':k==='eye1'?'오른쪽 눈':k==='mouth'?'입':PNAME[k];
function sideRig(){const r=rigBy[N];$('selCells').textContent=rsel?selName(rsel):'';$('selHelp').textContent=rsel?SELHELP[rsel]:'위에서 칸을 고르면 화살표마다 하는 일이 보여요.';
 const box=$('rigParts');box.textContent='';const ks=PARTS.filter((p,i)=>R&&R.cnt[i]);if(r&&r.eyeR){if(r.eyeR[0])ks.push('eye0');if(r.eyeR[1])ks.push('eye1')}if(r&&r.mouthR)ks.push('mouth');
 for(const k of ks){const b=document.createElement('button'),c=document.createElement('i');b.type='button';c.style.background=PCOL[k]||(k==='mouth'?'#2f7bff':'#d4145a');b.append(c,selName(k));b.setAttribute('aria-pressed',String(rsel===k));b.onclick=()=>{rsel=k;render()};box.appendChild(b)}
 const lab=PAD[rsel]||['','','',''],pc=$('padC');pc.textContent=rsel?selName(rsel):'칸을 고르세요';pc.style.background=rsel?(PCOL[rsel]||'#d4145a')+'33':'';
 $('cellPad').querySelectorAll('button').forEach((b,i)=>{const t=lab[[0,2,3,1][i]];b.querySelector('small').textContent=t||'—';b.disabled=!t;b.setAttribute('aria-label',t?`${selName(rsel)} ${t}`:'쓰지 않음')});
 syncUndo()}
function pushRig(){const r=rigBy[N];if(!r)return;rigRedo.length=0;rigUndo.push({N,r:JSON.stringify(r)});if(rigUndo.length>60)rigUndo.shift()}
function undoRig(redo){const from=redo?rigRedo:rigUndo,to=redo?rigUndo:rigRedo;while(from.length&&from[from.length-1].N!==N)from.pop();const u=from.pop();if(!u)return;to.push({N,r:JSON.stringify(rigBy[N])});
 const r=JSON.parse(u.r);rigBy[N]=r;if(r)R=prep(finR(),r);else{R=null;rigDirty=true}render();drawStage()}
/* 2단계: 고른 칸의 경계만 한 칸씩 옮겨요. 칸 구분(부위 지도)은 그대로 보여요. */
function adjustSel(dx,dy){const r=rigBy[N];if(!rsel||!r)return;pushRig();const [aT,aB]=armRows(r),g=(k,v)=>setGuide(k,v);
 if(rsel==='eye0'||rsel==='eye1'||rsel==='mouth'){const rc=rsel==='mouth'?r.mouthR:(r.eyeR||[])[+rsel[3]];if(!rc)return;rc.x0+=dx;rc.y0+=dy;clampRect(rc);r.mf=true;rigChanged();return}
 if(rsel==='head'){if(dy)g('neck',r.neck+dy)}
 else if(rsel==='body'){if(dy>0){g('hip',r.hip+dy);g('neck',r.neck+dy)}else if(dy<0){g('neck',r.neck+dy);g('hip',r.hip+dy)}}
 else if(rsel==='armL'||rsel==='armR'){if(dx)g(rsel,r[rsel]+dx);if(dy){r.armT=aT;r.armB=aB;if(dy>0){if(aB<N)g('armB',aB+dy);g('armT',aT+dy)}else{g('armT',aT+dy);if(aB<N)g('armB',aB+dy)}}}
 else if(rsel==='legL'||rsel==='legR'){if(dy)g('hip',r.hip+dy);if(dx)g('split',r.split+dx)}
 else if(rsel==='earL'||rsel==='earR'){if(dy)g('ear',r.ear+dy);if(dx)g('earX',r.earX+dx)}}
$('rigAuto').onclick=()=>{pushRig();rigBy[N]=null;R=null;render();drawStage();toast('자동으로 다시 나눴어요')};
for(const b of document.querySelectorAll('#cellPad button'))b.onclick=()=>{const [dx,dy]=b.dataset.d.split(',').map(Number);adjustSel(dx,dy)};
function showBgInfo(){
 const el=$('bgInfo');el.textContent='';
 if(!S.bg){el.textContent='꺼져 있어요. 원본의 투명 영역만 그대로 써요.';return}
 if(!bgFound)return;
 if(bgFound.transparent){el.textContent='이미 투명한 배경이라 그대로 썼어요.';return}
 const sw=document.createElement('span');sw.className='bgsw';sw.style.background=hex(bgFound.color);el.append(sw,'찾은 배경색 '+hex(bgFound.color)+'. 덜 지워지면 오차를 올려요.');
}

/* ---------- stage ---------- */
const stage=$('stage'),stx=stage.getContext('2d'),tmp=document.createElement('canvas');
let fi=0,acc=0,lastT=0,playing=!matchMedia('(prefers-reduced-motion: reduce)').matches;
function drawStage(){
 if(mode==='convert')return;ensureRig();
 const a=curA(),f=fi%a.frames.length,fr=a.frames[f],C=composite(fr),V=C.V,flip=$('flip').checked;
 if(stage.width!==V){stage.width=stage.height=V}
 tmp.width=tmp.height=V;tmp.getContext('2d').putImageData(new ImageData(C.px,V,V),0,0);
 stx.fillStyle='#c2cea3';stx.fillRect(0,0,V,V);
 const sh=shadowRect(fr,C.m);if(sh){stx.fillStyle='rgba(41,51,31,.25)';stx.fillRect(flip?V-sh.x-sh.w:sh.x,sh.y,sh.w,sh.h)}
 stx.save();if(flip){stx.translate(V,0);stx.scale(-1,1)}stx.imageSmoothingEnabled=false;stx.drawImage(tmp,0,0);stx.restore();
 $('frameInfo').textContent=`${a.name} ${f+1}/${a.frames.length}`;
}
function tick(t){const dt=Math.min(100,t-(lastT||t));lastT=t;
 if(mode!=='convert'&&playing&&R&&!dragA){acc+=dt;const a=curA();let ch=false;while(acc>=a.frames[fi%a.frames.length].d){acc-=a.frames[fi%a.frames.length].d;fi=(fi+1)%a.frames.length;ch=true}
  if(ch){drawStage();if(mode==='anim'){render();markTimeline()}}}
 requestAnimationFrame(tick)}
requestAnimationFrame(tick);
function renderAnimSeg(){const ps=$('poseAnim');ps.textContent='';for(const a of AN){const o=document.createElement('option');o.value=a.id;o.textContent=a.name;o.selected=a.id===anim;ps.appendChild(o)}
 const sg=$('animSeg');sg.textContent='';for(const a of AN){const b=document.createElement('button');b.type='button';b.textContent=a.name;b.setAttribute('aria-pressed',String(a.id===anim));b.onclick=()=>{anim=a.id;fi=0;acc=0;if(mode==='anim')refreshAnim();else{renderAnimSeg();drawStage()}};sg.appendChild(b)}}
const syncPlay=()=>{for(const id of ['playBtn','posePlay']){const b=$(id);b.innerHTML=playing?'<b>❚❚</b>':'<svg><use href="#i-play"/></svg>';b.title=playing?'멈춤':'재생'}};
$('poseAnim').addEventListener('change',e=>{anim=e.target.value;fi=0;acc=0;refreshAnim()});
$('posePlay').onclick=()=>$('playBtn').click();
$('jReset').onclick=()=>{const r=rigBy[N];if(!r||!r.joints)return;pushA();delete r.joints;saveSoon();refreshAnim()};
$('fReset').onclick=()=>{const fr=curF();if(!OFFKEYS.some(k=>fr[k])&&!fr.rot)return;editA(()=>{for(const k of OFFKEYS)delete fr[k];delete fr.rot})};
const offTxt=v=>{if(!v)return '';const f=n=>Math.abs(n)%1?Math.abs(n).toFixed(1):Math.abs(n);return (v[0]?(v[0]<0?'←':'→')+f(v[0]):'')+(v[1]?(v[1]<0?'↑':'↓')+f(v[1]):'')};
$('playBtn').onclick=()=>{playing=!playing;acc=0;syncPlay()};
$('stepBtn').onclick=()=>{playing=false;syncPlay();fi=(fi+1)%curA().frames.length;drawStage()};
$('flip').addEventListener('change',drawStage);

/* ---------- 3단계 편집 ---------- */
const saveA=()=>ls.set('dot32:anims',JSON.stringify(AN));
const jointsNow=()=>Object.fromEntries(SIZES.map(n=>[n,rigBy[n]&&rigBy[n].joints||null]));
const pushA=()=>{aRedo.length=0;aUndo.push(JSON.stringify({AN,anim,fi,J:jointsNow()}));if(aUndo.length>80)aUndo.shift()};
const curF=()=>{const a=curA();return a.frames[fi%a.frames.length]};
const step=()=>N>32&&$('fine').checked?32/N:1;
function setOff(fr,k,v){v=v.map(n=>clamp(Math.round(n*2)/2,-8,8));if(!v[0]&&!v[1])delete fr[k];else fr[k]=v}
function pause(){if(playing){playing=false;syncPlay()}acc=0}
function refreshAnim(){
 if(mode!=='anim')return;ensureRig();
 const a=curA();fi=clamp(fi,0,a.frames.length-1);
 renderAnimSeg();render();drawStage();buildTimeline();syncInspector();drawSheet();
}
function buildTimeline(){
 const a=curA(),tl=$('tl');tl.textContent='';
 a.frames.forEach((fr,i)=>{const b=document.createElement('button');b.type='button';b.className='tf';b.setAttribute('aria-pressed',String(i===fi));b.setAttribute('aria-label',`${i+1}번째 장, ${fr.d}밀리초`);
  const c=document.createElement('canvas'),C=composite(fr);c.width=c.height=C.V;c.getContext('2d').putImageData(new ImageData(C.px,C.V,C.V),0,0);
  const sp=document.createElement('span');sp.textContent=`${i+1} · ${fr.d}ms`;b.append(c,sp);b.onclick=()=>{pause();fi=i;refreshAnim()};tl.appendChild(b)});
 markTimeline();
}
function markTimeline(){const kids=$('tl').children;for(let i=0;i<kids.length;i++)kids[i].setAttribute('aria-pressed',String(i===fi%kids.length));const k=kids[fi%Math.max(1,kids.length)];if(k&&mode==='anim'){const tl=$('tl'),l=k.offsetLeft-tl.offsetLeft;if(l<tl.scrollLeft||l+k.offsetWidth>tl.scrollLeft+tl.clientWidth)tl.scrollTo({left:l-8})}}
function syncInspector(){
 if(typeof syncVA==='function')syncVA();
 const a=curA(),fr=curF(),isDef=DEF_ANIMS.some(d=>d.id===a.id);
 if(document.activeElement!==$('aName'))$('aName').value=a.name;
 $('aLoop').checked=!!a.loop;
 const tot=a.frames.reduce((s,f)=>s+f.d,0);$('aInfo').textContent=`${a.frames.length}장 · 한 바퀴 ${(tot/1000).toFixed(2)}초`;
 $('aDel').textContent=isDef?'기본값으로':'이 동작 지우기';
 $('fDur').value=fr.d;$('fDurV').textContent=fr.d+'ms';
 for(const b of $('fEyes').children)b.setAttribute('aria-pressed',String(b.dataset.v===(fr.eyes||'')));
 for(const b of $('fMouthS').children)b.setAttribute('aria-pressed',String(b.dataset.v===(fr.mouth||'')));
 $('fBlush').checked=!!fr.blush;
 syncFace(fr);
 {renderAL();
  palButtons($('fpPal'),[...colorsOf(fin).keys()].sort((x,y)=>luma(unhex(x))-luma(unhex(y))));
  for(const b of document.querySelectorAll('.tb[data-a]'))b.setAttribute('aria-pressed',String(b.dataset.a===aTool));}
 $('fFx').value=fr.fx||'';
 const hasEar=!!(R&&(R.cnt[PARTS.indexOf('earL')]||R.cnt[PARTS.indexOf('earR')]));if(!hasEar&&/^ear/.test(selK))selK='head';
 for(const b of $('partSeg').querySelectorAll('button')){b.setAttribute('aria-pressed',String(b.dataset.p===selK));if('ear' in b.dataset)b.hidden=!hasEar;let sm=b.querySelector('small');const t=offTxt(fr[b.dataset.p]);if(t&&!sm){sm=document.createElement('small');b.appendChild(sm)}if(sm)sm.textContent=t}
 {const a=curA();$('poseFr').textContent=`${fi%a.frames.length+1} / ${a.frames.length}장 · ${a.frames[fi%a.frames.length].d}ms`}
 $('fReset').disabled=!OFFKEYS.some(k=>fr[k])&&!fr.rot;$('jReset').disabled=!(rigBy[N]&&rigBy[N].joints&&Object.keys(rigBy[N].joints).length);
 $('fineL').hidden=N===32||aTool!=='pose';
 $('aNote').textContent=aTool==='pose'?'부위를 끌어 옮기고, 관절(큰 점)·뼈대 끝(작은 점)을 끌어 관절 자리와 회전을 바꿔요. Space를 누른 채 끌면 화면이 움직여요.':aTool==='pick'?'누르면 그 색을 주색으로, 오른쪽 버튼은 보조색으로 골라요.':(typeof apNote==='function'&&apNote())||(alCur().id==='char'?'이 장의 캐릭터 칸만 고쳐요.':`'${alCur().name}' 레이어에 칠해요${alCur().sh?' (모든 장 공통)':' (이 장만)'}.`)+' 오른쪽 버튼은 보조색이에요.';
 const v=fr[selK]||[0,0];$('selOff').textContent=`${PNAME[selK]} (${v[0]}, ${v[1]})`;
 {const ks=rotKeys(selK),on=ks.length>0,deg=on&&fr.rot&&fr.rot[ks[0]]||0;for(const id of ['rotL','rotR'])$(id).disabled=!on;$('rotZ').disabled=!on||!ks.some(k=>fr.rot&&fr.rot[k]);$('rotV').textContent=on?`${PNAME[selK]} ${deg>0?'+':''}${deg}°`:'(머리·몸·팔·다리·귀)'}
 syncUndo();$('fDel').disabled=a.frames.length<2;$('fLeft').disabled=fi===0;$('fRight').disabled=fi>=a.frames.length-1;$('fTween').disabled=tweenTarget()<0;
}
function editA(fn){pause();pushA();fn();saveA();refreshAnim()}
function nudge(dx,dy){editA(()=>{const fr=curF(),v=fr[selK]||[0,0];setOff(fr,selK,dx||dy?[v[0]+dx*step(),v[1]+dy*step()]:[0,0])})}
for(const b of $('dpad').querySelectorAll('button'))b.onclick=()=>{const [dx,dy]=b.dataset.d.split(',').map(Number);nudge(dx,dy)};
function rotNudge(d){const fr=curF(),ks=rotKeys(selK);if(!ks.length)return;editA(()=>{const cur=fr.rot&&fr.rot[ks[0]]||0;setRot(fr,selK,d===0?0:cur+d)})}
$('rotL').onclick=()=>rotNudge(-ROT_STEP);$('rotR').onclick=()=>rotNudge(ROT_STEP);$('rotZ').onclick=()=>rotNudge(0);
$('partSeg').addEventListener('click',e=>{const b=e.target.closest('button[data-p]');if(!b)return;selK=b.dataset.p;render();syncInspector()});
$('prevF').onclick=()=>{pause();const n=curA().frames.length;fi=(fi-1+n)%n;refreshAnim()};
$('nextF').onclick=()=>{pause();fi=(fi+1)%curA().frames.length;refreshAnim()};
function undoAnim(redo){const from=redo?aRedo:aUndo,to=redo?aUndo:aRedo;if(!from.length)return;to.push(JSON.stringify({AN,anim,fi,J:jointsNow()}));const s=JSON.parse(from.pop());AN=s.AN;anim=s.anim;fi=s.fi;if(s.J)for(const n of SIZES)if(rigBy[n]){if(s.J[n])rigBy[n].joints=s.J[n];else delete rigBy[n].joints}saveA();saveSoon();refreshAnim()}
$('aName').addEventListener('change',e=>{const v=e.target.value.trim().slice(0,16);if(!v){e.target.value=curA().name;return}editA(()=>{curA().name=v})});
$('aLoop').addEventListener('change',e=>editA(()=>{curA().loop=e.target.checked}));
function newId(){let k=1;while(AN.some(a=>a.id==='anim'+k))k++;return'anim'+k}
$('aNew').onclick=()=>editA(()=>{const id=newId();AN.push({id,name:'새 동작 '+id.slice(4),loop:true,frames:[{d:200},{d:200,upper:[0,1]}]});anim=id;fi=0});
$('aDup').onclick=()=>editA(()=>{const a=curA(),id=newId();AN.splice(AN.indexOf(a)+1,0,{...clone(a),id,name:(a.name+' 복사').slice(0,16)});anim=id;fi=0});
$('aDel').onclick=()=>editA(()=>{const a=curA(),d=DEF_ANIMS.find(x=>x.id===a.id);if(d){Object.assign(a,clone(d));fi=0;toast('기본 동작으로 되돌렸어요')}else{AN.splice(AN.indexOf(a),1);anim=AN[0].id;fi=0;toast('동작을 지웠어요. 되돌리기로 살릴 수 있어요')}});
/* 장 사이 보간: 이 장(A)과 다음 장(B)의 위치 옮김·회전을 같은 간격으로 이어 중간 장 n개를 끼워 넣어요. 표정 등 나머지는 A를 따르고, 손으로 고친 칸은 가져오지 않아요. 전체 시간은 그대로(장마다 같게 나눠요). 반복 동작의 마지막 장은 첫 장으로 이어요. */
const tweenTarget=()=>{const a=curA(),i=fi%a.frames.length;return a.frames.length<2?-1:i+1<a.frames.length?i+1:(a.loop?0:-1)};
function tweenFrames(){const a=curA(),n=+$('fTweenN').value,i=fi%a.frames.length,j=tweenTarget();if(j<0)return;
 editA(()=>{const A=a.frames[i],B=a.frames[j],dd=Math.max(40,Math.round(A.d/(n+1)/10)*10),ins=[];
  for(let q=1;q<=n;q++){const t=q/(n+1),f=clone(A);delete f.px;f.d=dd;
   for(const k of OFFKEYS){const va=A[k]||[0,0],vb=B[k]||[0,0];setOff(f,k,[va[0]+(vb[0]-va[0])*t,va[1]+(vb[1]-va[1])*t])}
   delete f.rot;for(const part of BONE_PARTS){const ra=A.rot&&A.rot[part]||0,rb=B.rot&&B.rot[part]||0;setRot(f,part,ra+(rb-ra)*t)}
   ins.push(f)}
  A.d=dd;a.frames.splice(i+1,0,...ins);fi=i+1});
 toast(`중간 장 ${n}장을 만들었어요`)}
$('fTween').onclick=tweenFrames;
$('fDup').onclick=()=>editA(()=>{const a=curA();a.frames.splice(fi+1,0,clone(curF()));fi++});
$('fDel').onclick=()=>{if(curA().frames.length<2)return;editA(()=>{curA().frames.splice(fi,1);fi=Math.max(0,fi-1)})};
$('fLeft').onclick=()=>{if(fi<1)return;editA(()=>{const f=curA().frames;[f[fi-1],f[fi]]=[f[fi],f[fi-1]];fi--})};
$('fRight').onclick=()=>{const f=curA().frames;if(fi>=f.length-1)return;editA(()=>{[f[fi+1],f[fi]]=[f[fi],f[fi+1]];fi++})};
let durPushed=false;
$('fDur').addEventListener('input',e=>{pause();if(!durPushed){pushA();durPushed=true}curF().d=+e.target.value;$('fDurV').textContent=e.target.value+'ms';saveA();render();markTimeline();const kid=$('tl').children[fi];if(kid)kid.lastChild.textContent=`${fi+1} · ${e.target.value}ms`;const a=curA();$('aInfo').textContent=`${a.frames.length}장 · 한 바퀴 ${(a.frames.reduce((s,f)=>s+f.d,0)/1000).toFixed(2)}초`});
$('fDur').addEventListener('change',()=>{durPushed=false;syncInspector()});
const speed=k=>editA(()=>{for(const f of curA().frames)f.d=clamp(Math.round(f.d*k/10)*10,40,2000)});
$('aFast').onclick=()=>speed(.8);$('aSlow').onclick=()=>speed(1.25);
$('fEyes').addEventListener('click',e=>{const b=e.target.closest('button');if(!b)return;editA(()=>{const fr=curF();if(b.dataset.v)fr.eyes=b.dataset.v;else delete fr.eyes})});
/* 눈·입 색: 눈 / 입(선·테두리) / 입 안(벌린 입) 세 곳이 같은 팔레트를 나눠 써요. 팔레트는 기본 눈·입 색 + 내가 추가한 색만 둬요. */
const FACE_IN='#e8657e',FACE_BL='#ff8aa0',FACE=[['fcol','눈 색'],['mcol','입 색 (선·테두리)'],['icol','입 안 색 (벌린 입)'],['bcol','볼 색']];
let facePal=[];try{facePal=JSON.parse(ls.get('dot32:facepal')||'[]').filter(h=>/^#[0-9a-f]{6}$/i.test(h))}catch(e){}
const faceDk=()=>R?hex(R.dk):'#333333',faceDef=k=>k==='icol'?FACE_IN:k==='bcol'?FACE_BL:faceDk();
/* 줄마다 팔레트 = 그 줄의 기본색 + 공용 팔레트(내가 추가한 색) */
const faceList=k=>[...new Set([faceDef(k),...facePal].map(h=>h.toLowerCase()))];
function syncFace(fr){
 const box=$('fFc'),key=FACE.map(f=>faceList(f[0]).join()).join('|');
 if(box.dataset.k!==key){box.dataset.k=key;box.textContent='';
  for(const [k,label] of FACE){const g=document.createElement('div');g.className='fcg';g.dataset.k=k;g.style.marginBottom='10px';
   g.innerHTML=`<div class="lab"><span>${label}</span> <span class="note"></span></div><div class="pal"></div>`;
   const pal=g.lastChild,auto=document.createElement('button');auto.type='button';auto.className='btn';auto.textContent='자동';auto.dataset.auto='1';
   auto.onclick=()=>editA(()=>{delete curF()[k]});pal.appendChild(auto);
   for(const h of faceList(k)){const b=document.createElement('button');b.type='button';b.className='sw';b.dataset.h=h;b.style.background=h;b.title=h;b.setAttribute('aria-label',label+' '+h);b.onclick=()=>editA(()=>{curF()[k]=h});pal.appendChild(b)}
   box.appendChild(g)}
  const row=document.createElement('div');row.className='row';
  row.innerHTML='<label class="cur"><input type="color" id="fFcAdd" value="#333333"><span>팔레트에 색 추가</span></label><button class="btn" id="fFcClr" type="button">추가한 색 지우기</button>';
  box.appendChild(row);
  $('fFcAdd').addEventListener('change',e=>{const h=e.target.value.toLowerCase();if(!facePal.includes(h)){facePal.push(h);ls.set('dot32:facepal',JSON.stringify(facePal))}syncFace(curF())});
  $('fFcClr').addEventListener('click',()=>{facePal=[];ls.set('dot32:facepal','[]');syncFace(curF())});
  $('fFcClr').disabled=!facePal.length}
 $('fFcClr').disabled=!facePal.length;
 for(const g of box.querySelectorAll('.fcg')){const v=(fr[g.dataset.k]||'').toLowerCase();g.querySelector('.note').textContent=v?'':'자동';
  g.querySelector('[data-auto]').setAttribute('aria-pressed',String(!v));
  for(const b of g.querySelectorAll('.sw'))b.setAttribute('aria-pressed',String(b.dataset.h===v))}
}
$('fBlush').addEventListener('change',e=>editA(()=>{const fr=curF();if(e.target.checked)fr.blush=true;else delete fr.blush}));
let paintA=null;
const paintMode=()=>mode==='anim'&&aTool!=='pose';
function setATool(t){aTool=t;document.body.dataset.tool=t;if(t!=='pose'&&!document.querySelector('[data-tabs=a] [aria-pressed=true][data-tab=acol]'))showTab('a','acol');render();syncInspector()}
$('fpClear').onclick=()=>alClear();
/* 장 하나의 칸 고치기: 화면 칸(V 격자) → 이 장 그림 칸(N 격자, 전체 위치 오프셋 뺀 자리) */
function framePt(e,fr){const C=composite(fr,false),s=sc(),rt=fr.root||[0,0],p=posG(e,C.V),X=Math.floor(p.x),Y=Math.floor(p.y);return{C,X,Y,x:X-C.m-Math.round(rt[0]*s),y:Y-C.m-Math.round(rt[1]*s)}}
function paintAt(e){const fr=curF(),P=framePt(e,fr);if(P.x<0||P.y<0||P.x>=N||P.y>=N)return;
 if(aTool==='pick'||e.altKey){const j=(P.Y*P.C.V+P.X)*4;if(P.C.px[j+3]){const c=[P.C.px[j],P.C.px[j+1],P.C.px[j+2]];if(e.button===2)setCur2(c);else{setCur(c);setATool(typeof aPickBack!=='undefined'&&aPickBack&&aPickBack!=='pick'?aPickBack:'pen')}}return}
 if(alPaint(fr,P.x,P.y,aTool==='erase',hex(paintA&&paintA.c2?cur2:cur)))return;
 if(!fr.px||fr.px.n!==N){const old=fr.px,d={};if(old&&old.d){const f=N/old.n,u=Math.max(1,f);for(const k in old.d){const [x,y]=k.split(',').map(Number);for(let a=0;a<u;a++)for(let b=0;b<u;b++)d[(Math.floor(x*f)+b)+','+(Math.floor(y*f)+a)]=old.d[k]}}fr.px={n:N,d}}
 const k=P.x+','+P.y,v=aTool==='erase'?'':hex(paintA&&paintA.c2?cur2:cur);if(fr.px.d[k]===v)return;fr.px.d[k]=v;render();drawStage();syncInspector()}
$('fMouthS').addEventListener('click',e=>{const b=e.target.closest('button');if(!b)return;editA(()=>{const fr=curF();if(b.dataset.v)fr.mouth=b.dataset.v;else delete fr.mouth})});
$('fFx').addEventListener('change',e=>editA(()=>{const fr=curF();if(e.target.value)fr.fx=e.target.value;else delete fr.fx}));
$('bake').addEventListener('change',drawSheet);

/* ---------- 스프라이트 시트 (pure) ---------- */
function sheetData(){
 ensureRig();const baked=$('bake').checked,s=sc(),m=6*s,cell=baked?N+2*m:N,cols=Math.max(...AN.map(a=>a.frames.length)),w=cols*cell,h=AN.length*cell;
 const px=new Uint8ClampedArray(w*h*4),frames=[],tags=[],extra=[];
 AN.forEach((a,r)=>{const from=frames.length;a.frames.forEach((fr,c)=>{const img=baked?composite(fr).px:buildFrame(fr).px;
   for(let y=0;y<cell;y++)px.set(img.subarray(y*cell*4,(y+1)*cell*4),((r*cell+y)*w+c*cell)*4);
   frames.push({filename:`${a.id} ${c}`,frame:{x:c*cell,y:r*cell,w:cell,h:cell},rotated:false,trimmed:false,spriteSourceSize:{x:0,y:0,w:cell,h:cell},sourceSize:{w:cell,h:cell},duration:fr.d});
   extra.push({root:(fr.root||[0,0]).map(v=>v*s),fx:fr.fx||null})});
  tags.push({name:a.id,from,to:frames.length-1,direction:'forward'})});
 return{px,w,h,cell,m:baked?m:0,baked,frames,tags,extra};
}
function sheetJSON(D,img){
 const pv=[D.m+(R.fx0+R.fx1+1)/2,D.m+R.fy+1];
 const meta={app:'32 dot studio',version:'1',image:img,format:'RGBA8888',size:{w:D.w,h:D.h},scale:'1',frameTags:D.tags,layers:[],slices:[],
  dot:{size:N,cell:D.cell,margin:D.m,baked:D.baked,pivot:pv,loops:Object.fromEntries(AN.map(a=>[a.id,!!a.loop])),names:Object.fromEntries(AN.map(a=>[a.id,a.name])),...(D.baked?{}:{frameData:D.extra})}};
 return '{\n  "frames": [\n'+D.frames.map(f=>'    '+JSON.stringify(f)).join(',\n')+'\n  ],\n  "meta": '+JSON.stringify(meta,null,2).replace(/\n/g,'\n  ')+'\n}\n';
}
function sheetCanvas(D,k){const t=document.createElement('canvas');t.width=D.w;t.height=D.h;t.getContext('2d').putImageData(new ImageData(D.px,D.w,D.h),0,0);if(k===1)return t;const c=document.createElement('canvas');c.width=D.w*k;c.height=D.h*k;const x=c.getContext('2d');x.imageSmoothingEnabled=false;x.drawImage(t,0,0,c.width,c.height);return c}
function drawSheet(){
 if($('ex').hidden)return;const D=sheetData(),c=$('sheetC');c.width=D.w;c.height=D.h;c.getContext('2d').putImageData(new ImageData(D.px,D.w,D.h),0,0);
 const tb=c.closest('.tabbody'),hk=tb&&tb.clientHeight?Math.floor((tb.clientHeight-250)/D.h):4,k=clamp(Math.min(Math.floor(($('sheetC').parentElement.clientWidth-20)/D.w),hk),1,4);c.style.width=D.w*k+'px';c.style.height=D.h*k+'px';
 $('sheetInfo').textContent=`한 칸 ${D.cell}×${D.cell} · ${AN.length}줄 · 프레임 ${D.frames.length}장 · 시트 ${D.w}×${D.h}`;
 $('bakeHint').textContent=D.baked?`칸마다 사방 ${D.m}픽셀 여백이 붙어요. 이대로 좌우 반전하면 Zz 같은 글자 효과도 뒤집혀요.`:'칸은 캐릭터만 담고, 점프 위치와 효과는 JSON의 frameData로 따로 넘겨요.';
}
const sheetBase=()=>fileBase()+'_sheet';
$('svS').onclick=async()=>{const D=sheetData(),c=sheetCanvas(D,1),n=sheetBase()+'.png';offer(n,await toBlob(c),(n,b)=>showPng(c,n,b))};
$('svS4').onclick=async()=>{const D=sheetData(),c=sheetCanvas(D,4),n=sheetBase()+'_x4.png';offer(n,await toBlob(c),(n,b)=>showPng(c,n,b))};
$('svSJ').onclick=()=>{const t=sheetJSON(sheetData(),sheetBase()+'.png'),n=sheetBase()+'.json';offer(n,t,()=>showJson(t,n))};
$('cpSJ').onclick=()=>copy(sheetJSON(sheetData(),sheetBase()+'.png'),sheetBase()+'.json');

