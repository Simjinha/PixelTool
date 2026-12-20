/* ---------- controls ---------- */
/* 외곽선 색 미리보기: 그림에서 많이 쓴 색 6개와 그 옆에 둘러질 외곽선 색 */
function olPreview(){const pv=$('olPrev');if(!pv)return;pv.textContent='';if(S.olTone!=='shade'||!base||!base.length)return;const cnt=new Map();
 for(let i=0;i<base.length;i+=4){if(!base[i+3])continue;const k=base[i]<<16|base[i+1]<<8|base[i+2];cnt.set(k,(cnt.get(k)||0)+1)}
 const cols=[...cnt].sort((a,b)=>b[1]-a[1]).slice(0,6).map(e=>[e[0]>>16&255,e[0]>>8&255,e[0]&255]);if(!cols.length)return;
 for(const [t,f] of [['그림',c=>c],['외곽선',shadeOf]]){const row=document.createElement('div');row.className='tprow';const s=document.createElement('span');s.textContent=t;row.appendChild(s);for(const c of cols){const i=document.createElement('i');i.style.background=hex(f(c));row.appendChild(i)}pv.appendChild(row)}}
function syncUI(){
 for(const el of document.querySelectorAll('[data-k]')){const k=el.dataset.k;
  if(el.classList.contains('seg'))for(const b of el.children)b.setAttribute('aria-pressed',String(b.dataset.v===S[k]));
  else if(el.type==='checkbox')el.checked=!!S[k];else el.value=S[k]}
 $('tolV').textContent=S.tol;showMerge();$('darkBoostV').textContent=S.darkBoost?S.darkBoost+'%':'끔';$('padV').textContent=padN()+'칸';$('thrV').textContent=S.thr+'%';$('kV').textContent=S.k+'색';
 const sg=v=>(v>0?'+':'')+v;$('satV').textContent=sg(S.sat);$('conV').textContent=sg(S.con);$('briV').textContent=sg(S.bri);
 document.body.classList.toggle('raw',!!S.raw);document.body.classList.toggle('rawfx',!!(S.raw&&S.rawFx));$('rawFxHint').textContent=S.rawFx?'팔레트·색 수·채도·대비·밝기를 도트에도 적용해요. 칸 색 고르기·채우는 기준·선 잇기는 그림이 칸보다 커서 줄일 때 쓰여요.'+(S.exact?' 1:1 그대로 열기 대신 배경 지우기·여백·정렬도 거쳐요.':''):'';$('kRow').hidden=S.pal!=='auto';$('olWrap').hidden=S.olAuto;$('olOneRow').hidden=S.olTone==='shade';$('olShadeBox').hidden=S.olTone!=='shade';$('olDarkV').textContent=(S.olDark||4)+'단계';$('olSatV').textContent=(S.olSat??50)+'%';olPreview();for(const el of document.querySelectorAll('.olx'))el.hidden=S.outline==='none';$('olToneHint').textContent=S.olTone==='shade'?'닿은 칸의 색을 어둡게 해서 써요. 머리는 짙은 갈색, 옷은 짙은 파랑처럼 부분마다 선 색이 달라져 부드러워 보여요. 아래에서 어둡기·채도·색조를 고르고, 맨 아래 줄에서 결과 색을 미리 봐요.':'외곽선을 한 색으로 둘러요.';$('methodHint').textContent=HINTS[S.method];for(const el of document.querySelectorAll('.lfx'))el.hidden=S.method!=='edge';
 if(typeof syncFlow==='function')syncFlow();
}
for(const el of document.querySelectorAll('[data-k]')){const k=el.dataset.k;
 /* 변환 설정을 바꾸면 '변환 미리보기'가 시작돼요(convTouch: 바꾸기 전 설정을 기억). 적용·취소는 flow.js. */
 if(el.classList.contains('seg'))el.addEventListener('click',e=>{const b=e.target.closest('button');if(!b)return;convTouch();S[k]=b.dataset.v;syncUI();schedule()});
 else el.addEventListener('input',()=>{convTouch();S[k]=el.type==='checkbox'?el.checked:el.type==='range'?+el.value:el.value;syncUI();schedule()});
}
$('raw').addEventListener('change',()=>{if(!$('raw').checked)S.exact=false;if(srcIm)setSrc(srcIm,srcName,isSample,true)});
/* 보정 초기화: 출력 크기와 그린 칸·레이어는 그대로, 변환 설정만 처음으로(미리보기로 시작해 적용·취소할 수 있어요). */
$('resetSet').onclick=()=>{convTouch();S={...DEF,raw:S.raw,exact:S.exact,bg:S.bg};syncUI();schedule();toast('변환 설정을 처음으로 돌렸어요. 적용 또는 취소를 눌러요')};
const THIRD={convert:'원본',rig:'부위',anim:'겹쳐'};let editMode=mode;
/* 작업 공간: 그리기(convert) · 골격(rig) · 애니메이션(anim). 내보내기와 작업 목록은 창으로 열어요. */
function setMode(m){
 if(!['convert','rig','anim'].includes(m))m='anim';
 mode=m;editMode=m;document.body.dataset.mode=m;ls.set('dot32:step',m);pending=null;dragA=null;
 document.body.dataset.tool=m==='anim'?aTool:m==='convert'?tool:'';
 for(const b of document.querySelectorAll('.sp[data-mode]'))b.setAttribute('aria-pressed',String(b.dataset.mode===m));
 $('bThirdT').textContent=THIRD[m]||'';$('bThird').setAttribute('aria-pressed',String(m==='rig'?view.parts:m==='anim'?view.onion:view.orig));
 $('bThird').title={convert:'원본 그림 겹쳐 보기',rig:'부위 색 보기',anim:'앞 장 겹쳐 보기(어니언 스킨)'}[m];
 hideSelMenu();if(m!=='convert'){dropFloat();swapHover=null}
 syncCtx();syncUndo();
 if(m==='anim'){pause();refreshAnim()}else{renderAnimSeg();render();drawStage()}
}
for(const b of document.querySelectorAll('.sp[data-mode]'))b.onclick=()=>setMode(b.dataset.mode);
/* 오른쪽 패널 탭: 고른 탭은 브라우저에 기억해요. */
const tabSel={c:'color',a:'pose'};try{Object.assign(tabSel,JSON.parse(ls.get('dot32:tabs')||'{}'))}catch(e){}
function showTab(g,t){const bar=document.querySelector(`[data-tabs="${g}"]`);if(!bar)return;if(!bar.querySelector(`[data-tab="${t}"]`))t=bar.querySelector('[data-tab]').dataset.tab;tabSel[g]=t;ls.set('dot32:tabs',JSON.stringify(tabSel));
 for(const b of bar.querySelectorAll('[data-tab]'))b.setAttribute('aria-pressed',String(b.dataset.tab===t));
 for(const p of bar.nextElementSibling.querySelectorAll('.pane[data-pane]'))p.classList.toggle('on',p.dataset.pane===t);
 if(g==='a'&&mode==='anim')syncInspector();if(g==='c'&&mode==='convert'&&window.renderPal!==undefined)render()}
for(const bar of document.querySelectorAll('[data-tabs]')){bar.addEventListener('click',e=>{const b=e.target.closest('[data-tab]');if(b)showTab(bar.dataset.tabs,b.dataset.tab)});showTab(bar.dataset.tabs,tabSel[bar.dataset.tabs])}
/* 되돌리기·다시 실행: 작업 공간마다 그 공간의 기록을 써요(Ctrl+Z · Ctrl+Y). */
function undoNow(){if(mode==='convert')undoEdit();else if(mode==='rig')undoRig();else if(mode==='anim')undoAnim();syncUndo()}
function redoNow(){if(mode==='convert')undoEdit(true);else if(mode==='rig')undoRig(true);else if(mode==='anim')undoAnim(true);syncUndo()}
function syncUndo(){if(typeof renderHist==='function')renderHist();const u=$('gUndo'),r=$('gRedo');if(!u)return;
 const has=(st)=>st.some(x=>!x||x.N===undefined||x.N===N);
 u.disabled=mode==='convert'?!undoSt.length:mode==='rig'?!has(rigUndo):!aUndo.length;
 r.disabled=mode==='convert'?!redoSt.length:mode==='rig'?!has(rigRedo):!aRedo.length}
