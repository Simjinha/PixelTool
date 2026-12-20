/* ---------- 작업 공간: 무한 캔버스 · 아트보드 · 슬라이스 · 타일 빌더 (Phase 3) ----------
   작업마다 space = {v:1, boards:[], slices:[], tiles:[], cam:{x,y,z}} 를 같이 저장해요.
   보드(아트보드) 종류 (모두 월드 좌표 x,y 에 놓여요. 단위 = 픽셀):
    cur  {n}            지금 작업의 32/64/128 그림(그리기 화면과 바로 이어짐)
    anim {n,anim}       지금 작업의 동작(장마다 재생)
    work {wid,n}        다른 작업의 그림(그 작업에 저장된 모습)
    pix  {w,h,px}       여기서 직접 그리는 빈 텍스처
    map  {w,h,grid,layers:[{id,name,vis,cells:[{x,y,t,rot,fx,s}]}],act}  타일 레벨
   슬라이스 {id,name,board,x,y,w,h,fmt:'png'|'gif'|'sheet',k}: 보드 안 사각형(보드 좌표).
   타일 {id,name,src:{board,x,y,w,h},n,d}: 보드의 한 영역. n>1이면 가로로 이어진 n장을 d ms마다 넘겨요(애니메이션 타일). 원본 보드가 동작이면 그대로 따라 움직여요. */
const newSpace=()=>({v:1,boards:[],slices:[],tiles:[],cam:{x:-20,y:-20,z:6}});
let space=newSpace(),finBy={},wsT=0,wsPlay=true,wsTool='move',wsSel=null,wsDrag=null,wsU=[],wsR=[],wsTile=null,wsBrush={rot:0,fx:false,s:1},wsRaf=0,wsLast=0;
const wsC=$('wsC'),wx=wsC.getContext('2d'),otherWork={};
const sid=p=>p+Date.now().toString(36)+Math.random().toString(36).slice(2,5);
const boardBy=id=>space.boards.find(b=>b.id===id);
/* 되돌리기(작업 공간 따로) */
function wsPush(){wsU.push(structuredClone({boards:space.boards,slices:space.slices,tiles:space.tiles}));if(wsU.length>40)wsU.shift();wsR.length=0}
function wsUndo(redo){const A=redo?wsR:wsU,B=redo?wsU:wsR;if(!A.length)return;B.push(structuredClone({boards:space.boards,slices:space.slices,tiles:space.tiles}));Object.assign(space,A.pop());wsSel=null;wsAll();saveSoon()}
/* ---------- 보드 그림 ---------- */
function animOf(id){return AN.find(a=>a.id===id)}
const animLen=a=>a.frames.reduce((s,f)=>s+f.d,0)||1;
function animFrameAt(a,t){let r=t%animLen(a);for(let i=0;i<a.frames.length;i++){if(r<a.frames[i].d)return i;r-=a.frames[i].d}return 0}
let animCache=new Map();/* 'n|anim|frame' → {w,h,px} (지금 크기에서 만든 장) */
function animPx(b,i){const key=b.n+'|'+b.anim+'|'+i+'|'+animStamp;let v=animCache.get(key);if(v)return v;if(b.n!==N)return null;const a=animOf(b.anim);if(!a)return null;ensureRig();const C=composite(a.frames[i]);v={w:C.V,h:C.V,px:C.px};animCache.set(key,v);return v}
let animStamp=0;
function boardSize(b){if(b.kind==='pix'||b.kind==='map')return[b.w,b.h];if(b.kind==='cur'&&lyBy[b.n])return rectOf(b.n);if(b.kind==='anim'){const m=6*b.n/32;return[b.n+2*m,b.n+2*m]}return[b.n,b.n]}
/* 시간 t(ms)의 보드 그림 {w,h,px}. 못 그리면 null(자리 표시). depth = 타일 안 타일 막기 */
function boardPx(b,t,depth=0){
 if(b.kind==='cur'){const p=b.n===N?fin:finBy[b.n];if(!(p&&p.length===b.n*b.n*4))return null;const [w,h]=lyBy[b.n]?rectOf(b.n):[b.n,b.n];if(w===b.n&&h===b.n)return{w,h,px:p};const o=new Uint8ClampedArray(w*h*4);for(let y=0;y<h;y++)o.set(p.subarray(y*b.n*4,(y*b.n+w)*4),y*w*4);return{w,h,px:o}}
 if(b.kind==='work'){const o=otherWork[b.wid+'|'+b.n];if(o===undefined){otherWork[b.wid+'|'+b.n]=null;idbGet('w:'+b.wid).then(d=>{const q=d&&d.fb&&d.fb[b.n];return q&&q.tb instanceof Blob?q.tb.arrayBuffer().then(a=>new Uint8ClampedArray(a)):q}).then(p=>{otherWork[b.wid+'|'+b.n]=p&&p.length===b.n*b.n*4?{w:b.n,h:b.n,px:new Uint8ClampedArray(p)}:false;wsDraw()}).catch(()=>{otherWork[b.wid+'|'+b.n]=false})}return o||null}
 if(b.kind==='pix')return{w:b.w,h:b.h,px:b.px};
 if(b.kind==='anim'){const a=animOf(b.anim);return a?animPx(b,animFrameAt(a,t)):null}
 if(b.kind==='map')return mapPx(b,t,depth);return null}
/* 타일 그림(시간 t) */
function tilePx(T,t,depth){if(depth>2)return null;const b=boardBy(T.src.board);if(!b)return null;const B=boardPx(b,t,depth+1);if(!B)return null;
 const k=T.n>1?Math.floor(t/(T.d||150))%T.n:0,x0=T.src.x+k*T.src.w,w=T.src.w,h=T.src.h,px=new Uint8ClampedArray(w*h*4);
 for(let y=0;y<h;y++)for(let x=0;x<w;x++){const X=x0+x,Y=T.src.y+y;if(X<0||Y<0||X>=B.w||Y>=B.h)continue;const s=(Y*B.w+X)*4;px.set(B.px.subarray(s,s+4),(y*w+x)*4)}return{w,h,px}}
