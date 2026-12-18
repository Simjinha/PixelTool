/* ---------- 색상만 정리 · 좌우 비교 · 버전 보관 · 부분 보호 · 고립 픽셀 검사 ----------
   모두 '형태 보존'이 먼저예요: 칸 자리·투명도는 바꾸지 않고, 보호한 칸은 자동 처리에서 빼요.
   강조·분할선·보호 표시는 화면에만 그려지고 저장(fin)에는 들어가지 않아요. */
const isProt=i=>protBy[N].has(i);

/* ===== 부분 보호 ===== */
function protSet(M,on){const P=protBy[N];let n=0;for(let i=0;i<N*N;i++){if(!M[i])continue;if(on){if(!P.has(i)){P.set(i,Array.from(base.subarray(i*4,i*4+4)));n++}}else if(P.delete(i))n++}
 protInfo();render();saveSoon();return n}
function protInfo(){const n=protBy[N].size,el=$('protInfo');if(el)el.textContent=n?`보호한 칸 ${n}개 (변환 다시 하기·색상 정리·색 조정·팔레트 합치기·색 줄이기·색 바꾸기·어둡게/밝게·고립 점 지우기에서 그대로 둬요) `:'';
 if(el&&n&&!el.querySelector('button')){const b=document.createElement('button');b.type='button';b.className='sb';b.textContent='보호 모두 풀기';b.onclick=()=>{protBy[N].clear();protInfo();render();saveSoon();toast('보호를 모두 풀었어요')};el.appendChild(b)}}
function protNote(n){const c=protBy[N].size;if(c&&n!==N)toast(`보호한 ${c}칸은 ${N}×${N}에만 있어요. ${n}×${n}에서는 보호가 적용되지 않아요(크기마다 따로예요)`,5000)}
SEL_ACTS.protect=()=>{if(!sel)return;dropFloat();const n=protSet(fullMask(sel),true);toast(n?`${n}칸을 보호했어요. 자동 정리에서 이 칸은 그대로 둬요(손으로 그리는 건 돼요)`:'이미 보호한 칸이에요')};
SEL_ACTS.unprotect=()=>{if(!sel)return;dropFloat();const n=protSet(fullMask(sel),false);toast(n?`${n}칸 보호를 풀었어요`:'보호한 칸이 없어요')};

/* ===== 색상만 정리 =====
   지금 해상도에서 고른 레이어의 RGB만 바꿔요(선택이 있으면 그 안만). 완전 투명 칸·보호 칸은 빼고, 알파는 그대로.
   많이 쓴 색부터 대표색으로 삼고(같은 수면 색 값이 작은 쪽), 대표와 OKLab 거리 강도/100 안의 색을 가장 가까운 대표로 바꿔요. 강도 0 = 변화 없음. */
function tidyColors(A,M,str){const cnt=new Map(),ok=i=>A[i*4+3]&&(!M||M[i])&&!isProt(i);
 for(let i=0;i<N*N;i++){if(!ok(i))continue;const q=i*4,k=A[q]<<16|A[q+1]<<8|A[q+2];cnt.set(k,(cnt.get(k)||0)+1)}
 const cs=[...cnt].sort((a,b)=>b[1]-a[1]||a[0]-b[0]).map(([k])=>({k,L:lab([k>>16&255,k>>8&255,k&255])})),th=(str/100)**2,reps=[],to=new Map();
 if(str>0)for(const c of cs){let best=null,bd=Infinity;for(const r of reps){const d=dist(c.L,r.L);if(d<=th&&d<bd){bd=d;best=r}}if(best)to.set(c.k,best.k);else reps.push(c)}
 const B=new Uint8ClampedArray(A),ch=new Uint8Array(N*N);let n=0;
 for(let i=0;i<N*N;i++){if(!ok(i))continue;const q=i*4,t=to.get(A[q]<<16|A[q+1]<<8|A[q+2]);if(t===undefined)continue;B[q]=t>>16&255;B[q+1]=t>>8&255;B[q+2]=t&255;ch[i]=1;n++}
 return{B,ch,n,from:cs.length,to:str>0?reps.length:cs.length}}
