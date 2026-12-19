/* ---------- 보기 설정: 굵은 격자 간격, 안내선과 붙이기, 참고 이미지 / 단축키 표와 바꾸기 / 작업 내역 ---------- */
let vx={step:8,guides:{},snap:true,ref:{on:true,op:40,under:false}};
try{const v=JSON.parse(ls.get('dot32:vx')||'null');if(v)vx={...vx,...v,ref:{...vx.ref,...(v.ref||{})}}}catch(e){}
const vxSave=()=>{ls.set('dot32:vx',JSON.stringify(vx));renderVx();render()};
const guidesN=()=>vx.guides[N]=vx.guides[N]||[];
/* 안내선은 칸 경계(p = 0~N)에 그어요. 붙이기를 켜면 직선·사각형·선택·그라데이션의 끝점이 1칸 안의 안내선 쪽 칸으로 붙어요. */
const SNAP_TOOLS=new Set(['line','rect','sel','grad']);
function snapCell(p){if(!vx.snap||!SNAP_TOOLS.has(tool)||mode!=='convert')return p;let {x,y}=p;
 for(const g of guidesN()){if(g.o==='v'){if(Math.abs(x-g.p)<=1)x=x<g.p?g.p-1:g.p;}else{if(Math.abs(y-g.p)<=1)y=y<g.p?g.p-1:g.p}}
 return{x:clamp(x,0,N-1),y:clamp(y,0,N-1)}}
function drawGuides(lx,e,lw){if(mode!=='convert')return;for(const g of guidesN()){lx.fillStyle='rgba(0,170,255,.9)';if(g.o==='v')lx.fillRect(e(g.p)-lw,0,2*lw,W);else lx.fillRect(0,e(g.p)-lw,W,2*lw)}}
/* 참고 이미지: 캔버스 크기에 맞춰 반투명하게 위나 아래에 깔아요. 그리기는 그대로 돼요. 이 화면을 닫으면 사라지지 않게 작은 그림으로 이 브라우저에 남겨요. */
let refImg=null;{const d=ls.get('dot32:ref');if(d){const im=new Image();im.onload=()=>{refImg=im;render()};im.src=d}}
/* rr = [x,y,크기]: 애니메이션에서는 그림 칸(N×N) 자리에 깔아요 */
function drawRef(lx,where,rr){if(!refImg||!vx.ref.on||(mode!=='convert'&&!(mode==='anim'&&rr))||(where==='under')!==!!vx.ref.under)return;const [ox,oy,Z]=rr||[0,0,W],iw=refImg.naturalWidth,ih=refImg.naturalHeight,s=Math.min(Z/iw,Z/ih);lx.save();lx.globalAlpha=vx.ref.op/100;lx.imageSmoothingEnabled=true;lx.drawImage(refImg,ox+(Z-iw*s)/2,oy+(Z-ih*s)/2,iw*s,ih*s);lx.restore()}
$('vxRefFile').addEventListener('change',e=>{const f=e.target.files[0];e.target.value='';if(!f)return;const im=new Image();im.onload=()=>{const c=document.createElement('canvas'),s=Math.min(1,512/Math.max(im.width,im.height));c.width=Math.round(im.width*s);c.height=Math.round(im.height*s);c.getContext('2d').drawImage(im,0,0,c.width,c.height);const d=c.toDataURL('image/jpeg',.85);ls.set('dot32:ref',d);const j=new Image();j.onload=()=>{refImg=j;vx.ref.on=true;vxSave();toast('참고 이미지를 깔았어요')};j.src=d};im.src=URL.createObjectURL(f)});
$('vxRefClear').onclick=()=>{refImg=null;try{localStorage.removeItem('dot32:ref')}catch(e){}vxSave()};
$('vxRefOn').addEventListener('change',()=>{vx.ref.on=$('vxRefOn').checked;vxSave()});
$('vxRefOp').addEventListener('input',()=>{vx.ref.op=+$('vxRefOp').value;vxSave()});
$('vxRefPos').addEventListener('click',e=>{const b=e.target.closest('button');if(!b)return;vx.ref.under=b.dataset.v==='under';vxSave()});
$('vxStep').addEventListener('change',()=>{vx.step=+$('vxStep').value;vxSave()});
$('vxSnap').addEventListener('change',()=>{vx.snap=$('vxSnap').checked;vxSave()});
$('vxAdd').onclick=()=>{const o=$('vxO').value,p=clamp(Math.round(+$('vxP').value),0,N);const G=guidesN();if(!G.some(g=>g.o===o&&g.p===p))G.push({o,p});vxSave()};
$('vxMid').onclick=()=>{const G=guidesN();for(const o of ['v','h'])if(!G.some(g=>g.o===o&&g.p===N/2))G.push({o,p:N/2});vxSave()};
$('vxClearG').onclick=()=>{vx.guides[N]=[];vxSave()};
function renderVx(){$('vxStep').value=String(vx.step);$('vxSnap').checked=vx.snap;$('vxRefOn').checked=vx.ref.on;$('vxRefOp').value=vx.ref.op;$('vxRefOpV').textContent=vx.ref.op+'%';for(const b of $('vxRefPos').children)b.setAttribute('aria-pressed',String((b.dataset.v==='under')===!!vx.ref.under));
 $('vxRefState').textContent=refImg?'깔린 이미지 있음':'아직 없어요';$('vxP').max=N;const box=$('vxList');box.textContent='';
 for(const [k,g] of guidesN().entries()){const b=document.createElement('button');b.type='button';b.className='sb chip';b.textContent=`${g.o==='v'?'세로':'가로'} ${g.p} ✕`;b.onclick=()=>{guidesN().splice(k,1);vxSave()};box.appendChild(b)}}
