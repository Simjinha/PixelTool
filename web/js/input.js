/* 화면 옮기기: 손 도구, Space를 누른 채, 가운데 버튼, 또는 캔버스 밖 빈 곳을 끌어요. */
let pan=null,spaceDown=false;
/* 휠 누르기의 자동 스크롤 막기 */
document.addEventListener('mousedown',e=>{if(e.button===1&&e.target.closest&&e.target.closest('#vport'))e.preventDefault()});
function startPan(e){pan={x:e.clientX,y:e.clientY,l:vport.scrollLeft,t:vport.scrollTop,id:e.pointerId};document.body.classList.add('panning');try{e.target.setPointerCapture(e.pointerId)}catch(err){}e.preventDefault()}
document.addEventListener('pointermove',e=>{if(!pan)return;vport.scrollLeft=pan.l-(e.clientX-pan.x);vport.scrollTop=pan.t-(e.clientY-pan.y)});
/* 가운데 버튼(휠): 그 자리에서 떼면 스포이드, 끌면 화면 옮기기 */
let midPick=null;
function pickColorAt(ev){let c=null;
 if(mode==='anim'){const fr=curF(),P=framePt(ev,fr);if(P.X>=0&&P.Y>=0&&P.X<P.C.V&&P.Y<P.C.V){const j=(P.Y*P.C.V+P.X)*4;if(P.C.px[j+3])c=[P.C.px[j],P.C.px[j+1],P.C.px[j+2]]}}
 else{const p=posF(ev),x=Math.floor(p.x),y=Math.floor(p.y);if(x>=0&&y>=0&&x<N&&y<N){const i=(y*N+x)*4;if(fin[i+3])c=[fin[i],fin[i+1],fin[i+2]]}}
 if(!c){toast('빈 칸이라 색을 못 골랐어요');return}setCur(c);toast('주색: '+hex(c));render()}
const endPan=e=>{if(midPick&&e&&e.type==='pointerup'&&Math.hypot(e.clientX-midPick.x,e.clientY-midPick.y)<5)pickColorAt(midPick.ev);midPick=null;if(pan){pan=null;document.body.classList.remove('panning')}};
document.addEventListener('pointerup',endPan);document.addEventListener('pointercancel',endPan);
$('vport').addEventListener('pointerdown',e=>{if(e.target===lcd)return;if(e.button===0||e.button===1)startPan(e)});
lcd.addEventListener('contextmenu',e=>e.preventDefault());
/* 직선·사각형: 누른 자리(a)부터 끄는 동안 레이어를 처음 모습(base)으로 되돌린 뒤 다시 그려요. */
let shape=null;
function drawShape(b,fillIt){const L=shape.L;writeLayer(L,shape.base,layerArr(L));const a=shape.a;
 if(tool==='line')line(a,b);
 else{const x0=Math.min(a.x,b.x),x1=Math.max(a.x,b.x),y0=Math.min(a.y,b.y),y1=Math.max(a.y,b.y);
  if(fillIt){for(let y=y0;y<=y1;y++)for(let x=x0;x<=x1;x++)paint({x,y})}else{line({x:x0,y:y0},{x:x1,y:y0});line({x:x1,y:y0},{x:x1,y:y1});line({x:x1,y:y1},{x:x0,y:y1});line({x:x0,y:y1},{x:x0,y:y0})}}
 commit()}