let ct=null;/* {l,A,M,fin0,r,m0} */
/* 레이어 칸 지도를 통째로 기억했다가 되돌려요. 칸별로 다시 써 넣으면 바탕에 '손본 칸'이 남아 변환을 다시 해도 안 바뀌어요. */
const lyMapGet=l=>l?new Map(l.d):new Map(edits);
function lyMapSet(l,m){if(l)l.d=new Map(m);else edits=editsBy[N]=new Map(m)}
function openTidy(){if(mode!=='convert')setMode('convert');dropFloat();hideSelMenu();if(!$('adj').hidden)adjCancel();if(!$('iso').hidden)$('iso').hidden=true;
 const l=actL();ct={l,A:layerArr(l),M:sel?fullMask(sel):null,fin0:fin.slice(),r:null,m0:lyMapGet(l)};
 $('ctTarget').textContent=(sel?`고른 곳 ${selCount()}칸`:'전체')+' · '+(l?l.name:'바탕')+(protBy[N].size?` · 보호 ${protBy[N].size}칸 제외`:'');
 $('ct').hidden=false;ctPreview()}
function ctPreview(){if(!ct)return;const str=+$('ctStr').value;$('ctStrV').textContent=str?String(str):'0 (변화 없음)';
 ct.r=tidyColors(ct.A,ct.M,str);lyMapSet(ct.l,ct.m0);writeLayer(ct.l,ct.r.B,ct.A);lyKey='';commit();
 $('ctOut').textContent=`색 ${ct.r.from}개 → ${ct.r.to}개 · 바뀌는 칸 ${ct.r.n}개`;$('ctOk').disabled=!ct.r.n}
function ctClose(apply){if(!ct)return;const c=ct;ct=null;$('ct').hidden=true;
 lyMapSet(c.l,c.m0);
 if(apply&&c.r&&c.r.n){uLabel='색상만 정리';pushUndo(true);writeLayer(c.l,c.r.B,c.A);cmpPrev={px:c.fin0,n:N,lb:'정리 직전'};toast(`색상을 정리했어요 (색 ${c.r.from}→${c.r.to}개, ${c.r.n}칸). 되돌리기로 돌아갈 수 있어요`)}
 lyKey='';commit();saveSoon()}
$('ctStr').addEventListener('input',ctPreview);$('ctHi').addEventListener('change',()=>render());
$('ctOk').onclick=()=>ctClose(true);$('ctCancel').onclick=()=>ctClose(false);
$('ct').addEventListener('click',e=>{if(e.target===$('ct')||e.target.closest('[data-close]')){e.stopPropagation();ctClose(false)}},true);
$('openTidy').onclick=openTidy;SEL_ACTS.tidy=openTidy;

/* ===== 고립 픽셀 검사 ===== */
let iso=null;/* {c:[칸 번호], k:지금 후보} */
function isoScan(){const c=[],a=(x,y)=>x>=0&&y>=0&&x<N&&y<N&&fin[(y*N+x)*4+3]>0;
 for(let y=0;y<N;y++)for(let x=0;x<N;x++){if(!a(x,y))continue;let nb=false;for(let dy=-1;dy<=1&&!nb;dy++)for(let dx=-1;dx<=1;dx++)if((dx||dy)&&a(x+dx,y+dy)){nb=true;break}if(!nb)c.push(y*N+x)}return c}
function openIso(){if(mode!=='convert')setMode('convert');dropFloat();hideSelMenu();if(ct)ctClose(false);iso={c:isoScan(),k:0};$('iso').hidden=false;isoSync(true)}
function isoSync(go){if(!iso)return;const n=iso.c.length,p=iso.c.filter(isProt).length;iso.k=n?clamp(iso.k,0,n-1):0;
 $('isoOut').textContent=n?`후보 ${n}개`+(p?` (보호한 칸 ${p}개는 지우지 않아요)`:''):'혼자 떨어진 점이 없어요';
 $('isoPos').textContent=n?`${iso.k+1} / ${n}`+(()=>{const i=iso.c[iso.k];return ` · (${i%N}, ${(i/N)|0})`})():'';
 for(const id of ['isoPrev','isoNext'])$(id).disabled=n<2;$('isoDel').disabled=!n||isProt(iso.c[iso.k]);$('isoDel').textContent=n&&isProt(iso.c[iso.k])?'보호한 칸이에요':'이 점 지우기';
 if(go&&n)isoShow(iso.c[iso.k]);render()}