/* 돌리기(90° 단위)·뒤집기·정수 배율 → 픽셀이 깨지지 않아요 */
function xformTile(P,rot,fx,s){let {w,h,px}=P;if(fx){const o=new Uint8ClampedArray(px.length);for(let y=0;y<h;y++)for(let x=0;x<w;x++)o.set(px.subarray((y*w+x)*4,(y*w+x)*4+4),(y*w+w-1-x)*4);px=o}
 for(let r=((rot||0)/90|0)%4;r>0;r--){const o=new Uint8ClampedArray(px.length);for(let y=0;y<h;y++)for(let x=0;x<w;x++)o.set(px.subarray((y*w+x)*4,(y*w+x)*4+4),(x*h+(h-1-y))*4);px=o;[w,h]=[h,w]}
 s=clamp(s|0||1,1,4);if(s>1){px=scalePx(w,h,px,s);w*=s;h*=s}return{w,h,px}}
function mapPx(b,t,depth){const px=new Uint8ClampedArray(b.w*b.h*4);
 for(const L of b.layers){if(!L.vis)continue;for(const c of L.cells){const T=space.tiles.find(x=>x.id===c.t);if(!T)continue;const P0=tilePx(T,t,depth);if(!P0)continue;const P=xformTile(P0,c.rot,c.fx,c.s),X0=c.x*b.grid,Y0=c.y*b.grid;
  for(let y=0;y<P.h;y++)for(let x=0;x<P.w;x++){const s=(y*P.w+x)*4;if(!P.px[s+3])continue;const X=X0+x,Y=Y0+y;if(X<0||Y<0||X>=b.w||Y>=b.h)continue;const q=(Y*b.w+X)*4;
   const a=P.px[s+3]/255,da=px[q+3]/255,oa=a+da*(1-a);for(let k=0;k<3;k++)px[q+k]=Math.round((P.px[s+k]*a+px[q+k]*da*(1-a))/oa);px[q+3]=Math.round(oa*255)}}}
 return{w:b.w,h:b.h,px}}
/* 보드가 움직이는지 → 장 목록 [{t,d}] (GIF·미리보기). 타일 주기는 최대 4초까지만 봐요. */
function boardFrames(b,depth=0){if(b.kind==='anim'){const a=animOf(b.anim);if(!a)return[{t:0,d:100}];let t=0;return a.frames.map(f=>{const r={t,d:f.d};t+=f.d;return r})}
 if(b.kind==='map'&&depth<2){const per=new Set();for(const L of b.layers)for(const c of L.cells){const T=space.tiles.find(x=>x.id===c.t);if(!T)continue;if(T.n>1)per.add(T.n*(T.d||150));const sb=boardBy(T.src.board);if(sb&&sb.kind!=='map'){const f=boardFrames(sb,depth+1);if(f.length>1)per.add(f[f.length-1].t+f[f.length-1].d)}}
  if(!per.size)return[{t:0,d:100}];const g=(a,b)=>b?g(b,a%b):a;let P=[...per].reduce((a,b)=>Math.min(4000,a*b/g(a,b)));const step=Math.max(20,Math.min(...[...per].map(p=>p/8),100));const fr=[];for(let t=0;t<P;t+=step)fr.push({t,d:step});return fr}
 return[{t:0,d:100}]}
