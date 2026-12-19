/* 동작별 저장 검수 (PIL 필요).  (cd ../.. && npx http-server -p 8765 -c-1 &) ; node asave.js */
const {chromium}=require('playwright');const {execSync}=require('child_process');const fs=require('fs');
const R=[];const ok=(id,c,msg)=>{R.push([id,!!c]);console.log((c?'PASS':'FAIL'),id,msg)};
const py=(code,f)=>execSync(`python3 -c "${code}" ${f}`).toString().trim();
(async()=>{const br=await chromium.launch();const ctx=await br.newContext({acceptDownloads:true,viewport:{width:1366,height:860}});const p=await ctx.newPage();
const errs=[];p.on('pageerror',e=>errs.push('PE '+e.message));p.on('console',m=>{if(m.type()==='error')errs.push(m.text())});
await p.goto('http://localhost:8765/web/');await p.waitForTimeout(1500);
const E=(f,a)=>p.evaluate(f,a);
await E(()=>{setMode('anim');pause();ensureRig();anim='walk';fi=0;refreshAnim();showTab('a','anim')});await p.waitForTimeout(200);
const info=await E(()=>({n:curA().frames.length,V:composite(curF()).V,name:curA().name}));
ok('S1',/장/.test(await p.textContent('#asInfo')),'동작 정보: '+await p.textContent('#asInfo'));
const dl=async(btn)=>{const [d]=await Promise.all([p.waitForEvent('download'),p.click(btn)]);const f='/tmp/as_'+d.suggestedFilename();await d.saveAs(f);return f};
await p.click('#asK [data-v="2"]');
let f=await dl('#asGif');let r=py("import sys;from PIL import Image;im=Image.open(sys.argv[1]);print(im.size[0],im.size[1],im.n_frames)",f);
ok('S2',r===`${info.V*2} ${info.V*2} ${info.n}`,`GIF ${f.split('/').pop()}: ${r} (기대 ${info.V*2}×${info.V*2}, ${info.n}장)`);
f=await dl('#asPng');r=py("import sys;from PIL import Image;im=Image.open(sys.argv[1]);print(im.size[0],im.size[1])",f);
ok('S3',r===`${info.V*2*info.n} ${info.V*2}`,'가로 줄 PNG '+r);
// 픽셀 확인: PNG 첫 칸 = composite(첫 장) 2배
const same=await E(async()=>{const C=composite(curA().frames[0]);let n=0;for(let i=0;i<C.V*C.V;i++)if(C.px[i*4+3])n++;return n});
r=py("import sys;from PIL import Image;im=Image.open(sys.argv[1]).convert('RGBA');w,h=im.size;print(sum(1 for y in range(0,h,2) for x in range(0,h,2) if im.getpixel((x,y))[3]))",f);ok('S4',+r===same,`첫 칸 칠한 칸 수 ${r} = 미리보기 ${same}`);
f=await dl('#asFile');const J=JSON.parse(fs.readFileSync(f,'utf8'));ok('S5',J.type==='dot-anim'&&J.anim.frames.length===info.n&&J.n===32,'동작 파일 '+f.split('/').pop());
// 불러오기: 이름 겹치면 숫자, 새 동작으로
const nAN=await E(()=>AN.length);await p.setInputFiles('#asIn',f);await p.waitForTimeout(300);
r=await E(()=>({n:AN.length,name:curA().name,fr:curA().frames.length,id:curA().id}));ok('S6',r.n===nAN+1&&r.fr===info.n&&r.name!==info.name&&r.id!=='walk',`새 동작으로 불러옴: ${JSON.stringify(r)}`);
await E(()=>undoNow());ok('S7',await E(()=>AN.length)===nAN,'불러오기 되돌리기');
// 레이어 있는 동작도 그대로
await E(()=>{alAdd(false);const fr=curF(),l=alCur();apPut(fr,l,(()=>{const A=new Uint8ClampedArray(N*N*4);A.set([255,0,0,255],(3*N+3)*4);return A})());showTab('a','anim')})
f=await dl('#asFile');await p.setInputFiles('#asIn',f);await p.waitForTimeout(300);
r=await E(()=>{const B=buildFrame(curF()).px;return[...B.slice((3*N+3)*4,(3*N+3)*4+4)].join()});ok('S8',r==='255,0,0,255','레이어 그림도 같이 저장·불러오기');
// 다른 크기에서 불러오기
await E(()=>setN(64));await p.setInputFiles('#asIn',f);await p.waitForTimeout(300);
r=await E(()=>{const B=buildFrame(curF()).px;return[[6,6],[7,7]].map(([x,y])=>B[(y*N+x)*4]).join()});ok('S9',r==='255,255','32칸 동작을 64칸 작업에서 불러오면 2배로: '+r);await E(()=>setN(32));
// 잘못된 파일
fs.writeFileSync('/tmp/bad.json','{"x":1}');await p.setInputFiles('#asIn','/tmp/bad.json');await p.waitForTimeout(200);ok('S10',/아니에요/.test(await p.textContent('#toast').catch(()=>'')||await E(()=>document.querySelector('.toast')?.textContent||'')),'동작 파일이 아니면 알려 줘요');
// ZIP
f=await dl('#asZip');r=py("import sys,zipfile;z=zipfile.ZipFile(sys.argv[1]);print(len(z.namelist()))",f);const nA=await E(()=>AN.length);ok('S11',+r===nA*3,`ZIP에 동작 ${nA}개 × 3파일 = ${r}`);
r=py("import sys,zipfile,io;from PIL import Image;z=zipfile.ZipFile(sys.argv[1]);print(all(Image.open(io.BytesIO(z.read(n))).size[0]>0 for n in z.namelist() if not n.endswith('.json')))",f);ok('S12',r==='True','ZIP 안 GIF·PNG가 열려요');
await E(()=>{anim='walk';fi=0;refreshAnim()});await p.waitForTimeout(200);await p.screenshot({path:'/tmp/asave.png'});
ok('S13',!errs.length,'오류 없음 '+errs.join(' | '));
console.log(`\n${R.filter(r=>r[1]).length}/${R.length} 통과`);await br.close()})();