/* 후보가 화면 밖이면 그 자리로 화면을 옮겨요 */
function isoShow(i){const rc=lcd.getBoundingClientRect(),vr=vport.getBoundingClientRect(),x=rc.left+(i%N+.5)/N*rc.width,y=rc.top+(((i/N)|0)+.5)/N*rc.height;
 if(x<vr.left+20||x>vr.right-20)vport.scrollLeft+=x-(vr.left+vr.width/2);if(y<vr.top+20||y>vr.bottom-20)vport.scrollTop+=y-(vr.top+vr.height/2)}
function isoDel(){if(!iso||!iso.c.length)return;const i=iso.c[iso.k];if(isProt(i)){toast('보호한 칸이라 지우지 않아요');return}
 const f0=fin.slice();uLabel='고립 점 지우기';pushUndo(true);let skip=0;
 if(ly.bv&&layerArr(null)[i*4+3]){if(ly.bl)skip++;else edits.set(i,[0,0,0,0])}
 for(const l of ly.L){if(l.auto||!l.vis||!l.d.has(i))continue;if(l.lock)skip++;else l.d.delete(i)}
 lyKey='';commit();cmpPrev={px:f0,n:N,lb:'지우기 직전'};if(fin[i*4+3]){toast(skip?'투명 칸 잠금이 켜진 레이어라 지우지 못했어요':'이 점은 외곽선 레이어라 지우지 못했어요');undoEdit();redoSt.pop();return}
 iso.c=isoScan();isoSync(true);saveSoon();toast('지웠어요. 되돌리기로 살릴 수 있어요')}
$('isoPrev').onclick=()=>{if(!iso)return;iso.k=(iso.k-1+iso.c.length)%iso.c.length;isoSync(true)};
$('isoNext').onclick=()=>{if(!iso)return;iso.k=(iso.k+1)%iso.c.length;isoSync(true)};
$('isoDel').onclick=isoDel;$('isoRe').onclick=()=>{if(!iso)return;iso.c=isoScan();isoSync(true)};
new MutationObserver(()=>{if($('iso').hidden&&iso){iso=null;render()}}).observe($('iso'),{attributes:true,attributeFilter:['hidden']});
$('openIso').onclick=openIso;

/* ===== 좌우 비교 =====
   왼쪽 = 기준(불러온 원본 · 적용 직전 · 버전), 오른쪽 = 지금. 한 캔버스라 확대·이동은 늘 같아요.
   비교 중 캔버스를 끌면 분할선만 움직이고 그리기는 막혀요. 끝내면 시작 때의 배율·위치로 돌아가요. */
let cmp=null,cmpDrag=false;/* {ref:'src'|'prev'|'v:<id>',x,z,sl,st} */
function cmpRefPx(){if(!cmp)return null;if(cmp.ref==='prev')return cmpPrev;if(cmp.ref.startsWith('v:')){const v=vers.find(v=>'v:'+v.id===cmp.ref);return v?{px:v.px,n:v.N,lb:v.name}:null}return null}
function cmpStart(ref){if(mode!=='convert')setMode('convert');if(!cmp)cmp={x:.5,z:zoom,sl:vport.scrollLeft,st:vport.scrollTop};
 cmp.ref=ref||(src&&!isSample||!cmpPrev?'src':'prev');if(view.orig){view.orig=false;$('bThird').setAttribute('aria-pressed','false')}cmpSync();render()}
function cmpEnd(){if(!cmp)return;const c=cmp;cmp=null;cmpDrag=false;cmpSync();setZoom(c.z);vport.scrollLeft=c.sl;vport.scrollTop=c.st;render()}
function cmpSync(){$('cmpBar').hidden=!cmp;$('bCmp').setAttribute('aria-pressed',String(!!cmp));if(!cmp)return;
 for(const b of $('cmpRef').children){b.setAttribute('aria-pressed',String(b.dataset.v===cmp.ref));b.disabled=b.dataset.v==='src'?!src:!cmpPrev}
 const sv=$('cmpVer');sv.textContent='';const o0=document.createElement('option');o0.value='';o0.textContent=vers.length?'버전과 비교…':'저장한 버전 없음';sv.appendChild(o0);
 for(const v of vers){const o=document.createElement('option');o.value='v:'+v.id;o.textContent=`${v.name} (${v.N}×${v.N} · ${v.colors}색)`;sv.appendChild(o)}sv.value=cmp.ref.startsWith('v:')?cmp.ref:'';sv.disabled=!vers.length;
 const r=cmpRefPx();$('cmpNote').textContent=cmp.ref==='src'?(isSample?'예시 이미지(원본)':'')+' 변환 때와 같은 배율·여백으로 맞춰 보여요':!r?'':r.n!==N?`이 기준은 ${r.n}×${r.n}이라 지금 크기(${N})와 맞지 않아요`:'캔버스를 끌어 분할선을 옮겨요'}