$('gUndo').onclick=undoNow;$('gRedo').onclick=redoNow;
function setN(n){
 if(n===N)return;if(typeof convApply==='function')convApply(true);if(typeof protNote==='function')protNote(n);rsel=null;dropFloat();sel=null;N=n;edits=editsBy[N];undoSt=undoBy[N];redoSt=[];ly=lyBy[N];R=null;rigDirty=true;acc=0;
 sizeCanvases();for(const b of $('resSeg').children)b.setAttribute('aria-pressed',String(+b.dataset.n===N));syncUI();run();
}
function sizeCanvases(){$('p1').width=$('p1').height=N;finSeen=null;if(typeof renderSizes==='function')renderSizes()}
$('resSeg').addEventListener('click',e=>{const b=e.target.closest('button');if(b)askN(+b.dataset.n)});
function setGuide(k,v){const r=rigBy[N];v=Math.round(v);
 if(k==='neck')r.neck=clamp(v,1,r.hip-1);else if(k==='hip')r.hip=clamp(v,r.neck+1,N-1);else if(k==='armL')r.armL=clamp(v,0,r.armR-1);else if(k==='armR')r.armR=clamp(v,r.armL+1,N);else if(k==='armT')r.armT=clamp(v,r.neck,(r.armB??N)-1);else if(k==='armB')r.armB=clamp(v,Math.max(r.neck,r.armT??r.neck)+1,N);else if(k==='ear')r.ear=clamp(v,0,r.neck-1);else if(k==='earX')r.earX=clamp(v,1,N-1);else r.split=clamp(v,r.armL,r.armR);
 r.split=clamp(r.split,r.armL,r.armR);r.mg=true;rigChanged()}

/* 도구 옵션 줄: 고른 도구에 맞는 묶음만 보여요. */
function syncCtx(){for(const g of document.querySelectorAll('.ctx [data-for]'))g.hidden=!g.dataset.for.split(' ').includes(tool);
 for(const b of document.querySelectorAll('.tb[data-t]'))b.setAttribute('aria-pressed',String(b.dataset.t===tool));
 $('edNote').hidden=mode!=='convert';$('mirX').setAttribute('aria-pressed',String(!!brush.mirror));if(typeof drawBrushPrev==='function')drawBrushPrev()}
function setTool(t){if(!isSelTool(t))dropFloat();hideSelMenu();swapHover=null;tool=t;if(mode==='convert')document.body.dataset.tool=t;syncCtx();render()}
function setCur(c,keepBase){cur=[c[0],c[1],c[2],255];if(typeof syncGrad==='function')syncGrad();if(typeof drawBrushPrev==='function')drawBrushPrev();$('curC').value=hex(cur);if(!keepBase)rampBase=cur.slice()}
function setCur2(c){cur2=[c[0],c[1],c[2],255];if(typeof syncGrad==='function')syncGrad();$('curC2').value=hex(cur2)}
for(const b of document.querySelectorAll('.tb[data-t]'))b.onclick=()=>setTool(b.dataset.t);
for(const b of document.querySelectorAll('.tb[data-a]'))b.onclick=()=>setATool(b.dataset.a);
$('curC').addEventListener('input',e=>pickColor(unhex(e.target.value)));
$('curC2').addEventListener('input',e=>{setCur2(unhex(e.target.value));render()});
function swapColors(){const a=cur.slice();setCur(cur2);setCur2(a);if(mode==='anim')syncInspector();else render()}
$('swapC').onclick=swapColors;
/* 되돌리기 기록: 바뀐 레이어 하나만 담아요({li,m}). 레이어를 더하거나 지우는 일은 전체를 담아요({all,e,ly}). 예전 기록(Map)은 바탕. */
const lyClone=o=>({bv:o.bv,act:o.act,bl:o.bl,...(o.nb?{nb:true}:{}),...(o.rect?{rect:{...o.rect}}:{}),...(o.bm?{bm:o.bm}:{}),gm:JSON.parse(JSON.stringify(o.gm||{})),L:o.L.map(l=>({...l,d:CM(l.d),...(l.mask?{mask:new Set(l.mask)}:{})}))});
/* 작업 내역에 보일 이름: 바로 앞에 uLabel을 정해 두면 그걸, 아니면 지금 도구 이름을 써요. */
let uLabel=null;const TOOL_NAME={pen:'연필',erase:'지우개',fill:'채우기',line:'직선',rect:'사각형',sel:'선택',lasso:'올가미',wand:'마술봉',swap:'색 바꾸기',reduce:'색 줄이기 붓',smudge:'문지르기',grad:'그라데이션',pick:'스포이드',view:'손',vpen:'벡터 펜',vbrush:'벡터 붓',vsel:'선 고르기',vshape:'벡터 도형'};
const pushUndo=all=>{const L=actL();redoSt.length=0;const lb=uLabel||TOOL_NAME[tool]||'편집';uLabel=null;undoSt.push(all===true?{all:true,e:CM(edits),ly:lyClone(ly),lb,t:Date.now()}:L?{li:L.id,m:CM(L.d),...(L.mask?{mk:new Set(L.mask)}:{}),lb,t:Date.now()}:{li:'base',m:CM(edits),lb,t:Date.now()});if(undoSt.length>80)undoSt.shift();if(typeof renderHist==='function')renderHist()};
/* 지금 상태를 u와 같은 모양으로 찍어요(되돌리기 ↔ 다시 실행). */
function snapLike(u){const lb=u.lb,t=u.t;if(u.conv&&!u.all)return{conv:{...S},lb,t};if(u.all&&u.conv)return{all:true,e:CM(edits),ly:lyClone(ly),conv:{...S},pr:new Map(protBy[N]),lb,t};if(u instanceof Map||u.li==='base')return{li:'base',m:CM(edits),lb,t};if(u.all)return{all:true,e:CM(edits),ly:lyClone(ly),...(u.ol!==undefined?{ol:S.outline}:{}),lb,t};const l=ly.L.find(x=>x.id===u.li);return l?{li:l.id,m:CM(l.d),...(l.mask?{mk:new Set(l.mask)}:{}),lb,t}:{all:true,e:CM(edits),ly:lyClone(ly),lb,t}}
function undoEdit(redo){dropFloat();const from=redo?redoSt:undoSt,to=redo?undoSt:redoSt;if(!from.length)return;const u=from.pop();to.push(snapLike(u));
 /* 변환 설정 기록(conv): 설정을 되돌리고 다시 변환해요. 버전 복원(all+conv)은 칸·레이어·보호까지 함께. */
 if(u.conv){if(u.all){edits=editsBy[N]=u.e;ly=lyBy[N]=u.ly;if(u.pr)protBy[N]=u.pr}applyConvS(u.conv);lyKey='';commit();if(typeof renderHist==='function')renderHist();return}
 if(u instanceof Map)edits=editsBy[N]=u;else if(u.all){edits=editsBy[N]=u.e;ly=lyBy[N]=u.ly;if(u.ol!==undefined){S.outline=u.ol;ls.set('dot32:set',JSON.stringify(S));syncUI()}}else if(u.li==='base')edits=editsBy[N]=u.m;else{const l=ly.L.find(x=>x.id===u.li);if(l){l.d=u.m;if(u.mk)l.mask=u.mk}}
 lyKey='';commit();if(typeof renderHist==='function')renderHist()}
$('clearEd').onclick=()=>{if(!edits.size)return;dropFloat();redoSt.length=0;undoSt.push({li:'base',m:CM(edits)});edits.clear();commit();toast('손본 칸을 지웠어요. 되돌리기로 살릴 수 있어요')};