lcd.addEventListener('pointerdown',e=>{
 if(pan)return;if(e.button===1){startPan(e);midPick={x:e.clientX,y:e.clientY,ev:{clientX:e.clientX,clientY:e.clientY,altKey:false,button:0}};return}
 if(spaceDown||(mode==='convert'&&tool==='view')){startPan(e);return}
 if(paintMode()){e.preventDefault();pause();ensureRig();try{lcd.setPointerCapture(e.pointerId)}catch(err){}if(aTool==='pick'||(e.altKey&&aTool!=='vpen'&&!apIsSel(aTool))){paintA={c2:e.button===2};paintAt(e);return}apDown(e);return}
 if(mode==='anim'){e.preventDefault();pause();ensureRig();const fr=curF(),C=composite(fr),p=posG(e,C.V),X=Math.floor(p.x),Y=Math.floor(p.y);
  if(view.bones){const defs=boneDefs(),rad=Math.max(1,13/p.cell);let best=null,bd=rad;for(const part of BONE_PARTS){const d=defs[part];if(!d)continue;const q=jointPos(fr,C.m,part,d.j,defs),dd=Math.hypot(q[0]-p.x,q[1]-p.y);if(dd<=bd){bd=dd;best={part,d}}}
   if(best){selK=best.part;const r=rigBy[N];dragJ={part:best.part,V:C.V,sx:p.x,sy:p.y,orig:best.d.j.slice(),prev:JSON.stringify(r.joints||null),pushed:false};try{lcd.setPointerCapture(e.pointerId)}catch(err){}render();syncInspector();return}
   bd=Math.max(.9,11/p.cell);best=null;for(const part of BONE_PARTS){const d=defs[part];if(!d)continue;const q=jointPos(fr,C.m,part,d.e,defs),dd=Math.hypot(q[0]-p.x,q[1]-p.y);if(dd<=bd){bd=dd;best={part,d}}}
   if(best){selK=best.part;const jq=jointPos(fr,C.m,best.part,best.d.j,defs);dragR={part:best.part,V:C.V,jq,a0:Math.atan2(p.y-jq[1],p.x-jq[0])-(fr.rot&&fr.rot[best.part]||0)*Math.PI/180,orig:(fr.rot&&fr.rot[best.part])||0,pushed:false};try{lcd.setPointerCapture(e.pointerId)}catch(err){}render();syncInspector();return}}
  const id=X>=0&&Y>=0&&X<C.V&&Y<C.V?C.ids[Y*C.V+X]:0;
  if(id>0&&id<=PARTS.length){const part=PARTS[id-1];if(!(GROUP[selK]&&GROUP[selK].includes(part)))selK=part}
  dragA={k:selK,sx:p.x,sy:p.y,V:C.V,orig:(fr[selK]||[0,0]).slice(),pushed:false};try{lcd.setPointerCapture(e.pointerId)}catch(err){}
  render();syncInspector();return}
 if(mode==='rig'){const p=posF(e);e.preventDefault();
  if(false&&pending){const x=clamp(Math.floor(p.x),0,N-1),y=clamp(Math.floor(p.y),0,N-1),r=rigBy[N];if(pending==='mouth'){r.mouth={x,y};const m=r.mouthR;if(m){m.x0=x-((m.w-1)>>1);m.y0=y-((m.h-1)>>1);clampRect(m)}else r.mouthR=mouthRectFor({x,y},null)}else{const k=pending==='eyeL'?0:1;r.eyeR=r.eyeR||[null,null];const rc=r.eyeR[k];r.eyes[k]={x,y};if(rc){rc.x0=x-((rc.w-1)>>1);rc.y0=y-((rc.h-1)>>1);clampRect(rc)}else{r.eyeR[k]=eyeRectAt(fin,{x,y},darkThr(fin,r.neck));if(r.eyeLink!==false)linkEyes(r.eyeR)}}r.mf=true;pending=null;rigChanged();toast('표시했어요');return}
  const er=rigBy[N].eyeR||[],th=Math.max(.9,14/p.cell);for(const k of [0,1,'m']){const rc=faceRect(rigBy[N],k);if(!rc)continue;const [hx,hy]=handlePos(rc,k),dh=Math.hypot(p.x-hx,p.y-hy),inside=p.x>rc.x0&&p.x<rc.x0+rc.w&&p.y>rc.y0&&p.y<rc.y0+rc.h;if(dh<th&&!(inside&&dh>.6)){pushRig();rsel=k==='m'?'mouth':'eye'+k;dragE={k,size:true};try{lcd.setPointerCapture(e.pointerId)}catch(err){}render();return}}
  for(const k of [0,1,'m']){const rc=faceRect(rigBy[N],k);if(rc&&p.x>=rc.x0-.4&&p.x<=rc.x0+rc.w+.4&&p.y>=rc.y0-.4&&p.y<=rc.y0+rc.h+.4){rsel=k==='m'?'mouth':'eye'+k;pushRig();dragE={k,sx:p.x,sy:p.y,x0:rc.x0,y0:rc.y0};render();try{lcd.setPointerCapture(e.pointerId)}catch(err){}return}}
  const X=Math.floor(p.x),Y=Math.floor(p.y),hit=X>=0&&Y>=0&&X<N&&Y<N&&op(fin,X,Y)?PARTS[R.pm[Y*N+X]-1]:null;rsel=hit;
  gCand={k:nearestG(p),sx:p.x,sy:p.y};try{lcd.setPointerCapture(e.pointerId)}catch(err){}render();return}
 if(view.orig){toast("원본을 겹쳐 보는 중이에요. 아래 '원본'을 끄면 그릴 수 있어요");return}
 const p=cellAt(e);if(!p)return;e.preventDefault();drawCol=e.button===2?cur2:cur;
 if(tool==='pick'||(e.altKey&&!isSelTool(tool))){const i=(p.y*N+p.x)*4;if(fin[i+3]){const c=[fin[i],fin[i+1],fin[i+2]];if(e.button===2){setCur2(c);toast('보조색: '+hex(c))}else{setCur(c);if(tool==='pick')setTool(pickBack&&pickBack!=='pick'?pickBack:'pen');toast('주색: '+hex(c))}render()}return}
 if(isSelTool(tool)){hideSelMenu();menuAt=[e.clientX,e.clientY];const op=e.shiftKey?'add':e.altKey?'sub':selMode;
  if(op==='new'&&inSelAt(p.x,p.y)){const had=!!flt;lift();selDrag={kind:'move',sx:p.x,sy:p.y,ox:flt.x,oy:flt.y,had}}
  else if(tool==='wand'){dropFloat();if(op==='new'&&!fin[(p.y*N+p.x)*4+3]){sel=null;render();sideSel();hideSelMenu();return}/* 빈 칸을 누르면 선택 풀기 */sel=combineSel(wandMask(p),op);render();sideSel();if(sel)showSelMenu(...menuAt);else toast('고른 칸이 없어요');return}
  else{dropFloat();const q=posF(e);selDrag=tool==='lasso'?{kind:'lasso',op,base:sel,pts:[[q.x,q.y]]}:{kind:'rect',op,base:sel,ax:p.x,ay:p.y};if(op==='new'&&tool==='sel'){sel=rectSel(p.x,p.y,1,1)}}
  if(selDrag){selDrag.cx=e.clientX;selDrag.cy=e.clientY}
  try{lcd.setPointerCapture(e.pointerId)}catch(err){}render();return}
 if(tool==='swap'){swapColor(p);return}
 if(tool==='grad'){grDrag={a:p,b:p};try{lcd.setPointerCapture(e.pointerId)}catch(err){}render();return}
 if(tool==='smudge'){smStart(p);try{lcd.setPointerCapture(e.pointerId)}catch(err){}return}
 if(tool==='reduce'){rdStart(p);try{lcd.setPointerCapture(e.pointerId)}catch(err){}return}
 pushUndo();
 if(tool==='fill'){flood(p);commit();return}
 if(tool==='line'||tool==='rect'){const L=actL();shape={a:p,L,base:layerArr(L)};try{lcd.setPointerCapture(e.pointerId)}catch(err){}drawShape(p,e.shiftKey);return}
 drawing=true;last=p;try{lcd.setPointerCapture(e.pointerId)}catch(err){}paint(p);commit();if(N*N>=262144)cellDirty=[];
});
lcd.addEventListener('pointermove',e=>{
 if(pan)return;
 if(paintA)return;if(apS){apMove(e);return}
 if(shape){const p=cellAt(e);if(!p||(shape.b&&p.x===shape.b.x&&p.y===shape.b.y&&shape.f===e.shiftKey))return;shape.b=p;shape.f=e.shiftKey;drawShape(p,e.shiftKey);return}
 if(mode==='anim'&&dragR){const p=posG(e,dragR.V);let dg=(Math.atan2(p.y-dragR.jq[1],p.x-dragR.jq[0])-dragR.a0)*180/Math.PI;dg=((dg+540)%360)-180;const nv=clamp(Math.round(dg/ROT_STEP)*ROT_STEP,-ROT_MAX,ROT_MAX),fr=curF();if(nv===(fr.rot&&fr.rot[dragR.part]||0))return;if(!dragR.pushed){pushA();dragR.pushed=true}setRot(fr,dragR.part,nv);render();drawStage();syncInspector();return}
 if(mode==='anim'&&dragJ){const p=posG(e,dragJ.V),nx=clamp(Math.round((dragJ.orig[0]+p.x-dragJ.sx)*2)/2,0,N),ny=clamp(Math.round((dragJ.orig[1]+p.y-dragJ.sy)*2)/2,0,N),r=rigBy[N],cur=r.joints&&r.joints[dragJ.part];
  if(cur&&cur[0]===nx&&cur[1]===ny)return;if(!dragJ.pushed){pushA();dragJ.pushed=true}r.joints=r.joints||{};r.joints[dragJ.part]=[nx,ny];render();return}
 if(mode==='anim'){if(!dragA)return;const p=posG(e,dragA.V),s=sc(),st=step(),du=Math.round((p.x-dragA.sx)/(s*st))*st,dv=Math.round((p.y-dragA.sy)/(s*st))*st,fr=curF(),v=fr[dragA.k]||[0,0],nv=[dragA.orig[0]+du,dragA.orig[1]+dv];
  if(clamp(nv[0],-8,8)===v[0]&&clamp(nv[1],-8,8)===v[1])return;if(!dragA.pushed){pushA();dragA.pushed=true}setOff(fr,dragA.k,nv);render();drawStage();syncInspector();return}
 if(mode==='rig'){if(dragE&&dragE.size){const p=posF(e),r=rigBy[N],before=JSON.stringify([r.eyeR,r.mouthR]);if(dragE.k==='m')resizeMouthTo(r,p.x,p.y);else resizeEyeTo(r,dragE.k,p.x,p.y);if(JSON.stringify([r.eyeR,r.mouthR])!==before){r.mf=true;rigChanged()}return}
  if(dragE){const p=posF(e),r=rigBy[N],rc=faceRect(r,dragE.k),nx=dragE.x0+Math.round(p.x-dragE.sx),ny=dragE.y0+Math.round(p.y-dragE.sy);if(nx!==rc.x0||ny!==rc.y0){rc.x0=nx;rc.y0=ny;clampRect(rc);r.mf=true;rigChanged()}return}if(!dragG&&gCand&&gCand.k){const p=posF(e);if(Math.hypot(p.x-gCand.sx,p.y-gCand.sy)>.6){dragG=gCand.k;pushRig()}}if(dragG){const p=posF(e);setGuide(dragG,['neck','hip','armT','armB','ear'].includes(dragG)?p.y:p.x)}return}
 if(selDrag){const q=posF(e),x=Math.floor(q.x),y=Math.floor(q.y);menuAt=[e.clientX,e.clientY];if(!selDrag.far&&Math.hypot(e.clientX-selDrag.cx,e.clientY-selDrag.cy)>8)selDrag.far=true;if(!selDrag.far)return;/* 손가락이 살짝 떨린 건 누르기로 봐요 */
  if(selDrag.kind==='move'){const nx=selDrag.ox+x-selDrag.sx,ny=selDrag.oy+y-selDrag.sy;if(flt&&(nx!==flt.x||ny!==flt.y)){flt.x=nx;flt.y=ny;selDrag.moved=true;stamp()}}
  else if(selDrag.kind==='lasso'){const l=selDrag.pts[selDrag.pts.length-1];if(Math.hypot(q.x-l[0],q.y-l[1])>.35){selDrag.pts.push([clamp(q.x,0,N),clamp(q.y,0,N)]);render()}}
  else{const cx=clamp(x,0,N-1),cy=clamp(y,0,N-1);if(cx!==selDrag.ax||cy!==selDrag.ay)selDrag.moved=true;const M=new Uint8Array(N*N),x0=Math.min(cx,selDrag.ax),y0=Math.min(cy,selDrag.ay),x1=Math.max(cx,selDrag.ax),y1=Math.max(cy,selDrag.ay);
   for(let yy=y0;yy<=y1;yy++)for(let xx=x0;xx<=x1;xx++)M[yy*N+xx]=1;sel=selDrag.base;sel=combineSel(M,selDrag.op);render()}
  return}
 if(grDrag){const p=cellAt(e);if(p&&(p.x!==grDrag.b.x||p.y!==grDrag.b.y)){grDrag.b=p;render()}return}
 if(rdStroke){const p=cellAt(e);if(p)rdMove(p);return}
 if(smStroke){const p=cellAt(e);if(p)smMove(p);return}
 if(!drawing)return;const p=cellAt(e);if(!p||(p.x===last.x&&p.y===last.y))return;line(last,p);last=p;commitSoon()});
