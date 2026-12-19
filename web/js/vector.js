/* ---------- 벡터 픽셀 드로잉 (Phase 2) ----------
   벡터 레이어: { kind:'vector', paths:[{id,col,w,closed,fill,pp,pts:[{x,y,in:[dx,dy],out:[dx,dy]}]}], xf:{tx,ty,rot,s}, vanim, vpart, vz, d }
   좌표는 칸 단위 실수(칸 가운데 = .5). in/out = 앵커 기준 베지어 핸들.
   l.d 는 래스터 결과(캐시)라서 합성·썸네일·내보내기·모디파이어는 보통 레이어처럼 그대로 써요. 고칠 때마다 vSync로 다시 찍어요.
   변형(xf)은 앵커·핸들 좌표에 먼저 적용하고 래스터화해서, 돌리거나 키워도 픽셀이 뭉개지지 않아요.
   동작 파츠(vanim): 골격 부위 나누기에서 빠지고(finA), 장마다 fr.vx[id] = {rot,tx,ty,s} 만큼 더 변형해 다시 찍어요. vpart에 붙이면 그 부위 움직임을 따라가요.
   paths·xf 는 고칠 때마다 새로 만들어 끼워요(되돌리기 스냅샷이 얕은 복사). */
const isVec=l=>!!(l&&l.kind==='vector');
let vecW=1,vecSnap=true;try{const v=JSON.parse(ls.get('dot32:vec')||'null');if(v){vecW=clamp(v.w??1,0,3);vecSnap=v.snap!==false}}catch(e){}
const vecPrefs=()=>ls.set('dot32:vec',JSON.stringify({w:vecW,snap:vecSnap}));
/* 피벗 = 레이어 앵커들의 가운데(변형 전 좌표) */
function vPivot(l){let x0=1e9,y0=1e9,x1=-1e9,y1=-1e9;for(const p of l.paths||[])for(const a of p.pts){x0=Math.min(x0,a.x);x1=Math.max(x1,a.x);y0=Math.min(y0,a.y);y1=Math.max(y1,a.y)}return x1<x0?[N/2,N/2]:[(x0+x1)/2,(y0+y1)/2]}
/* 변형: 레이어 xf 에 (동작 장의) 추가 변형 ex 를 더해요. 회전은 시계 방향 +, 크기는 %. */
function vMat(l,ex){const x=l.xf||{},e=ex||{},[px,py]=vPivot(l),th=((x.rot||0)+(e.rot||0))*Math.PI/180,k=(x.s??100)/100*((e.s??100)/100),c=Math.cos(th)*k,s=Math.sin(th)*k,tx=(x.tx||0)+(e.tx||0),ty=(x.ty||0)+(e.ty||0),det=c*c+s*s||1;
 return{f:(X,Y)=>[px+c*(X-px)-s*(Y-py)+tx,py+s*(X-px)+c*(Y-py)+ty],v:(dx,dy)=>[c*dx-s*dy,s*dx+c*dy],
  inv:(X,Y)=>{const u=X-tx-px,w=Y-ty-py;return[px+(c*u+s*w)/det,py+(-s*u+c*w)/det]},iv:(dx,dy)=>[(c*dx+s*dy)/det,(-s*dx+c*dy)/det]}}
/* 경로 하나 → 펼친 점들(베지어를 0.25칸 이하 간격으로) */
function vFlat(p,M){const T=p.pts.map(a=>({p:M.f(a.x,a.y),i:M.v(a.in[0],a.in[1]),o:M.v(a.out[0],a.out[1])}));if(!T.length)return[];
 const pts=[T[0].p],seg=(a,b)=>{const P0=a.p,P1=[a.p[0]+a.o[0],a.p[1]+a.o[1]],P2=[b.p[0]+b.i[0],b.p[1]+b.i[1]],P3=b.p,len=Math.hypot(P1[0]-P0[0],P1[1]-P0[1])+Math.hypot(P2[0]-P1[0],P2[1]-P1[1])+Math.hypot(P3[0]-P2[0],P3[1]-P2[1]),n=Math.max(1,Math.ceil(len*4));
  for(let k=1;k<=n;k++){const t=k/n,u=1-t;pts.push([u*u*u*P0[0]+3*u*u*t*P1[0]+3*u*t*t*P2[0]+t*t*t*P3[0],u*u*u*P0[1]+3*u*u*t*P1[1]+3*u*t*t*P2[1]+t*t*t*P3[1]])}};
 for(let k=0;k<T.length-1;k++)seg(T[k],T[k+1]);if(p.closed&&T.length>2)seg(T[T.length-1],T[0]);return pts}