const posG=(e,G)=>{const rc=lcd.getBoundingClientRect();return{x:(e.clientX-rc.left)/rc.width*G,y:(e.clientY-rc.top)/rc.height*G,cell:rc.width/G}};
const posF=e=>posG(e,N);
const cellAt=e=>{const p=posF(e),x=Math.floor(p.x),y=Math.floor(p.y);return x<0||y<0||x>=N||y>=N?null:typeof snapCell==='function'?snapCell({x,y}):{x,y}};
function nearestG(p){const r=rigBy[N],th=Math.max(1.2,18/p.cell),kp=knobPos(r);let b=null,bd=th;
 for(const k in kp){const d=Math.hypot(p.x-kp[k][0],p.y-kp[k][1]);if(d<bd*1.4&&d<bd+1){bd=d;b=k}}if(b)return b;
 const [aT,aB]=armRows(r),inA=p.y>=aT-1&&p.y<=aB+1,out=p.x<=r.armL+1||p.x>=r.armR-1;
 const c=[['neck',Math.abs(p.y-r.neck),true],['hip',Math.abs(p.y-r.hip),p.x>=r.armL-1&&p.x<=r.armR+1],['armL',Math.abs(p.x-r.armL),inA],['armR',Math.abs(p.x-r.armR),inA],['split',Math.abs(p.x-r.split),p.y>=r.hip-1],
  ['armT',Math.abs(p.y-aT),out&&aT>r.neck],['armB',Math.abs(p.y-aB),out&&aB<N],['ear',Math.abs(p.y-r.ear),r.ear>0],['earX',Math.abs(p.x-r.earX),r.ear>0&&p.y<=r.ear+1]];
 for(const [k,d,ok] of c)if(ok&&d<bd){bd=d;b=k}return b}
/* 그리는 색: 왼쪽 버튼 = 주색, 오른쪽 버튼 = 보조색(누를 때 정해요). 좌우 대칭이면 가운데 선 건너편에도 같이 찍어요. */
let drawCol=null;
const paint=p=>{const s=brush.size,o=(s-1)>>1,pf=PATS[brush.pat]||PATS.solid,c=tool==='erase'?[0,0,0,0]:(drawCol||cur);
 for(let dy=0;dy<s;dy++)for(let dx=0;dx<s;dx++){const x=p.x-o+dx,y=p.y-o+dy;if(x<0||y<0||x>=N||y>=N||!pf(x,y))continue;setCell(y*N+x,c.slice());if(brush.mirror){const mx=N-1-x;if(pf(mx,y))setCell(y*N+mx,c.slice())}}};
let drawing=false,last=null;
function line(a,b){let x=a.x,y=a.y;const dx=Math.abs(b.x-x),dy=-Math.abs(b.y-y),sx=x<b.x?1:-1,sy=y<b.y?1:-1;let er=dx+dy;for(;;){paint({x,y});if(x===b.x&&y===b.y)break;const e2=2*er;if(e2>=dy){er+=dy;x+=sx}if(e2<=dx){er+=dx;y+=sy}}}
/* 채우기: 고른 레이어에서 같은 색으로 이어진 곳. 무늬가 있으면 무늬 칸만 칠해요. */
function flood(p){const fc=drawCol||cur,A=layerArr(actL()),i0=p.y*N+p.x,t=[...A.slice(i0*4,i0*4+4)],t0=t[0],t1=t[1],t2=t[2],t3=t[3],
  same=i=>{const q=i*4;return t3?A[q]===t0&&A[q+1]===t1&&A[q+2]===t2&&A[q+3]===t3:!A[q+3]},pf=PATS[brush.pat]||PATS.solid;
 if(brush.pat==='solid'&&t[3]&&hex(t)===hex(fc))return;
 /* 큰 캔버스도 빠르게: 칸 번호 쌓기는 typed array, 칠하기는 cellSetter 하나로. 같은 색 배열을 같이 써요(칸 색 배열은 제자리에서 고치지 않아요). */
 const seen=new Uint8Array(N*N),st=new Int32Array(N*N),put=cellSetter(),fcc=fc.slice();let sp=0;st[sp++]=i0;seen[i0]=1;
 while(sp){const i=st[--sp],x=i%N,y=(i-x)/N;if(pf(x,y))put(i,fcc);
  if(x>0){const j=i-1;if(!seen[j]&&same(j)){seen[j]=1;st[sp++]=j}}if(x<N-1){const j=i+1;if(!seen[j]&&same(j)){seen[j]=1;st[sp++]=j}}
  if(y>0){const j=i-N;if(!seen[j]&&same(j)){seen[j]=1;st[sp++]=j}}if(y<N-1){const j=i+N;if(!seen[j]&&same(j)){seen[j]=1;st[sp++]=j}}}}
/* ---------- 그리기 도구: 레이어 · 붓 무늬 · 선택 영역 · 색 바꾸기 · 외곽선 정리 · 명암 단계 · 실제 크기 창 ---------- */
const actL=()=>ly.act==='base'?null:ly.L.find(l=>l.id===ly.act)||null;
/* 레이어 한 장의 픽셀(N×N RGBA). l = null 이면 바탕(변환 결과 + 손본 칸). */
function layerArr(l){const a=new Uint8ClampedArray(N*N*4);
 const NN=N*N,put=(i,c,o)=>{if(i<NN){const q=i*4;a[q]=c[o];a[q+1]=c[o+1];a[q+2]=c[o+2];a[q+3]=c[o+3]}};
 if(!l){if(base.length===a.length)a.set(base);eachCell(edits,put)}
 else eachCell(l.d,put);
 return a}
/* arr가 prev와 다른 칸만 레이어에 적어요. 바탕은 손본 칸으로, 다른 레이어는 칸 지도로. */
function writeLayer(l,arr,prev){let n=0;if(l&&l.kind==='vector')return 0;const lk=l?l.lock:ly.bl;
 for(let i=0;i<N*N;i++){const p=i*4;if(!arr[p+3]&&!prev[p+3])continue;if(arr[p]===prev[p]&&arr[p+1]===prev[p+1]&&arr[p+2]===prev[p+2]&&arr[p+3]===prev[p+3])continue;if(lk&&(!prev[p+3]||!arr[p+3]))continue;
  const c=arr[p+3]?[arr[p],arr[p+1],arr[p+2],arr[p+3]]:[0,0,0,0];n++;
  if(!l)edits.set(i,c);else if(c[3])l.d.set(i,c);else l.d.delete(i)}
 return n}
/* 칸 하나 칠하기. 투명 칸 잠금이면 비어 있던 칸에 칠하거나 칠한 칸을 비우지 않아요. 가리기 편집 중이면 칸 대신 가리기를 고쳐요(지우개 = 가리기, 연필 = 다시 보이기). */
function cellOpaque(L,i){if(L)return L.d.has(i)&&L.d.get(i)[3]>0;const c=edits.get(i);return c?c[3]>0:base[i*4+3]>0}
function setCell(i,c){cellSetter()(i,c)}
/* 칸 칠하기 함수를 지금 레이어·영역 기준으로 한 번 만들어요(많은 칸을 칠할 때 빠르게). */
function cellSetter(){const L=actL();if(L&&L.kind==='vector')return()=>{};const [w,h]=cwh(),lk=L?L.lock:ly.bl;
 return(i,c)=>{if(i%N>=w||((i/N)|0)>=h)return;if(cellDirty)cellDirty.push(i);
  if(L&&maskEdit){if(!L.mask)L.mask=new Set();if(c[3])L.mask.delete(i);else L.mask.add(i);return}
  if(lk){if(!cellOpaque(L,i)||!c[3])return}
  if(!L)edits.set(i,c);else if(c[3])L.d.set(i,c);else L.d.delete(i)}}

/* 붓: 크기(정사각형)와 무늬. 무늬는 그림 칸 자리로 정해져서 여러 번 칠해도 이어져요. */
const PATS={solid:()=>true,c50:(x,y)=>!((x+y)&1),c25:(x,y)=>!(x&1)&&!(y&1),c75:(x,y)=>!((x&1)&&(y&1)),h:(x,y)=>!(y&1),v:x=>!(x&1)};
let brush={size:1,pat:'solid',mirror:false};try{const b=JSON.parse(ls.get('dot32:brush')||'null');if(b&&[1,2,3,5].includes(b.size)&&PATS[b.pat])brush={...brush,...b}}catch(e){}
function syncBrush(){if(typeof drawBrushPrev==='function')drawBrushPrev();for(const b of $('brSize').children)b.setAttribute('aria-pressed',String(+b.dataset.v===brush.size));for(const b of $('brPat').children)b.setAttribute('aria-pressed',String(b.dataset.v===brush.pat))}
for(const [id,k] of [['brSize','size'],['brPat','pat']])$(id).addEventListener('click',e=>{const b=e.target.closest('button');if(!b)return;brush[k]=k==='size'?+b.dataset.v:b.dataset.v;ls.set('dot32:brush',JSON.stringify(brush));syncBrush()});
$('mirX').onclick=()=>{brush.mirror=!brush.mirror;ls.set('dot32:brush',JSON.stringify(brush));syncCtx()};
syncBrush();