/* 큰 캔버스는 다시 합치는 데 시간이 걸려서, 붓질 중에는 화면 한 장(프레임)에 한 번만 합쳐요. 손을 떼면 바로 마저 합쳐요. */
let cmRaf=0,cmFast=false;
function commitSoon(){if(N*N<262144){commit();return}if(!cmRaf)cmRaf=requestAnimationFrame(()=>{cmRaf=0;if(drawing&&cellDirty){cmFast=true;commitCells()}else commit()})}
function commitFlush(){const p=cmRaf||cmFast;if(cmRaf){cancelAnimationFrame(cmRaf);cmRaf=0}cellDirty=null;cmFast=false;if(p)commit()}
/* 선택을 마치면(손을 떼면) 메뉴를 띄워요. 사각형을 끌지 않고 누르기만 하면 선택을 풀어요. */
/* 끌지 않고 톡 누르기만 하면(새로 고르기 방식일 때) 선택을 풀어요: 고른 곳 안이든 밖이든. */
function endSelDrag(){const d=selDrag;selDrag=null;
 if(d.kind==='move'&&!d.moved){if(!d.had){undoSt.pop();flt=null}if(!d.far){dropFloat();sel=null;render();sideSel();hideSelMenu();return}}
 if(d.kind==='lasso'){sel=d.base;if(d.far&&d.pts.length>=3){sel=combineSel(polyMask(d.pts),d.op)}else if(d.op==='new')sel=null}
 else if(d.kind==='rect'&&(!d.moved||!d.far)&&d.op==='new')sel=null;
 render();sideSel();if(sel)showSelMenu(...menuAt);else hideSelMenu()}
