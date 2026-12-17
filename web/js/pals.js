/* ---------- 내 팔레트: 저장·불러오기 ----------
   이 브라우저(localStorage 'dot32:pals')에 이름 붙은 색 묶음으로 남아요. 지금 그림 색이나 명암 줄을 팔레트로 저장하고,
   .hex(한 줄에 한 색)·.gpl·.txt 파일을 불러오거나 .hex로 내보내요. 색을 누르면 주색, 오른쪽 클릭은 보조색. */
let pals=[];try{const v=JSON.parse(ls.get('dot32:pals')||'[]');if(Array.isArray(v))pals=v.filter(p=>p&&Array.isArray(p.c))}catch(e){}
const palsSave=()=>{ls.set('dot32:pals',JSON.stringify(pals));renderPals()};
function renderPals(){const box=$('palsList');box.textContent='';$('palsEmpty').hidden=pals.length>0;
 pals.forEach((p,pi)=>{const d=document.createElement('div');d.className='palrow';const nm=document.createElement('input');nm.className='txt';nm.value=p.name;nm.maxLength=24;nm.setAttribute('aria-label','팔레트 이름');nm.addEventListener('keydown',ev=>ev.stopPropagation());nm.addEventListener('change',()=>{p.name=nm.value.trim().slice(0,24)||p.name;palsSave()});
  const sw=document.createElement('div');sw.className='pal';const ch=hex(cur);for(const h of p.c)sw.appendChild(swatch(h,h===ch,()=>{pickColor(unhex(h))}));
  const ex=document.createElement('button');ex.type='button';ex.className='sb';ex.textContent='내보내기';ex.onclick=()=>offer((p.name||'palette').replace(/[\\/:*?"<>|]/g,'_')+'.hex',new Blob([p.c.map(h=>h.slice(1)).join('\n')+'\n'],{type:'text/plain'}),(n,data)=>{toast('내려받기가 막혀 있어요')});
  const rm=document.createElement('button');rm.type='button';rm.className='sb';rm.textContent='지우기';rm.onclick=()=>{pals.splice(pi,1);palsSave();toast('팔레트를 지웠어요')};
  const row=document.createElement('div');row.className='row';row.append(nm,ex,rm);d.append(row,sw);box.appendChild(d)})}
function addPal(name,cols){cols=[...new Set(cols.map(h=>h.toLowerCase()))].slice(0,256);if(!cols.length){toast('색이 없어요');return}pals.push({name:name.slice(0,24),c:cols});palsSave();toast(`팔레트 '${name}'을 저장했어요 (${cols.length}색)`)}
$('palsFromPic').onclick=()=>{const m=colorsOf(fin);const cols=[...m].sort((a,b)=>b[1]-a[1]).map(e=>e[0]);addPal(`${workName||'그림'} 색`,cols)};
$('palsFromRamp').onclick=()=>addPal('명암 줄 '+hex(rampBase),rampOf(rampBase));
$('palsFile').addEventListener('change',async e=>{const f=e.target.files[0];e.target.value='';if(!f)return;const t=await f.text(),cols=[];
 for(const line of t.split(/\r?\n/)){const s=line.trim();if(!s||s.startsWith('#')&&!/^#[0-9a-f]{6}$/i.test(s)||/^(GIMP|Name|Columns)/i.test(s))continue;let m=s.match(/^#?([0-9a-f]{6})\b/i);if(m){cols.push('#'+m[1]);continue}m=s.match(/^(\d+)\s+(\d+)\s+(\d+)/);if(m)cols.push(hex([+m[1],+m[2],+m[3]]))}
 addPal(f.name.replace(/\.[^.]+$/,''),cols)});
renderPals();
