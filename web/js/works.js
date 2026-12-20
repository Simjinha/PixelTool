/* ---------- 작업 목록 + 작업별 저장 (IndexedDB) ----------
   'dot32' DB의 'work' 저장소에 작업마다 한 덩어리로 저장해요.
   키: 'index' = [{id,name,t,thumb}] 목록, 'cur' = 지금 연 작업 id, 'w:<id>' = 작업 본체.
   본체에는 원본 이미지(PNG Blob), 설정, 손본 칸, 골격, 동작, 되돌리기 기록(손보기·골격·동작)까지 들어가서
   다른 작업에 갔다 와도, 새로고침해도 그대로 이어져요. 예전 'current' 키는 처음 열 때 작업 하나로 옮겨요. */
const DB_NAME='dot32',DB_STORE='work';
let srcVer=0,blobVer=-1,srcBlob=null,saveT=0,booted=false;
let works=[],curId=null,workName='',autoName=true;
const idb=(()=>{let p=null;return()=>p||(p=new Promise((res,rej)=>{if(!window.indexedDB){rej(new Error('IndexedDB 없음'));return}const q=indexedDB.open(DB_NAME,1);q.onupgradeneeded=()=>{if(!q.result.objectStoreNames.contains(DB_STORE))q.result.createObjectStore(DB_STORE)};q.onsuccess=()=>res(q.result);q.onerror=()=>rej(q.error);q.onblocked=()=>rej(new Error('blocked'))}))})();
const idbGet=k=>idb().then(db=>new Promise((res,rej)=>{const q=db.transaction(DB_STORE,'readonly').objectStore(DB_STORE).get(k);q.onsuccess=()=>res(q.result??null);q.onerror=()=>rej(q.error)}));
const idbTx=fn=>idb().then(db=>new Promise((res,rej)=>{const t=db.transaction(DB_STORE,'readwrite');fn(t.objectStore(DB_STORE));t.oncomplete=()=>res();t.onerror=t.onabort=()=>rej(t.error)}));
const newWid=()=>'w'+Date.now().toString(36)+Math.random().toString(36).slice(2,6);
const srcToBlob=()=>{if(isSample)return Promise.resolve(null);if(srcFile)return Promise.resolve(srcFile);if(blobVer===srcVer)return Promise.resolve(srcBlob);const v=srcVer;return new Promise(r=>srcCanvas.toBlob(r,'image/png')).then(b=>{if(v===srcVer){srcBlob=b;blobVer=v}return b})};
const thumb=()=>{try{const c=document.createElement('canvas'),t=Math.min(N*2,256);c.width=c.height=t;const x=c.getContext('2d');x.imageSmoothingEnabled=N*2>t;x.drawImage($('p1'),0,0,t,t);return c.toDataURL('image/png')}catch(e){return ''}};
const snap=()=>({v:2,id:curId,wname:workName,autoName,S,N,mode,AN,anim,selK,...Object.fromEntries(SIZES.flatMap(n=>[['e'+n,cmEnc(editsBy[n])],['r'+n,rigBy[n]],['u'+n,undoBy[n].map(serU)],['l'+n,serLy(lyBy[n])],['p'+n,[...protBy[n]]]])),ramps,qsVer,vers:vers.map(serVer),
 sizes:SIZES.slice(),rU:rigUndo.slice(),aU:aUndo.slice(),space:typeof spaceSnap==='function'?spaceSnap():undefined,fb:typeof finBy!=='undefined'?{...finBy}:undefined,name:srcName,sample:isSample,srcInfo,t:Date.now()});
function upsertIndex(e){const i=works.findIndex(w=>w.id===e.id);if(i<0)works.unshift(e);else works[i]=e;works.sort((a,b)=>b.t-a.t)}
let saving=Promise.resolve();
/* 상태는 부른 순간에 찍어 두고(작업을 바꿔도 섞이지 않게) 저장만 차례로 해요. */
/* 큰 캔버스 저장: IndexedDB에 한 번에 아주 큰 값을 넣으면 Chrome이 저장에 실패해요. 그래서
   칸 지도 묶음(cmEnc)의 배열은 같은 배열을 한 번만 모아 큰 Blob 몇 개(cmP·cmH)로, 1MB 넘는 typed array는 Blob 하나({tb,tt})로 바꿔 넣고,
   읽을 때 unpackWork로 되돌려요. 되돌리기 기록끼리 같이 쓰는 묶음은 한 번만 저장돼요. */