function drawCmp(lx,cell,lw,B){if(!cmp||mode!=='convert')return;const sx=Math.round(cmp.x*W);
 lx.save();lx.beginPath();lx.rect(0,0,sx,W);lx.clip();
 for(let y=0;y<N;y++)for(let x=0;x<N;x++){const c=cell(x,y);if(c[0]>sx)break;lx.fillStyle=(x+y)&1?B.b:B.a;lx.fillRect(...c)}
 if(cmp.ref==='src'&&src){const f=W/N;lx.imageSmoothingEnabled=!S.raw;
  if(convXf){const {bb,k,ox,oy}=convXf;lx.drawImage(srcCanvas,(ox-bb.x0/k)*f,(oy-bb.y0/k)*f,src.w/k*f,src.h/k*f)}
  else{const s=Math.min(W/src.w,W/src.h);lx.drawImage(srcCanvas,(W-src.w*s)/2,(W-src.h*s)/2,src.w*s,src.h*s)}}
 else{const r=cmpRefPx();if(r&&r.n===N){const P=r.px;for(let i=0;i<N*N;i++){const p=i*4;if(!P[p+3])continue;lx.fillStyle=`rgba(${P[p]},${P[p+1]},${P[p+2]},${P[p+3]/255})`;lx.fillRect(...cell(i%N,(i/N)|0))}}}
 lx.restore();
 lx.fillStyle='#ffffff';lx.fillRect(sx-2*lw,0,4*lw,W);lx.fillStyle='#d4145a';lx.fillRect(sx-lw,0,2*lw,W);
 lx.beginPath();lx.arc(sx,W/2,9*lw,0,Math.PI*2);lx.fillStyle='#d4145a';lx.fill();lx.lineWidth=2*lw;lx.strokeStyle='#fff';lx.stroke();
 const tag=(t,x,al)=>{lx.font=`600 ${12*lw}px sans-serif`;const w=lx.measureText(t).width+10*lw;const X=clamp(al==='r'?x-w-6*lw:x+6*lw,2*lw,W-w-2*lw);lx.fillStyle='rgba(20,16,26,.75)';lx.fillRect(X,6*lw,w,18*lw);lx.fillStyle='#fff';lx.fillText(t,X+5*lw,19*lw)};
 const r=cmpRefPx();tag(cmp.ref==='src'?'불러온 원본':r?r.lb:'',sx,'r');tag('지금',sx,'l')}
const cmpAt=e=>{const rc=lcd.getBoundingClientRect();cmp.x=clamp((e.clientX-rc.left)/rc.width,0,1);render()};
$('bCmp').onclick=()=>cmp?cmpEnd():cmpStart();$('cmpOff').onclick=cmpEnd;
$('cmpRef').addEventListener('click',e=>{const b=e.target.closest('button');if(b&&!b.disabled){cmp.ref=b.dataset.v;cmpSync();render()}});
$('cmpVer').addEventListener('change',()=>{const v=$('cmpVer').value;if(v){cmp.ref=v;cmpSync();render()}});
document.addEventListener('keydown',e=>{if(e.key==='Escape'&&cmp&&!e.target.closest?.('input,textarea,select')){cmpEnd()}});

/* 캔버스 누르기: 비교 중이면 분할선, 정리·검사 창이 열려 있으면 그리기를 막아요(화면 옮기기·확대는 돼요). */
lcd.addEventListener('pointerdown',e=>{if(e.button===1||spaceDown||mode!=='convert')return;
 if(cmp){if(tool==='view')return;e.stopImmediatePropagation();e.preventDefault();cmpDrag=true;try{lcd.setPointerCapture(e.pointerId)}catch(err){}cmpAt(e);return}
 if(!$('ct').hidden||!$('iso').hidden){e.stopImmediatePropagation();toast(!$('ct').hidden?'색상 정리 창을 닫으면 다시 그릴 수 있어요':'검사 창을 닫으면 다시 그릴 수 있어요')}},true);