const stop=()=>{drawing=false;commitFlush();if(grDrag){const g=grDrag;grDrag=null;grFill(g.a,g.b)}if(rdStroke)rdEnd();if(smStroke)smEnd();if(shape){shape=null;render()}gCand=null;if(selDrag){endSelDrag()}if(paintA){paintA=null;refreshAnim()}if(apS)apUp();if(dragE){dragE=null;if(mode==='rig')render()}if(dragG){dragG=null;render()}if(dragA){const ch=dragA.pushed;dragA=null;if(ch){saveA();refreshAnim()}}if(dragR){const ch=dragR.pushed;dragR=null;if(ch){saveA();refreshAnim()}}if(dragJ){const ch=dragJ.pushed;dragJ=null;if(ch){saveA();saveSoon();refreshAnim()}}};
lcd.addEventListener('pointerup',stop);lcd.addEventListener('pointercancel',stop);

$('bBg').onclick=()=>{view.bg=(view.bg+1)%BGS.length;render()};
$('bGrid').onclick=e=>{view.grid=!view.grid;e.currentTarget.setAttribute('aria-pressed',String(view.grid));render()};
$('bBones').onclick=e=>{view.bones=!view.bones;e.currentTarget.setAttribute('aria-pressed',String(view.bones));render()};
$('bThird').onclick=e=>{const k=mode==='rig'?'parts':mode==='anim'?'onion':'orig';view[k]=!view[k];e.currentTarget.setAttribute('aria-pressed',String(view[k]));render()};
const typing=e=>e.target.closest&&e.target.closest('select,textarea,input:not([type=range]):not([type=checkbox]):not([type=color]):not([type=radio])');
document.addEventListener('keyup',e=>{if(e.code==='Space'){spaceDown=false;document.body.classList.remove('space')}});
window.addEventListener('blur',()=>{spaceDown=false;document.body.classList.remove('space')});
document.addEventListener('keydown',e=>{if(typing(e))return;
 const k=e.key.toLowerCase(),mod=e.ctrlKey||e.metaKey,openOv=[...document.querySelectorAll('.ov')].find(o=>!o.hidden);
 if(e.key==='Escape'){if(openOv){openOv.hidden=true;return}if(!$('selMenu').hidden){hideSelMenu();return}pending=null;rsel=null;if(mode==='convert'){dropFloat();sel=null}render();return}
 if(openOv)return;
 if(e.code==='Space'&&!e.repeat){spaceDown=true;document.body.classList.add('space');e.preventDefault();return}
 if(mod&&(k==='y'||(k==='z'&&e.shiftKey))){e.preventDefault();redoNow();return}
 if(mod&&k==='z'){e.preventDefault();undoNow();return}
 if(mod&&k==='e'){e.preventDefault();openExport();return}
 if(mod&&k==='s'){e.preventDefault();saveNow().then(()=>toast('이 브라우저에 저장했어요'));return}
 if(!mod&&!e.altKey){
  if(e.key==='1'||e.key==='2'||e.key==='3'){setMode(['convert','rig','anim'][+e.key-1]);return}
  if(e.key==='+'||e.key==='='){setZoom(zoom*1.25);return}if(e.key==='-'){setZoom(zoom/1.25);return}if(e.key==='0'){$('zFit').click();return}
  if(e.key==='#'){$('bGrid').click();return}
  if(k==='x'&&mode!=='rig'){swapColors();return}
 }
 if(mode==='anim'){const d={ArrowUp:[0,-1],ArrowDown:[0,1],ArrowLeft:[-1,0],ArrowRight:[1,0]}[e.key];if(d){e.preventDefault();nudge(...d);return}
  if(e.key==='['){$('prevF').click();return}if(e.key===']'){$('nextF').click();return}
  const a={p:'pose',b:'pen',e:'erase',i:'pick'}[k];if(a&&!mod)setATool(a);return}
 if(mode==='rig'){const d={ArrowUp:[0,-1],ArrowDown:[0,1],ArrowLeft:[-1,0],ArrowRight:[1,0]}[e.key];if(d&&rsel){e.preventDefault();adjustSel(...d)}return}
 if(mode!=='convert')return;
 if(mod&&k==='c'&&sel){e.preventDefault();copySel();return}
 if(mod&&k==='v'&&clip){e.preventDefault();pasteClip();return}
 if(mod&&k==='a'){e.preventDefault();if(!isSelTool(tool))setTool('sel');dropFloat();sel=rectSel(0,0,N,N);render();sideSel();return}
 if((e.key==='Delete'||e.key==='Backspace')&&sel){e.preventDefault();delSel();return}
 {const d={ArrowUp:[0,-1],ArrowDown:[0,1],ArrowLeft:[-1,0],ArrowRight:[1,0]}[e.key];if(d&&sel&&isSelTool(tool)){e.preventDefault();moveSel(...d);return}}
 const m=keyTool(k);if(m&&!mod)setTool(m)});

