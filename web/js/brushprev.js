/* ---------- 붓 미리보기 ----------
   1) 옵션 줄의 작은 그림: 지금 붓(크기·무늬·좌우 대칭·주색)으로 물결 선을 그은 모습.
   2) 캔버스: 마우스를 올리면(휴대폰은 그리는 동안) 붓이 찍힐 칸을 주색으로 옅게, 붓 크기 테두리와 함께 보여요. */
let bHover=null;
const FOOT_TOOLS=new Set(['pen','erase','line','rect','smudge','reduce','fill']);
/* 붓이 찍는 칸 목록. edge = 붓 크기 테두리 [x0,y0,x1,y1] (무늬로 빠지는 칸도 테두리 안에 보여요). */
function brushFoot(p){const cells=[],boxes=[];let s,shape='sq',pat=PATS.solid,mir=false;
 if(tool==='pen'||tool==='erase'||tool==='line'||tool==='rect'){s=brush.size;pat=PATS[brush.pat]||PATS.solid;mir=brush.mirror}
 else if(tool==='smudge'){s=sm.size;shape=s===5?'dia':'sq'}else if(tool==='reduce'){s=rd.size;shape=s>=5?'circ':'sq'}else if(tool==='fill'){s=1;pat=PATS[brush.pat]||PATS.solid}else return null;
 const o=(s-1)>>1,in_=(dx,dy)=>shape==='dia'?Math.abs(dx-o)+Math.abs(dy-o)<=3:shape==='circ'?(dx-o)**2+(dy-o)**2<=(s/2)**2+.01:true;
 const one=(cx)=>{boxes.push([cx-o,p.y-o,cx-o+s,p.y-o+s]);for(let dy=0;dy<s;dy++)for(let dx=0;dx<s;dx++){if(!in_(dx,dy))continue;const x=cx-o+dx,y=p.y-o+dy;if(x<0||y<0||x>=N||y>=N||!pat(x,y))continue;cells.push([x,y])}};
 one(p.x);if(mir&&N-1-p.x!==p.x)one(N-1-p.x);return{cells,boxes}}
function drawFoot(lx,e,cell,lw){if(!bHover||mode!=='convert'||view.orig||!FOOT_TOOLS.has(tool)||drawing&&tool!=='pen'&&tool!=='erase')return;const f=brushFoot(bHover);if(!f)return;
 const er=tool==='erase',col=er?'rgba(255,255,255,.7)':tool==='reduce'?'rgba(212,20,90,.35)':tool==='smudge'?'rgba(255,255,255,.35)':`rgba(${cur[0]},${cur[1]},${cur[2]},.6)`;
 lx.fillStyle=col;for(const [x,y] of f.cells)lx.fillRect(...cell(x,y));
 if(er){lx.strokeStyle='rgba(212,20,90,.8)';lx.lineWidth=lw;for(const [x,y] of f.cells){const [a,b,w,h]=cell(x,y);lx.beginPath();lx.moveTo(a+w*.2,b+h*.2);lx.lineTo(a+w*.8,b+h*.8);lx.moveTo(a+w*.8,b+h*.2);lx.lineTo(a+w*.2,b+h*.8);lx.stroke()}}
 for(const [x0,y0,x1,y1] of f.boxes){lx.lineWidth=2*lw;lx.strokeStyle='#ffffff';lx.strokeRect(e(x0),e(y0),e(x1)-e(x0),e(y1)-e(y0));lx.lineWidth=lw;lx.strokeStyle='#1b0f17';lx.strokeRect(e(x0),e(y0),e(x1)-e(x0),e(y1)-e(y0))}}
/* 옵션 줄 미리보기: 22×9칸 물결 선 */
function drawBrushPrev(){const c=$('brPrev');if(!c)return;const GW=22,GH=9,k=5;c.width=GW*k;c.height=GH*k;const x=c.getContext('2d');
 for(let yy=0;yy<GH;yy++)for(let xx=0;xx<GW;xx++){x.fillStyle=(xx+yy)&1?'#e8e2ea':'#ffffff';x.fillRect(xx*k,yy*k,k,k)}
 const s=brush.size,o=(s-1)>>1,pf=PATS[brush.pat]||PATS.solid,on=new Uint8Array(GW*GH),er=tool==='erase';
 if(er){for(let i=0;i<GW*GH;i++)on[i]=1}
 const stamp=(px,py,v)=>{for(let dy=0;dy<s;dy++)for(let dx=0;dx<s;dx++){const X=px-o+dx,Y=py-o+dy;if(X<0||Y<0||X>=GW||Y>=GH||!pf(X,Y))continue;on[Y*GW+X]=v}};
 let last=null;for(let t=0;t<=40;t++){const px=Math.round(2+t*(GW-5)/40),py=Math.round(GH/2+Math.sin(t/40*Math.PI*2)*(GH/2-2.5));if(last&&last[0]===px&&last[1]===py)continue;stamp(px,py,er?0:1);last=[px,py]}
 const col=er?[90,70,90]:cur;x.fillStyle=`rgb(${col[0]},${col[1]},${col[2]})`;for(let i=0;i<GW*GH;i++)if(on[i])x.fillRect((i%GW)*k,((i/GW)|0)*k,k,k);
 if(brush.mirror){x.fillStyle='rgba(212,20,90,.8)';x.fillRect(GW*k/2-1,0,2,GH*k)}}
lcd.addEventListener('pointermove',e=>{if(e.pointerType==='touch'&&!e.buttons){return}if(mode!=='convert'||!FOOT_TOOLS.has(tool)){if(bHover){bHover=null;render()}return}const p=cellAt(e);const k=p?p.x+','+p.y:'';if(k===(bHover?bHover.x+','+bHover.y:''))return;bHover=p;render()});
lcd.addEventListener('pointerdown',e=>{if(mode==='convert'&&FOOT_TOOLS.has(tool)){const p=cellAt(e);if(p){bHover=p;render()}}});
lcd.addEventListener('pointerleave',()=>{if(bHover){bHover=null;render()}});
lcd.addEventListener('pointerup',e=>{if(e.pointerType==='touch'&&bHover){bHover=null;render()}});
drawBrushPrev();
