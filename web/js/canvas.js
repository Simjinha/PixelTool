/* ---------- 캔버스 크기 자유롭게 ----------
   크기 줄(32·64·128)에 직접 정한 크기가 더해져요. 그리기 칸은 N×N 정사각형(N = 가로·세로 중 큰 값)이고, 가로·세로가 다르면 ly.rect 바깥을 막아요.
   '캔버스 크기' 창: 그림을 늘이거나 줄이지 않고, 고른 기준점(9곳)에 맞춰 넓히거나 잘라요.
   지금 보이는 바탕(변환 결과+손본 칸)은 손본 칸으로 굳혀서 옮기고, 레이어·가리기·보호 칸·벡터 경로도 같이 옮겨요. 크기(N)가 바뀌면 원래 크기 그림은 그대로 남아요. */
function renderSizes(){const sg=$('resSeg');const k=SIZES.map(n=>n+':'+szL(n)).join()+'|'+N;if(sg.dataset.sk===k)return;sg.dataset.sk=k;sg.textContent='';
 for(const n of SIZES){const b=document.createElement('button');b.type='button';b.dataset.n=n;const l=szL(n);b.textContent=l===n+'×'+n&&STD.includes(n)?String(n):l;b.title=l;b.setAttribute('aria-pressed',String(n===N));sg.appendChild(b)}
 const c=document.createElement('button');c.type='button';c.id='cvsBtn';c.textContent='크기…';c.title='캔버스 크기 바꾸기 (가로·세로 자유롭게)';c.onclick=e=>{e.stopPropagation();openCvs()};sg.appendChild(c)}
let cvsA=[0,0];
function openCvs(){const [w,h]=cwh();$('cvW').value=w;$('cvH').value=h;cvsA=[0,0];cvsSync();$('cvs').hidden=false;$('cvW').focus();$('cvW').select()}
function cvsVals(){return[clamp(+$('cvW').value|0,1,MAXW),clamp(+$('cvH').value|0,1,MAXH)]}
function cvsSync(){for(const b of $('cvAnc').children)b.setAttribute('aria-pressed',String(+b.dataset.x===cvsA[0]&&+b.dataset.y===cvsA[1]));
 const [w,h]=cvsVals(),[ow,oh]=cwh(),n=Math.max(8,w,h),busy=n!==N&&typeof sizeData==='function'&&sizeData(n);
 $('cvInfo').textContent=`${ow}×${oh} → ${w}×${h}`+(n!==N?` · 그리기 칸 ${n}×${n}로 옮겨요(지금 ${szL(N)} 그림은 그대로 남아요)`:'')+(w<ow||h<oh?' · 잘리는 부분이 있어요':'');
 $('cvWarn').hidden=!busy;$('cvOver').checked=false;$('cvGo').disabled=!!busy}
for(const id of ['cvW','cvH'])$(id).addEventListener('input',cvsSync);
$('cvOver').onchange=()=>{$('cvGo').disabled=!$('cvOver').checked};
$('cvAnc').addEventListener('click',e=>{const b=e.target.closest('button');if(!b)return;cvsA=[+b.dataset.x,+b.dataset.y];cvsSync()});
$('cvPre').addEventListener('click',e=>{const b=e.target.closest('button');if(!b)return;const [w,h]=b.dataset.v.split('x').map(Number);$('cvW').value=w;$('cvH').value=h;cvsSync()});
$('cvs').addEventListener('keydown',e=>{e.stopPropagation();if(e.key==='Enter'&&!$('cvGo').disabled)$('cvGo').click();if(e.key==='Escape')$('cvs').hidden=true});
$('cvGo').onclick=()=>{const [w,h]=cvsVals();$('cvs').hidden=true;resizeCanvas(w,h,cvsA[0],cvsA[1])};
function resizeCanvas(W,H,ax,ay){dropFloat();sel=null;if(typeof convApply==='function'&&typeof convSess!=='undefined'&&convSess)convApply(true);
 const oN=N,[oW,oH]=cwh(),nN=Math.max(8,W,H),dx=Math.round((W-oW)*ax/2),dy=Math.round((H-oH)*ay/2);
 if(W===oW&&H===oH&&nN===oN){toast('크기가 같아요');return}
 const mv=i=>{const x=i%oN+dx,y=((i/oN)|0)+dy;return x>=0&&y>=0&&x<W&&y<H?y*nN+x:-1};
 /* 지금 보이는 바탕을 손본 칸으로 굳히고, 이 크기의 변환 결과는 더는 쓰지 않아요(ly.nb). 칠한 칸만 적어서 큰 캔버스도 가벼워요. */
 const A=layerArr(null),E=CM();
 for(let sy=0;sy<oH;sy++)for(let sx=0;sx<oW;sx++){const q=(sy*oN+sx)*4;if(!A[q+3])continue;const x=sx+dx,y=sy+dy;if(x>=0&&y>=0&&x<W&&y<H)E.set(y*nN+x,[A[q],A[q+1],A[q+2],A[q+3]])}
 const L2=lyClone(ly);for(const l of L2.L){if(l.auto){l.d=CM();continue}const d=CM();eachCell(l.d,(i,c,o)=>{const j=mv(i);if(j>=0)d.set(j,[c[o],c[o+1],c[o+2],c[o+3]])});l.d=d;if(l.mask){const m=new Set();for(const i of l.mask){const j=mv(i);if(j>=0)m.add(j)}l.mask=m}
  if(l.kind==='vector'&&l.paths)l.paths=l.paths.map(p=>({...p,pts:p.pts.map(a=>({...a,x:a.x+dx,y:a.y+dy}))}))}
 const P=new Map();for(const [i,c] of protBy[oN]){const j=mv(i);if(j>=0)P.set(j,c)}
 if(W===nN&&H===nN)delete L2.rect;else L2.rect={w:W,h:H};L2.nb=true;
 /* 새 크기로 옮길 때 그 크기의 변환을 하지 않게 잠깐 nb를 켜 둬요(큰 캔버스 변환은 오래 걸려요). 되돌리기 기록에는 원래 값이 들어가요. */
 if(nN!==oN){ensureSize(nN);const L0=lyBy[nN],nb0=L0.nb;L0.nb=true;setN(nN);if(nb0)L0.nb=true;else delete L0.nb}
 uLabel='캔버스 크기';pushUndo(true);
 edits=editsBy[N]=E;ly=lyBy[N]=L2;protBy[N]=P;rigBy[N]=null;R=null;rigDirty=true;
 for(const l of ly.L)if(l.kind==='vector'&&typeof vSync==='function')vSync(l);
 lyKey='';renderSizes();commit();saveSoon();toast(`캔버스를 ${W}×${H}로 바꿨어요`+(nN!==oN?` (${szL(oN)} 그림은 그대로 남아 있어요)`:'. 되돌리기로 취소해요'),4000)}