/* ---------- input image ---------- */
function setSrc(im,name,sample,keep){
 srcIm=im;
 const iw=im.naturalWidth||im.width,ih=im.naturalHeight||im.height,s=Math.min(1,(S.raw?1024:512)/Math.max(iw,ih)),w=Math.max(1,Math.round(iw*s)),h=Math.max(1,Math.round(ih*s));
 srcCanvas.width=w;srcCanvas.height=h;const x=srcCanvas.getContext('2d',{willReadFrequently:true});x.imageSmoothingEnabled=!S.raw;x.imageSmoothingQuality='high';x.clearRect(0,0,w,h);
 /* 직접 푼 PNG가 있고 줄이지 않아도 되면 그 픽셀을 그대로 써요(반투명 칸 색이 안 바뀌어요). */
 const ex=!sample&&s===1&&srcPx&&srcPx.im===im?srcPx:null;
 if(ex){x.putImageData(new ImageData(new Uint8ClampedArray(ex.data),w,h),0,0);src={w,h,data:new Uint8ClampedArray(ex.data)}}
 else{x.drawImage(im,0,0,w,h);src={w,h,data:x.getImageData(0,0,w,h).data}}
 if(sample){srcPx=null;srcFile=null;srcInfo=null}
 srcName=name;isSample=sample;srcVer++;
 $('fname').textContent=(sample?'예시 이미지 (직접 그린 2등신 캐릭터) · ':name+' · 원본 ')+iw+'×'+ih+(!sample&&srcInfo?(srcInfo.transparent?' · 투명 배경':' · 불투명 배경'):'');
 if(!keep){dropFloat();sel=null;for(const n of SIZES){editsBy[n].clear();undoBy[n].length=0;rigBy[n]=null;lyBy[n]=newLy();protBy[n].clear()}redoSt=[];ly=lyBy[N];if(rectNext){ly.rect={...rectNext}}rectNext=null;R=null;if(typeof convEnd==='function')convEnd()}
 run();saveSoon();
}
/* 그림 부분(불투명)의 긴 변이 160픽셀 이하면 이미 도트 그림으로 봐요. 이런 그림을 다시 칸에 나눠 색을 고르면 선이 두꺼워지고 밝은 색이 빠져요. */
function looksDot(im){const w=im.naturalWidth||im.width,h=im.naturalHeight||im.height;if(Math.max(w,h)>320)return false;
 try{const c=document.createElement('canvas');c.width=w;c.height=h;const x=c.getContext('2d',{willReadFrequently:true});x.drawImage(im,0,0);const b=bbox(x.getImageData(0,0,w,h).data,w,h);return !!b&&Math.max(b.x1-b.x0,b.y1-b.y0)<=160}catch(e){return false}}
