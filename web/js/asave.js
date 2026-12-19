/* ---------- 동작(애니메이션)별 저장 ----------
   동작 탭 '이 동작 저장': 지금 동작 하나만 GIF · 가로 줄 PNG · 동작 파일(.json)로 내려받고, 동작 파일을 다른 작업에서 새 동작으로 불러와요.
   '모든 동작 따로 저장'은 동작마다 세 파일을 ZIP 하나에 담아요.
   그림은 composite(장마다 위치 옮김·효과·애니메이션 레이어 포함, 사방 여백 포함)라 미리보기와 같아요.
   동작 파일 = {type:'dot-anim',v:1,n:N,anim} — 장(위치·회전·표정·고친 칸)·레이어·벡터 선을 그대로 담아요. 칸 데이터는 크기(n)를 같이 저장해서 다른 크기 작업에서도 배율에 맞춰 보여요. */
let asK=+(ls.get('dot32:asK')||2)||2;
const asSafe=s=>String(s||'anim').replace(/[^\w가-힣-]+/g,'_');
/* 파일 이름은 동작 id(영문)로: 한글 이름은 일부 브라우저·압축 프로그램에서 깨져요. 이름은 파일 안에 그대로 있어요 */
const asBase=a=>fileBase()+'_'+asSafe(a.id);
function asFrames(a){ensureRig();return a.frames.map(fr=>{const C=composite(fr);return{V:C.V,px:C.px,d:fr.d}})}
function asGif(a,k){const F=asFrames(a),V=F[0].V;return encodeGIF(V*k,V*k,F.map(f=>({px:scalePx(V,V,f.px,k),d:f.d})))}
function asStrip(a,k){const F=asFrames(a),V=F[0].V,w=V*F.length,px=new Uint8ClampedArray(w*V*4);F.forEach((f,c)=>{for(let y=0;y<V;y++)px.set(f.px.subarray(y*V*4,(y+1)*V*4),(y*w+c*V)*4)});return{w:w*k,h:V*k,px:scalePx(w,V,px,k),cell:V*k,n:F.length}}
function asFile(a){return JSON.stringify({type:'dot-anim',v:1,n:N,anim:a})}
const asBlobPng=async(w,h,px)=>{const c=document.createElement('canvas');c.width=w;c.height=h;c.getContext('2d').putImageData(new ImageData(px,w,h),0,0);return toBlob(c)};
async function asSave(kind){const a=curA(),k=asK;pause();
 if(kind==='gif'){const n=asBase(a)+(k>1?`_x${k}`:'')+'.gif';offer(n,new Blob([asGif(a,k)],{type:'image/gif'}),()=>toast('내려받기가 막혀 있어요'));return}
 if(kind==='png'){const S=asStrip(a,k),n=asBase(a)+(k>1?`_x${k}`:'')+'.png',b=await asBlobPng(S.w,S.h,S.px);offer(n,b,()=>toast('내려받기가 막혀 있어요'));return}
 if(kind==='file'){const n=asBase(a)+'.dotanim.json',t=asFile(a);offer(n,t,()=>showJson(t,n))}}
async function asZip(){pause();const files=[],k=asK,enc=new TextEncoder(),used=new Set();
 for(const a of AN){let b=asSafe(a.id),i=2;while(used.has(b))b=asSafe(a.id)+'_'+i++;used.add(b);
  files.push({name:b+'.gif',data:asGif(a,k)});const S=asStrip(a,k);files.push({name:b+'.png',data:await pngBytes(S.w,S.h,S.px)});files.push({name:b+'.dotanim.json',data:enc.encode(asFile(a))})}
 const n=fileBase()+'_anims.zip';offer(n,new Blob([makeZip(files)],{type:'application/zip'}),()=>toast('내려받기가 막혀 있어요'));toast(`동작 ${AN.length}개를 따로 담았어요`)}
/* 불러오기: 새 동작으로 더해요(이름이 겹치면 뒤에 숫자). 지금 동작은 그대로. */
function asLoad(text){let d;try{d=JSON.parse(text)}catch(e){toast('동작 파일을 읽을 수 없어요');return false}
 const a=d&&d.type==='dot-anim'&&d.anim;if(!a||!Array.isArray(a.frames)||!a.frames.length||!a.frames.every(f=>f&&typeof f==='object')){toast('동작 파일이 아니에요');return false}
 editA(()=>{const id=newId();let name=String(a.name||'불러온 동작').slice(0,16),i=2;while(AN.some(x=>x.name===name))name=(String(a.name||'동작').slice(0,13)+' '+i++);
  for(const f of a.frames)f.d=clamp(+f.d||200,40,2000);AN.push({...a,id,name});anim=id;fi=0});toast(`'${curA().name}' 동작을 불러왔어요`);return true}
function syncAS(){for(const b of $('asK').children)b.setAttribute('aria-pressed',String(+b.dataset.v===asK));const a=curA(),F=a.frames.length;
 $('asInfo').textContent=`'${a.name}' · ${F}장 · ${a.frames.reduce((s,f)=>s+f.d,0)}ms`}
$('asK').addEventListener('click',e=>{const b=e.target.closest('button');if(!b)return;asK=+b.dataset.v;ls.set('dot32:asK',String(asK));syncAS()});
$('asGif').onclick=()=>asSave('gif');$('asPng').onclick=()=>asSave('png');$('asFile').onclick=()=>asSave('file');$('asZip').onclick=asZip;
$('asOpen').onclick=()=>$('asIn').click();
$('asIn').addEventListener('change',async e=>{const f=e.target.files[0];e.target.value='';if(f)asLoad(await f.text())});
{const si0=syncInspector;syncInspector=function(){si0();if(mode==='anim')syncAS()}}
