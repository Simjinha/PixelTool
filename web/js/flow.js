/* ---------- 불러오기 · 변환 미리보기(적용/취소) · PNG 빠른 저장 ----------
   목표: 캐릭터를 불러와 원본과 비교하고, 필요한 색과 픽셀만 손본 뒤 게임용 투명 PNG를 안전하게 저장하기.
   - 이미지 열기(버튼·Ctrl+O·끌어다 놓기·붙여넣기)는 모두 loadFile → 같은 확인 창(#imp)을 거쳐요. 취소·실패면 지금 작업은 그대로.
   - 변환 설정을 바꾸면 '미리보기'가 시작되고, 적용하면 되돌리기 한 번 단위로 남아요. 취소하면 바꾸기 전 설정·선택으로 돌아가요.
     변환은 늘 원본(src)에서 새로 계산해서 미리보기를 여러 번 바꿔도 보정이 쌓이지 않고, 손본 칸·레이어는 건드리지 않아요. */

/* ===== 이미지 살펴보기 ===== */
const IMG_TYPES=/^image\/(png|jpe?g|webp|gif|bmp)$/;
/* 파일 → {im, px(직접 푼 RGBA 또는 캔버스로 읽은 것), exactPx(PNG 직접 풀기 성공 시)} */
async function readImage(f){
 const url=URL.createObjectURL(f);
 try{
  const im=await new Promise((res,rej)=>{const i=new Image();i.onload=()=>res(i);i.onerror=()=>rej(new Error('decode'));i.src=url});
  let exact=null;if(f.type==='image/png'&&pngIOok){exact=await decodePNG(await f.arrayBuffer());if(exact&&(exact.w!==im.naturalWidth||exact.h!==im.naturalHeight))exact=null}
  let px=exact;if(!px){const w=im.naturalWidth,h=im.naturalHeight,s=Math.min(1,2048/Math.max(w,h)),cw=Math.max(1,Math.round(w*s)),ch=Math.max(1,Math.round(h*s)),c=document.createElement('canvas');c.width=cw;c.height=ch;const x=c.getContext('2d',{willReadFrequently:true});x.drawImage(im,0,0,cw,ch);px={w:cw,h:ch,data:x.getImageData(0,0,cw,ch).data}}
  return{im,url,px,exact}}
 catch(e){URL.revokeObjectURL(url);throw e}}
/* 투명 배경: 가장자리 칸 절반 넘게 완전 투명(알파 0)일 때만. 반투명 경계만 있는 그림은 투명 배경으로 보지 않아요. */
function analyze(f,r){const {w,h,data}=r.px,iw=r.im.naturalWidth,ih=r.im.naturalHeight;let tz=0,tot=0,semi=0,alpha=false;
 const at=(x,y)=>data[(y*w+x)*4+3];
 for(let x=0;x<w;x++)for(const y of h>1?[0,h-1]:[0]){tot++;const a=at(x,y);if(!a)tz++;else if(a<255)semi++}
 for(let y=1;y<h-1;y++)for(const x of w>1?[0,w-1]:[0]){tot++;const a=at(x,y);if(!a)tz++;else if(a<255)semi++}
 for(let i=3;i<data.length;i+=4)if(data[i]<255){alpha=true;break}
 /* 그대로 열 수 있는 크기: 32·64·128 정사각형이거나, 그걸 f배로 키운 도트(같은 색 f×f 덩어리) */
 const P=r.exact||(r.px.w===iw?r.px:null),keep=[];
 if(P&&iw===ih)for(const n of STD){if(iw%n)continue;const f=iw/n;if(exactF(P,n,n))keep.push({n,f})}
 return{name:f.name.replace(/\.[^.]+$/,'')||'image',file:f.name,type:f.type,size:f.size,w:iw,h:ih,transparent:tz>tot*.5,semiEdge:semi>tot*.2,alpha,exact:!!r.exact,keep,dot:looksDot(r.im)}}