/* 픽셀 퍼펙트: ㄱ자로 꺾인 가운데 칸을 빼서 1칸 두께 대각선으로 */
function vPerfect(c){const r=[];for(const q of c){if(r.length>=2){const a=r[r.length-2],b=r[r.length-1];if((a[0]===b[0]||a[1]===b[1])&&(q[0]===b[0]||q[1]===b[1])&&a[0]!==q[0]&&a[1]!==q[1])r.pop()}r.push(q)}return r}
/* 레이어(또는 동작 장 변형 ex) → 칸 지도 */
function vRaster(l,ex){const M=vMat(l,ex),d=new Map(),set=(x,y,c)=>{if(x>=0&&y>=0&&x<N&&y<N)d.set(y*N+x,c)};
 for(const p of l.paths||[]){if(!p.pts||!p.pts.length)continue;const C=[...unhex(p.col||'#000000')],poly=vFlat(p,M);
  /* holes: 안쪽 구멍 고리들(도트 → 벡터에서 생겨요). 바깥 고리와 같이 홀짝 규칙으로 채워요 */
  const rings=[poly,...(p.holes||[]).map(h=>vFlat({pts:h,closed:true},M)).filter(r=>r.length>2)];
  if(p.closed&&p.fill&&poly.length>2){const F=[...unhex(p.fill)];let x0=N,y0=N,x1=0,y1=0;for(const q of poly){x0=Math.min(x0,q[0]);x1=Math.max(x1,q[0]);y0=Math.min(y0,q[1]);y1=Math.max(y1,q[1])}
   for(let y=Math.max(0,Math.floor(y0));y<=Math.min(N-1,Math.ceil(y1));y++)for(let x=Math.max(0,Math.floor(x0));x<=Math.min(N-1,Math.ceil(x1));x++){const X=x+.5,Y=y+.5;let ins=false;
    for(const rg of rings)for(let i=0,j=rg.length-1;i<rg.length;j=i++){const a=rg[i],b=rg[j];if((a[1]>Y)!==(b[1]>Y)&&X<(b[0]-a[0])*(Y-a[1])/(b[1]-a[1])+a[0])ins=!ins}if(ins)set(x,y,F)}}
  if(p.w===0)continue;/* 선 없이 채우기만 */
  let cells=[];const add=(x,y)=>{const t=cells[cells.length-1];if(t&&t[0]===x&&t[1]===y)return;
   if(t&&Math.max(Math.abs(t[0]-x),Math.abs(t[1]-y))>1){let cx=t[0],cy=t[1];const dx=Math.abs(x-cx),dy=-Math.abs(y-cy),sx=cx<x?1:-1,sy=cy<y?1:-1;let er=dx+dy;while(cx!==x||cy!==y){const e2=2*er;if(e2>=dy){er+=dy;cx+=sx}if(e2<=dx){er+=dx;cy+=sy}cells.push([cx,cy])}return}
   cells.push([x,y])};
  for(const q of poly)add(Math.floor(q[0]),Math.floor(q[1]));
  if(p.pp!==false)cells=vPerfect(cells);
  const w=clamp(p.w|0||1,1,3),o=w===3?[-1,0,1]:w===2?[0,1]:[0];
  for(const [x,y] of cells)for(const dy of o)for(const dx of o){if(w===3&&dx&&dy)continue;set(x+dx,y+dy,C)}}
 return d}
const vSync=l=>{if(isVec(l))l.d=vRaster(l)};

