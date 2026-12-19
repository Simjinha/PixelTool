/* ---------- 벡터 파츠 애니메이션 (Phase 2) ----------
   동작 파츠(vanim) 벡터 레이어는 골격 부위 나누기에서 빠지고(finA), 장을 만들 때(buildFrame 끝) 여기서 다시 찍어 얹어요.
   장마다 fr.vx[레이어 id] = {rot, tx, ty, s} (레이어 변형 위에 더하는 값). 직접 정한 장이 '키', 키 사이 장은 자동으로 채워요(auto:true).
   vpart에 붙이면 그 부위의 장 움직임(off)을 따라가고, vz='back'이면 그림 뒤(빈 칸)에만 그려요. */
const VA0={rot:0,tx:0,ty:0,s:100};
const vaLayers=()=>ly.L.filter(l=>isVec(l)&&l.vanim);
function vecFrame(fr,out,ids){for(const l of vaLayers()){if(!l.vis||!grpVis(l))continue;const ex={...VA0,...((fr.vx&&fr.vx[l.id])||{})};
 if(l.vpart&&PARTS.includes(l.vpart)){const o=off(fr,l.vpart);ex.tx+=o[0];ex.ty+=o[1]}
 let d=vRaster(l,ex);if(modsOn(l.mods))d=modCells(d,null,l.mods);const pi=PARTS.indexOf(l.vpart&&PARTS.includes(l.vpart)?l.vpart:'body')+1,back=l.vz==='back';
 for(const [i,c] of d){if(i>=N*N||!c[3])continue;const q=i*4;if(back&&out[q+3])continue;out[q]=c[0];out[q+1]=c[1];out[q+2]=c[2];out[q+3]=255;ids[i]=pi}}}
/* 키 사이 장 채우기(선형). 키가 하나뿐이면 모든 장이 그 값, 없으면 지워요. */
function vInterp(a,id){const F=a.frames,keys=[];F.forEach((f,i)=>{if(f.vx&&f.vx[id]&&!f.vx[id].auto)keys.push(i)});
 if(!keys.length){for(const f of F)if(f.vx){delete f.vx[id];if(!Object.keys(f.vx).length)delete f.vx}return}
 F.forEach((f,i)=>{if(keys.includes(i))return;let p=-1,n=-1;for(const k of keys){if(k<i)p=k;if(k>i&&n<0)n=k}
  const A=p>=0?F[p].vx[id]:null,B=n>=0?F[n].vx[id]:null,t=A&&B?(i-p)/(n-p):0,L=(k)=>A&&B?A[k]+(B[k]-A[k])*t:(A||B)[k];
  f.vx=f.vx||{};f.vx[id]={rot:+L('rot').toFixed(2),tx:+L('tx').toFixed(2),ty:+L('ty').toFixed(2),s:+L('s').toFixed(2),auto:true}})}
let vaId=null,vaPushed=false;
function syncVA(){const box=$('vaBox');if(!box)return;const Ls=vaLayers();box.hidden=!Ls.length;if(!Ls.length)return;
 if(!Ls.some(l=>l.id===vaId))vaId=Ls[0].id;const s=$('vaL');if(s.dataset.sk!==Ls.map(l=>l.id+l.name).join()){s.dataset.sk=Ls.map(l=>l.id+l.name).join();s.textContent='';for(const l of Ls){const o=document.createElement('option');o.value=l.id;o.textContent=l.name;s.appendChild(o)}}s.value=vaId;
 const a=curA(),fr=curF(),v={...VA0,...((fr.vx&&fr.vx[vaId])||{})};
 for(const [id,k,u] of [['vaRot','rot','°'],['vaS','s','%'],['vaX','tx','칸'],['vaY','ty','칸']]){if(document.activeElement!==$(id))$(id).value=v[k];$(id+'V').textContent=(+v[k]).toFixed(k==='s'||k==='rot'?0:1).replace(/\.0$/,'')+u}
 $('vaX').min=$('vaY').min=-N;$('vaX').max=$('vaY').max=N;
 const keys=a.frames.map((f,i)=>f.vx&&f.vx[vaId]&&!f.vx[vaId].auto?i+1:0).filter(Boolean);
 $('vaKeys').textContent=keys.length?`키 장: ${keys.join(', ')}번 · 지금 ${fi%a.frames.length+1}번 장은 ${keys.includes(fi%a.frames.length+1)?'키예요':'자동으로 채운 장이에요'}`:'아직 키가 없어요. 값을 바꾸면 이 장이 키가 되고, 키 사이 장은 자동으로 채워져요.';
 $('vaKeyDel').disabled=!keys.includes(fi%a.frames.length+1)}
function vaSet(k,v){const a=curA(),fr=curF();if(!vaId)return;if(!vaPushed){pause();pushA();vaPushed=true}fr.vx=fr.vx||{};const o={...VA0,...(fr.vx[vaId]||{})};delete o.auto;o[k]=v;fr.vx[vaId]=o;vInterp(a,vaId);refreshAnim()}
for(const [id,k] of [['vaRot','rot'],['vaS','s'],['vaX','tx'],['vaY','ty']]){$(id).addEventListener('input',()=>vaSet(k,+$(id).value));$(id).addEventListener('change',()=>{vaPushed=false;saveSoon()});$(id).addEventListener('dblclick',()=>{vaSet(k,VA0[k]);vaPushed=false})}
$('vaL').onchange=()=>{vaId=$('vaL').value;syncVA()};
$('vaKeyDel').onclick=()=>{const a=curA(),fr=curF();if(!fr.vx||!fr.vx[vaId])return;pushA();delete fr.vx[vaId];vInterp(a,vaId);refreshAnim();saveSoon()};
$('vaKeyAll').onclick=()=>{const a=curA();pushA();for(const f of a.frames)if(f.vx){delete f.vx[vaId];if(!Object.keys(f.vx).length)delete f.vx}refreshAnim();saveSoon();toast('이 동작의 벡터 파츠 키를 모두 지웠어요')};