/* ===== 불러오기 창 ===== */
let imp=null;/* {f,r,info,mode,n,k,corr,raw,dest,sure} */
const workDirty=()=>!isSample||SIZES.some(n=>editsBy[n].size||lyBy[n].L.some(l=>!l.auto&&l.d.size));
async function loadFile(f){
 if(!f)return;
 if(!IMG_TYPES.test(f.type)){toast('PNG나 JPG 이미지 파일을 넣어 주세요. 지금 작업은 그대로예요');return}
 let r;try{r=await readImage(f)}catch(e){toast("이미지를 읽지 못했어요. 파일이 손상됐을 수 있어요. 지금 작업은 그대로예요. 다른 파일이나 PNG로 다시 저장해 열어 보세요",6000);return}
 if(imp&&imp.r.url!==r.url)URL.revokeObjectURL(imp.r.url);
 const info=analyze(f,r),k0=info.keep[0];
 /* 원본 크기: 키운 도트면 f로 나눈 크기. 256칸까지 열 수 있어요. */
 const P0=r.exact||(r.px.w===info.w?r.px:null),of=P0?dotF(P0):1,ow=Math.round(info.w/of),oh=Math.round(info.h/of),origOk=ow<=256&&oh<=256;
 const useOrig=!k0&&info.dot&&origOk;
 imp={f,r,info,mode:k0||useOrig?'keep':'conv',sz:useOrig?'orig':'std',n:k0?k0.n:128,ow,oh,of,origOk,cw:Math.min(256,Math.max(ow,8)),ch:Math.min(256,Math.max(oh,8)),anc:[1,1],k:24,corr:'off',raw:!k0&&info.dot,rawFx:false,dest:workDirty()?'new':'replace',sure:false};
 if(!$('wl').hidden)closeWorks();if(!$('ex').hidden)$('ex').hidden=true;
 $('imp').hidden=false;impSync();$('impGo').focus()}
function impS(){/* 이 창에서 고른 대로 만든 변환 설정. 같은 파일·같은 선택이면 늘 같은 설정(이전 작업 설정이 섞이지 않게 기본값에서 시작). */
 const {info,mode,k,corr,raw}=imp,s={...DEF,bg:!info.transparent};
 if(mode!=='conv')return{...s,raw:true,exact:true,bg:false,rawClean:false,...(impSz()!=='std'?{exPlace:true,exA:imp.anc.slice()}:{})};
 if(raw&&!imp.rawFx)return{...s,raw:true};
 if(raw)s.raw=s.rawFx=true;
 Object.assign(s,corr==='legacy'?{k:12,sat:15,con:10,bri:0}:{sat:0,con:0,bri:0,darkBoost:0,darkUni:false,lineFix:false});
 if(k===0)s.pal='none';else{s.pal='auto';s.k=k}
 return s}
/* 미리보기 계산: 전역 상태(N·S·src…)를 잠깐 바꿔 convertInto를 돌리고 되돌려요. */
function withTemp(n,s,im,px,fn){const o={N,S,src,srcIm,srcPx,rawInfo,convXf,bgFound,lineFitOn,mergeInfo};
 try{N=n;S=s;srcIm=im;srcPx=px?{...px,im}:null;
  const iw=im.naturalWidth,ih=im.naturalHeight,sc=Math.min(1,(s.raw?1024:512)/Math.max(iw,ih)),w=Math.max(1,Math.round(iw*sc)),h=Math.max(1,Math.round(ih*sc));
  if(px&&sc===1)src={w,h,data:new Uint8ClampedArray(px.data)};else{const c=document.createElement('canvas');c.width=w;c.height=h;const x=c.getContext('2d',{willReadFrequently:true});x.imageSmoothingEnabled=!s.raw;x.imageSmoothingQuality='high';x.drawImage(im,0,0,w,h);src={w,h,data:x.getImageData(0,0,w,h).data}}
  return fn()}
 finally{({N,S,src,srcIm,srcPx,rawInfo,convXf,bgFound,lineFitOn,mergeInfo}=o)}}