/* ---------- 벡터 펜 도구 ---------- */
let vCur=null,vSel=null,vd=null,vecKey='',vecLive=false,vDown=[];
function vNewLayer(){let id;lyOp(()=>{id=newLid();const k=ly.L.filter(isVec).length+1,l={id,name:'벡터 '+k,vis:true,kind:'vector',paths:[],xf:{tx:0,ty:0,rot:0,s:100},d:new Map()};const oi=ly.L.findIndex(x=>x.auto);ly.L.splice(oi>=0?oi:ly.L.length,0,l);ly.act=id});vCur=null;vSel=null;return actL()}
/* 고치기(경로 깊은 복사 → fn → 다시 찍기). push = 이 동작에서 처음이면 되돌리기 한 칸. */
function vMut(fn,push,label){const L=actL();if(!isVec(L))return;if(push){uLabel=label||'벡터 펜';pushUndo(true)}const P=JSON.parse(JSON.stringify(L.paths||[]));fn(P,L);L.paths=P;vSync(L);lyKey='';commit()}
function vSetXf(fn,push){const L=actL();if(!isVec(L))return;if(push){uLabel='벡터 변형';pushUndo(true)}L.xf=fn({tx:0,ty:0,rot:0,s:100,...(L.xf||{})});vSync(L);lyKey='';commit()}
const vSnapPt=([x,y])=>vecSnap?[Math.floor(x)+.5,Math.floor(y)+.5]:[Math.round(x*4)/4,Math.round(y*4)/4];
/* 화면 점 근처의 앵커·핸들 찾기(변형된 위치 기준) */
function vHit(L,q){const M=vMat(L),r=Math.max(.45,9/q.cell);let best=null,bd=r;
 (L.paths||[]).forEach((p,pi)=>p.pts.forEach((a,k)=>{const A=M.f(a.x,a.y),cand=[['anchor',A]];if(vSel&&vSel.pi===pi){const vi=M.v(...a.in),vo=M.v(...a.out);if(a.in[0]||a.in[1])cand.push(['in',[A[0]+vi[0],A[1]+vi[1]]]);if(a.out[0]||a.out[1])cand.push(['out',[A[0]+vo[0],A[1]+vo[1]]])}
  for(const [part,P] of cand){const dd=Math.hypot(P[0]-q.x,P[1]-q.y)-(part==='anchor'?0:.05);if(dd<bd){bd=dd;best={pi,k,part}}}}));return best}
lcd.addEventListener('pointerdown',e=>{if(mode!=='convert'||e.button===1||spaceDown||view.orig)return;
 const L0=actL();
 if(tool!=='vpen'){if(isVec(L0)&&['pen','erase','fill','line','rect','grad','smudge','reduce','swap'].includes(tool)){e.stopImmediatePropagation();toast("벡터 레이어예요. 벡터 펜(P)으로 고치거나, 레이어 탭의 '픽셀로 굽기'로 보통 레이어로 바꾸세요")}return}
 e.stopImmediatePropagation();e.preventDefault();
 const L=isVec(L0)?L0:vNewLayer(),q=posF(e),M=vMat(L);vDown=[vDown[1],[q.x,q.y,q.cell]];
 if(e.button===2){vCur=null;render();return}
 const h=vHit(L,q);
 if(h){if(h.part==='anchor'&&vCur===h.pi&&h.k===0&&L.paths[h.pi].pts.length>2&&!L.paths[h.pi].closed){vMut(P=>{P[h.pi].closed=true},true,'선 닫기');vCur=null;vSel={pi:h.pi,k:0};renderVec(true);toast('선을 닫았어요');return}
  if(h.part==='anchor'&&e.altKey){vMut(P=>{const a=P[h.pi].pts[h.k];a.in=[0,0];a.out=[0,0]},true,'핸들 지우기');vSel={pi:h.pi,k:h.k};renderVec(true);return}
  vSel={pi:h.pi,k:h.k};const a=L.paths[h.pi].pts[h.k],A=M.f(a.x,a.y);vd={...h,gx:q.x-A[0],gy:q.y-A[1],pushed:false,alt:e.altKey};}
 else{const [x,y]=vSnapPt(M.inv(q.x,q.y));
  if(vCur===null||!L.paths[vCur]||L.paths[vCur].closed){vMut(P=>{P.push({id:'p'+Date.now().toString(36),col:hex(cur),w:Math.max(1,vecW),closed:false,fill:null,pp:true,pts:[{x,y,in:[0,0],out:[0,0]}]})},true,'벡터 선');vCur=L.paths.length-1}
  else vMut(P=>{P[vCur].pts.push({x,y,in:[0,0],out:[0,0]})},true,'벡터 점');
  vSel={pi:vCur,k:L.paths[vCur].pts.length-1};const a=L.paths[vCur].pts[vSel.k];vd={pi:vCur,k:vSel.k,part:'new',ax:a.x,ay:a.y,pushed:true}}
 vecLive=true;try{lcd.setPointerCapture(e.pointerId)}catch(err){}renderVec(true);render()},true);
