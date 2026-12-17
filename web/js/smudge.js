/* ---------- 문지르기 붓 ----------
   끄는 방향으로 색을 밀어 섞어요. 붓 칸마다 '묻은 색'을 들고 다니다가, 지나가는 칸 색과 세기(sm.str %)만큼 섞어 칠하고
   묻은 색도 그 결과로 바꿔요(그래서 끌수록 옅어져요). 빈 칸에는 세기 50% 이상일 때만 묻은 색을 남겨요.
   고른 레이어에만, 선택 영역이 있으면 그 안에서만 칠해요. */
let sm={size:3,str:70,pal:true},smStroke=null;
try{const v=JSON.parse(ls.get('dot32:smudge')||'null');if(v&&[1,3,5].includes(v.size)&&v.str>=10&&v.str<=100)sm={...sm,...v}}catch(e){}
/* 보이는 그림 전체(자동 외곽선 레이어 빼고)에서 색을 묻혀 와서 고른 레이어에 칠해요.
   예전엔 고른 레이어 색만 봐서, 외곽선을 다른 레이어에 합쳐 두면 그 선은 문질러도 꿈쩍 안 했어요. */
function visibleNoAuto(){const a=new Uint8ClampedArray(N*N*4);if(ly.bv){if(base.length===a.length)a.set(base);for(const [i,c] of edits)if(i<N*N)a.set(c,i*4)}
 for(const l of ly.L){if(!l.vis||l.auto)continue;for(const [i,c] of l.d)if(i<N*N&&c[3])a.set(c,i*4)}return a}
function smStart(p){dropFloat();const L=actL(),A=visibleNoAuto();
 pushUndo();smStroke={L,A,carry:new Map(),inS:inSelFn(),last:p};smStep(p,true);commit()}
/* 묻은 색 = 원래 색들의 비율 [[색키, 비율],...]. '그림에 있는 색만'이면 비율대로 4×4 바둑 무늬(Bayer)로 원래 색 중 하나를 골라 찍어요(도트답게 섞임). 끄면 비율대로 평균 색. */
const BAYER=[0,8,2,10,12,4,14,6,3,11,1,9,15,7,13,5];
function smPick(mix,x,y){if(!sm.pal){let r=0,g=0,b=0;for(const [k,w] of mix){r+=(k>>16&255)*w;g+=(k>>8&255)*w;b+=(k&255)*w}return[Math.round(r),Math.round(g),Math.round(b)]}
 const th=(BAYER[(y&3)*4+(x&3)]+.5)/16;let acc=0;for(const [k,w] of mix){acc+=w;if(th<acc)return[k>>16&255,k>>8&255,k&255]}const k=mix[mix.length-1][0];return[k>>16&255,k>>8&255,k&255]}
function smStep(p,first){const S=smStroke,s=sm.size,o=(s-1)>>1,t=sm.str/100,A=S.A;
 for(let dy=0;dy<s;dy++)for(let dx=0;dx<s;dx++){if(s===5&&Math.abs(dx-o)+Math.abs(dy-o)>3)continue;const x=p.x-o+dx,y=p.y-o+dy,key=dx+','+dy;if(x<0||y<0||x>=N||y>=N)continue;
  const i=y*N+x,q=i*4,ck=A[q+3]?A[q]<<16|A[q+1]<<8|A[q+2]:-1,k=S.carry.get(key);
  if(first||!S.inS(i)){S.carry.set(key,ck<0?null:[[ck,1]]);continue}
  if(!k){if(ck>=0)S.carry.set(key,[[ck,1]]);continue}
  let mix;if(ck>=0){const m=new Map();for(const [c,w] of k)m.set(c,(m.get(c)||0)+w*t);m.set(ck,(m.get(ck)||0)+(1-t));mix=[...m].filter(e=>e[1]>=.04).sort((a,b)=>b[1]-a[1]);const sum=mix.reduce((a,e)=>a+e[1],0);for(const e of mix)e[1]/=sum}
  else if(t>=.5)mix=k;else continue;
  const out=smPick(mix,x,y);A[q]=out[0];A[q+1]=out[1];A[q+2]=out[2];A[q+3]=255;setCell(i,[out[0],out[1],out[2],255]);S.carry.set(key,mix)}}
function smMove(p){const S=smStroke;if(!S||(p.x===S.last.x&&p.y===S.last.y))return;let x=S.last.x,y=S.last.y;const dx=Math.abs(p.x-x),dy=-Math.abs(p.y-y),sx=x<p.x?1:-1,sy=y<p.y?1:-1;let er=dx+dy;
 for(;;){const e2=2*er;if(e2>=dy){er+=dy;x+=sx}if(e2<=dx){er+=dx;y+=sy}smStep({x,y});if(x===p.x&&y===p.y)break}S.last=p;commit()}
function smEnd(){smStroke=null}
function syncSmudge(){for(const b of $('smSize').children)b.setAttribute('aria-pressed',String(+b.dataset.v===sm.size));$('smStr').value=sm.str;$('smStrV').textContent=sm.str+'%';$('smPal').checked=sm.pal}
const smSave=()=>{ls.set('dot32:smudge',JSON.stringify(sm));syncSmudge()};
$('smSize').addEventListener('click',e=>{const b=e.target.closest('button');if(!b)return;sm.size=+b.dataset.v;smSave()});
$('smStr').addEventListener('input',()=>{sm.str=+$('smStr').value;smSave()});
$('smPal').addEventListener('change',()=>{sm.pal=$('smPal').checked;smSave()});
syncSmudge();