let impT=0;
/* 불러올 캔버스: [가로, 세로, 칸 N] */
/* 새 레이어로 넣을 땐 크기를 고르지 않아요: 지금 캔버스 크기 그대로, 원본 크기 열기와 같은 '직접 지정' 흐름을 써요. */
const impSz=()=>imp.dest==='layer'?'custom':imp.sz;
function impWH(){if(imp.dest==='layer'){const [w,h]=rectOf(N);return[w,h,N]}const W=imp.sz==='orig'?imp.ow:imp.sz==='custom'?imp.cw:imp.n,H=imp.sz==='orig'?imp.oh:imp.sz==='custom'?imp.ch:imp.n;return[W,H,Math.max(8,W,H)]}
function impSync(){if(!imp)return;const {info}=imp,sz=impSz(),toLy=imp.dest==='layer',keepOk=sz!=='std'||info.keep.length>0;
 if(!keepOk&&imp.mode!=='conv')imp.mode='conv';
 if(toLy&&imp.mode==='tidy')imp.mode='keep';
 if(sz==='std'&&imp.mode!=='conv'&&!info.keep.some(k=>k.n===imp.n))imp.n=info.keep[0].n;
 const [IW,IH]=impWH();
 const li=[`파일: <b>${esc(info.file)}</b>`,`원본 크기: ${info.w}×${info.h}`,
  info.transparent?'배경: 투명 (배경 지우기를 건너뛰어요)':info.alpha?'배경: 불투명 가장자리 (반투명 부분만 있어요 · 배경 지우기 켜요)':'배경: 불투명 (배경 지우기 켜요)',
  info.keep.length?(info.keep[0].f>1?`도트: ${info.keep[0].f}배로 키운 ${info.keep[0].n}×${info.keep[0].n} 도트로 보여요`:`도트: 지원 크기 ${info.w}×${info.h} 그대로 열 수 있어요`):info.dot?'도트: 작은 도트 그림으로 보여요 (원본 크기 그대로 열 수 있어요)':'',
  `열면: <b>${IW}×${IH}</b>`+(imp.mode!=='conv'?' · 픽셀 1:1 그대로':' · 축소 변환')+(toLy?' · 새 레이어로':'')];
 $('impInfo').innerHTML=li.filter(Boolean).map(t=>'<li>'+t+'</li>').join('');
 for(const b of $('impMode').children){b.setAttribute('aria-pressed',String(b.dataset.v===imp.mode));b.disabled=b.dataset.v!=='conv'&&!keepOk||toLy&&b.dataset.v==='tidy'}
 $('impModeHint').textContent=imp.mode==='keep'?'픽셀·투명도를 그대로 옮겨요. 줄이거나 자르거나 색을 바꾸지 않아요.':imp.mode==='tidy'?"그대로 연 뒤 '색상만 정리' 창이 열려요. 모양(자리·투명도)은 그대로 두고 비슷한 색만 합쳐요.":
  keepOk||sz!=='std'?'원본을 다시 칸에 맞춰 줄이고 색을 줄여요. 왼쪽 미리보기가 결과예요.':`${info.w}×${info.h}는 그대로 열 수 있는 크기(32·64·128 정사각형)가 아니라서, 자동으로 줄이거나 자르지 않고 변환 결과를 먼저 보여 드려요.`;
 for(const b of $('impN').children){const v=b.dataset.v||b.dataset.n,n=+v;b.setAttribute('aria-pressed',String(v==='orig'||v==='custom'?imp.sz===v:imp.sz==='std'&&n===imp.n));b.disabled=v==='orig'?!imp.origOk:v==='custom'?false:imp.mode!=='conv'&&!info.keep.some(k=>k.n===n)}
 $('impOrig').textContent=`원본 크기 ${imp.ow}×${imp.oh}`;$('impOrig').title=imp.origOk?(imp.of>1?`${imp.of}배로 키운 도트라 ${imp.ow}×${imp.oh}로 되돌려 열어요`:'원본 픽셀 그대로 같은 크기 캔버스로 열어요'):'256칸보다 커서 원본 크기로는 못 열어요';
 $('impN').hidden=toLy;$('impCW').disabled=$('impCH').disabled=toLy;
 $('impCustom').hidden=sz!=='custom';if(toLy){const [w,h]=impWH();$('impCW').value=w;$('impCH').value=h}else{if(document.activeElement!==$('impCW'))$('impCW').value=imp.cw;if(document.activeElement!==$('impCH'))$('impCH').value=imp.ch}
 $('impAnc').hidden=$('impAncL').hidden=imp.mode==='conv';for(const b of $('impAnc').children)b.setAttribute('aria-pressed',String(+b.dataset.x===imp.anc[0]&&+b.dataset.y===imp.anc[1]));
 $('impNHint').textContent=toLy?(imp.mode==='conv'?`지금 캔버스(${IW}×${IH})에 맞게 줄여 새 레이어에 넣어요.`:`원본 픽셀을 그대로(1:1) 지금 캔버스(${IW}×${IH})의 고른 자리에 놓아요. 넘치는 곳은 잘려요.`):imp.sz==='orig'?(imp.origOk?`캔버스를 원본과 같은 ${imp.ow}×${imp.oh}로 만들어요`+(imp.of>1?` (${imp.of}배로 키운 도트를 원래 크기로)`:'')+'.':'원본이 256칸보다 커서 이 크기로는 열 수 없어요.'):sz==='custom'?(imp.mode==='conv'?`그림을 ${IW}×${IH} 안에 맞게 줄여 넣어요.`:`원본 픽셀을 그대로(1:1) ${IW}×${IH} 캔버스의 고른 자리에 놓아요. 넘치는 곳은 잘려요.`):'';
 $('impConv').hidden=imp.mode!=='conv';$('impRaw').checked=imp.raw;$('impRawFxRow').hidden=!imp.raw;$('impRawFx').checked=imp.rawFx;for(const el of document.querySelectorAll('.impnr'))el.hidden=imp.raw&&!imp.rawFx;
 $('impK').value=String(imp.k);for(const b of $('impCorr').children)b.setAttribute('aria-pressed',String(b.dataset.v===imp.corr));
 const s=impS();
 $('impConvHint').textContent=imp.raw&&!imp.rawFx?'색을 줄이거나 섞지 않아요. 지금 크기보다 크면 가까운 점만 골라 줄여요.':
  (imp.corr==='off'?'채도·대비·밝기·어두운 색 강조를 0으로 두고 선 자동 보정을 꺼요. ':'예전 기본값(12색 · 채도 +15 · 대비 +10 · 밝기 0)이에요. ')+
  `그래도 원본과 다른 부분은 ${s.pal==='none'?'':'색 수 제한(최대 '+s.k+'색)과 '}크기 축소(${info.w}×${info.h}→${IW}×${IH}) 때문이에요.`;
 const dirty=workDirty();
 for(const b of $('impDest').children)b.setAttribute('aria-pressed',String(b.dataset.v===imp.dest));
 $('impDestHint').textContent=toLy?'지금 작업에 새 레이어를 하나 만들어 그 위에 넣어요. 원본·다른 레이어·손본 칸은 그대로고, 되돌리기 한 번으로 뺄 수 있어요.':imp.dest==='new'?"지금 작업은 작업 목록에 그대로 남아요.":dirty?"지금 작업의 원본·손본 칸·레이어·골격이 이 이미지로 바뀌어요(작업 목록의 다른 작업은 그대로).":'지금 작업이 비어 있어서 바로 바꿔 넣어요.';
 imp.sure=false;const g=$('impGo');g.textContent=imp.mode==='tidy'?'열고 색상 정리':toLy?'새 레이어로 넣기':'열기';g.classList.remove('warn');
 clearTimeout(impT);impT=setTimeout(impPreview,30)}