$('bView').onclick=()=>{renderVx();$('vset').hidden=false};
/* ---------- 단축키 ---------- */
const KEY_DEF={view:'h',pen:'b',erase:'e',fill:'g',line:'l',rect:'u',pick:'i',sel:'m',lasso:'q',wand:'w',swap:'r',reduce:'d',smudge:'s',grad:'j',vpen:'p',vbrush:'y',vsel:'a',vshape:'o'};
let keymap={...KEY_DEF};try{const v=JSON.parse(ls.get('dot32:keys')||'null');if(v)for(const t in KEY_DEF)if(typeof v[t]==='string'&&v[t].length===1)keymap[t]=v[t]}catch(e){}
const keyTool=k=>Object.keys(keymap).find(t=>keymap[t]===k)||(k==='v'&&!Object.values(keymap).includes('v')?'view':null);
let keyWait=null;
function syncKbd(){for(const b of document.querySelectorAll('.tb[data-t]')){const t=b.dataset.t,kb=b.querySelector('kbd');if(kb&&keymap[t])kb.textContent=keymap[t].toUpperCase()}}
function renderKeys(){const tb=$('keysList');tb.textContent='';for(const t of Object.keys(KEY_DEF)){const tr=document.createElement('tr'),a=document.createElement('td'),c=document.createElement('td'),bt=document.createElement('button');a.textContent=TOOL_NAME[t]||t;bt.type='button';bt.className='sb';bt.textContent=keyWait===t?'키를 누르세요…':keymap[t].toUpperCase();bt.onclick=()=>{keyWait=t;renderKeys()};c.appendChild(bt);tr.append(a,c);tb.appendChild(tr)}}
document.addEventListener('keydown',e=>{if(!keyWait)return;e.preventDefault();e.stopImmediatePropagation();if(e.key==='Escape'){keyWait=null;renderKeys();return}const k=e.key.toLowerCase();
 if(k.length!==1||!/[a-z]/.test(k)){toast('알파벳 한 글자만 쓸 수 있어요');return}if(['x'].includes(k)){toast('X는 주색·보조색 바꾸기라 못 써요');return}
 const other=Object.keys(keymap).find(t=>keymap[t]===k&&t!==keyWait);if(other){keymap[other]=keymap[keyWait];toast(`${TOOL_NAME[other]}와 키를 바꿨어요`)}keymap[keyWait]=k;keyWait=null;ls.set('dot32:keys',JSON.stringify(keymap));syncKbd();renderKeys()},true);
$('keysReset').onclick=()=>{keymap={...KEY_DEF};ls.set('dot32:keys',JSON.stringify(keymap));syncKbd();renderKeys()};
$('bKeys').onclick=()=>{keyWait=null;renderKeys();$('keys').hidden=false};
syncKbd();
/* ---------- 작업 내역(그리기 공간) ---------- */
const hm=t=>{if(!t)return'';const d=new Date(t);return d.getHours().toString().padStart(2,'0')+':'+d.getMinutes().toString().padStart(2,'0')};
function renderHist(){const ul=$('histList');if(!ul)return;ul.textContent='';const add=(txt,cls,fn,t)=>{const li=document.createElement('li');li.className='hrow '+cls;const s=document.createElement('span');s.textContent=txt;const m=document.createElement('small');m.textContent=hm(t);li.append(s,m);if(fn)li.onclick=fn;ul.appendChild(li)};
 const n=undoSt.length;add('처음 상태','past',n?()=>histGo(0):null);
 undoSt.forEach((u,i)=>add(`${i+1}. ${u.lb||'편집'}`,i===n-1?'now':'past',i===n-1?null:()=>histGo(i+1),u.t));
 for(let j=redoSt.length-1,k=1;j>=0;j--,k++){const u=redoSt[j];add(`${n+k}. ${u.lb||'편집'} (되돌린 것)`,'future',()=>histGo(n+k),u.t)}
 $('histNote').textContent=n||redoSt.length?`되돌리기 ${n}개 · 다시 하기 ${redoSt.length}개. 줄을 누르면 그 단계로 한 번에 가요.`:'아직 기록이 없어요.';
 const now=ul.querySelector('.now');if(now)now.scrollIntoView({block:'nearest'})}
function histGo(k){if(mode!=='convert')return;let g=0;while(undoSt.length>k&&g++<200)undoEdit();while(undoSt.length<k&&redoSt.length&&g++<400)undoEdit(true);syncUndo();renderHist();saveSoon()}