const isMoving=b=>boardFrames(b).length>1;
/* ---------- 화면 ---------- */
const w2s=(x,y)=>[(x-space.cam.x)*space.cam.z,(y-space.cam.y)*space.cam.z];
const s2w=(X,Y)=>[X/space.cam.z+space.cam.x,Y/space.cam.z+space.cam.y];
const pxCanvas=(P)=>{const c=document.createElement('canvas');c.width=P.w;c.height=P.h;c.getContext('2d').putImageData(new ImageData(new Uint8ClampedArray(P.px),P.w,P.h),0,0);return c};
function wsDraw(){if($('ws').hidden)return;const r=wsC.getBoundingClientRect(),dpr=window.devicePixelRatio||1,W2=Math.round(r.width*dpr),H2=Math.round(r.height*dpr);if(wsC.width!==W2||wsC.height!==H2){wsC.width=W2;wsC.height=H2}
 wx.setTransform(dpr,0,0,dpr,0,0);wx.fillStyle='#2a2630';wx.fillRect(0,0,r.width,r.height);const z=space.cam.z;
 /* 바닥 격자 (16px마다) */
 const g=16*z;if(g>=12){wx.strokeStyle='rgba(255,255,255,.05)';wx.lineWidth=1;wx.beginPath();const [ox,oy]=w2s(0,0);for(let X=((ox%g)+g)%g;X<r.width;X+=g){wx.moveTo(X,0);wx.lineTo(X,r.height)}for(let Y=((oy%g)+g)%g;Y<r.height;Y+=g){wx.moveTo(0,Y);wx.lineTo(r.width,Y)}wx.stroke()}
 wx.imageSmoothingEnabled=false;
 for(const b of space.boards){const [w,h]=boardSize(b),[X,Y]=w2s(b.x,b.y);if(X>r.width||Y>r.height||X+w*z<0||Y+h*z<0)continue;
  const ck=Math.max(4,8*z/2);wx.fillStyle='#fff';wx.fillRect(X,Y,w*z,h*z);wx.fillStyle='#e8e2ea';for(let yy=0;yy<h*z;yy+=ck)for(let xx=((yy/ck)&1)*ck;xx<w*z;xx+=2*ck)wx.fillRect(X+xx,Y+yy,Math.min(ck,w*z-xx),Math.min(ck,h*z-yy));
  const P=boardPx(b,wsT);if(P)wx.drawImage(pxCanvas(P),X,Y,P.w*z,P.h*z);else{wx.fillStyle='#8a8090';wx.font='12px sans-serif';wx.fillText(b.kind==='anim'||b.kind==='cur'?`${b.n}×${b.n}로 바꾸면 보여요`:'그 작업을 한 번 열면 보여요',X+6,Y+18)}
  if(b.kind==='map'&&z*b.grid>=8){wx.strokeStyle='rgba(0,0,0,.12)';wx.beginPath();for(let gx=b.grid;gx<b.w;gx+=b.grid){wx.moveTo(X+gx*z,Y);wx.lineTo(X+gx*z,Y+h*z)}for(let gy=b.grid;gy<b.h;gy+=b.grid){wx.moveTo(X,Y+gy*z);wx.lineTo(X+w*z,Y+gy*z)}wx.stroke()}
  const on=wsSel&&wsSel.board===b.id;wx.lineWidth=on?2:1;wx.strokeStyle=on?'#ff5f8f':'rgba(255,255,255,.35)';wx.strokeRect(X-.5,Y-.5,w*z+1,h*z+1);
  wx.save();wx.beginPath();wx.rect(X-2,Y-22,Math.max(w*z,40)+4,20);wx.clip();wx.fillStyle=on?'#ff9fbd':'#cfc6d6';wx.font='600 12px sans-serif';wx.fillText(`${b.name}  ${w}×${h}`,X,Y-6);wx.restore()}
 for(const s of space.slices){const b=boardBy(s.board);if(!b)continue;const [X,Y]=w2s(b.x+s.x,b.y+s.y),on=wsSel&&wsSel.slice===s.id;wx.setLineDash([5,3]);wx.lineWidth=on?2:1.2;wx.strokeStyle=on?'#ffd400':'#4fd1ff';wx.strokeRect(X,Y,s.w*z,s.h*z);wx.setLineDash([]);
  wx.font='11px sans-serif';const tw=wx.measureText(s.name).width;wx.fillStyle=on?'#ffd400':'#4fd1ff';wx.fillRect(X,Y+s.h*z,tw+8,15);wx.fillStyle='#1b0f17';wx.fillText(s.name,X+4,Y+s.h*z+11)}
 if(wsDrag&&wsDrag.kind==='rect'){const b=boardBy(wsDrag.board),R0=normRect(wsDrag);if(b){const [X,Y]=w2s(b.x+R0.x,b.y+R0.y);wx.strokeStyle=wsTool==='tile'?'#7cff8a':'#ffd400';wx.lineWidth=2;wx.strokeRect(X,Y,R0.w*z,R0.h*z)}}
 if(wsHover&&(wsTool==='draw')){const b=boardBy(wsHover.board);if(b&&b.kind==='map'&&wsTile){const T=space.tiles.find(x=>x.id===wsTile),P0=T&&tilePx(T,wsT,0);if(P0){const P=xformTile(P0,wsBrush.rot,wsBrush.fx,wsBrush.s),[X,Y]=w2s(b.x+wsHover.gx*b.grid,b.y+wsHover.gy*b.grid);wx.globalAlpha=.55;wx.drawImage(pxCanvas(P),X,Y,P.w*z,P.h*z);wx.globalAlpha=1;wx.strokeStyle='#7cff8a';wx.strokeRect(X,Y,P.w*z,P.h*z)}}}
 $('wsZ').textContent=Math.round(z*100)+'%'}
let wsHover=null;
/* 재생: 움직이는 보드가 있으면 시간을 흘려요 */
function wsTick(ts){wsRaf=0;if($('ws').hidden)return;if(wsPlay){wsT+=wsLast?Math.min(100,ts-wsLast):0;wsLast=ts;wsDraw();wsThumbs()}else wsLast=0;if(wsPlay)wsRaf=requestAnimationFrame(wsTick)}
const normRect=d=>({x:Math.min(d.ax,d.bx),y:Math.min(d.ay,d.by),w:Math.abs(d.bx-d.ax)+1,h:Math.abs(d.by-d.ay)+1});
/* 화면 점 → 보드와 보드 안 좌표 (위에 있는 보드 먼저) */
function hitBoard(X,Y){const [x,y]=s2w(X,Y);for(let i=space.boards.length-1;i>=0;i--){const b=space.boards[i],[w,h]=boardSize(b);if(x>=b.x&&y>=b.y&&x<b.x+w&&y<b.y+h)return{b,x:Math.floor(x-b.x),y:Math.floor(y-b.y),fx:x-b.x,fy:y-b.y}}return null}
function hitSlice(X,Y){const [x,y]=s2w(X,Y);for(let i=space.slices.length-1;i>=0;i--){const s=space.slices[i],b=boardBy(s.board);if(!b)continue;const lx=x-b.x-s.x,ly=y-b.y-s.y;const z=space.cam.z,near=(v,m)=>v>=-4/z&&v<=m+4/z;if(near(lx,s.w)&&near(ly,s.h)&&(lx<3/z||ly<3/z||lx>s.w-3/z||ly>s.h-3/z||(ly>s.h&&ly<s.h+15/z)))return s}return null}
const evXY=e=>{const r=wsC.getBoundingClientRect();return[e.clientX-r.left,e.clientY-r.top]};
wsC.addEventListener('pointerdown',e=>{const [X,Y]=evXY(e);wsC.setPointerCapture(e.pointerId);
 if(e.button===1||wsSpace||wsTool==='hand'){wsDrag={kind:'pan',X,Y,cx:space.cam.x,cy:space.cam.y};return}
 const h=hitBoard(X,Y);
 if(wsTool==='move'){const s=hitSlice(X,Y);if(s){wsSel={slice:s.id,board:s.board};const [x,y]=s2w(X,Y);wsDrag={kind:'mslice',s,ox:s.x,oy:s.y,sx:x,sy:y,pushed:false};wsAll();return}
  if(h){wsSel={board:h.b.id};const [x,y]=s2w(X,Y);wsDrag={kind:'mboard',b:h.b,ox:h.b.x,oy:h.b.y,sx:x,sy:y,pushed:false};wsAll();return}
  wsSel=null;wsDrag={kind:'pan',X,Y,cx:space.cam.x,cy:space.cam.y};wsAll();return}
 if(!h){wsDrag={kind:'pan',X,Y,cx:space.cam.x,cy:space.cam.y};return}
 wsSel={board:h.b.id};
 if(wsTool==='slice'||wsTool==='tile'){wsDrag={kind:'rect',board:h.b.id,ax:h.x,ay:h.y,bx:h.x,by:h.y};wsDraw();return}
 if(wsTool==='draw'||wsTool==='erase'||wsTool==='pick'){wsPaint(h,e,true);wsDrag={kind:'paint'};return}},);