/* 창에서 고른 대로 변환한 n×n RGBA와 결과 정보 */
function impRender(){const {r}=imp,s=impS(),[W,H,n]=impWH();let out,res;const ro=rectOverride;
 try{rectOverride=[W,H];out=withTemp(n,s,r.im,r.exact,()=>{const o=new Uint8ClampedArray(n*n*4);res=convertInto(o);res={...res,raw:rawInfo};return o})}finally{rectOverride=ro}
 return{out,res}}
function impPreview(){if(!imp||$('imp').hidden)return;const [W,H,n]=impWH();
 let out,res;try{({out,res}=impRender())}catch(e){console.warn(e);return}
 if(W<n||H<n){const o=new Uint8ClampedArray(W*H*4);for(let y=0;y<H;y++)o.set(out.subarray(y*n*4,(y*n+W)*4),y*W*4);out=o}
 const c=$('impC');c.width=W;c.height=H;c.getContext('2d').putImageData(new ImageData(out,W,H),0,0);const z=Math.max(1,Math.floor(256/Math.max(W,H)));c.style.width=W*z+'px';c.style.height=H*z+'px';
 let cols=new Set();for(let i=0;i<out.length;i+=4)if(out[i+3])cols.add(out[i]<<16|out[i+1]<<8|out[i+2]);
 $('impCN').textContent=`결과 ${W}×${H} · ${cols.size}색 · ${z}배로 보기`+(res.ex?' · 1:1 그대로':res.raw&&res.raw.shrunk?' · 칸보다 커서 줄였어요':'')+(!res.bb&&!res.ex?' · 남은 그림이 없어요':'')}
