/* Phase 3 검수: 작업 공간(아트보드), 슬라이스 내보내기(PNG·GIF·ZIP), 타일 빌더.  (cd ../.. && npx http-server -p 8765 -c-1 &) ; node phase3.js */
const {chromium}=require('playwright');const fs=require('fs');const {execSync}=require('child_process');
const R=[];const ok=(id,c,msg)=>{R.push([id,!!c]);console.log((c?'PASS':'FAIL'),id,msg)};
(async()=>{const br=await chromium.launch();const ctx=await br.newContext({viewport:{width:1366,height:860},acceptDownloads:true});const p=await ctx.newPage();
const errs=[];p.on('pageerror',e=>errs.push('PE '+e.message));p.on('console',m=>{if(m.type()==='error')errs.push(m.text())});
await p.goto('http://localhost:8765/web/');await p.waitForTimeout(1500);
const E=(f,a)=>p.evaluate(f,a);
await p.click('#spaceBtn');await p.waitForTimeout(300);
ok('S1',await p.isVisible('#ws')&&(await E(()=>space.boards.length))===1,'작업 공간 열면 지금 그림 보드 하나');
const wxy=(x,y)=>E(([x,y])=>{const r=wsC.getBoundingClientRect(),[X,Y]=w2s(x,y);return[r.left+X,r.top+Y]},[x,y]);
const drag=async(a,b)=>{const [x0,y0]=await wxy(...a),[x1,y1]=await wxy(...b);await p.mouse.move(x0,y0);await p.mouse.down();for(let k=1;k<=6;k++)await p.mouse.move(x0+(x1-x0)*k/6,y0+(y1-y0)*k/6);await p.mouse.up()};
// 동작 보드, 텍스처, 레벨
await p.click('[data-tab="bd"]');await E(()=>{$('wsAnim').value='walk'});await p.click('#wsAddAnim');await p.click('#wsAddPix');await p.click('#wsAddMap');
ok('S2',(await E(()=>space.boards.map(b=>b.kind).join()))==='cur,anim,pix,map','보드 4종: '+await E(()=>space.boards.map(b=>b.kind).join()));
// 겹치지 않게 배치
const ov=await E(()=>{const B=space.boards.map(b=>{const [w,h]=boardSize(b);return[b.x,b.y,b.x+w,b.y+h]});for(let i=0;i<B.length;i++)for(let j=i+1;j<B.length;j++){const a=B[i],c=B[j];if(a[0]<c[2]&&c[0]<a[2]&&a[1]<c[3]&&c[1]<a[3])return true}return false});ok('S3',!ov,'새 보드는 겹치지 않게 놓임');
// 보드 옮기기
await E(()=>wsSetTool('move'));await E(()=>{const b=space.boards[2];wsFocus(b);wsDraw()});const b2=await E(()=>({x:space.boards[2].x,y:space.boards[2].y}));
await drag([b2.x+10,b2.y+10],[b2.x+20,b2.y+15]);const b2b=await E(()=>({x:space.boards[2].x,y:space.boards[2].y}));ok('S4',b2b.x===b2.x+10&&b2b.y===b2.y+5,`보드 끌어 옮기기 (${b2.x},${b2.y})→(${b2b.x},${b2b.y})`);
// 텍스처에 그리기
await E(()=>{wsSetTool('draw');setCur([255,0,0,255])});for(let i=0;i<16;i++){const [x,y]=await wxy(b2b.x+2+i+.5,b2b.y+2.5);await p.mouse.click(x,y)}
const red=await E(()=>{const b=space.boards[2];let n=0;for(let i=0;i<b.px.length;i+=4)if(b.px[i]===255&&b.px[i+3])n++;return n});ok('S5',red===16,'텍스처에 16칸 그림: '+red);
// 타일 등록: 텍스처 16×16, 2장 애니메이션 (두 번째 장에 다른 색)
await E(()=>{const b=space.boards[2];for(let y=0;y<16;y++)for(let x=16;x<32;x++)if((x+y)%3===0)b.px.set([0,0,255,255],(y*b.w+x)*4)});
await E(()=>{$('wsTileN').value=2;$('wsTileD').value=200;wsSetTool('tile')});await drag([b2b.x+.5,b2b.y+.5],[b2b.x+.5,b2b.y+.5]);
const T=await E(()=>space.tiles[0]&&{...space.tiles[0].src,n:space.tiles[0].n});ok('T1',T&&T.w===16&&T.h===16&&T.n===2,'누르면 16×16 타일, 2장: '+JSON.stringify(T));
// 레벨에 타일 놓기 (돌리기 90)
const mb=await E(()=>{const b=space.boards[3];wsFocus(b);wsDraw();return{x:b.x,y:b.y,g:b.grid}});await E(()=>{wsSetTool('draw');wsBrush.rot=90});
for(const [gx,gy] of [[0,0],[1,0],[2,0],[3,1]]){const [x,y]=await wxy(mb.x+gx*16+8,mb.y+gy*16+8);await p.mouse.click(x,y)}
const cells=await E(()=>{const b=space.boards[3],L=b.layers.find(l=>l.id===b.act);return L.cells.length+':'+L.cells[0].rot});ok('T2',cells==='4:90','바닥 레이어에 타일 4개, 90° 돌림: '+cells);
const anim=await E(()=>{const b=space.boards[3],a=mapPx(b,0,0).px,c=mapPx(b,250,0).px;let n=0;for(let i=0;i<a.length;i++)if(a[i]!==c[i])n++;return n});ok('T3',anim>0,'애니메이션 타일: 시간에 따라 레벨 그림이 바뀜');
ok('T4',(await E(()=>boardFrames(space.boards[3]).length))>1,'레벨 보드가 움직이는 보드로 잡힘 ('+(await E(()=>boardFrames(space.boards[3]).length))+'장)');
// 레이어 숨기면 사라짐
await E(()=>{const b=space.boards[3];b.layers.find(l=>l.id===b.act).vis=false});const hid=await E(()=>{const p=mapPx(space.boards[3],0,0).px;for(let i=3;i<p.length;i+=4)if(p[i])return false;return true});await E(()=>{const b=space.boards[3];b.layers.find(l=>l.id===b.act).vis=true});ok('T5',hid,'레이어 숨기면 타일이 안 보임');
// 슬라이스
await E(()=>wsSetTool('slice'));const a1=await E(()=>{const b=space.boards[1];wsFocus(b);wsDraw();return{x:b.x,y:b.y}});await drag([a1.x+.5,a1.y+.5],[a1.x+.5,a1.y+.5]);
await E(()=>{space.slices[0].name='Hero_Walk'});const l1=await E(()=>{const b=space.boards[3];wsFocus(b);wsDraw();return{x:b.x,y:b.y}});await drag([l1.x+2,l1.y+2],[l1.x+70,l1.y+40]);await E(()=>{space.slices[1].name='Level_1'});
await E(()=>{const b=space.boards[0];space.slices.push({id:'sX',name:'Hero_Still',board:b.id,x:0,y:0,w:b.n,h:b.n,fmt:'png',k:2});renderSlices()});
const sl=await E(()=>space.slices.map(s=>[s.name,s.fmt,s.w,s.h].join(':')));ok('L1',sl.length===3&&sl[0].startsWith('Hero_Walk:gif')&&sl[1].startsWith('Level_1:gif'),'슬라이스 3개 '+sl.join(' '));
// 파일 만들기
const files=await E(async()=>{const r=[];for(const s of space.slices){const f=await sliceFile(s);let s2='';for(const v of f.data)s2+=String.fromCharCode(v);r.push({name:f.name,b64:btoa(s2)})}return r});
fs.mkdirSync('/tmp/p3',{recursive:true});for(const f of files)fs.writeFileSync('/tmp/p3/'+f.name,Buffer.from(f.b64,'base64'));
const chk=execSync(`python3 -c "
from PIL import Image
import sys
for n in ['Hero_Walk.gif','Level_1.gif','Hero_Still.png']:
  im=Image.open('/tmp/p3/'+n);print(n,im.size,getattr(im,'n_frames',1))
"`).toString().trim();console.log(chk);
ok('X1',/Hero_Walk.gif \(176, 176\) 4/.test(chk),'걷기 GIF 4장, 4배');ok('X2',/Level_1.gif \(\d+, \d+\) [2-9]/.test(chk),'레벨 GIF 여러 장');ok('X3',/Hero_Still.png \(64, 64\) 1/.test(chk),'PNG 2배');
// GIF 첫 장 픽셀 = 원본

{const raw=await E(()=>{const s=space.slices[0],px=scalePx(s.w,s.h,slicePx(s,0),4);let t='';for(const v of px)t+=String.fromCharCode(v);return btoa(t)});fs.writeFileSync('/tmp/p3/raw.bin',Buffer.from(raw,'base64'));
 const r=execSync(`python3 -c "
from PIL import Image
im=Image.open('/tmp/p3/Hero_Walk.gif').convert('RGBA');a=im.tobytes();b=open('/tmp/p3/raw.bin','rb').read()
bad=sum(1 for i in range(0,len(b),4) if (b[i+3]>=128)!=(a[i+3]>0) or (b[i+3]>=128 and a[i:i+3]!=b[i:i+3]))
print(bad)"`).toString().trim();ok('X5',r==='0','GIF 첫 장 픽셀이 원본과 같음 (다른 칸 '+r+')')}
// ZIP
const [dl]=await Promise.all([p.waitForEvent('download',{timeout:5000}).catch(()=>null),p.click('[data-tab="sl"]').then(()=>p.click('#wsZip'))]);
if(dl){await dl.saveAs('/tmp/p3/all.zip');const z=execSync('python3 -c "import zipfile;z=zipfile.ZipFile(\'/tmp/p3/all.zip\');print(z.testzip(),sorted(z.namelist()))"').toString().trim();ok('X4',/^None .*Hero_Still.png.*Hero_Walk.gif.*Level_1.gif/.test(z),'ZIP 정상: '+z)}else ok('X4',false,'ZIP 다운로드 없음');
// 저장·다시 열기
await E(()=>saveNow());await p.waitForTimeout(500);await p.reload();await p.waitForTimeout(1800);
const back=await E(()=>({b:space.boards.length,s:space.slices.length,t:space.tiles.length,px:space.boards[2]&&space.boards[2].px instanceof Uint8ClampedArray}));ok('P1',back.b===4&&back.s===3&&back.t===1&&back.px,'새로고침 후 작업 공간 그대로 '+JSON.stringify(back));
await p.click('#spaceBtn');await p.waitForTimeout(400);await E(()=>{$('wsFit').click()});await p.waitForTimeout(300);await p.screenshot({path:'/tmp/p3-space.png'});
await E(()=>wsTab('tl'));await p.waitForTimeout(200);await p.screenshot({path:'/tmp/p3-tiles.png'});await E(()=>wsTab('sl'));await p.waitForTimeout(200);await p.screenshot({path:'/tmp/p3-slices.png'});
// 되돌리기
const nb=await E(()=>space.boards.length);await E(()=>{$('wsAddPix').click()});await p.keyboard.press('Control+z');ok('U1',(await E(()=>space.boards.length))===nb,'작업 공간 되돌리기');
ok('E0',errs.length===0,'콘솔 에러 없음 '+errs.join(' | '));
await br.close();const f=R.filter(r=>!r[1]).length;console.log(`${R.length-f}/${R.length} pass`);process.exit(f?1:0)})();
