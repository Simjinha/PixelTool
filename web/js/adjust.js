/* ---------- 색 조정 창: 색조·채도·밝기·대비, 색 균형(빨강↔청록, 초록↔자홍, 파랑↔노랑), 밝기 곡선(어두운 곳·중간·밝은 곳) ----------
   대상: 선택한 곳(있으면) 또는 고른 레이어, '모든 레이어'를 켜면 모든 레이어. 막대를 움직이면 바로 미리 보이고, '적용'으로 확정, '취소'로 원래대로.
   계산은 OKLab(눈 기준 밝기)으로 해서 밝기를 바꿔도 색이 탁해지지 않아요. 같은 색은 같은 결과라 도트 색 수가 늘지 않아요. */
const ADJ_KEYS=['hue','sat','bri','con','cr','cg','cb','cs','cm','ch'];
let adj=null;/* {snap:[{l,A}],M,applied} */
function adjVals(){const v={};for(const k of ADJ_KEYS)v[k]=+$('aj_'+k).value;return v}
function adjColor(c,v){let [r,g,b]=c;r=clamp(r+v.cr*.6,0,255);g=clamp(g+v.cg*.6,0,255);b=clamp(b+v.cb*.6,0,255);
 let [L,a,bb]=lab([r,g,b]),C=Math.hypot(a,bb),h=Math.atan2(bb,a);
 h+=v.hue*Math.PI/180;C*=1+v.sat/100;L+=v.bri/100*.35;L=.5+(L-.5)*(1+v.con/100);
 L+=v.cs/100*.25*(1-L)**2*2+v.cm/100*.25*4*L*(1-L)*.5+v.ch/100*.25*L*L*2;
 return labFit(clamp(L,0,1),Math.max(0,C),h)}
function adjTargets(){const all=$('aj_all').checked;return all?[null,...ly.L.filter(l=>!l.auto)]:[actL()]}
function openAdjust(){if(mode!=='convert')setMode('convert');dropFloat();for(const k of ADJ_KEYS)$('aj_'+k).value=0;$('aj_all').checked=false;adjStart();$('adj').hidden=false;adjOut();if(innerWidth<=700){$('adj').classList.remove('top');lcd.scrollIntoView({block:'start',behavior:'smooth'})}}
function adjStart(){const M=sel?fullMask(sel):null;adj={snap:adjTargets().map(l=>({l,A:layerArr(l),m:l?new Map(l.d):new Map(edits)})),M,pushed:false};$('ajTarget').textContent=(sel?`고른 곳 ${selCount()}칸`:'전체')+' · '+($('aj_all').checked?'모든 레이어':(actL()?actL().name:'바탕'))}
function adjPreview(){if(!adj)return;const v=adjVals(),memo=new Map(),nz=ADJ_KEYS.some(k=>v[k]);
 for(const {l,A,m} of adj.snap){const B=new Uint8ClampedArray(A);if(nz)for(let i=0;i<N*N;i++){if(adj.M&&!adj.M[i])continue;if(protBy[N].has(i))continue;const q=i*4;if(!B[q+3])continue;const k=B[q]<<16|B[q+1]<<8|B[q+2];let r=memo.get(k);if(!r){r=adjColor([B[q],B[q+1],B[q+2]],v);memo.set(k,r)}B[q]=r[0];B[q+1]=r[1];B[q+2]=r[2]}
  /* 칸 지도를 처음 것으로 돌린 뒤 바뀐 칸만 써요(되돌린 칸이 '손본 칸'으로 남지 않게) */
  if(l)l.d=new Map(m);else edits=editsBy[N]=new Map(m);writeLayer(l,B,A)}
 commit()}
function adjOut(){for(const k of ADJ_KEYS){const v=+$('aj_'+k).value;$('aj_'+k+'V').textContent=(v>0?'+':'')+v+(k==='hue'?'°':'')}}
for(const k of ADJ_KEYS)$('aj_'+k).addEventListener('input',()=>{adjOut();if(adj&&!adj.pushed){uLabel='색 조정';pushUndo(true);adj.pushed=true}adjPreview()});
$('aj_all').addEventListener('change',()=>{adjCancel(true);adjStart();adjPreview()});
function adjCancel(keepOpen){if(adj){for(const {l,m} of adj.snap){if(l)l.d=new Map(m);else edits=editsBy[N]=new Map(m)}if(adj.pushed)undoSt.pop();adj=null;lyKey='';commit()}if(!keepOpen)$('adj').hidden=true}
$('ajOk').onclick=()=>{adj=null;$('adj').hidden=true;lyKey='';commit();saveSoon();toast('색을 조정했어요. 되돌리기로 돌아갈 수 있어요')};
$('ajCancel').onclick=()=>adjCancel();
$('ajReset').onclick=()=>{for(const k of ADJ_KEYS)$('aj_'+k).value=0;adjOut();adjPreview()};
$('adj').addEventListener('click',e=>{if(e.target===$('adj')||e.target.closest('[data-close]')){e.stopPropagation();adjCancel()}},true);
$('openAdj').onclick=openAdjust;

$('ajMove').onclick=()=>{const t=$('adj').classList.toggle('top');$('ajMove').textContent=t?'아래로 옮기기':'위로 옮기기'};
/* 창이 열려 있는 동안 캔버스는 보기만 해요(화면 옮기기·확대는 돼요) */
lcd.addEventListener('pointerdown',e=>{if(!$('adj').hidden&&e.button!==1&&!spaceDown){e.stopImmediatePropagation();toast('색 조정 창을 닫으면 다시 그릴 수 있어요')}},true);
SEL_ACTS.adjust=()=>{if(!sel)return;hideSelMenu();openAdjust()};