const PKN=1024,TYPED={Uint8ClampedArray,Uint8Array,Int8Array,Uint16Array,Int16Array,Uint32Array,Int32Array,Float32Array,Float64Array};
function packWork(d){const iP=new Map(),iH=new Map(),P=[],H=[],ix=(a,L,M)=>{let i=M.get(a);if(i===undefined){i=L.length;L.push(a);M.set(a,i)}return i};
 const walk=o=>{if(o instanceof Blob)return o;if(ArrayBuffer.isView(o))return o.byteLength>(1<<20)?{tb:new Blob([o]),tt:o.constructor.name}:o;
  if(o.cm===1&&Array.isArray(o.k))return{cm:2,k:o.k,p:o.p.map(a=>ix(a,P,iP)),h:o.h.map(a=>ix(a,H,iH))};
  if(Array.isArray(o)){for(let i=0;i<o.length;i++){const v=o[i];if(v&&typeof v==='object')o[i]=walk(v)}return o}
  for(const k in o){const v=o[k];if(v&&typeof v==='object')o[k]=walk(v)}return o};
 walk(d);const blobs=L=>{const out=[];for(let i=0;i<L.length;i+=PKN)out.push(new Blob(L.slice(i,i+PKN)));return out};
 if(P.length){d.cmP=blobs(P);d.cmH=blobs(H)}return d}
async function unpackWork(d){if(!d||typeof d!=='object')return d;const rd=L=>Array.isArray(L)?Promise.all(L.map(b=>b.arrayBuffer())):Promise.resolve([]);
 const [P,H]=await Promise.all([rd(d.cmP),rd(d.cmH)]);delete d.cmP;delete d.cmH;
 const view=(B,i,sz,T)=>{const b=B[Math.floor(i/PKN)],o=(i%PKN)*sz;return b&&b.byteLength>=o+sz?new T(b,o,sz):null},tbs=[];
 const walk=o=>{if(o instanceof Blob||ArrayBuffer.isView(o))return o;
  if(o.cm===2&&Array.isArray(o.k))return{cm:1,k:o.k,p:o.p.map(i=>view(P,i,16384,Uint8ClampedArray)),h:o.h.map(i=>view(H,i,4096,Uint8Array))};
  if(o.tb instanceof Blob){tbs.push(o);return o}
  if(Array.isArray(o)){for(let i=0;i<o.length;i++){const v=o[i];if(v&&typeof v==='object')o[i]=walk(v)}return o}
  for(const k in o){const v=o[k];if(v&&typeof v==='object')o[k]=walk(v)}return o};
 walk(d);if(!tbs.length)return d;
 await Promise.all(tbs.map(async o=>{const T=TYPED[o.tt];o.arr=T?new T(await o.tb.arrayBuffer()):null}));
 const put=o=>{if(o instanceof Blob||ArrayBuffer.isView(o))return o;if(o.tb instanceof Blob)return o.arr;
  if(Array.isArray(o)){for(let i=0;i<o.length;i++){const v=o[i];if(v&&typeof v==='object')o[i]=put(v)}return o}
  for(const k in o){const v=o[k];if(v&&typeof v==='object')o[k]=put(v)}return o};
 return put(d)}
function saveNow(){clearTimeout(saveT);if(!booted||!curId)return saving;
 const d=packWork(structuredClone(snap())),bp=srcToBlob(),th=thumb();
 const e={id:d.id,name:d.wname,t:d.t,thumb:th};upsertIndex(e);renderWorkBar();
 saving=saving.then(()=>bp).then(b=>{d.src=b;const idx=works.map(w=>({...w}));return idbTx(s=>{s.put(d,'w:'+d.id);s.put(idx,'index');s.put(d.id,'cur')})}).then(()=>{saveFailed=false}).catch(err=>{console.warn('작업 저장 실패',err);saveFail(err)});
 return saving}
/* 저장 실패(대개 저장 공간 부족): 이미 저장된 작업·버전은 지우지 않고, 방법을 알려 줘요. 같은 안내는 한 번만. */
let saveFailed=false;
function saveFail(err){if(saveFailed)return;saveFailed=true;const q=err&&(err.name==='QuotaExceededError'||/quota|space/i.test(String(err.message||err)));
 toast((q?'저장 공간이 부족해서 이 작업을 저장하지 못했어요.':'이 작업을 저장하지 못했어요.')+' 쓰지 않는 작업이나 버전을 지우거나, PNG 빠른 저장으로 내려받아 두세요. 다음 변경 때 다시 저장해 봐요',7000)}