const esc=t=>String(t).replace(/[&<>"]/g,c=>({'&':'&amp;','<':'&lt;','>':'&gt;','"':'&quot;'}[c]));
$('impMode').addEventListener('click',e=>{const b=e.target.closest('button');if(!b||b.disabled)return;imp.mode=b.dataset.v;impSync()});
$('impN').addEventListener('click',e=>{const b=e.target.closest('button');if(!b||b.disabled)return;const v=b.dataset.n;if(v==='orig'||v==='custom'){imp.sz=v;if(imp.mode==='conv'&&v==='orig'&&imp.info.dot)imp.mode='keep'}else{imp.sz='std';imp.n=+v}impSync()});
for(const [id,k] of [['impCW','cw'],['impCH','ch']])$(id).addEventListener('input',()=>{const v=clamp(+$(id).value|0,1,256);if(v){imp[k]=v;impSync()}});
$('impAnc').addEventListener('click',e=>{const b=e.target.closest('button');if(!b)return;imp.anc=[+b.dataset.x,+b.dataset.y];impSync()});
$('impK').addEventListener('change',()=>{imp.k=+$('impK').value;impSync()});
$('impRaw').addEventListener('change',()=>{imp.raw=$('impRaw').checked;impSync()});
$('impRawFx').addEventListener('change',()=>{imp.rawFx=$('impRawFx').checked;impSync()});
$('impCorr').addEventListener('click',e=>{const b=e.target.closest('button');if(!b)return;imp.corr=b.dataset.v;imp.k=imp.corr==='legacy'?12:24;impSync()});
$('impDest').addEventListener('click',e=>{const b=e.target.closest('button');if(!b)return;imp.dest=b.dataset.v;impSync()});
$('imp').addEventListener('keydown',e=>e.stopPropagation());
/* 창을 닫으면(취소) 아무것도 바꾸지 않아요. */
new MutationObserver(()=>{if($('imp').hidden&&imp&&!imp.opening){URL.revokeObjectURL(imp.r.url);imp=null}}).observe($('imp'),{attributes:true,attributeFilter:['hidden']});
$('impGo').onclick=async()=>{if(!imp)return;
 if(imp.dest==='replace'&&workDirty()&&!imp.sure){imp.sure=true;const g=$('impGo');g.textContent='한 번 더 누르면 바꿔 넣어요';g.classList.add('warn');return}
 if(imp.dest==='layer'){impToLayer();return}
 const {f,r,info,mode,dest}=imp,s=impS(),name=info.name,[W,H,n]=impWH(),rect=W<n||H<n?{w:W,h:H}:null;imp.opening=true;$('imp').hidden=true;imp=null;
 const after=()=>{const bgDet=$('bgDet');if(bgDet)bgDet.open=!info.transparent;syncFlow();
  toast(`'${info.file}'을 ${szL(N)}로 열었어요`+(mode==='conv'?' (도트로 변환)':' (그대로)')+(info.transparent?' · 투명 배경 유지 중':''));
  if(mode==='tidy'&&typeof openTidy==='function')openTidy()};
 if(dest==='new'){await saveNow();const id=newWid();
  applyWork({id,wname:name,autoName:false,mode:'convert',S:s,N:n,name,src:r.url,srcBlob:f,srcInfo:info,...(STD.includes(n)?{}:{sizes:[n]}),...(rect?{['l'+n]:{bv:true,act:'base',L:[],rect}}:{})},()=>{saveNow();after()})}
 else{dropFloat();sel=null;convEnd();cmpEnd();S=s;srcInfo=info;srcFile=f;srcPx=r.exact?{...r.exact,im:r.im}:null;
  if(autoName){workName=name;renderWorkBar()}
  syncUI();ensureSize(n);rectNext=rect;if(N!==n){N=n;edits=editsBy[N];undoSt=undoBy[N];ly=lyBy[N];for(const b of $('resSeg').children)b.setAttribute('aria-pressed',String(+b.dataset.n===N));sizeCanvases()}
  setSrc(r.im,name,false,false);URL.revokeObjectURL(r.url);setMode('convert');after()}};
/* 지금 캔버스에 새 레이어를 만들어 넣기. 원본(src)·변환 설정·다른 레이어는 그대로예요. */
function impToLayer(){const {info}=imp,how=imp.mode,[W,H,n]=impWH();let out;
 try{({out}=impRender())}catch(e){console.warn(e);toast('이미지를 레이어로 바꾸지 못했어요. 지금 작업은 그대로예요',5000);return}
 const d=new Map();for(let i=0;i<n*n;i++){const p=i*4;if(!out[p+3]||i%n>=W||((i/n)|0)>=H)continue;d.set(i,[out[p],out[p+1],out[p+2],255])}
 imp.opening=true;$('imp').hidden=true;URL.revokeObjectURL(imp.r.url);imp=null;
 if(!d.size){toast('넣을 그림이 남지 않았어요(전부 투명). 지금 작업은 그대로예요',5000);return}
 if(mode!=='convert')setMode('convert');
 let l;uLabel='이미지 레이어';lyOp(()=>{l={id:newLid(),name:info.name.slice(0,24),vis:true,d};const oi=ly.L.findIndex(x=>x.auto);ly.L.splice(oi>=0?oi:ly.L.length,0,l);ly.act=l.id});
 toast(`'${info.file}'을 새 레이어 '${l.name}'로 넣었어요 (${d.size}칸`+(how==='conv'?' · 도트로 변환':' · 그대로')+'). 되돌리기로 뺄 수 있어요',5000)}
$('openImg').onclick=()=>$('file').click();
document.addEventListener('keydown',e=>{if((e.ctrlKey||e.metaKey)&&!e.shiftKey&&!e.altKey&&e.key.toLowerCase()==='o'){e.preventDefault();$('file').click()}},true);

/* ===== 변환 미리보기: 적용 · 취소 ===== */
let convSess=null;/* {S:바꾸기 전 설정, sel, fin:바꾸기 전 그림} */
const CONV_LB={k:'색 수',pal:'팔레트',sat:'채도',con:'대비',bri:'밝기',bg:'배경 지우기',tol:'허용 오차',bgMode:'지우는 범위',pad:'여백',align:'세로 위치',method:'칸 색 고르기',thr:'채우는 기준',lineFix:'선 잇기',raw:'이미 도트',rawFx:'도트에 색 줄이기·보정',exact:'그대로',merge:'비슷한 색 합치기',darkBoost:'어두운 색 강조',darkUni:'어두운 색 하나로',outline:'외곽선',olW:'외곽선 굵기',olCorner:'모서리',olTone:'외곽선 색',olAuto:'가장 어두운 색',olColor:'외곽선 색',olDark:'어둡기',olSat:'외곽선 채도',olHue:'외곽선 색조',edgeCol:'튀는 색 정리',spike:'삐죽 점',olThin:'두 겹 선',olJag:'계단 점',rawClean:'떨어진 점',clean:'떨어진 점'};
function convTouch(){if(convSess||!booted)return;convSess={S:{...S},sel:sel?{...sel,m:sel.m.slice()}:null,fin:fin.slice()};$('convBar').hidden=false;syncConvBar()}
const fmtV=v=>v===true?'켬':v===false?'끔':String(v);
function convDiff(){if(!convSess)return[];return Object.keys(CONV_LB).filter(k=>String(convSess.S[k])!==String(S[k]))}
function syncConvBar(){if(!convSess)return;const d=convDiff();$('convBarN').textContent=d.length?d.slice(0,3).map(k=>`${CONV_LB[k]} ${fmtV(convSess.S[k])}→${fmtV(S[k])}`).join(' · ')+(d.length>3?` 외 ${d.length-3}개`:''):'바뀐 설정 없음';
 $('convOk').disabled=!d.length}
function convEnd(){convSess=null;const b=$('convBar');if(b)b.hidden=true}
/* 바꾼 설정 s를 쓰고 다시 변환. '이미 도트'가 바뀌면 원본을 다시 읽어요(읽는 크기가 달라요). */
function applyConvS(s){const rawCh=!!s.raw!==!!S.raw;S={...s};syncUI();if(rawCh&&srcIm)setSrc(srcIm,srcName,isSample,true);else run()}
function convApply(quiet){if(!convSess)return;const ss=convSess,ch=convDiff().length||JSON.stringify(ss.S)!==JSON.stringify(S);convEnd();cancelAnimationFrame(raf);run();
 if(!ch)return;
 redoSt.length=0;undoSt.push({conv:ss.S,lb:'변환 설정',t:Date.now()});if(undoSt.length>80)undoSt.shift();
 cmpPrev={px:ss.fin,n:N,lb:'적용 직전'};syncUndo();saveSoon();if(!quiet)toast('변환 설정을 적용했어요. 되돌리기 한 번으로 돌아갈 수 있어요');else toast('바꾼 변환 설정을 적용했어요')}
function convCancel(){if(!convSess)return;const ss=convSess;convEnd();cancelAnimationFrame(raf);applyConvS(ss.S);sel=ss.sel;render();syncUndo();saveSoon();toast('변환 설정을 바꾸기 전으로 돌렸어요')}
$('convOk').onclick=()=>convApply();$('convCancel').onclick=()=>convCancel();
/* 미리보기 중 캔버스에 그리기 시작하면 먼저 적용해요. 되돌리기(Ctrl+Z·버튼)는 미리보기 취소로. */
lcd.addEventListener('pointerdown',e=>{if(convSess&&!cmp&&$('ct').hidden&&$('iso').hidden&&e.button!==1&&!spaceDown&&!(mode==='convert'&&tool==='view'))convApply(true)},true);
document.addEventListener('keydown',e=>{if(!convSess)return;const t=e.target;if(t&&/^(INPUT|TEXTAREA|SELECT)$/.test(t.tagName)&&t.type!=='range'&&t.type!=='checkbox')return;
 if((e.ctrlKey||e.metaKey)&&e.key.toLowerCase()==='z'&&!e.shiftKey){e.preventDefault();e.stopImmediatePropagation();convCancel()}},true);
$('gUndo').addEventListener('click',e=>{if(convSess){e.stopImmediatePropagation();convCancel()}},true);

/* ===== 먼저 볼 설정: 출력 크기 · 색 수(상한) · 보정 묶음 ===== */
const KV=[...Array.from({length:23},(_,i)=>i+2),32,48,64,128];
const kIdx=k=>{let b=0;for(let i=0;i<KV.length;i++)if(Math.abs(KV[i]-k)<Math.abs(KV[b]-k))b=i;return b};
$('k').max=String(KV.length-1);
$('k').addEventListener('input',()=>{convTouch();S.k=KV[+$('k').value];syncUI();schedule()});
$('convN').addEventListener('click',e=>{const b=e.target.closest('button');if(b)askN(+b.dataset.n)});
/* 크기 바꾸기: 크기마다 그린 칸·레이어·골격이 따로라, 지금 크기에 그린 게 있고 새 크기가 비어 있으면
   새 크기는 원본에서 새로 변환돼요(골격·동작 좌표도 새로). 원본 작업은 그대로 두고 사본 작업에서 진행할 수 있게 물어봐요. */
const sizeData=n=>!!editsBy[n]&&(editsBy[n].size>0||lyBy[n].L.some(l=>!l.auto&&l.d.size)||!!rigBy[n]);
let nAskTo=0;
function askN(n){if(n===N)return;
 if(ls.get('dot32:nask')==='no'||!sizeData(N)||sizeData(n)){setN(n);return}
 nAskTo=n;$('nAskP').textContent=`${N}×${N}에서 그린 칸·레이어·골격은 이 작업의 ${N}칸에 그대로 남지만, ${n}×${n}로 옮겨지지는 않아요. ${n}칸은 원본 이미지에서 새로 변환하고 골격·동작 좌표도 새로 잡아요. 지금 작업을 그대로 두고 사본 작업에서 ${n}칸으로 진행할 수 있어요.`;
 $('nAskNo').checked=false;$('nAsk').hidden=false;$('nAskCopy').focus()}
$('nAskHere').onclick=()=>{$('nAsk').hidden=true;if($('nAskNo').checked)ls.set('dot32:nask','no');setN(nAskTo)};
$('nAskCopy').onclick=async()=>{$('nAsk').hidden=true;const n=nAskTo;if(convSess)convApply(true);await saveNow();
 const d0=structuredClone(snap());d0.src=await srcToBlob();const d=prepWork(d0);if(!d){toast('사본을 만들지 못했어요');return}
 const from=workName;d.id=newWid();d.wname=(from||'작업')+' 사본 ('+n+')';d.autoName=false;d.N=n;
 applyWork(d,()=>{saveNow();toast(`'${from}'은 그대로 두고 사본 작업에서 ${n}×${n}로 진행해요`,4000)})};
const PRESETS={off:{pal:'auto',k:24,sat:0,con:0,bri:0,darkBoost:0,darkUni:false,lineFix:false},legacy:{pal:'auto',k:12,sat:15,con:10,bri:0},more:{pal:'auto',k:24,sat:15,con:10,bri:0}};
for(const b of document.querySelectorAll('[data-preset]'))b.onclick=()=>{convTouch();Object.assign(S,PRESETS[b.dataset.preset]);syncUI();schedule()};
function syncFlow(){
 $('k').value=String(kIdx(S.k));
 const pr=protBy[N],pc=pr&&pr.size?colorsOf((()=>{const a=new Uint8ClampedArray(N*N*4);for(const [i,c] of pr)if(i<N*N)a.set(c,i*4);return a})()).size:0;
 $('kV').textContent=`${S.k}색`+(src&&(!S.raw||S.rawFx)&&S.pal==='auto'?` · 결과 ${convColors}색`:'');
 $('kNote').textContent=S.raw&&!S.rawFx||S.pal!=='auto'||!src?'':convColors>S.k?`보호한 칸의 색(${pc}색)을 그대로 두느라 목표보다 ${convColors-S.k}색 많아요.`:convColors<S.k?'원본에 색이 목표보다 적어서 그만큼만 써요(색을 늘리지 않아요).':'';
 for(const b of $('convN').children)b.setAttribute('aria-pressed',String(+b.dataset.n===N));
 for(const b of document.querySelectorAll('[data-preset]')){const p=PRESETS[b.dataset.preset];b.setAttribute('aria-pressed',String(Object.keys(p).every(k=>S[k]===p[k])))}
 $('corrNote').textContent=S.sat||S.con||S.bri||S.darkBoost?`보정이 켜져 있어요(채도 ${S.sat>0?'+':''}${S.sat} · 대비 ${S.con>0?'+':''}${S.con} · 밝기 ${S.bri>0?'+':''}${S.bri}${S.darkBoost?' · 어두운 색 강조 '+S.darkBoost+'%':''}).`:'보정이 꺼져 있어요. 원본과 달라 보이는 부분은 색 수 제한과 크기 축소 때문이에요.';
 const bs=$('bgState');if(bs){const t=!isSample&&srcInfo;bs.hidden=!t;if(t)bs.textContent=S.raw&&S.exact&&!S.rawFx?'그대로 열기: 픽셀·투명도를 1:1로 옮기는 중 (배경 지우기 안 함)':srcInfo.transparent?(S.bg?'투명 배경인데 배경 지우기가 켜져 있어요':'투명 배경 유지 중 · 배경 지우기 꺼짐 (아래에서 켤 수 있어요)'):(S.bg?'불투명 배경 · 배경 지우기 켜짐':'불투명 배경 · 배경 지우기 꺼짐')}
 syncConvBar();if(typeof fxSync==='function')fxSync()}

/* ===== PNG 빠른 저장 ===== */
const qsBase=()=>((isSample&&typeof workName!=='undefined'?workName:srcName)||'sprite').replace(/[^\w가-힣-]+/g,'_');
const rgbCount=px=>{const m=new Set();for(let p=0;p<px.length;p+=4)if(px[p+3])m.add(px[p]<<16|px[p+1]<<8|px[p+2]);return m.size};
function qsName(v){return `${qsBase()}_${N}x${N}_${rgbCount(fin)}c_v${String(v).padStart(2,'0')}.png`}
function afterRender(nc){const el=$('qsInfo');if(el){el.textContent=`${szL(N)} · ${nc}색`;$('qsBtn').title=`지금 보이는 그림을 원래 크기(${szL(N)}) 투명 PNG로 저장해요. 다음 파일 이름: ${qsName(qsVer+1)}`}}
async function quickSave(){if(convSess){$('qsAsk').hidden=false;$('qsApply').focus();return}
 dropFloat();qsVer++;const name=qsName(qsVer);saveSoon();
 const b=await png1Blob();offer(name,b,(n,bb)=>showPng(pngCanvas(1),n,bb))}
$('qsBtn').onclick=quickSave;
$('qsApply').onclick=()=>{$('qsAsk').hidden=true;convApply(true);quickSave()};