wsC.addEventListener('pointermove',e=>{const [X,Y]=evXY(e),d=wsDrag;
 {const h=hitBoard(X,Y);const nh=h&&h.b.kind==='map'?{board:h.b.id,gx:Math.floor(h.x/h.b.grid),gy:Math.floor(h.y/h.b.grid)}:null;if(JSON.stringify(nh)!==JSON.stringify(wsHover)){wsHover=nh;if(!d)wsDraw()}}
 if(!d)return;
 if(d.kind==='pan'){space.cam.x=d.cx-(X-d.X)/space.cam.z;space.cam.y=d.cy-(Y-d.Y)/space.cam.z;wsDraw();return}
 const [x,y]=s2w(X,Y);
 if(d.kind==='mboard'){const nx=Math.round(d.ox+x-d.sx),ny=Math.round(d.oy+y-d.sy);if(nx===d.b.x&&ny===d.b.y)return;if(!d.pushed){wsPush();d.pushed=true}d.b.x=nx;d.b.y=ny;wsDraw();return}
 if(d.kind==='mslice'){const b=boardBy(d.s.board),[w,h]=boardSize(b),nx=clamp(Math.round(d.ox+x-d.sx),0,w-d.s.w),ny=clamp(Math.round(d.oy+y-d.sy),0,h-d.s.h);if(nx===d.s.x&&ny===d.s.y)return;if(!d.pushed){wsPush();d.pushed=true}d.s.x=nx;d.s.y=ny;wsDraw();return}
 if(d.kind==='rect'){const b=boardBy(d.board),[w,h]=boardSize(b);let bx=clamp(Math.floor(x-b.x),0,w-1),by=clamp(Math.floor(y-b.y),0,h-1);
  if(wsTool==='tile'&&b.kind!=='map'&&e.shiftKey){const g=+$('wsTileGrid').value||16;bx=d.ax+Math.ceil((bx-d.ax+1)/g)*g-1;by=d.ay+Math.ceil((by-d.ay+1)/g)*g-1}
  d.bx=bx;d.by=by;wsDraw();return}
 if(d.kind==='paint'){const h=hitBoard(X,Y);if(h)wsPaint(h,e,false)}});
const wsUpEv=e=>{const d=wsDrag;wsDrag=null;if(!d)return;
 if(d.kind==='rect'){const R0=normRect(d),b=boardBy(d.board);
  if(wsTool==='slice'){let r=R0;if(R0.w<=1&&R0.h<=1){const [w,h]=boardSize(b);r={x:0,y:0,w,h}}wsPush();const n=space.slices.filter(s=>s.board===b.id).length+1,s={id:sid('s'),name:(b.name.replace(/\s+/g,'_')||'slice')+(n>1?'_'+n:''),board:b.id,...r,fmt:isMoving(b)?'gif':'png',k:4};space.slices.push(s);wsSel={slice:s.id,board:b.id};wsTab('sl');toast(`슬라이스 '${s.name}' (${r.w}×${r.h})를 만들었어요. 이름은 오른쪽 목록에서 바꿔요`)}
  else if(wsTool==='tile'){if(b.kind==='map'){toast('타일 원본은 그림·텍스처·동작 보드에서 골라요');wsDraw();return}let r=R0;if(R0.w<=1&&R0.h<=1){const g=+$('wsTileGrid').value||16;r={x:Math.floor(R0.x/g)*g,y:Math.floor(R0.y/g)*g,w:g,h:g}}
   wsPush();const n=clamp(+$('wsTileN').value||1,1,16),T={id:sid('t'),name:'타일 '+(space.tiles.length+1),src:{board:b.id,...r},n,d:clamp(+$('wsTileD').value||150,40,2000)};space.tiles.push(T);wsTile=T.id;wsTab('tl');toast(`타일로 등록했어요 (${r.w}×${r.h}${n>1?`, ${n}장 애니메이션`:''})`)}
  wsAll();saveSoon();return}
 if(d.pushed||d.kind==='paint'){wsAll();saveSoon()}};