$('file').addEventListener('change',e=>{const f=e.target.files[0];e.target.value='';if(f)loadFile(f)});
document.addEventListener('dragover',e=>{e.preventDefault();document.body.classList.add('drag')});
document.addEventListener('dragleave',e=>{if(!e.relatedTarget)document.body.classList.remove('drag')});
document.addEventListener('drop',e=>{e.preventDefault();document.body.classList.remove('drag');loadFile(e.dataTransfer?.files?.[0])});
/* 글자를 입력하는 칸에 붙여넣을 때는 가로채지 않아요. */
window.addEventListener('paste',e=>{const t=e.target;if(t&&(t.isContentEditable||/^(INPUT|TEXTAREA|SELECT)$/.test(t.tagName)&&!(t.type==='file'||t.type==='range'||t.type==='checkbox')))return;const f=[...(e.clipboardData?.files||[])].find(f=>f.type.startsWith('image/'));if(f){e.preventDefault();loadFile(f)}});
function sampleImage(){
 const c=document.createElement('canvas');c.width=c.height=420;const x=c.getContext('2d');
 const g=x.createLinearGradient(0,0,0,420);g.addColorStop(0,'#eaf0f7');g.addColorStop(1,'#e1e8f0');x.fillStyle=g;x.fillRect(0,0,420,420);
 x.lineWidth=7;x.strokeStyle='#3a2416';x.lineJoin='round';
 const ell=(cx,cy,rx,ry,f,st,rot)=>{x.beginPath();x.ellipse(cx,cy,rx,ry,rot||0,0,Math.PI*2);if(f){x.fillStyle=f;x.fill()}if(st)x.stroke()};
 const rr=(x0,y0,w,h,r,f)=>{x.beginPath();x.roundRect(x0,y0,w,h,r);x.fillStyle=f;x.fill();x.stroke()};
 rr(158,316,38,62,10,'#3d4f91');rr(224,316,38,62,10,'#3d4f91');
 ell(176,384,22,12,'#5a3418',1);ell(244,384,22,12,'#5a3418',1);
 rr(86,250,34,64,14,'#ffd5b0');rr(300,250,34,64,14,'#ffd5b0');
 rr(86,246,34,36,12,'#49b3a6');rr(300,246,34,36,12,'#49b3a6');
 rr(150,232,120,96,18,'#49b3a6');
 x.beginPath();x.moveTo(210,50);x.quadraticCurveTo(204,28,218,12);x.stroke();
 ell(192,22,24,12,'#6cc24a',1,-.5);ell(242,16,24,12,'#6cc24a',1,.45);
 const hg=x.createRadialGradient(180,120,20,210,150,140);hg.addColorStop(0,'#ffe6cf');hg.addColorStop(1,'#ffcda0');
 ell(210,150,118,104,hg,0);
 x.save();x.beginPath();x.ellipse(210,150,118,104,0,0,Math.PI*2);x.clip();x.fillStyle='#8a5a35';ell(210,66,140,62,'#8a5a35');
 for(const bx of [128,172,216,260,300])ell(bx,108,28,20,'#8a5a35');x.restore();ell(210,150,118,104,null,1);
 ell(168,172,13,18,'#2a1a12');ell(252,172,13,18,'#2a1a12');ell(164,165,5,5,'#ffffff');ell(248,165,5,5,'#ffffff');
 ell(138,202,18,10,'rgba(255,120,150,.7)');ell(282,202,18,10,'rgba(255,120,150,.7)');
 x.beginPath();x.arc(210,200,13,.2*Math.PI,.8*Math.PI);x.lineWidth=6;x.stroke();
 const id=x.getImageData(0,0,420,420),d=id.data;let s=7;for(let i=0;i<d.length;i+=4){s=s*16807%2147483647;const n=(s%9)-4;d[i]+=n;d[i+1]+=n;d[i+2]+=n}x.putImageData(id,0,0);
 return c;
}
function loadSample(keep){setSrc(sampleImage(),'chibi',true,keep)}
$('sampleBtn').onclick=()=>{loadSample(false);toast('예시 이미지로 돌아왔어요')};

/* ---------- export ---------- */
function spriteJSON(){const pal=[],m=new Map(),rows=[];
 for(let y=0;y<N;y++){const r=[];for(let x=0;x<N;x++){const p=(y*N+x)*4;if(!fin[p+3]){r.push(-1);continue}const h=hex([fin[p],fin[p+1],fin[p+2]]);let j=m.get(h);if(j===undefined){j=pal.length;pal.push(h);m.set(h,j)}r.push(j)}rows.push(r)}
 return '{\n  "name": '+JSON.stringify(srcName)+',\n  "size": '+N+',\n  "origin": "top-left",\n  "palette": '+JSON.stringify(pal)+',\n  "pixels": [\n'+rows.map(r=>'    '+JSON.stringify(r)).join(',\n')+'\n  ]\n}\n';}
function rigJSON(){const r=ensureRig(),map=[];
 for(let y=0;y<N;y++){let s='';for(let x=0;x<N;x++)s+=op(fin,x,y)?String(R.pm[y*N+x]-1):'.';map.push(s)}
 const head={type:'chibi-2head',size:N,origin:'top-left',unit:N/32,parts:PARTS,drawOrder:ORDER,guides:{neck:r.neck,hip:r.hip,armL:r.armL,armR:r.armR,split:r.split,armTop:armRows(r)[0],armBottom:armRows(r)[1],ear:r.ear||0,earX:r.earX},follow:{earL:'head',earR:'head'},underArms:R.under.length,eyes:r.eyes.map(e=>e?[e.x,e.y]:null),eyeBoxes:R.eyes.map(b=>b?[b.x0,b.y0,b.x1,b.y1]:null),eyeRects:(r.eyeR||[]).map(rc=>rc?[rc.x0,rc.y0,rc.w,rc.h]:null),eyeLink:r.eyeLink!==false,mouth:r.mouth?[r.mouth.x,r.mouth.y]:null,mouthRect:r.mouthR?[r.mouthR.x0,r.mouthR.y0,r.mouthR.w,r.mouthR.h]:null,fx:FX};
 const anims=AN.map(a=>'    '+JSON.stringify(a.id)+': {"name": '+JSON.stringify(a.name)+', "loop": '+!!a.loop+', "frames": [\n'+a.frames.map(f=>'      '+JSON.stringify(f)).join(',\n')+'\n    ]}').join(',\n');
 const t=JSON.stringify(head,null,2);
 return t.slice(0,-2)+',\n  "partMap": [\n'+map.map(s=>'    "'+s+'"').join(',\n')+'\n  ],\n  "anims": {\n'+anims+'\n  }\n}\n';}