lcd.addEventListener('pointermove',e=>{if(cmpDrag&&cmp){e.stopImmediatePropagation();cmpAt(e)}},true);
for(const ev of ['pointerup','pointercancel'])lcd.addEventListener(ev,e=>{if(cmpDrag){cmpDrag=false;e.stopImmediatePropagation()}},true);

/* 화면에만 그리는 표시: 보호 칸(청록 모서리), 색상 정리로 바뀌는 칸(분홍), 고립 점 후보(고리) */
function drawFxOver(lx,cell,lw){if(mode!=='convert'||view.orig)return;
 const P=protBy[N];if(P.size){lx.fillStyle='rgba(0,170,160,.75)';for(const i of P.keys()){if(i>=N*N)continue;const [x,y,w]=cell(i%N,(i/N)|0),t=Math.max(3*lw,w*.45);lx.beginPath();lx.moveTo(x,y);lx.lineTo(x+t,y);lx.lineTo(x,y+t);lx.closePath();lx.fill()}}
 if(ct&&ct.r&&$('ctHi').checked){lx.fillStyle='rgba(212,20,90,.5)';const C=ct.r.ch;for(let i=0;i<N*N;i++)if(C[i])lx.fillRect(...cell(i%N,(i/N)|0))}
 if(iso&&iso.c.length){iso.c.forEach((i,k)=>{const [x,y,w,h]=cell(i%N,(i/N)|0),on=k===iso.k,pad=on?4*lw:2*lw;lx.lineWidth=(on?3:1.5)*lw;lx.strokeStyle='#ffffff';lx.strokeRect(x-pad-lw,y-pad-lw,w+2*pad+2*lw,h+2*pad+2*lw);lx.strokeStyle=isProt(i)?'#00aaa0':'#d4145a';lx.strokeRect(x-pad,y-pad,w+2*pad,h+2*pad);
  if(on){lx.lineWidth=lw;lx.beginPath();lx.moveTo(x+w/2,0);lx.lineTo(x+w/2,y-pad);lx.moveTo(x+w/2,y+h+pad);lx.lineTo(x+w/2,W);lx.moveTo(0,y+h/2);lx.lineTo(x-pad,y+h/2);lx.moveTo(x+w+pad,y+h/2);lx.lineTo(W,y+h/2);lx.stroke()}})}}

/* ===== 버전 보관 =====
   버전 = 이름 · 썸네일 · 해상도 · 색 수 · 변환 설정 · 손본 칸 · 레이어 · 보호 칸 · 그림 픽셀. 작업과 함께 저장돼요.
   보기(비교)는 지금 그림을 안 바꾸고, 복원은 되돌리기 한 번으로 취소돼요. 저장할 때·복원할 때 모두 깊은 복사라 서로 덮어쓰지 않아요. */
const srcKeyNow=()=>isSample?'sample':srcFile?`${srcFile.name||srcName}|${srcFile.size}`:'name:'+srcName;
const serVer=v=>({...v,px:new Uint8ClampedArray(v.px)});
const deVer=v=>{try{if(!v||!v.id||!SIZES.includes(v.N)||!v.px||v.px.length!==v.N*v.N*4)return null;return{...v,S:{...DEF,...v.S},px:new Uint8ClampedArray(v.px)}}catch(e){return null}};
const verSum=s=>s.raw?(s.exact?'그대로 열기':'이미 도트'):`${s.pal==='auto'?s.k+'색':s.pal==='none'?'줄이지 않음':s.pal} · 채도 ${s.sat} · 대비 ${s.con} · 밝기 ${s.bri}`;
function verMake(name){dropFloat();const th=(()=>{try{const c=document.createElement('canvas');c.width=c.height=N;c.getContext('2d').putImageData(new ImageData(new Uint8ClampedArray(fin),N,N),0,0);return c.toDataURL('image/png')}catch(e){return ''}})();
 return{id:'v'+Date.now().toString(36)+Math.random().toString(36).slice(2,5),name,t:Date.now(),N,colors:rgbCount(fin),S:{...S},e:[...edits].map(([i,c])=>[i,[...c]]),l:clone(serLy(ly)),p:[...protBy[N]].map(([i,c])=>[i,[...c]]),px:new Uint8ClampedArray(fin),thumb:th,srcKey:srcKeyNow()}}