lcd.addEventListener('pointermove',e=>{if(!vd||mode!=='convert')return;const L=actL();if(!isVec(L))return;const q=posF(e),M=vMat(L);
 const push=!vd.pushed;vd.pushed=true;
 if(vd.part==='anchor'){const [x,y]=vSnapPt(M.inv(q.x-vd.gx,q.y-vd.gy));vMut(P=>{const a=P[vd.pi].pts[vd.k];a.x=x;a.y=y},push,'벡터 점 옮기기')}
 else{const a=L.paths[vd.pi].pts[vd.k],A=M.f(a.x,a.y),dv=M.iv(q.x-A[0],q.y-A[1]);if(vd.part==='new'&&Math.hypot(...dv)<.3)return;
  vMut(P=>{const b=P[vd.pi].pts[vd.k];if(vd.part==='in'){b.in=dv;if(!e.altKey)b.out=[-dv[0],-dv[1]]}else{b.out=dv;if(!e.altKey&&!vd.alt)b.in=[-dv[0],-dv[1]]}},push,'벡터 곡률')}},true);
const vUp=()=>{if(!vd)return;vd=null;vecLive=false;renderVec(true);saveSoon()};
lcd.addEventListener('pointerup',vUp,true);lcd.addEventListener('pointercancel',vUp,true);
lcd.addEventListener('dblclick',e=>{const [a,b]=vDown;if(mode==='convert'&&tool==='vpen'&&vCur!==null&&a&&b&&Math.hypot(a[0]-b[0],a[1]-b[1])*b[2]<8){vCur=null;render();toast('선을 끝냈어요')}});
document.addEventListener('keydown',e=>{if(mode!=='convert'||tool!=='vpen'||typing(e))return;const L=actL();
 if((e.key==='Enter'||e.key==='Escape')&&vCur!==null){e.stopImmediatePropagation();vCur=null;render();return}
 if((e.key==='Delete'||e.key==='Backspace')&&vSel&&isVec(L)&&!sel){e.preventDefault();e.stopImmediatePropagation();const {pi,k}=vSel;vMut(P=>{P[pi].pts.splice(k,1);if(!P[pi].pts.length)P.splice(pi,1)},true,'벡터 점 지우기');vSel=null;if(vCur===pi&&!L.paths[pi])vCur=null;renderVec(true)}},true);
