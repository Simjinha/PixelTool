/* ---------- 선택 더 하기: 1칸 넓히기·줄이기, 선택 저장·불러오기, 크기·회전·기울이기(도트 그대로), 선택 밖 지우기 ---------- */
function growSel(k){if(!sel)return;dropFloat();const M=fullMask(sel),O=new Uint8Array(N*N);
 for(let y=0;y<N;y++)for(let x=0;x<N;x++){const i=y*N+x,n=[[x-1,y],[x+1,y],[x,y-1],[x,y+1]].map(([X,Y])=>X>=0&&Y>=0&&X<N&&Y<N?M[Y*N+X]:0);
  O[i]=k>0?(M[i]||n.some(v=>v)?1:0):(M[i]&&n.every(v=>v)?1:0)}
 sel=fromMask(O);render();sideSel();if(!sel)toast('고른 칸이 없어졌어요')}
/* 고른 칸을 들어 올린 뒤(px,m,w,h) 바꾼 모양으로 다시 찍어요. 가운데 자리는 지켜요. */
function xformSel(fn,label){if(!sel)return;uLabel=label;lift();const r=fn(flt.px,flt.m,flt.w,flt.h);if(!r)return;
 flt.x+=Math.floor((flt.w-r.w)/2);flt.y+=Math.floor((flt.h-r.h)/2);flt.px=r.px;flt.m=r.m;flt.w=r.w;flt.h=r.h;stamp()}
const remap=(px,m,w,h,nw,nh,src)=>{const o=new Uint8ClampedArray(nw*nh*4),om=new Uint8Array(nw*nh);
 for(let y=0;y<nh;y++)for(let x=0;x<nw;x++){const s=src(x,y);if(!s)continue;const [sx,sy]=s;if(sx<0||sy<0||sx>=w||sy>=h||!m[sy*w+sx])continue;om[y*nw+x]=1;o.set(px.subarray((sy*w+sx)*4,(sy*w+sx)*4+4),(y*nw+x)*4)}return{px:o,m:om,w:nw,h:nh}};
const XF={
 rotR:(px,m,w,h)=>remap(px,m,w,h,h,w,(x,y)=>[y,h-1-x]),
 rotL:(px,m,w,h)=>remap(px,m,w,h,h,w,(x,y)=>[w-1-y,x]),
 rot180:(px,m,w,h)=>remap(px,m,w,h,w,h,(x,y)=>[w-1-x,h-1-y]),
 up2:(px,m,w,h)=>w*2>N*2?null:remap(px,m,w,h,w*2,h*2,(x,y)=>[x>>1,y>>1]),
 down2:(px,m,w,h)=>w<2||h<2?null:remap(px,m,w,h,Math.ceil(w/2),Math.ceil(h/2),(x,y)=>{/* 2×2에서 색 있는 칸 중 많은 색 */let best=null,bn=0;const cnt=new Map();for(const [dx,dy] of [[0,0],[1,0],[0,1],[1,1]]){const sx=x*2+dx,sy=y*2+dy;if(sx>=w||sy>=h||!m[sy*w+sx]||!px[(sy*w+sx)*4+3])continue;const k=px.subarray((sy*w+sx)*4,(sy*w+sx)*4+3).join(),v=(cnt.get(k)||0)+1;cnt.set(k,v);if(v>bn){bn=v;best=[sx,sy]}}return best||[x*2,y*2]}),
 /* 기울이기: 아래로 갈수록 한 칸씩(2줄에 1칸) 오른쪽/왼쪽으로 밀어요 */
 skewR:(px,m,w,h)=>{const sh=Math.floor((h-1)/2);return remap(px,m,w,h,w+sh,h,(x,y)=>[x-Math.floor((h-1-y)/2),y])},
 skewL:(px,m,w,h)=>{const sh=Math.floor((h-1)/2);return remap(px,m,w,h,w+sh,h,(x,y)=>[x-(sh-Math.floor((h-1-y)/2)),y])},
};
/* 선택 밖 지우기: 모든 레이어(바탕 포함)에서 고른 곳 밖의 칸을 비워요 */
function cropOut(){if(!sel)return;dropFloat();const M=fullMask(sel);uLabel='선택 밖 지우기';pushUndo(true);let n=0;
 for(const l of [null,...ly.L.filter(l=>!l.auto)]){const A=layerArr(l),B=new Uint8ClampedArray(A);for(let i=0;i<N*N;i++)if(!M[i]&&B[i*4+3]){B[i*4+3]=0}const lk=l?l.lock:ly.bl;if(l)l.lock=false;else ly.bl=false;n+=writeLayer(l,B,A);if(l)l.lock=lk;else ly.bl=lk}
 if(!n){undoSt.pop();toast('지울 칸이 없어요');return}lyKey='';commit();toast(`고른 곳 밖 ${n}칸을 지웠어요`)}
/* 선택 저장: 크기마다 따로, 이 브라우저에 남아요 */
let selSaved={};try{selSaved=JSON.parse(ls.get('dot32:selsaved')||'{}')||{}}catch(e){}
const selSaveKey=()=>String(N);
function renderSelSaved(){const box=$('selSaved');if(!box)return;box.textContent='';const list=selSaved[selSaveKey()]||[];
 list.forEach((s,i)=>{const b=document.createElement('button');b.type='button';b.className='sb chip';b.textContent=`불러오기 ${i+1}`;b.title=`${s.n}칸`;b.onclick=()=>{dropFloat();const m=new Uint8Array(s.w*s.h);for(const k of s.m)m[k]=1;sel={x:s.x,y:s.y,w:s.w,h:s.h,m};if(!isSelTool(tool))setTool('sel');render();sideSel();toast(`저장한 선택 ${i+1}을 불러왔어요`)};
  const x=document.createElement('button');x.type='button';x.className='ib chipx';x.textContent='✕';x.setAttribute('aria-label',`저장한 선택 ${i+1} 지우기`);x.onclick=()=>{list.splice(i,1);ls.set('dot32:selsaved',JSON.stringify(selSaved));renderSelSaved()};box.append(b,x)})}
function saveSel(){if(!sel)return;dropFloat();const list=selSaved[selSaveKey()]=selSaved[selSaveKey()]||[];const m=[];sel.m.forEach((v,k)=>{if(v)m.push(k)});list.push({x:sel.x,y:sel.y,w:sel.w,h:sel.h,m,n:m.length});if(list.length>6)list.shift();ls.set('dot32:selsaved',JSON.stringify(selSaved));renderSelSaved();toast(`선택을 저장했어요 (${list.length}번)`)}
Object.assign(SEL_ACTS,{grow:()=>growSel(1),shrink:()=>growSel(-1),save:saveSel,cropOut,
 rotR:()=>xformSel(XF.rotR,'오른쪽으로 돌리기'),rotL:()=>xformSel(XF.rotL,'왼쪽으로 돌리기'),rot180:()=>xformSel(XF.rot180,'반 바퀴 돌리기'),
 up2:()=>xformSel(XF.up2,'2배로 키우기'),down2:()=>xformSel(XF.down2,'반으로 줄이기'),skewR:()=>xformSel(XF.skewR,'오른쪽으로 기울이기'),skewL:()=>xformSel(XF.skewL,'왼쪽으로 기울이기')});
renderSelSaved();