/* ---------- 선택: 사각 선택 · 올가미 · 마술봉 ----------
   sel = {x,y,w,h,m}: 바깥 상자와 그 안의 선택 지도(m[w*h], 1 = 고름). 사각 선택도 지도로 다뤄요.
   옮기거나 뒤집을 때는 고른 칸을 들어 올려(flt) 아래(under) 위에 다시 찍어요. */
let sel=null,flt=null,clip=null,selDrag=null,selMode='new',wandCont=true;
let wandLine=true,wandTol=30;try{const v=JSON.parse(ls.get('dot32:wl')||'null');if(v){wandLine=v.on!==false;if(v.tol>=0&&v.tol<=60)wandTol=v.tol}}catch(e){}
const wlPrefs=()=>ls.set('dot32:wl',JSON.stringify({on:wandLine,tol:wandTol}));
const isSelTool=t=>t==='sel'||t==='lasso'||t==='wand';
const rectSel=(x,y,w,h)=>({x,y,w,h,m:new Uint8Array(w*h).fill(1)});
/* 선택 지도 ↔ 캔버스 전체 지도(N*N) */
function fullMask(s){const M=new Uint8Array(N*N);if(!s)return M;for(let y=0;y<s.h;y++)for(let x=0;x<s.w;x++){const X=s.x+x,Y=s.y+y;if(X<0||Y<0||X>=N||Y>=N||!s.m[y*s.w+x])continue;M[Y*N+X]=1}return M}
function fromMask(M){let x0=N,y0=N,x1=-1,y1=-1;for(let i=0;i<N*N;i++)if(M[i]){const x=i%N,y=(i/N)|0;if(x<x0)x0=x;if(x>x1)x1=x;if(y<y0)y0=y;if(y>y1)y1=y}
 if(x1<0)return null;const w=x1-x0+1,h=y1-y0+1,m=new Uint8Array(w*h);for(let y=0;y<h;y++)for(let x=0;x<w;x++)m[y*w+x]=M[(y0+y)*N+x0+x];return{x:x0,y:y0,w,h,m}}
/* 새로 고른 지도(M)를 지금 선택과 합쳐요: 새로 · 더하기 · 빼기 */
function combineSel(M,op){if(op==='new')return fromMask(M);const B=fullMask(sel);for(let i=0;i<N*N;i++)B[i]=op==='add'?(B[i]|M[i]):(B[i]&&!M[i]?1:0);return fromMask(B)}
const inSelAt=(x,y)=>!!sel&&x>=sel.x&&y>=sel.y&&x<sel.x+sel.w&&y<sel.y+sel.h&&!!sel.m[(y-sel.y)*sel.w+x-sel.x];
const inSelFn=()=>{if(!sel)return()=>true;const M=fullMask(sel);return i=>!!M[i]};
function dropFloat(){flt=null;if(sel)sel=fromMask(fullMask(sel))}
function lift(){if(flt||!sel)return;const L=actL(),A=layerArr(L),px=new Uint8ClampedArray(sel.w*sel.h*4),under=new Uint8ClampedArray(A);
 for(let y=0;y<sel.h;y++)for(let x=0;x<sel.w;x++){if(!sel.m[y*sel.w+x])continue;const X=sel.x+x,Y=sel.y+y;if(X<0||Y<0||X>=N||Y>=N)continue;const i=(Y*N+X)*4,j=(y*sel.w+x)*4;px.set(A.subarray(i,i+4),j);under[i]=under[i+1]=under[i+2]=under[i+3]=0}
 pushUndo();flt={px,m:sel.m.slice(),w:sel.w,h:sel.h,x:sel.x,y:sel.y,under,L,shown:A}}
function stamp(){const out=new Uint8ClampedArray(flt.under);
 for(let y=0;y<flt.h;y++)for(let x=0;x<flt.w;x++){const X=flt.x+x,Y=flt.y+y,j=(y*flt.w+x)*4;if(X<0||Y<0||X>=N||Y>=N||!flt.m[y*flt.w+x]||!flt.px[j+3])continue;out.set(flt.px.subarray(j,j+4),(Y*N+X)*4)}
 writeLayer(flt.L,out,flt.shown);flt.shown=out;sel={x:flt.x,y:flt.y,w:flt.w,h:flt.h,m:flt.m};commit()}
function flipSel(h){if(!sel)return;lift();const {w,h:hh,px,m}=flt,o=new Uint8ClampedArray(px.length),om=new Uint8Array(m.length);
 for(let y=0;y<hh;y++)for(let x=0;x<w;x++){const sx=h?w-1-x:x,sy=h?y:hh-1-y;o.set(px.subarray((sy*w+sx)*4,(sy*w+sx)*4+4),(y*w+x)*4);om[y*w+x]=m[sy*w+sx]}
 flt.px=o;flt.m=om;stamp()}
function copySel(quiet){if(!sel)return;if(flt)clip={w:flt.w,h:flt.h,px:flt.px.slice(),m:flt.m.slice()};else{const A=layerArr(actL()),px=new Uint8ClampedArray(sel.w*sel.h*4);for(let y=0;y<sel.h;y++)for(let x=0;x<sel.w;x++){if(!sel.m[y*sel.w+x])continue;const X=sel.x+x,Y=sel.y+y;if(X<0||Y<0||X>=N||Y>=N)continue;const i=(Y*N+X)*4;px.set(A.subarray(i,i+4),(y*sel.w+x)*4)}clip={w:sel.w,h:sel.h,px,m:sel.m.slice()}}
 if(!quiet)toast(`${clip.m.reduce((a,b)=>a+b,0)}칸을 복사했어요`);sideSel()}
function pasteClip(){if(!clip)return;if(!isSelTool(tool))setTool('sel');dropFloat();pushUndo();const L=actL(),A=layerArr(L),x=sel?sel.x:Math.max(0,(N-clip.w)>>1),y=sel?sel.y:Math.max(0,(N-clip.h)>>1);
 flt={px:clip.px.slice(),m:clip.m.slice(),w:clip.w,h:clip.h,x,y,under:A,L,shown:A};stamp();toast('붙여넣었어요. 안쪽을 끌거나 화살표로 옮겨요')}
function delSel(){if(!sel)return;lift();flt.px=new Uint8ClampedArray(flt.px.length);stamp();dropFloat();render()}
function moveSel(dx,dy){if(!sel)return;lift();flt.x+=dx;flt.y+=dy;stamp()}
const selCount=()=>sel?sel.m.reduce((a,b)=>a+b,0):0;
function sideSel(){$('selInfo').textContent=sel?`${selCount()}칸 고름`+(flt?' · 옮기는 중':''):({sel:'끌어서 사각형으로 골라요',lasso:'모양을 따라 그리고 손을 떼요',wand:'같은 색 칸을 눌러요. 선을 누르면 이어진 선 전체'}[tool]||'');
 for(const b of $('selModeSeg').children)b.setAttribute('aria-pressed',String(b.dataset.v===selMode));$('wandCont').checked=wandCont;$('selMenuBtn').disabled=!sel&&!clip;$('selNoneBtn').disabled=!sel}
$('selNoneBtn').onclick=()=>{dropFloat();sel=null;hideSelMenu();render();sideSel()};
/* 고른 칸에 한꺼번에 적용: fn(A,i) 가 A(고른 레이어 픽셀)를 고쳐요. */
function applySel(fn,msg){if(!sel)return;dropFloat();const L=actL(),A=layerArr(L),B=new Uint8ClampedArray(A),M=fullMask(sel);for(let i=0;i<N*N;i++)if(M[i])fn(B,i,M);
 pushUndo();const n=writeLayer(L,B,A);if(!n){undoSt.pop();toast('바뀐 칸이 없어요');return}commit();if(msg)toast(msg)}