/* 화면 위 안내선: 곡선(매끈한 선), 앵커(네모), 고른 선의 핸들(동그라미) */
function drawVec(lx,e,lw){const L=actL();if(!isVec(L))return;const k=W/N,M=vMat(L),on=tool==='vpen'||tool==='vsel';lx.save();
 (L.paths||[]).forEach((p,pi)=>{const poly=vFlat(p,M);if(!poly.length)return;lx.beginPath();poly.forEach((q,i)=>i?lx.lineTo(q[0]*k,q[1]*k):lx.moveTo(q[0]*k,q[1]*k));if(p.closed)lx.closePath();for(const h of p.holes||[]){vFlat({pts:h,closed:true},M).forEach((q,i)=>i?lx.lineTo(q[0]*k,q[1]*k):lx.moveTo(q[0]*k,q[1]*k));lx.closePath()}
  lx.lineWidth=(on?2:1)*lw;lx.strokeStyle=on?'rgba(212,20,90,.85)':'rgba(212,20,90,.35)';lx.stroke();if(!on)return;
  /* 점은 고른 선과 지금 긋는 선만 보여 줘요 */
  if(!(vSel&&vSel.pi===pi)&&vCur!==pi)return;
  p.pts.forEach((a,ki)=>{const A=M.f(a.x,a.y),X=A[0]*k,Y=A[1]*k,selP=vSel&&vSel.pi===pi;
   if(selP)for(const hv of [a.in,a.out]){if(!hv[0]&&!hv[1])continue;const v=M.v(...hv),H=[X+v[0]*k,Y+v[1]*k];lx.beginPath();lx.moveTo(X,Y);lx.lineTo(...H);lx.lineWidth=lw;lx.strokeStyle='#1b0f17';lx.stroke();lx.beginPath();lx.arc(H[0],H[1],4*lw,0,7);lx.fillStyle='#ffffff';lx.fill();lx.stroke()}
   const s=(vSel&&vSel.pi===pi&&vSel.k===ki?5:4)*lw;lx.fillStyle=vSel&&vSel.pi===pi&&vSel.k===ki?'#d4145a':vCur===pi&&ki===0&&p.pts.length>2?'#ffd400':'#ffffff';lx.fillRect(X-s,Y-s,2*s,2*s);lx.lineWidth=1.5*lw;lx.strokeStyle='#1b0f17';lx.strokeRect(X-s,Y-s,2*s,2*s)})});
 lx.restore();if(typeof vtOverlay==='function')vtOverlay(lx,k,M,lw,L)}

/* ---------- 패널 (레이어 탭) ---------- */
function selPath(){const L=actL();if(!isVec(L)||!L.paths.length)return null;const pi=vSel&&L.paths[vSel.pi]?vSel.pi:L.paths.length-1;return{L,pi,p:L.paths[pi]}}
function renderVec(force){const box=$('vecBox');if(!box)return;const L=actL(),v=isVec(L);box.hidden=!v;
 for(const b of $('vecW').children)b.setAttribute('aria-pressed',String(+b.dataset.v===vecW));$('vecSnap').checked=vecSnap;
 $('vecNote').textContent=!v?'캔버스를 누르면 벡터 레이어를 새로 만들어 그려요.':vCur!==null?'누르면 점이 이어져요. 끌면 곡선이 돼요. 첫 점(노란색)을 누르면 닫히고, Enter·더블클릭·오른쪽 버튼으로 끝내요.':'빈 곳을 누르면 새 선을 시작해요. 점·핸들을 끌어 고치고, Alt+점은 핸들 지우기, Delete는 점 지우기예요.';
 if(!v||(vecLive&&!force))return;const sp=selPath(),key=JSON.stringify([L.id,L.xf,L.vanim,L.vpart,L.vz,sp&&sp.pi,sp&&{...sp.p,pts:0},L.paths.length]);if(key===vecKey&&!force)return;vecKey=key;
 $('vpEmpty').hidden=!!sp;$('vpProps').hidden=!sp;
 if(sp){const p=sp.p;$('vpInfo').textContent=`선 ${sp.pi+1}/${L.paths.length} · 점 ${p.pts.length}개`;$('vpCol').value=p.col;$('vpPP').checked=p.pp!==false;$('vpClosed').checked=!!p.closed;$('vpFill').checked=!!p.fill;$('vpFillC').value=p.fill||p.col;$('vpFillC').disabled=!p.fill;
  for(const b of $('vpW').children)b.setAttribute('aria-pressed',String(+b.dataset.v===(p.w||1)))}
 const x={tx:0,ty:0,rot:0,s:100,...(L.xf||{})};for(const [id,k,u] of [['vxRot','rot','°'],['vxS','s','%'],['vxX','tx','칸'],['vxY','ty','칸']]){$(id).value=x[k];$(id+'V').textContent=x[k]+u}
 $('vxX').min=$('vxY').min=-N;$('vxX').max=$('vxY').max=N;
 $('vaOn').checked=!!L.vanim;$('vaPart').value=L.vpart||'';$('vaZ').value=L.vz||'front';$('vaOpts').hidden=!L.vanim}