function pngCanvas(scale){const [cw,ch]=cwh(),t=document.createElement('canvas');t.width=cw;t.height=ch;t.getContext('2d').putImageData(new ImageData(cropFin(),cw,ch),0,0);if(scale===1)return t;const c=document.createElement('canvas');c.width=cw*scale;c.height=ch*scale;const x=c.getContext("2d");x.imageSmoothingEnabled=false;x.drawImage(t,0,0,cw*scale,ch*scale);return c}
let dlP=null;const getDL=()=>dlP||(dlP=(window.claude&&window.claude.use?window.claude.use('downloads'):Promise.resolve(null)).catch(()=>null));
/* 바로 내려받기: <a download> + blob 주소. 맨 바깥 창(파일로 열기·일반 사이트)에서는 이것만 씀. */
const topWin=(()=>{try{return window.top===window}catch(e){return false}})();
const asBlob=d=>d instanceof Blob?d:new Blob([d],{type:'application/json;charset=utf-8'});
let dlUrl=null;
function blobUrl(d){if(dlUrl)URL.revokeObjectURL(dlUrl);dlUrl=URL.createObjectURL(asBlob(d));return dlUrl}
function aDownload(name,data){const a=document.createElement('a');a.href=blobUrl(data);a.download=name;a.rel='noopener';a.hidden=true;document.body.appendChild(a);a.click();a.remove()}
async function offer(name,data,fallback){
 if(topWin){try{aDownload(name,data);toast('다운로드 시작: '+name);return}catch(e){}}
 const dl=await Promise.race([getDL(),new Promise(r=>setTimeout(()=>r(null),1500))]);
 if(dl){try{await dl.save({filename:name,data});toast('저장했어요: '+name);return}catch(err){const c=err&&err.code;if(c==='declined'){toast('저장을 취소했어요');return}if(c==='rate_limited'){toast('잠시 뒤 다시 눌러 주세요');return}}}
 /* 다른 페이지 안에 끼워진 화면: 내려받기가 막혔는지 알 수 없어서 한 번 시도하고, 받기 단추가 있는 창도 함께 띄움 */
 try{aDownload(name,data)}catch(e){}
 fallback(name,data);
}
function sheet(title,msg,body,copyText,dlName,dlData){$('ovT').textContent=title;$('ovP').textContent=msg;const b=$('ovBody');b.textContent='';b.appendChild(body);$('ovCopy').hidden=!copyText;$('ovCopy').onclick=()=>copy(copyText);const a=$('ovDl');if(dlName){a.href=blobUrl(dlData);a.download=dlName;a.hidden=false}else{a.hidden=true;a.removeAttribute('href')}$('ov').hidden=false;$('ovClose').focus()}
function showPng(c,name,blob){const im=new Image();im.src=c.toDataURL('image/png');im.alt=name;im.style.width=Math.min(480,c.width<=64?c.width*5:c.width)+'px';sheet(name,"'파일로 받기'가 안 되면 그림을 길게 누르거나 우클릭해서 저장하세요.",im,null,name,blob)}
function showJson(t,name){const ta=document.createElement('textarea');ta.readOnly=true;ta.value=t;sheet(name,"'파일로 받기'가 안 되면 아래 내용을 복사해서 .json 파일로 저장하세요.",ta,t,name,t)}
async function copy(t,name){try{await navigator.clipboard.writeText(t);toast('복사했어요')}catch(e){showJson(t,(name||'dots')+(/\.json$/.test(name||'')?'':'.json'))}}
const fileBase=()=>(srcName||'sprite').replace(/[^\w가-힣-]+/g,'_')+'_'+N;
const toBlob=c=>new Promise(r=>c.toBlob(r,'image/png'));
$('sv1').onclick=async()=>{const n=fileBase()+'.png';offer(n,await png1Blob(),(n,b)=>showPng(pngCanvas(1),n,b))};
$('sv10').onclick=async()=>{const k={32:10,64:5,128:4}[N]||4,c=pngCanvas(k),n=fileBase()+'_x'+k+'.png';offer(n,await toBlob(c),(n,b)=>showPng(c,n,b))};
$('svJ').onclick=()=>{const t=spriteJSON(),n=fileBase()+'.json';offer(n,t,()=>showJson(t,n))};
$('cpJ').onclick=()=>copy(spriteJSON(),fileBase()+'.json');
$('svR').onclick=()=>{const t=rigJSON(),n=fileBase()+'_rig.json';offer(n,t,()=>showJson(t,n))};
$('cpR').onclick=()=>copy(rigJSON(),fileBase()+'_rig.json');
$('ovClose').onclick=()=>{$('ov').hidden=true};
for(const o of document.querySelectorAll('.ov')){o.addEventListener('click',e=>{if(e.target===o||e.target.closest('[data-close]'))o.hidden=true})}
/* 내보내기 창 */
function openExport(){pause();ensureRig();$('saveN').textContent=`지금 크기 ${szL(N)} 기준으로 내보내요. 크기는 위쪽 줄에서 바꿔요.`;$('ex').hidden=false;drawSheet();$('ex').querySelector('[data-close]').focus()}
$('exportBtn').onclick=openExport;