const shadeCell=(k)=>(B,i)=>{const q=i*4;if(!B[q+3])return;const r=rampOf([B[q],B[q+1],B[q+2]]),m=(r.length-1)>>1,c=unhex(r[clamp(m+k,0,r.length-1)]);B[q]=c[0];B[q+1]=c[1];B[q+2]=c[2]};
const SEL_ACTS={
 move:()=>{hideSelMenu();toast('고른 곳 안쪽을 끌거나 화살표로 옮겨요')},
 copy:()=>copySel(),
 cut:()=>{copySel(true);delSel();toast('잘라 냈어요. 붙여넣기로 다시 넣어요')},
 paste:()=>pasteClip(),
 del:()=>{delSel();toast('지웠어요')},
 fill:()=>applySel((B,i)=>{B.set(cur,i*4)},'주색으로 채웠어요'),
 flipH:()=>flipSel(true),flipV:()=>flipSel(false),
 /* 외곽선 두르기: 고른 칸 중 색이 있는 칸 둘레의 빈 칸을 주색으로 */
 outline:()=>{if(!sel)return;dropFloat();const L=actL(),A=layerArr(L),B=new Uint8ClampedArray(A),M=fullMask(sel),src=i=>M[i]&&A[i*4+3];
  for(let y=0;y<N;y++)for(let x=0;x<N;x++){const i=y*N+x;if(A[i*4+3])continue;if((x>0&&src(i-1))||(x<N-1&&src(i+1))||(y>0&&src(i-N))||(y<N-1&&src(i+N)))B.set(cur,i*4)}
  pushUndo();if(!writeLayer(L,B,A)){undoSt.pop();toast('두를 자리가 없어요');return}commit();toast('주색으로 외곽선을 둘렀어요')},
 /* 새 레이어로 떼어 내기: 고른 칸을 지금 레이어에서 빼서 바로 위 새 레이어로 */
 layer:()=>{if(!sel)return;dropFloat();const L=actL(),A=layerArr(L),B=new Uint8ClampedArray(A),M=fullMask(sel),d=CM();
  for(let i=0;i<N*N;i++)if(M[i]&&A[i*4+3]){d.set(i,[A[i*4],A[i*4+1],A[i*4+2],255]);B[i*4+3]=0}
  if(!d.size){toast('고른 곳에 색이 있는 칸이 없어요');return}
  pushUndo(true);writeLayer(L,B,A);const l={id:newLid(),name:'떼어 낸 '+(ly.L.length+1),vis:true,d};ly.L.splice(lyIdx()+1,0,l);ly.act=l.id;lyKey='';commit();saveSoon();hideSelMenu();toast(`${d.size}칸을 새 레이어로 떼어 냈어요`)},
 invert:()=>{if(!sel)return;dropFloat();const M=fullMask(sel);for(let i=0;i<N*N;i++)M[i]=M[i]?0:1;sel=fromMask(M);render();if(!sel)hideSelMenu()},
 none:()=>{dropFloat();sel=null;hideSelMenu();render()}};
/* 손을 떼면 뜨는 선택 메뉴 */
function showSelMenu(cx,cy){const m=$('selMenu');if(!sel&&!clip)return;m.hidden=false;if(typeof syncTone==='function')syncTone();
 for(const b of m.querySelectorAll('[data-act]'))b.disabled=b.dataset.act==='paste'?!clip:!sel;
 /* 고른 곳을 가리지 않게 고른 곳 상자 바깥(오른쪽 → 왼쪽 → 아래 → 위)에 둬요. */
 const r=m.getBoundingClientRect(),vw=innerWidth,vh=innerHeight,lr=lcd.getBoundingClientRect(),k=lr.width/N,s=sel||{x:cx,y:cy,w:0,h:0},
  b=sel?{l:lr.left+s.x*k,t:lr.top+s.y*k,r:lr.left+(s.x+s.w)*k,b:lr.top+(s.y+s.h)*k}:{l:cx,t:cy,r:cx,b:cy},g=10;let x,y;
 /* 휴대폰처럼 옆에 둘 자리가 없으면 고른 곳 반대쪽 화면 끝(위나 아래)에 붙여요. 예전엔 고른 곳을 덮어서 안을 눌러도 메뉴가 눌렸어요. */
 if(!(b.r+g+r.width<=vw-8)&&!(b.l-g-r.width>=8)){m.classList.add('sheet');const r2=m.getBoundingClientRect(),cyc=(b.t+b.b)/2;m.style.left='8px';m.style.top=(cyc>vh/2?8:Math.max(8,vh-8-r2.height))+'px';return}
 m.classList.remove('sheet');
 if(b.r+g+r.width<=vw-8){x=b.r+g;y=b.t}else if(b.l-g-r.width>=8){x=b.l-g-r.width;y=b.t}else if(b.b+g+r.height<=vh-8){x=b.l;y=b.b+g}else if(b.t-g-r.height>=8){x=b.l;y=b.t-g-r.height}else{x=vw-8-r.width;y=vh-8-r.height}
 m.style.left=clamp(x,8,vw-8-r.width)+'px';m.style.top=clamp(y,8,Math.max(8,vh-8-r.height))+'px'}
function hideSelMenu(){$('selMenu').hidden=true}
$('selMenu').addEventListener('click',e=>{const b=e.target.closest('[data-act]');if(b&&!b.disabled){SEL_ACTS[b.dataset.act]();if(!$('selMenu').hidden)showSelMenu(...menuAt)}if(e.target.closest('[data-close]'))hideSelMenu()});
let menuAt=[0,0];
$('selMenuBtn').onclick=()=>{const r=$('selMenuBtn').getBoundingClientRect();menuAt=[r.left,r.bottom];showSelMenu(...menuAt)};
$('selModeSeg').addEventListener('click',e=>{const b=e.target.closest('button');if(b){selMode=b.dataset.v;sideSel()}});
$('wandCont').addEventListener('change',e=>{wandCont=e.target.checked});
function wlSync(){for(const id of ['wandLine','awLine'])if($(id))$(id).checked=wandLine;for(const id of ['wandTol','awTol'])if($(id))$(id).value=wandTol;for(const id of ['wandTolV','awTolV'])if($(id))$(id).textContent=wandTol?wandTol:'같은 색만'}
for(const id of ['wandLine','awLine'])$(id).addEventListener('change',e=>{wandLine=e.target.checked;wlPrefs();wlSync()});
for(const id of ['wandTol','awTol'])$(id).addEventListener('input',e=>{wandTol=+e.target.value;wlPrefs();wlSync()});wlSync();
/* 올가미: 그린 모양 안에 칸 가운데가 들어간 칸(짝홀 규칙) */
function polyMask(pts){const M=new Uint8Array(N*N);let x0=N,y0=N,x1=0,y1=0;for(const [x,y] of pts){x0=Math.min(x0,x);x1=Math.max(x1,x);y0=Math.min(y0,y);y1=Math.max(y1,y)}
 for(let y=Math.max(0,Math.floor(y0));y<=Math.min(N-1,Math.ceil(y1));y++)for(let x=Math.max(0,Math.floor(x0));x<=Math.min(N-1,Math.ceil(x1));x++){const px=x+.5,py=y+.5;let ins=false;
  for(let i=0,j=pts.length-1;i<pts.length;j=i++){const [xi,yi]=pts[i],[xj,yj]=pts[j];if((yi>py)!==(yj>py)&&px<(xj-xi)*(py-yi)/(yj-yi)+xi)ins=!ins}if(ins)M[y*N+x]=1}
 return M}
/* 마술봉: 누른 칸과 같은 색(빈 칸이면 빈 칸)을, 이어진 곳만 또는 그림 전체에서 */
/* 선 따라 고르기: 누른 칸이 가는 선(같은 색 4방향 덩어리 속이 거의 비어 있음)이면, 대각선까지 8방향으로 비슷한 색(OKLab 거리 ≤ tol)을 따라 선 전체를 골라요.
   두꺼운 면이면 null → 원래 마술봉. inB(X,Y)는 고를 수 있는 칸인지. */