wsC.addEventListener('pointerup',wsUpEv);wsC.addEventListener('pointercancel',wsUpEv);
wsC.addEventListener('wheel',e=>{e.preventDefault();const [X,Y]=evXY(e),[x,y]=s2w(X,Y),z=clamp(space.cam.z*(e.deltaY<0?1.25:.8),.25,48);space.cam.z=z;space.cam.x=x-X/z;space.cam.y=y-Y/z;wsDraw()},{passive:false});
wsC.addEventListener('contextmenu',e=>e.preventDefault());
/* 그리기: 텍스처 보드는 칸, 레벨 보드는 타일 */
let wsPainted=null;
function wsPaint(h,e,first){const b=h.b;
 if(wsTool==='pick'){if(b.kind==='map')return;const P=boardPx(b,wsT);if(!P)return;const q=(h.y*P.w+h.x)*4;if(P.px[q+3]){setCur([P.px[q],P.px[q+1],P.px[q+2]]);toast('주색: '+hex(cur));wsSyncCol()}return}
 if(b.kind==='pix'){if(first)wsPush();const q=(h.y*b.w+h.x)*4,c=wsTool==='erase'||e.button===2?[0,0,0,0]:cur;b.px.set(c,q);wsDraw();return}
 if(b.kind==='map'){const L=b.layers.find(l=>l.id===b.act)||b.layers[0];if(!L)return;const gx=Math.floor(h.x/b.grid),gy=Math.floor(h.y/b.grid),k=gx+','+gy;if(!first&&wsPainted===k)return;wsPainted=k;
  const i=L.cells.findIndex(c=>c.x===gx&&c.y===gy);
  if(wsTool==='erase'||e.button===2){if(i<0)return;if(first)wsPush();L.cells.splice(i,1)}
  else{if(!wsTile){toast('먼저 오른쪽 타일 목록에서 타일을 골라요');return}if(first)wsPush();const c={x:gx,y:gy,t:wsTile,rot:wsBrush.rot,fx:wsBrush.fx,s:wsBrush.s};if(i>=0)L.cells[i]=c;else L.cells.push(c)}
  wsDraw();return}
 if(first)toast(b.kind==='cur'?"이 보드는 그리기 화면의 그림이에요. '그리기에서 열기'로 고쳐요":'이 보드는 여기서 그릴 수 없어요')}
/* ---------- 패널 ---------- */
function wsTab(t){for(const b of $('wsTabs').children)b.setAttribute('aria-pressed',String(b.dataset.tab===t));for(const p of document.querySelectorAll("#ws [data-wpane]")){p.hidden=p.dataset.wpane!==t;p.classList.toggle("on",p.dataset.wpane===t)}}
$('wsTabs').addEventListener('click',e=>{const b=e.target.closest('button');if(b)wsTab(b.dataset.tab)});
function wsSetTool(t){wsTool=t;for(const b of $('wsTools').children)b.setAttribute('aria-pressed',String(b.dataset.t===t));wsC.dataset.tool=t;
 $('wsHint').textContent={move:'보드나 슬라이스를 끌어 옮겨요. 빈 곳을 끌면 화면이 움직이고, 휠로 확대해요.',hand:'끌어서 화면을 옮겨요.',slice:'보드 위를 끌어 슬라이스(내보낼 영역)를 만들어요. 그냥 누르면 보드 전체예요.',tile:'그림 위를 끌어 타일로 등록해요. 그냥 누르면 칸 크기만큼, Shift를 누르면 칸 크기에 맞춰 늘어나요.',draw:'텍스처 보드에는 주색으로 칸을, 레벨 보드에는 고른 타일을 놓아요. 오른쪽 버튼은 지우기.',erase:'텍스처 칸이나 레벨 타일을 지워요.',pick:'텍스처·그림에서 주색을 골라요.'}[t]||''}
$('wsTools').addEventListener('click',e=>{const b=e.target.closest('button');if(b)wsSetTool(b.dataset.t)});
function wsAll(){wsDraw();renderBoards();renderSlices();renderTiles();renderMapLy()}
function renderBoards(){const ul=$('wsBoards');ul.textContent='';
 for(const b of space.boards){const li=document.createElement('li');li.className='wsrow'+(wsSel&&wsSel.board===b.id&&!wsSel.slice?' on':'');const [w,h]=boardSize(b);
  const nm=document.createElement('input');nm.className='txt';nm.value=b.name;nm.maxLength=32;nm.setAttribute('aria-label','보드 이름');nm.addEventListener('keydown',e=>e.stopPropagation());nm.onchange=()=>{wsPush();b.name=nm.value.trim()||b.name;wsAll();saveSoon()};
  const info=document.createElement('span');info.className='note';info.textContent={cur:'그림',anim:'동작',work:'다른 작업',pix:'텍스처',map:'레벨'}[b.kind]+` · ${w}×${h}`;
  const go=document.createElement('button');go.type='button';go.className='sb';go.textContent='보기';go.onclick=()=>{wsSel={board:b.id};wsFocus(b);wsAll()};
  const del=document.createElement('button');del.type='button';del.className='sb';del.textContent='빼기';del.onclick=()=>{wsPush();space.boards=space.boards.filter(x=>x!==b);space.slices=space.slices.filter(s=>s.board!==b.id);wsSel=null;wsAll();saveSoon()};
  li.append(nm,info,go);if(b.kind==='cur'||b.kind==='anim'){const op=document.createElement('button');op.type='button';op.className='sb';op.textContent='그리기에서 열기';op.onclick=()=>{wsClose();setN(b.n);if(b.kind==='anim'){anim=b.anim;setMode('anim')}else setMode('convert')};li.append(op)}
  if(b.kind!=='map'){const sl=document.createElement('button');sl.type='button';sl.className='sb';sl.textContent='전체 슬라이스';sl.onclick=()=>{wsPush();space.slices.push({id:sid('s'),name:b.name.replace(/\s+/g,'_'),board:b.id,x:0,y:0,w,h,fmt:isMoving(b)?'gif':'png',k:4});wsTab('sl');wsAll();saveSoon()};li.append(sl)}
  li.append(del);ul.appendChild(li)}
 $('wsBoardsEmpty').hidden=space.boards.length>0;
 const wsel=$('wsWork');const cur=wsel.value;wsel.textContent='';for(const w of works)if(w.id!==curId){const o=document.createElement('option');o.value=w.id;o.textContent=w.name;wsel.appendChild(o)}wsel.value=cur;$('wsAddWork').disabled=!wsel.options.length;
 const as=$('wsAnim'),ac=as.value;as.textContent='';for(const a of AN){const o=document.createElement('option');o.value=a.id;o.textContent=a.name;as.appendChild(o)}as.value=ac||anim}