function verAdd(v){vers.push(v);renderVers();if(cmp)cmpSync();saveNow()}
$('verSave').onclick=()=>{if(convSess)convApply(true);const v=verMake(`버전 ${vers.length+1}`);verAdd(v);toast(`'${v.name}'을 저장했어요 (${v.N}×${v.N} · ${v.colors}색)`)};
/* 2절의 세 설정: 지금 손본 칸·레이어는 그대로 두고 변환 설정만 바꿔 각각 버전으로 남긴 뒤, 원래 설정으로 돌아와요. */
$('verTri').onclick=()=>{if(S.raw){toast("'이미 도트 그림'일 때는 색 줄이기·보정을 쓰지 않아서 만들 수 없어요");return}if(convSess)convApply(true);const s0={...S};
 for(const [nm,k] of [['기존 기본값','legacy'],['색 수만 늘리기','more'],['보정 끔','off']]){S={...s0,...PRESETS[k]};run();vers.push(verMake(`${nm} (${verSum(S)})`))}
 S=s0;run();syncUI();renderVers();if(cmp)cmpSync();saveNow();toast('세 가지 설정을 버전으로 저장했어요. 비교에서 골라 봐요')};
function verRestore(v){if(v.srcKey!==srcKeyNow()){toast('다른 원본 이미지로 만든 버전이라 복원할 수 없어요. 비교로만 볼 수 있어요',5000);return}
 if(convSess)convApply(true);if(ct)ctClose(false);if(v.N!==N)setN(v.N);dropFloat();sel=null;
 const f0=fin.slice();redoSt.length=0;undoSt.push({all:true,e:new Map(edits),ly:lyClone(ly),conv:{...S},pr:new Map(protBy[N]),lb:'버전 복원: '+v.name,t:Date.now()});if(undoSt.length>80)undoSt.shift();
 edits=editsBy[N]=new Map(v.e.map(([i,c])=>[i,[...c]]));ly=lyBy[N]=deLy(clone(v.l));protBy[N]=new Map(v.p.map(([i,c])=>[i,[...c]]));
 cmpPrev={px:f0,n:N,lb:'복원 직전'};applyConvS({...v.S});lyKey='';commit();protInfo();syncUndo();saveSoon();toast(`'${v.name}'으로 돌아왔어요. 되돌리기로 취소할 수 있어요`)}
function renderVers(){const ul=$('verList');if(!ul)return;ul.textContent='';$('verN').textContent=vers.length?vers.length+'개':'';
 for(const v of [...vers].reverse()){const li=document.createElement('li'),im=document.createElement('img');im.alt='';if(v.thumb)im.src=v.thumb;
  const nm=document.createElement('input');nm.className='txt';nm.value=v.name;nm.maxLength=60;nm.setAttribute('aria-label','버전 이름');nm.addEventListener('keydown',e=>{e.stopPropagation();if(e.key==='Enter')nm.blur()});nm.addEventListener('change',()=>{v.name=nm.value.trim()||v.name;nm.value=v.name;if(cmp)cmpSync();saveSoon()});
  const meta=document.createElement('small');meta.className='note';meta.textContent=`${v.N}×${v.N} · ${v.colors}색 · ${verSum(v.S)}`+(v.srcKey!==srcKeyNow()?' · 다른 원본':'');
  const row=document.createElement('div');row.className='row';
  const bt=(t,fn)=>{const b=document.createElement('button');b.type='button';b.className='sb';b.textContent=t;b.onclick=fn;row.appendChild(b);return b};
  bt('비교',()=>cmpStart('v:'+v.id));bt('복원',()=>verRestore(v));
  const del=bt('삭제',()=>{if(del.dataset.sure){vers=vers.filter(x=>x!==v);if(cmp&&cmp.ref==='v:'+v.id)cmp.ref='src';renderVers();if(cmp){cmpSync();render()}saveNow();toast('버전을 지웠어요')}else{del.dataset.sure='1';del.textContent='정말 삭제';setTimeout(()=>{if(del.isConnected){delete del.dataset.sure;del.textContent='삭제'}},3000)}});
  const mid=document.createElement('div');mid.append(nm,meta);li.append(im,mid,row);ul.appendChild(li)}}
/* 작업을 열거나 크기를 바꾸면(변환이 다시 돌면) 목록·보호 표시를 새로. 목록은 바뀐 게 있을 때만 다시 그려요. */
let verKey='';
function fxSync(){protInfo();const k=N+'|'+srcKeyNow()+'|'+vers.map(v=>v.id+v.name).join();if(k!==verKey){verKey=k;renderVers()}if(cmp)cmpSync()}