function wandLineMask(A,x,y,inB){const i0=y*N+x,q0=i0*4;if(!A[q0+3])return null;const t=[A[q0],A[q0+1],A[q0+2]],key=q=>A[q]<<16|A[q+1]<<8|A[q+2],k0=key(q0);
 const R=new Uint8Array(N*N),st=[i0];R[i0]=1;let n=1;const nb4=[[-1,0],[1,0],[0,-1],[0,1]];
 while(st.length){const i=st.pop(),cx=i%N,cy=(i-cx)/N;for(const [dx,dy] of nb4){const X=cx+dx,Y=cy+dy;if(!inB(X,Y))continue;const j=Y*N+X;if(!R[j]&&A[j*4+3]&&key(j*4)===k0){R[j]=1;n++;st.push(j)}}}
 let inner=0;for(let i=0;i<N*N;i++)if(R[i]){const cx=i%N,cy=(i-cx)/N;if(nb4.every(([dx,dy])=>{const X=cx+dx,Y=cy+dy;return inB(X,Y)&&R[Y*N+X]}))inner++}
 if(n>=6&&inner/n>.3)return null;
 const L0=lab(t),tol=wandTol/100,memo=new Map(),near=q=>{const k=key(q);let v=memo.get(k);if(v===undefined){const L=lab([A[q],A[q+1],A[q+2]]);v=Math.hypot(L[0]-L0[0],L[1]-L0[1],L[2]-L0[2])<=tol+1e-9;memo.set(k,v)}return v};
 const M=new Uint8Array(N*N);M[i0]=1;st.push(i0);
 while(st.length){const i=st.pop(),cx=i%N,cy=(i-cx)/N;for(let dy=-1;dy<=1;dy++)for(let dx=-1;dx<=1;dx++){if(!dx&&!dy)continue;const X=cx+dx,Y=cy+dy;if(!inB(X,Y))continue;const j=Y*N+X,q=j*4;if(!M[j]&&A[q+3]&&near(q)){M[j]=1;st.push(j)}}}
 return M}
function wandMask(p){const A=layerArr(actL()),i0=p.y*N+p.x,t=A.slice(i0*4,i0*4+4),same=i=>t[3]?(A[i*4+3]&&A[i*4]===t[0]&&A[i*4+1]===t[1]&&A[i*4+2]===t[2]):!A[i*4+3],M=new Uint8Array(N*N);
 if(wandCont&&wandLine){const L=wandLineMask(A,p.x,p.y,(X,Y)=>X>=0&&Y>=0&&X<N&&Y<N);if(L)return L}
 if(!wandCont){for(let i=0;i<N*N;i++)if(same(i))M[i]=1;return M}
 const st=[i0];M[i0]=1;while(st.length){const i=st.pop(),x=i%N,y=(i-x)/N;for(const [X,Y] of [[x-1,y],[x+1,y],[x,y-1],[x,y+1]]){if(X<0||Y<0||X>=N||Y>=N)continue;const j=Y*N+X;if(!M[j]&&same(j)){M[j]=1;st.push(j)}}}
 return M}

/* 비슷한 색 한꺼번에 바꾸기 */
for(const id of ['swAll','swKeep'])$(id).addEventListener('change',()=>{swapHover=null;render()});
$('swTol').addEventListener('input',()=>{swapHover=null;$('swTolV').textContent=$('swTol').value==='0'?'똑같은 색만':$('swTol').value});$('swTolV').textContent=$('swTol').value;
/* 바꿀 색(t): 누른 칸의 색. 비슷한 정도 = RGB 거리. 명암 차이 살리기 = t와의 밝기·채도·색상 차이를 새 색에 그대로 얹어요(HSL). */
function swapPlan(p){const all=$('swAll').checked,i0=(p.y*N+p.x)*4,P=all?fin:layerArr(actL());
 if(!P[i0+3])return{empty:true,all};
 const t=[P[i0],P[i0+1],P[i0+2]],tol=+$('swTol').value,t2=tol*tol,inS=inSelFn(),match=A=>{const m=new Uint8Array(N*N);let n=0;for(let i=0;i<N*N;i++){const q=i*4;if(!A[q+3]||!inS(i))continue;if((A[q]-t[0])**2+(A[q+1]-t[1])**2+(A[q+2]-t[2])**2<=t2){m[i]=1;n++}}return{m,n}};
 return{all,t,match,show:match(P)}}
function swapColor(p){dropFloat();const pl=swapPlan(p);
 if(pl.empty){toast(pl.all?'빈 칸이에요. 색이 있는 칸을 눌러요':'고른 레이어의 이 칸은 비어 있어요');return}
 const t=pl.t,keep=$('swKeep').checked,[th,ts,tl]=rgb2hsl(t),[ch,cs,cl]=rgb2hsl(cur),cache=new Map();
 if(hex(t)===hex(cur)){toast('바꿀 색과 현재 색이 같아요. 현재 색을 먼저 골라요');return}
 const nc=c=>{if(!keep)return cur;const k=c[0]<<16|c[1]<<8|c[2];let v=cache.get(k);if(v)return v;const [h,s,l]=rgb2hsl(c),dh=s>.1&&ts>.1?((h-th+540)%360)-180:0;
  v=hsl2rgb(ch+dh,clamp(cs+(s-ts),0,1),clamp(cl+(l-tl),0,1)).map(Math.round);cache.set(k,v);return v};
 const conv=A=>{const o=new Uint8ClampedArray(A),{m}=pl.match(A);for(let i=0;i<N*N;i++){if(!m[i])continue;const q=i*4,c=nc([A[q],A[q+1],A[q+2]]);o[q]=c[0];o[q+1]=c[1];o[q+2]=c[2]}return o};
 let n=0;
 if(pl.all){pushUndo(true);for(const l of [null,...ly.L]){const A=layerArr(l);n+=writeLayer(l,protKeep(conv(A),A),A)}}
 else{pushUndo();const L=actL(),A=layerArr(L);n=writeLayer(L,protKeep(conv(A),A),A)}
 swapHover=null;
 if(!n){undoSt.pop();toast('바뀐 칸이 없어요');render();return}
 commit();toast(`${n}칸을 ${hex(cur)}(으)로 바꿨어요. 되돌리기(Ctrl+Z)로 취소해요`)}
/* 색 바꾸기 도구로 그림 위를 지나가면 바뀔 칸을 미리 표시해요. */
let swapHover=null,swapShow=null;
lcd.addEventListener('pointermove',e=>{if(mode!=='convert'||tool!=='swap'||view.orig||e.buttons)return;const p=cellAt(e);const k=p?p.x+','+p.y:'';if(k===(swapHover&&swapHover.k))return;
 if(!p){swapHover=null;render();return}const pl=swapPlan(p);swapHover={k,p,pl};render()});
lcd.addEventListener('pointerleave',()=>{if(swapHover){swapHover=null;render()}});

/* 외곽선 정리: 선 색 칸만 보고
   1) 두 겹 선: 두께 2칸 이하인 곳을 한 줄로 가늘게(Zhang–Suen). 3×3이 꽉 찬 두꺼운 면과 작은 덩어리(눈동자 등)는 그대로.
   2) 계단: 가로·세로 이웃 하나씩만 붙은 꺾인 점(ㄱ자 모서리)을 빼서 대각선으로 매끈하게.
   뺀 칸은 바깥쪽 이웃 색(없으면 투명)으로 채워요. */

/* 명암 단계: 기본색(rampBase)에서 어두운 쪽은 푸른빛(240°)으로, 밝은 쪽은 노란빛(60°)으로 색상을 조금씩 돌려요. */
let rampBase=cur.slice(),ramps=[];
function rgb2hsl(c){const r=c[0]/255,g=c[1]/255,b=c[2]/255,mx=Math.max(r,g,b),mn=Math.min(r,g,b),l=(mx+mn)/2;let h=0,s=0;
 if(mx!==mn){const d=mx-mn;s=l>.5?d/(2-mx-mn):d/(mx+mn);h=mx===r?(g-b)/d+(g<b?6:0):mx===g?(b-r)/d+2:(r-g)/d+4;h*=60}return[h,s,l]}