function wsFocus(b){const r=wsC.getBoundingClientRect(),[w,h]=boardSize(b),z=clamp(Math.min((r.width-80)/w,(r.height-80)/h),.5,32);space.cam.z=z;space.cam.x=b.x+w/2-r.width/2/z;space.cam.y=b.y+h/2-r.height/2/z}
/* 새 보드는 다른 보드 오른쪽 빈 자리에 */
function placeNew(b){const [w]=boardSize(b);let x=0,y=0;for(const o of space.boards){const [ow]=boardSize(o);x=Math.max(x,o.x+ow+24);y=Math.min(y,o.y)}b.x=space.boards.length?x:0;b.y=space.boards.length?y:0;wsPush();space.boards.push(b);wsSel={board:b.id};wsFocus(b);wsAll();saveSoon();return b}
$('wsAddCur').onclick=()=>placeNew({id:sid('b'),kind:'cur',n:N,name:`${workName} ${N}`});
$('wsAddAnim').onclick=()=>{const a=animOf($('wsAnim').value)||AN[0];placeNew({id:sid('b'),kind:'anim',n:N,anim:a.id,name:`${workName} ${a.name}`})};
$('wsAddWork').onclick=()=>{const id=$('wsWork').value,w=works.find(x=>x.id===id);if(!w)return;placeNew({id:sid('b'),kind:'work',wid:id,n:+$('wsWorkN').value,name:w.name})};
$('wsAddPix').onclick=()=>{const w=clamp(+$('wsPixW').value|0||32,4,256),h=clamp(+$('wsPixH').value|0||32,4,256);placeNew({id:sid('b'),kind:'pix',w,h,px:new Uint8ClampedArray(w*h*4),name:'텍스처 '+(space.boards.filter(b=>b.kind==='pix').length+1)})};
$('wsAddMap').onclick=()=>{const g=+$('wsMapG').value||16,cw=clamp(+$('wsMapW').value|0||20,1,64),ch=clamp(+$('wsMapH').value|0||12,1,64);
 placeNew({id:sid('b'),kind:'map',grid:g,w:cw*g,h:ch*g,layers:[{id:sid('m'),name:'배경',vis:true,cells:[]},{id:sid('m'),name:'바닥',vis:true,cells:[]},{id:sid('m'),name:'오브젝트',vis:true,cells:[]}],act:null,name:'레벨 '+(space.boards.filter(b=>b.kind==='map').length+1)});const b=space.boards[space.boards.length-1];b.act=b.layers[1].id;wsSetTool('draw');wsTab('tl');wsAll()};