let vPushed=false;const vEnd=()=>{vPushed=false;vecLive=false;saveSoon();renderVec(true)};
const vpSet=fn=>{const s=selPath();if(!s)return;vMut(P=>fn(P[s.pi]),true,'벡터 선 설정');renderVec(true);saveSoon()};
$('vpCol').addEventListener('input',()=>{const s=selPath();if(!s)return;vecLive=true;vMut(P=>{P[s.pi].col=$('vpCol').value},!vPushed,'벡터 선 색');vPushed=true});$('vpCol').addEventListener('change',vEnd);
$('vpUseCur').onclick=()=>vpSet(p=>{p.col=hex(cur)});
$('vpW').addEventListener('click',e=>{const b=e.target.closest('button');if(b)vpSet(p=>{p.w=+b.dataset.v})});
$('vpPP').onchange=()=>vpSet(p=>{p.pp=$('vpPP').checked});
$('vpClosed').onchange=()=>vpSet(p=>{p.closed=$('vpClosed').checked});
$('vpFill').onchange=()=>vpSet(p=>{p.fill=$('vpFill').checked?(p.fill||hex(cur2)):null});
$('vpFillC').addEventListener('input',()=>{const s=selPath();if(!s||!s.p.fill)return;vecLive=true;vMut(P=>{P[s.pi].fill=$('vpFillC').value},!vPushed,'벡터 채우기 색');vPushed=true});$('vpFillC').addEventListener('change',vEnd);
$('vpDel').onclick=()=>{const s=selPath();if(!s)return;vMut(P=>{P.splice(s.pi,1)},true,'벡터 선 지우기');vSel=null;vCur=null;renderVec(true);saveSoon()};
for(const [id,k] of [['vxRot','rot'],['vxS','s'],['vxX','tx'],['vxY','ty']]){$(id).addEventListener('input',()=>{vecLive=true;vSetXf(x=>({...x,[k]:+$(id).value}),!vPushed);vPushed=true;$(id+'V').textContent=$(id).value+(k==='rot'?'°':k==='s'?'%':'칸')});$(id).addEventListener('change',vEnd);
 $(id).addEventListener('dblclick',()=>{vSetXf(x=>({...x,[k]:k==='s'?100:0}),true);vEnd()})}
$('vxReset').onclick=()=>{vSetXf(()=>({tx:0,ty:0,rot:0,s:100}),true);vEnd()};
$('vecBake').onclick=()=>{const L=actL();if(!isVec(L))return;lyOp(()=>{for(const k of ['kind','paths','xf','vanim','vpart','vz'])delete L[k]});vCur=null;vSel=null;renderVec(true);toast('픽셀 레이어로 바꿨어요. 되돌리기로 벡터로 돌아갈 수 있어요')};
$('lyAddVec').onclick=()=>{vNewLayer();setTool('vpen');renderVec(true);toast('벡터 레이어를 만들었어요. 캔버스를 눌러 점을 찍어요')};
$('vecW').addEventListener('click',e=>{const b=e.target.closest('button');if(!b)return;vecW=+b.dataset.v;vecPrefs();renderVec(true)});
$('vecSnap').onchange=()=>{vecSnap=$('vecSnap').checked;vecPrefs()};
$('vecEnd').onclick=()=>{vCur=null;render();renderVec(true)};
/* 동작 파츠 설정 */
$('vaOn').onchange=()=>{const L=actL();if(!isVec(L))return;lyOp(()=>{L.vanim=$('vaOn').checked;if(!L.vanim){delete L.vanim}});renderVec(true);toast($('vaOn').checked?'동작 공간(3)에서 장마다 따로 돌리고 옮길 수 있어요':'동작 파츠를 껐어요')};
$('vaPart').onchange=()=>{const L=actL();if(!isVec(L))return;lyOp(()=>{if($('vaPart').value)L.vpart=$('vaPart').value;else delete L.vpart});renderVec(true)};
$('vaZ').onchange=()=>{const L=actL();if(!isVec(L))return;lyOp(()=>{L.vz=$('vaZ').value});renderVec(true)};
{const s=$('vaPart');for(const p of PARTS){const o=document.createElement('option');o.value=p;o.textContent=PNAME[p];s.appendChild(o)}}