function saveSoon(){if(!booted)return;clearTimeout(saveT);saveT=setTimeout(saveNow,400)}
for(const ev of ['pointerup','keyup','change','input','drop','paste'])document.addEventListener(ev,saveSoon,{capture:true,passive:true});
document.addEventListener('visibilitychange',()=>{if(document.visibilityState==='hidden')saveNow()});
window.addEventListener('pagehide',saveNow);

function prepWork(d){
 if(!d||(d.v!==1&&d.v!==2))return null;
 if(!SIZES.includes(d.N)&&!(Array.isArray(d.sizes)&&d.sizes.includes(d.N)))delete d.N;
 if(d.mode==='engine')d.mode='anim';if(!['convert','rig','anim'].includes(d.mode))delete d.mode;
 if(d.src instanceof Blob&&!d.sample){d.name=d.name||'image';d.srcBlob=d.src;d.src=URL.createObjectURL(d.src)}else delete d.src;
 return d;
}
/* 작업 하나를 화면에 펼쳐요. d가 비어 있으면 기본 설정 + 예시 이미지로 된 새 작업. */
function applyWork(d,done){
 d=d||{};booted=false;clearTimeout(saveT);
 curId=d.id||curId;workName=d.wname||d.name||'새 작업';autoName=d.autoName!==undefined?!!d.autoName:!d.wname;
 S={...DEF,...(d.S||{})};
 dropFloat();sel=null;resetSizes();if(Array.isArray(d.sizes))for(const n of d.sizes)if(n>=8&&n<=MAXW&&!STD.includes(n))ensureSize(n);if(!SIZES.includes(N))N=32;for(const n of SIZES){protBy[n]=new Map(d['p'+n]||[]);editsBy[n]=cmDec(d['e'+n]);undoBy[n]=(d['u'+n]||[]).map(deU).filter(Boolean);rigBy[n]=d['r'+n]||null;lyBy[n]=deLy(d['l'+n])}
 ramps=Array.isArray(d.ramps)?d.ramps.filter(r=>Array.isArray(r)):[];
 if(typeof spaceLoad==='function')spaceLoad(d);
 qsVer=+d.qsVer||0;vers=Array.isArray(d.vers)?d.vers.map(deVer).filter(Boolean):[];if(typeof convEnd==='function')convEnd();if(typeof cmpEnd==='function')cmpEnd();
 AN=Array.isArray(d.AN)&&d.AN.length?d.AN:clone(DEF_ANIMS);
 anim=d.anim&&AN.some(a=>a.id===d.anim)?d.anim:AN[0].id;
 selK=d.selK&&PNAME[d.selK]?d.selK:'head';
 aUndo=Array.isArray(d.aU)?d.aU.slice():[];rigUndo=Array.isArray(d.rU)?d.rU.slice():[];
 fi=0;acc=0;R=null;rigDirty=true;pending=null;rsel=null;
 edits=editsBy[N];undoSt=undoBy[N];ly=lyBy[N];
 mode=d.mode||mode;redoSt=[];rigRedo=[];aRedo=[];
 sizeCanvases();syncUI();syncPlay();document.body.dataset.mode=mode;renderWorkBar();
 const go=()=>{if(d.N&&d.N!==N)setN(d.N);setMode(mode);booted=true;done&&done()};
 /* 원본: PNG면 직접 풀어서(반투명 색 그대로) 써요. srcInfo는 불러올 때 저장해 둔 것. */
 srcPx=null;srcFile=d.srcBlob||null;srcInfo=d.srcInfo||null;
 if(d.src){const im=new Image(),pxP=d.srcBlob&&d.srcBlob.type!=='image/jpeg'&&pngIOok?d.srcBlob.arrayBuffer().then(decodePNG).catch(()=>null):Promise.resolve(null);
  im.onload=()=>pxP.then(px=>{if(px&&px.w===im.naturalWidth&&px.h===im.naturalHeight)srcPx={...px,im};setSrc(im,d.name||'image',false,true);if(d.src.startsWith('blob:'))URL.revokeObjectURL(d.src);go()});
  im.onerror=()=>{loadSample(true);go()};im.src=d.src}else{loadSample(true);go()}
}
async function openWork(id,stay){
 if(id===curId){closeWorks();return}
 await saveNow();
 let d=null;try{d=prepWork(await unpackWork(await idbGet('w:'+id)))}catch(e){console.warn(e)}
 if(!d){toast('작업을 읽지 못했어요');return}
 d.id=id;
 applyWork(d,()=>{saveNow();if(stay)renderWorkList();else{closeWorks();toast(`'${workName}' 작업을 열었어요`)}});
}
async function newWork(){
 await saveNow();
 const id=newWid(),n=works.length+1;
 applyWork({id,wname:'새 작업 '+n,autoName:true,mode:'convert'},()=>{saveNow();closeWorks();showTab('c','conv');toast('새 작업을 만들었어요. 이미지를 불러오거나 바로 그려요')});
}
async function delWork(id){
 works=works.filter(w=>w.id!==id);
 try{await saving;await idbTx(s=>{s.delete('w:'+id);s.put(works.map(w=>({...w})),'index')})}catch(e){console.warn(e)}
 if(id===curId){curId=null;if(works.length)await openWork(works[0].id,true);else await newWork()}
 renderWorkList();toast('작업을 지웠어요');
}
function renameWork(id,name){name=name.trim().slice(0,40);if(!name)return;
 if(id===curId){workName=name;autoName=false;saveNow();return}
 const w=works.find(x=>x.id===id);if(!w)return;w.name=name;
 idbGet('w:'+id).then(d=>{if(!d)return;d.wname=name;d.autoName=false;return idbTx(s=>{s.put(d,'w:'+id);s.put(works.map(w=>({...w})),'index')})}).catch(e=>console.warn(e));
}
const ago=t=>{const s=(Date.now()-t)/1000;if(s<60)return '방금';if(s<3600)return Math.floor(s/60)+'분 전';if(s<86400)return Math.floor(s/3600)+'시간 전';const d=new Date(t);return `${d.getMonth()+1}월 ${d.getDate()}일`};
function renderWorkBar(){const el=$('wName');if(el)el.textContent=workName||'새 작업'}
function renderWorkList(){
 const ul=$('wlList');ul.textContent='';
 for(const w of works){
  const li=document.createElement('li');li.className='wi'+(w.id===curId?' on':'');
  const im=document.createElement('img');im.alt='';if(w.thumb)im.src=w.thumb;
  const mid=document.createElement('div');mid.className='wmid';
  const nm=document.createElement('input');nm.className='txt';nm.value=w.name;nm.maxLength=40;nm.setAttribute('aria-label','작업 이름');
  nm.addEventListener('change',()=>{renameWork(w.id,nm.value);w.name=nm.value.trim()||w.name;nm.value=w.name;renderWorkBar()});
  nm.addEventListener('keydown',e=>{e.stopPropagation();if(e.key==='Enter')nm.blur()});
  const meta=document.createElement('span');meta.className='note';meta.textContent=(w.id===curId?'지금 여는 중 · ':'')+ago(w.t);
  mid.append(nm,meta);
  const op=document.createElement('button');op.type='button';op.className='btn pri';op.textContent=w.id===curId?'이어서 하기':'열기';op.onclick=()=>openWork(w.id);
  const del=document.createElement('button');del.type='button';del.className='btn';del.textContent='삭제';
  del.onclick=()=>{if(del.dataset.sure){delWork(w.id)}else{del.dataset.sure='1';del.textContent='정말 삭제';setTimeout(()=>{if(del.isConnected){delete del.dataset.sure;del.textContent='삭제'}},3000)}};
  li.append(im,mid,op,del);ul.appendChild(li);
 }
 $('wlEmpty').hidden=works.length>0;
}
function openWorks(){pause();saveNow();renderWorkList();$('wl').hidden=false}
function closeWorks(){$('wl').hidden=true}
$('wListBtn').onclick=openWorks;
$('wlNew').onclick=newWork;

async function boot(){
 let d=null;
 try{
  works=(await idbGet('index'))||[];
  const id=await idbGet('cur');
  if(id)d=prepWork(await unpackWork(await idbGet('w:'+id)));
  if(!d&&works.length)d=prepWork(await unpackWork(await idbGet('w:'+works[0].id)));
  if(!d){const old=prepWork(await idbGet('current'));if(old){old.id=newWid();old.wname=old.name&&!old.sample?old.name:'내 작업';d=old}}
 }catch(e){console.warn('저장된 작업을 읽지 못했어요',e)}
 if(d){if(!d.id)d.id=works[0]?.id||newWid();curId=d.id;d.restored=true}else{curId=newWid();d={id:curId,wname:'새 작업 1',autoName:true}}
 applyWork(d,()=>{if(d.restored)toast(`'${workName}' 작업을 불러왔어요`);saveNow().then(()=>idbTx(s=>s.delete('current'))).catch(()=>{})});
 setTimeout(getDL,0);
}
boot();
try{navigator.storage?.persist?.()}catch(e){}