/* 슬라이스 목록 (SUMMARY) */
const thumbs=new Map();
function renderSlices(){const ul=$('wsSlices');ul.textContent='';thumbs.clear();
 for(const s of space.slices){const b=boardBy(s.board);if(!b)continue;const li=document.createElement('li');li.className='wsrow slrow'+(wsSel&&wsSel.slice===s.id?' on':'');
  const c=document.createElement('canvas');c.width=s.w;c.height=s.h;c.className='slth';thumbs.set(s.id,c);c.onclick=()=>{wsSel={slice:s.id,board:b.id};wsFocus(b);wsAll()};
  const nm=document.createElement('input');nm.className='txt';nm.value=s.name;nm.maxLength=40;nm.setAttribute('aria-label','슬라이스 이름');nm.addEventListener('keydown',e=>e.stopPropagation());nm.onchange=()=>{wsPush();s.name=nm.value.trim().replace(/[\\/:*?"<>|]/g,'_')||s.name;wsAll();saveSoon()};
  const info=document.createElement('span');info.className='note';info.textContent=`${b.name} · ${s.w}×${s.h}${isMoving(b)?` · ${boardFrames(b).length}장`:''}`;
  const fm=document.createElement('select');fm.setAttribute('aria-label','형식');for(const [v,t] of [['png','PNG'],['gif','GIF'],['sheet','시트 PNG']]){const o=document.createElement('option');o.value=v;o.textContent=t;fm.appendChild(o)}fm.value=s.fmt;fm.onchange=()=>{s.fmt=fm.value;saveSoon()};
  const k=document.createElement('select');k.setAttribute('aria-label','배율');for(const v of [1,2,4,8]){const o=document.createElement('option');o.value=v;o.textContent=v+'×';k.appendChild(o)}k.value=s.k||1;k.onchange=()=>{s.k=+k.value;saveSoon()};
  const ex=document.createElement('button');ex.type='button';ex.className='sb';ex.textContent='내보내기';ex.onclick=async()=>{const f=await sliceFile(s);if(f)offer(f.name,new Blob([f.data],{type:f.type}),(n,bl)=>aDownload(n,bl))};
  const tl=document.createElement('button');tl.type='button';tl.className='sb';tl.textContent='타일로';tl.title='이 영역을 타일로 등록';tl.onclick=()=>{if(b.kind==='map'){toast('레벨 보드는 타일 원본이 될 수 없어요');return}wsPush();const T={id:sid('t'),name:s.name,src:{board:b.id,x:s.x,y:s.y,w:s.w,h:s.h},n:1,d:150};space.tiles.push(T);wsTile=T.id;wsTab('tl');wsAll();saveSoon()};
  const del=document.createElement('button');del.type='button';del.className='sb';del.textContent='빼기';del.onclick=()=>{wsPush();space.slices=space.slices.filter(x=>x!==s);wsAll();saveSoon()};
  const row=document.createElement('div');row.className='row';row.append(fm,k,ex,tl,del);const box=document.createElement('div');box.className='slbody';box.append(nm,info,row);li.append(c,box);ul.appendChild(li)}
 $('wsSlicesEmpty').hidden=space.slices.length>0;$('wsZip').disabled=!space.slices.length;wsThumbs()}
function slicePx(s,t){const b=boardBy(s.board),P=b&&boardPx(b,t);if(!P)return null;const px=new Uint8ClampedArray(s.w*s.h*4);for(let y=0;y<s.h;y++)for(let x=0;x<s.w;x++){const X=s.x+x,Y=s.y+y;if(X>=P.w||Y>=P.h)continue;const q=(Y*P.w+X)*4;px.set(P.px.subarray(q,q+4),(y*s.w+x)*4)}return px}
function wsThumbs(){for(const s of space.slices){const c=thumbs.get(s.id);if(!c)continue;const px=slicePx(s,wsT);if(px)c.getContext('2d').putImageData(new ImageData(px,s.w,s.h),0,0)}
 for(const [id,c] of tileThumbs){const T=space.tiles.find(x=>x.id===id),P=T&&tilePx(T,wsT,0);if(P){if(c.width!==P.w){c.width=P.w;c.height=P.h}c.getContext('2d').putImageData(new ImageData(new Uint8ClampedArray(P.px),P.w,P.h),0,0)}}}
/* 슬라이스 하나 → 파일 */
const pngBytes=async(w,h,px)=>new Uint8Array(await (await encodePNG(w,h,px)).arrayBuffer());
async function sliceFile(s){const b=boardBy(s.board);if(!b)return null;const k=s.k||1,fr=boardFrames(b),safe=s.name||'slice';
 if(!boardPx(b,0)){toast(`'${s.name}': 보드 그림이 아직 없어요 (${b.kind==='anim'?b.n+'×'+b.n+'로 바꾸면 돼요':'그 작업을 한 번 열면 돼요'})`);return null}
 if(s.fmt==='gif'){const F=fr.map(f=>({px:scalePx(s.w,s.h,slicePx(s,f.t),k),d:f.d}));return{name:safe+'.gif',type:'image/gif',data:encodeGIF(s.w*k,s.h*k,F)}}
 if(s.fmt==='sheet'&&fr.length>1){const W2=s.w*fr.length,px=new Uint8ClampedArray(W2*s.h*4);fr.forEach((f,i)=>{const p=slicePx(s,f.t);for(let y=0;y<s.h;y++)px.set(p.subarray(y*s.w*4,(y+1)*s.w*4),(y*W2+i*s.w)*4)});return{name:safe+'_sheet.png',type:'image/png',data:await pngBytes(W2*k,s.h*k,scalePx(W2,s.h,px,k))}}
 return{name:safe+'.png',type:'image/png',data:await pngBytes(s.w*k,s.h*k,scalePx(s.w,s.h,slicePx(s,0),k))}}
$('wsZip').onclick=async()=>{const files=[],used=new Set();for(const s of space.slices){const f=await sliceFile(s);if(!f)continue;let n=f.name,i=2;while(used.has(n))n=f.name.replace(/(\.\w+)$/,`_${i++}$1`);used.add(n);files.push({name:n,data:f.data})}
 if(!files.length)return;const nm=(workName||'slices').replace(/[\\/:*?"<>|]/g,'_')+'_slices.zip';offer(nm,makeZip(files),(n,bl)=>aDownload(n,bl));toast(`슬라이스 ${files.length}개를 ZIP으로 묶었어요`)};
/* 타일 목록 (All tiles) + 붓 */
const tileThumbs=new Map();
function renderTiles(){const ul=$('wsTiles');ul.textContent='';tileThumbs.clear();
 for(const T of space.tiles){const li=document.createElement('li');li.className='tile'+(wsTile===T.id?' on':'');const c=document.createElement('canvas');c.width=T.src.w;c.height=T.src.h;tileThumbs.set(T.id,c);
  const nm=document.createElement('span');nm.textContent=T.name+(T.n>1?` (${T.n}장)`:'');li.title=`${T.name} · ${T.src.w}×${T.src.h}`;li.append(c,nm);li.onclick=()=>{wsTile=T.id;if(wsTool!=='draw')wsSetTool('draw');renderTiles()};ul.appendChild(li)}
 $('wsTilesEmpty').hidden=space.tiles.length>0;$('wsTileDel').disabled=!wsTile;
 for(const b of $('wsRot').children)b.setAttribute('aria-pressed',String(+b.dataset.v===wsBrush.rot));for(const b of $('wsScale').children)b.setAttribute('aria-pressed',String(+b.dataset.v===wsBrush.s));$('wsFlip').checked=wsBrush.fx;wsThumbs()}
$('wsRot').addEventListener('click',e=>{const b=e.target.closest('button');if(b){wsBrush.rot=+b.dataset.v;renderTiles();wsDraw()}});
$('wsScale').addEventListener('click',e=>{const b=e.target.closest('button');if(b){wsBrush.s=+b.dataset.v;renderTiles();wsDraw()}});
$('wsFlip').onchange=()=>{wsBrush.fx=$('wsFlip').checked;wsDraw()};
$('wsTileDel').onclick=()=>{if(!wsTile)return;wsPush();space.tiles=space.tiles.filter(t=>t.id!==wsTile);for(const b of space.boards)if(b.kind==='map')for(const L of b.layers)L.cells=L.cells.filter(c=>c.t!==wsTile);wsTile=null;wsAll();saveSoon()};
/* 레벨 레이어 */
function selMap(){const b=wsSel&&boardBy(wsSel.board);return b&&b.kind==='map'?b:space.boards.find(x=>x.kind==='map')||null}
function renderMapLy(){const b=selMap(),box=$('wsMapLy');$('wsMapBox').hidden=!b;if(!b)return;$('wsMapName').textContent=b.name;box.textContent='';
 [...b.layers].reverse().forEach(L=>{const li=document.createElement('li');li.className='wsrow'+(b.act===L.id?' on':'');const eye=document.createElement('button');eye.type='button';eye.className='eye';eye.textContent=L.vis?'보임':'숨김';eye.onclick=ev=>{ev.stopPropagation();wsPush();L.vis=!L.vis;wsAll();saveSoon()};
  const nm=document.createElement('input');nm.className='txt';nm.value=L.name;nm.addEventListener('keydown',e=>e.stopPropagation());nm.onchange=()=>{L.name=nm.value.trim()||L.name;saveSoon()};const n=document.createElement('span');n.className='note';n.textContent=L.cells.length+'개';
  li.append(eye,nm,n);li.onclick=()=>{b.act=L.id;renderMapLy()};box.appendChild(li)})}
const mapLyOp=fn=>{const b=selMap();if(!b)return;wsPush();fn(b,b.layers.findIndex(l=>l.id===b.act));wsAll();saveSoon()};
$('wsLyAdd').onclick=()=>mapLyOp((b,i)=>{const L={id:sid('m'),name:'레이어 '+(b.layers.length+1),vis:true,cells:[]};b.layers.splice(i+1,0,L);b.act=L.id});
$('wsLyUp').onclick=()=>mapLyOp((b,i)=>{if(i<b.layers.length-1)[b.layers[i],b.layers[i+1]]=[b.layers[i+1],b.layers[i]]});
$('wsLyDown').onclick=()=>mapLyOp((b,i)=>{if(i>0)[b.layers[i],b.layers[i-1]]=[b.layers[i-1],b.layers[i]]});
$('wsLyDel').onclick=()=>mapLyOp((b,i)=>{if(b.layers.length<2||i<0)return;b.layers.splice(i,1);b.act=b.layers[Math.max(0,i-1)].id});
/* 열기·닫기·단축키 */
function wsSyncCol(){$('wsCol').style.background=hex(cur)}
let wsSpace=false;
function openSpace(){pause();saveNow();animCache.clear();animStamp++;$('ws').hidden=false;wsSyncCol();if(!space.boards.length){placeNew({id:sid('b'),kind:'cur',n:N,name:`${workName} ${N}`})}wsSetTool(wsTool);wsAll();if(!wsRaf)wsRaf=requestAnimationFrame(wsTick)}
function wsClose(){$('ws').hidden=true;saveSoon()}
$('spaceBtn').onclick=openSpace;
$('wsClose').onclick=wsClose;
$('wsPlay').onclick=()=>{wsPlay=!wsPlay;$('wsPlay').setAttribute('aria-pressed',String(wsPlay));$('wsPlay').textContent=wsPlay?'❚❚ 멈춤':'▶ 재생';if(wsPlay&&!wsRaf)wsRaf=requestAnimationFrame(wsTick)};
$('wsFit').onclick=()=>{if(!space.boards.length)return;let x0=1e9,y0=1e9,x1=-1e9,y1=-1e9;for(const b of space.boards){const [w,h]=boardSize(b);x0=Math.min(x0,b.x);y0=Math.min(y0,b.y);x1=Math.max(x1,b.x+w);y1=Math.max(y1,b.y+h)}wsFocus({x:x0,y:y0,kind:'pix',w:x1-x0,h:y1-y0});wsDraw()};
$('wsUndo').onclick=()=>wsUndo(false);$('wsRedo').onclick=()=>wsUndo(true);
document.addEventListener('keydown',e=>{if($('ws').hidden)return;if(e.target.closest&&e.target.closest('input:not([type=range]):not([type=checkbox]),select,textarea'))return;const k=e.key.toLowerCase(),mod=e.ctrlKey||e.metaKey;
 if(e.key==='Escape'){e.stopImmediatePropagation();wsClose();return}
 if(e.code==='Space'){wsSpace=true;e.preventDefault();e.stopImmediatePropagation();return}
 if(mod&&k==='z'){e.preventDefault();e.stopImmediatePropagation();wsUndo(e.shiftKey);return}if(mod&&k==='y'){e.preventDefault();e.stopImmediatePropagation();wsUndo(true);return}
 const t={v:'move',h:'hand',k:'slice',t:'tile',b:'draw',e:'erase',i:'pick'}[k];if(t&&!mod){e.stopImmediatePropagation();wsSetTool(t);return}
 if(k==='r'&&!mod){e.stopImmediatePropagation();wsBrush.rot=(wsBrush.rot+90)%360;renderTiles();wsDraw();return}
 if(k==='f'&&!mod){e.stopImmediatePropagation();wsBrush.fx=!wsBrush.fx;renderTiles();wsDraw();return}
 if((e.key==='Delete'||e.key==='Backspace')&&wsSel){e.preventDefault();e.stopImmediatePropagation();wsPush();if(wsSel.slice)space.slices=space.slices.filter(s=>s.id!==wsSel.slice);else{space.boards=space.boards.filter(b=>b.id!==wsSel.board);space.slices=space.slices.filter(s=>s.board!==wsSel.board)}wsSel=null;wsAll();saveSoon()}},true);
document.addEventListener('keyup',e=>{if(e.code==='Space')wsSpace=false});
window.addEventListener('resize',()=>wsDraw());
/* 저장: 작업 본체에 space, 크기별 그림 fb (다른 작업의 보드가 이걸 써요) */
const spaceSnap=()=>({...space,boards:space.boards.map(b=>({...b}))});
function spaceLoad(d){space=d&&d.space&&Array.isArray(d.space.boards)?{...newSpace(),...d.space}:newSpace();for(const b of space.boards)if(b.kind==='pix'&&!(b.px instanceof Uint8ClampedArray))b.px=new Uint8ClampedArray(b.px||b.w*b.h*4);
 finBy={};if(d&&d.fb)for(const n of SIZES)if(d.fb[n]&&d.fb[n].length===n*n*4)finBy[n]=new Uint8ClampedArray(d.fb[n]);wsU=[];wsR=[];wsSel=null;wsTile=null;animCache.clear()}