let tt=0;function toast(m,ms){const t=$('toast');t.textContent=m;t.hidden=false;clearTimeout(tt);tt=setTimeout(()=>{t.hidden=true},ms||Math.max(2400,m.length*70))}
/* W = lcd 전체를 기기 픽셀로 잰 크기(그림은 lcdV에 보이는 부분만 그려요, view.js vwSync) */
const fit=()=>{const rc=lcd.getBoundingClientRect(),px=Math.max(64,Math.round(rc.width*(window.devicePixelRatio||1)));if(px!==W){W=px}render()};
const ro=new ResizeObserver(fit);ro.observe(lcd);
/* 보기 확대·축소: zoom 1 = 보기 창에 꼭 맞는 크기. 휠은 마우스 위치를 기준으로 확대·축소, Shift+휠은 그대로 스크롤. */
const vport=$('vport');let zoom=1;
/* 가장 크게: 칸 하나가 화면에서 32픽셀쯤 될 때까지(큰 캔버스는 16배보다 더 확대해요) */
const zMax=()=>Math.max(16,Math.ceil(32*N/fitPx()));
let vwRaf=0;vport.addEventListener('scroll',()=>{if(vwRaf)return;vwRaf=requestAnimationFrame(()=>{vwRaf=0;render()})},{passive:true});
const fitPx=()=>Math.max(120,Math.min(vport.clientWidth,vport.clientHeight)-26);
function setZoom(z,cx,cy){const old=lcd.getBoundingClientRect(),vr=vport.getBoundingClientRect();z=clamp(z,.25,zMax());
 const ax=cx==null?vr.left+vr.width/2:cx,ay=cy==null?vr.top+vr.height/2:cy,fx=(ax-old.left)/old.width,fy=(ay-old.top)/old.height;
 zoom=z;const sz=Math.round(fitPx()*zoom);lcd.style.width=lcd.style.height=sz+'px';$('zV').textContent=Math.round(zoom*100)+'%';
 const nw=lcd.getBoundingClientRect();vport.scrollLeft+=nw.left+fx*nw.width-ax;vport.scrollTop+=nw.top+fy*nw.height-ay;fit()}
vport.addEventListener('wheel',e=>{if(e.shiftKey)return;e.preventDefault();setZoom(zoom*Math.pow(1.0015,-e.deltaY),e.clientX,e.clientY)},{passive:false});
$('zIn').onclick=()=>setZoom(zoom*1.25);$('zOut').onclick=()=>setZoom(zoom/1.25);$('zFit').onclick=()=>{setZoom(1);vport.scrollTo(0,0)};
new ResizeObserver(()=>setZoom(zoom)).observe(vport);


/* 두 손가락: 끌어서 화면 옮기기, 벌리거나 오므려 확대·축소. 두 번째 손가락이 닿으면 첫 손가락으로 시작한 그리기는 취소해요. */
const touches=new Map();let pinch=null,pinchHold=false;
function cancelStroke(){
 if(drawing||shape){drawing=false;shape=null;undoEdit();redoSt.pop()}
 if(selDrag){if(selDrag.kind==='move'&&flt){undoEdit();redoSt.pop()}else sel=selDrag.base;selDrag=null}
 if(apS){const S=apS;apS=null;if(S.t!=='sel'&&S.t!=='lasso'&&S.t!=='wand'||S.move){undoAnim();aRedo.pop()}}
 const ap=(dragA&&dragA.pushed)||(dragR&&dragR.pushed)||(dragJ&&dragJ.pushed);paintA=null;dragA=null;dragR=null;dragJ=null;if(ap){undoAnim();aRedo.pop()}
 rdStroke=null;grDrag=null;if(smStroke){smStroke=null;undoEdit();redoSt.pop()}gCand=null;dragG=null;dragE=null;render()}
const tmid=()=>{const [a,b]=[...touches.values()];return{x:(a.x+b.x)/2,y:(a.y+b.y)/2,d:Math.hypot(a.x-b.x,a.y-b.y)||1}};
window.addEventListener('pointerdown',e=>{if(e.pointerType!=='touch'||!vport.contains(e.target))return;touches.set(e.pointerId,{x:e.clientX,y:e.clientY});
 if(touches.size===2){cancelStroke();hideSelMenu();endPan();const m=tmid();pinch={...m,z:zoom};pinchHold=true;e.stopPropagation();e.preventDefault()}else if(touches.size>2||pinchHold){e.stopPropagation();e.preventDefault()}},true);
window.addEventListener('pointermove',e=>{if(!touches.has(e.pointerId))return;touches.set(e.pointerId,{x:e.clientX,y:e.clientY});if(!pinchHold)return;e.stopPropagation();
 if(pinch&&touches.size>=2){const m=tmid();setZoom(pinch.z*m.d/pinch.d,m.x,m.y);vport.scrollLeft+=pinch.x-m.x;vport.scrollTop+=pinch.y-m.y;pinch.x=m.x;pinch.y=m.y}},true);
const touchEnd=e=>{if(!touches.has(e.pointerId))return;touches.delete(e.pointerId);if(pinchHold){e.stopPropagation();if(touches.size<2)pinch=null;if(!touches.size)pinchHold=false}};
window.addEventListener('pointerup',touchEnd,true);window.addEventListener('pointercancel',touchEnd,true);

/* 색 칸 옆 스포이드 버튼: 한 번 찍으면 쓰던 도구로 돌아가요 */
let pickBack=null,aPickBack=null;
$('pickBtn').onclick=()=>{if(mode==='anim'){if(aTool==='pick')setATool(aPickBack||'pen');else{aPickBack=aTool;setATool('pick')}}
 else{if(mode!=='convert')setMode('convert');if(tool==='pick')setTool(pickBack||'pen');else{pickBack=tool;setTool('pick')}}syncPickBtn()};
function syncPickBtn(){const b=$('pickBtn');if(b)b.setAttribute('aria-pressed',String(mode==='anim'?aTool==='pick':mode==='convert'&&tool==='pick'))}
new MutationObserver(syncPickBtn).observe(document.body,{attributes:true,attributeFilter:['data-tool','data-mode','class']});syncPickBtn();