function hsl2rgb(h,s,l){h=((h%360)+360)%360/360;if(!s)return[l*255,l*255,l*255];const q=l<.5?l*(1+s):l+s-l*s,p=2*l-q,f=t=>{t=(t+1)%1;return t<1/6?p+(q-p)*6*t:t<.5?q:t<2/3?p+(q-p)*(2/3-t)*6:p};return[f(h+1/3)*255,f(h)*255,f(h-1/3)*255]}
/* 휴 시프트 램프(OKLCh). HS = 단계 수 n, 어두운 쪽 dark{h,s,l,m}, 밝은 쪽 light{h,s,l}. 단계마다 색조(°)는 어두우면 푸른빛(264°), 밝으면 노란빛(100°) 쪽으로 돌아요.
   어두운 단계 t의 누적 가중 W_t = Σ m^(i-1): m>1이면 어두울수록 더 크게 바뀌어요. 결과: 어두운 n개 + 기본색 + 밝은 n개(어두운 색부터). */
const HS_DEF={n:3,dark:{h:8,s:6,l:11,m:1},light:{h:6,s:-10,l:10}};
let HS=clone(HS_DEF);try{const v=JSON.parse(ls.get('dot32:hs')||'null');if(v&&v.dark&&v.light)HS={n:clamp(v.n|0||3,2,5),dark:{...HS_DEF.dark,...v.dark},light:{...HS_DEF.light,...v.light}}}catch(e){}
function rampOf(c,P){P=P||HS;const [L0,a,b]=lab(c),C0=Math.hypot(a,b),h0=Math.atan2(b,a),out=[],R=Math.PI/180,grey=clamp(C0/.03,0,1);
 const turn=(tg,deg)=>{const d=Math.atan2(Math.sin(tg-h0),Math.cos(tg-h0)),amt=deg*R*grey;return amt>=0?h0+Math.sign(d)*Math.min(Math.abs(d),amt):h0-Math.sign(d)*Math.min(Math.PI,-amt)};
 const D=P.dark,Lt=P.light,n=P.n;let W=0;const ws=[];for(let t=1;t<=n;t++){W+=(D.m??1)**(t-1);ws.push(W)}
 for(let t=n;t>=1;t--){const w=ws[t-1];out.push(hex(labFit(clamp(L0-D.l/100*w,.02,1),Math.max(0,C0*(1+D.s/100*w)),turn(264*R,D.h*w))))}
 out.push(hex(c));
 for(let t=1;t<=n;t++)out.push(hex(labFit(clamp(L0+Lt.l/100*t,0,.995),Math.max(0,C0*(1+Lt.s/100*t)),turn(100*R,Lt.h*t))));
 return out}
function swatch(h,on,click){const b=document.createElement('button');b.type='button';b.className='sw';b.style.background=h;b.title=h+' (오른쪽 클릭: 보조색)';b.setAttribute('aria-label','색 '+h);b.setAttribute('aria-pressed',String(on));b.onclick=click;b.oncontextmenu=e=>{e.preventDefault();setCur2(unhex(h));render()};return b}
function renderRamp(){const ch=hex(cur),box=$('ramp');box.textContent='';$('rampV').textContent='기본색 '+hex(rampBase);if(typeof hsRelink==='function')hsRelink();
 for(const h of rampOf(rampBase))box.appendChild(swatch(h,h===ch,()=>{pickColor(unhex(h),true)}));
 const rb=$('ramps');rb.textContent='';ramps.forEach((row,ri)=>{const d=document.createElement('div');d.className='ramp';for(const h of row)d.appendChild(swatch(h,h===ch,()=>{pickColor(unhex(h),true)}));
  const x=document.createElement('button');x.type='button';x.className='btn x';x.textContent='빼기';x.setAttribute('aria-label',`저장한 명암 줄 ${ri+1} 빼기`);x.onclick=()=>{ramps.splice(ri,1);renderRamp();saveSoon()};d.appendChild(x);rb.appendChild(d)})}
$('rampSave').onclick=()=>{const r=rampOf(rampBase);if(ramps.some(x=>x.join()===r.join()))return;ramps.push(r);if(ramps.length>12)ramps.shift();renderRamp();saveSoon();toast('명암 줄을 저장했어요')};

/* 레이어 목록 */
let lySeq=0;const newLid=()=>'L'+Date.now().toString(36)+(lySeq++);
const lyIdx=()=>ly.L.findIndex(l=>l.id===ly.act);
const LPROPS=['op','blend','clip','lock','g','mods','kind','paths','xf','vanim','vpart','vz'];
const serLy=o=>({bv:o.bv,act:o.act,bl:!!o.bl,...(o.nb?{nb:true}:{}),...(o.rect?{rect:{...o.rect}}:{}),...(o.bm&&o.bm.length?{bm:o.bm}:{}),gm:o.gm||{},L:o.L.map(l=>{const r={id:l.id,name:l.name,vis:l.vis,...(l.auto?{auto:l.auto}:{}),d:cmEnc(l.d)};for(const k of LPROPS)if(l[k]!==undefined)r[k]=l[k];if(l.mask&&l.mask.size)r.mask=[...l.mask];return r})});
const deLy=o=>{if(!o||!Array.isArray(o.L))return newLy();const r={bv:o.bv!==false,act:o.act||'base',L:o.L.map(l=>({id:String(l.id),name:String(l.name||'레이어'),vis:l.vis!==false,...(l.auto?{auto:String(l.auto)}:{}),d:cmDec(l.d),...Object.fromEntries(LPROPS.filter(k=>l[k]!==undefined).map(k=>[k,l[k]])),...(Array.isArray(l.mask)?{mask:new Set(l.mask)}:{})}))};r.bl=!!o.bl;if(o.nb)r.nb=true;if(Array.isArray(o.bm))r.bm=o.bm;if(o.rect&&o.rect.w>0&&o.rect.h>0)r.rect={w:o.rect.w|0,h:o.rect.h|0};r.gm=o.gm&&typeof o.gm==='object'?o.gm:{};if(r.act!=='base'&&!r.L.some(l=>l.id===r.act))r.act='base';return r};
const serU=u=>{const x=u instanceof Map?cmEnc(u):u.conv?{conv:{...u.conv},...(u.all?{all:1,e:cmEnc(u.e),ly:serLy(u.ly),pr:[...(u.pr||[])]}:{})}:u.all?{all:1,e:cmEnc(u.e),ly:serLy(u.ly),...(u.ol!==undefined?{ol:u.ol}:{})}:{li:u.li,m:cmEnc(u.m),...(u.mk?{mk:[...u.mk]}:{})};if(!(u instanceof Map)&&u.lb){x.lb=u.lb;x.t=u.t}return x};
const deU=u=>{try{if(Array.isArray(u)||u&&u.cm)return cmDec(u);const x=u.conv?{conv:{...DEF,...u.conv},...(u.all?{all:true,e:cmDec(u.e),ly:deLy(u.ly),pr:new Map(u.pr||[])}:{})}:u.all?{all:true,e:cmDec(u.e),ly:deLy(u.ly),...(u.ol!==undefined?{ol:String(u.ol)}:{})}:{li:u.li,m:cmDec(u.m),...(Array.isArray(u.mk)?{mk:new Set(u.mk)}:{})};if(u.lb){x.lb=String(u.lb);x.t=u.t}return x}catch(e){return null}};
function selectLayer(id){if(ly.act===id)return;const t=ly.L.find(l=>l.id===id);if(t&&t.auto){toast("외곽선 레이어는 지금 그림을 따라 자동으로 그려져서 직접 고칠 수 없어요. '그림에 합치기'로 합칠 수 있어요");return}dropFloat();ly.act=id;render()}
let lyKey='';
function renderLayers(){const ul=$('lyList'),rows=[...ly.L.map((l,i)=>({l,i})).reverse(),{l:null}],key=N+'|'+ly.act+'|'+ly.bv+'|'+ly.L.map(l=>l.id+l.vis).join();
 if(key!==lyKey){lyKey=key;ul.textContent='';
  for(const {l} of rows){const li=document.createElement('li'),id=l?l.id:'base',on=ly.act===id;li.className='ly'+(on?' on':'');li.dataset.id=id;
   const eye=document.createElement('button');eye.type='button';eye.className='eye';const vis=l?l.vis:ly.bv;eye.textContent=vis?'보임':'숨김';eye.setAttribute('aria-pressed',String(vis));eye.setAttribute('aria-label',(l?l.name:'바탕')+(vis?' 숨기기':' 보이기'));
   eye.onclick=ev=>{ev.stopPropagation();dropFloat();if(l)l.vis=!l.vis;else ly.bv=!ly.bv;commit();saveSoon()};
   const c=document.createElement('canvas');c.width=c.height=N;
   let nm;if(l&&l.auto){nm=document.createElement('span');nm.className='lname';nm.textContent='외곽선 (자동)';const mb=document.createElement('button');mb.type='button';mb.className='sb olmerge';mb.textContent='그림에 합치기';mb.onclick=ev=>{ev.stopPropagation();mergeOutline()};li.append(mb)}
   else if(l){nm=document.createElement('input');nm.className='txt';nm.value=l.name;nm.maxLength=24;nm.setAttribute('aria-label','레이어 이름');nm.addEventListener('click',ev=>{ev.stopPropagation();selectLayer(id)});nm.addEventListener('keydown',ev=>{ev.stopPropagation();if(ev.key==='Enter')nm.blur()});nm.addEventListener('change',()=>{l.name=nm.value.trim().slice(0,24)||l.name;nm.value=l.name;sideLyNow();saveSoon()})}
   else{nm=document.createElement('span');nm.className='lname';nm.textContent='바탕 (변환 결과 + 손본 칸)'}
   const cn=document.createElement('span');cn.className='cnt';
   li.prepend(eye,c,nm,cn);li.onclick=()=>selectLayer(id);ul.appendChild(li)}}
 for(const li of ul.children){const id=li.dataset.id,l=id==='base'?null:ly.L.find(x=>x.id===id),A=layerArr(l),c=li.querySelector('canvas');if(c.width!==N)c.width=c.height=N;c.getContext('2d').putImageData(new ImageData(A,N,N),0,0);
  let k=0;for(let i=3;i<A.length;i+=4)if(A[i])k++;li.querySelector('.cnt').textContent=k+'칸'}
 const i=lyIdx();$('lyUp').disabled=i<0||i>=ly.L.length-1;$('lyDown').disabled=i<0;$('lyMerge').disabled=i<0;$('lyDel').disabled=i<0;
 sideLyNow()}
function sideLyNow(){const L=actL();$('lyNow').textContent=`그리는 레이어: ${L?L.name:'바탕'}`+(ly.L.length?` (레이어 ${ly.L.length+1}장)`:'')+((L?!L.vis:!ly.bv)?' · 숨겨져 있어요':'')}
const lyOp=fn=>{dropFloat();pushUndo(true);fn();lyKey='';commit();saveSoon()};
$('lyAdd').onclick=()=>lyOp(()=>{const l={id:newLid(),name:'레이어 '+(ly.L.length+1),vis:true,d:CM()};ly.L.splice(lyIdx()+1,0,l);ly.act=l.id});
$('lyDup').onclick=()=>lyOp(()=>{const L=actL(),A=layerArr(L),d=CM();for(let i=0;i<N*N;i++)if(A[i*4+3])d.set(i,[A[i*4],A[i*4+1],A[i*4+2],255]);const l={id:newLid(),name:((L?L.name:'바탕')+' 복사').slice(0,24),vis:true,d};ly.L.splice(lyIdx()+1,0,l);ly.act=l.id});
$('lyUp').onclick=()=>{const i=lyIdx();if(i<0||i>=ly.L.length-1)return;lyOp(()=>{[ly.L[i],ly.L[i+1]]=[ly.L[i+1],ly.L[i]]})};
$('lyDown').onclick=()=>{const i=lyIdx();if(i<0)return;if(i===0){toast('바탕은 맨 아래에 있어요');return}lyOp(()=>{[ly.L[i],ly.L[i-1]]=[ly.L[i-1],ly.L[i]]})};
$('lyMerge').onclick=()=>{const i=lyIdx();if(i<0)return;lyOp(()=>{const l=ly.L[i],below=i?ly.L[i-1]:null;for(const [k,c] of l.d){if(!c[3])continue;if(below)below.d.set(k,c.slice());else edits.set(k,c.slice())}ly.L.splice(i,1);ly.act=below?below.id:'base'});toast('아래 레이어로 합쳤어요')};
/* 외곽선 합치기: 지금 외곽선 칸을 지금 고른 레이어(바탕이면 손본 칸)에 찍고, 외곽선 설정을 '없음'으로 바꿔요(안 그러면 합친 선 둘레에 또 외곽선이 생겨요).
   되돌리기하면 레이어와 외곽선 설정이 같이 돌아와요. */
function mergeOutline(){const ol=ly.L.find(l=>l.auto==='outline');if(!ol||!ol.d.size){toast('합칠 외곽선이 없어요');return}dropFloat();
 undoSt.push({all:true,e:CM(edits),ly:lyClone(ly),ol:S.outline});redoSt.length=0;
 const tgt=actL();/* 지금 그리는 레이어에 합쳐요(바로 이어서 문지르거나 고칠 수 있게) */
 for(const [k,c] of ol.d){if(tgt)tgt.d.set(k,c.slice());else edits.set(k,c.slice())}
 S.outline='none';ls.set('dot32:set',JSON.stringify(S));syncUI();lyKey='';commit();saveSoon();syncUndo&&syncUndo();
 toast(`외곽선을 '${tgt?tgt.name:'바탕'}'에 합쳤어요. 외곽선 설정은 '없음'이 됐어요`)}
$('lyDel').onclick=()=>{const i=lyIdx();if(i<0)return;lyOp(()=>{ly.L.splice(i,1);ly.act=i?ly.L[i-1].id:'base'});toast('레이어를 지웠어요. 되돌리기로 살릴 수 있어요')};

/* 실제 크기 창: 확대해서 찍는 동안 1배·2배 크기 그림을 늘 옆에 띄워요. */
/* 미리보기 배율: 'fit' = 칸 전체가 보이게 맞춤(정수배로 맞출 수 있으면 정수배), 1·2·4 = 실제 배율(넘치면 스크롤).
   한 번도 안 고르면(null) 1×가 들어가면 1×, 아니면 맞춤. 패널 크기·캔버스 크기가 바뀌면 다시 계산해요. */
let navZ=(v=>v==='fit'?'fit':[1,2,4].includes(+v)?+v:null)(ls.get('dot32:navz2'));
function navFit(){const box=$('navC').closest('.pvbox'),cs=getComputedStyle(box),aw=box.clientWidth-parseFloat(cs.paddingLeft)-parseFloat(cs.paddingRight),ah=(parseFloat(cs.maxHeight)||220)-parseFloat(cs.paddingTop)-parseFloat(cs.paddingBottom);
 if(aw<=0)return 1;const f=Math.min(aw,ah)/N;return f>=1?Math.floor(f):f}
function syncNav(){const fit=navFit(),z=navZ??(fit>=1?1:'fit'),px=z==='fit'?fit:z;
 for(const b of $('navZ').querySelectorAll('[data-z]'))b.setAttribute('aria-pressed',String(b.dataset.z===String(z)));
 const c=$('navC');c.style.width=c.style.height=Math.round(N*px)+'px';
 const o=$('navZV');if(o){const r=Math.round(px*100)/100;o.textContent=(z==='fit'?'맞춤 ':'')+r+'×'+(r===1?' (실제 크기)':'')+(z!=='fit'&&px>fit?' · 넘쳐서 스크롤':'');}}
function drawNav(){const c=$('navC');if(c.width!==N){c.width=c.height=N;syncNav()}const x=c.getContext('2d');x.clearRect(0,0,N,N);x.drawImage($('p1'),0,0)}
for(const b of $('navZ').querySelectorAll('[data-z]'))b.onclick=()=>{navZ=b.dataset.z==='fit'?'fit':+b.dataset.z;ls.set('dot32:navz2',String(navZ));syncNav()};
new ResizeObserver(()=>syncNav()).observe($('navC').closest('.pvbox'));
syncNav();
