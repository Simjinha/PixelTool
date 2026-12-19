/* 마술봉 '선은 선 전체' 검수.  (cd ../.. && npx http-server -p 8765 -c-1 &) ; node wline.js */
const {chromium}=require('playwright');
const R=[];const ok=(id,c,msg)=>{R.push([id,!!c]);console.log((c?'PASS':'FAIL'),id,msg)};
(async()=>{const br=await chromium.launch();const p=await br.newPage({viewport:{width:1366,height:860}});
const errs=[];p.on('pageerror',e=>errs.push('PE '+e.message));p.on('console',m=>{if(m.type()==='error')errs.push(m.text())});
await p.goto('http://localhost:8765/web/');await p.waitForTimeout(1500);
const E=(f,a)=>p.evaluate(f,a);
// 그림: 계단처럼 대각선으로 이어진 검은 선(중간 몇 칸은 진한 갈색) + 선에 붙은 노란 면 + 떨어진 검은 선 + 선에 붙은 회색 면
await E(()=>{document.querySelector('[data-tab="layers"]').click();lyOp(()=>{ly.bv=false;const id=newLid();ly.L.push({id,name:'t',vis:true,d:new Map()});ly.act=id});
 const K=[0,0,0,255],B=[40,26,20,255],Y=[250,210,60,255],G=[150,150,150,255],put=(x,y,c)=>setCell(y*N+x,c);
 for(let k=0;k<12;k++){put(2+k,2+k,k===4||k===5?B:K);if(k%3===0)put(3+k,2+k,K)}
 for(let y=4;y<10;y++)for(let x=16;x<22;x++)put(x,y,Y);for(let x=8;x<16;x++)put(x,6,K);
 for(let x=2;x<9;x++)put(x,20,K);for(let y=21;y<26;y++)for(let x=2;x<9;x++)put(x,y,G);
 for(let x=20;x<28;x++)put(x,25,K);commit();setTool('wand');selMode='new';render()});
await p.waitForTimeout(200);
const at=(x,y)=>E(([x,y])=>{const r=lcd.getBoundingClientRect();return[r.left+(x+.5)/N*r.width,r.top+(y+.5)/N*r.height]},[x,y]);
const click=async(x,y)=>{await E(()=>{sel=null;hideSelMenu();render()});await p.waitForTimeout(150);await p.mouse.click(...await at(x,y));await p.waitForTimeout(80)};
const S=()=>E(()=>{if(!sel)return null;const M=fullMask(sel),o=[];for(let i=0;i<N*N;i++)if(M[i])o.push(i);return o});
let NN=32;const has=(s,x,y)=>!!s&&s.includes(y*NN+x);
NN=await E(()=>N);await click(2,2);let s=await S();
ok('L1',s&&has(s,13,13)&&has(s,6,6)&&has(s,7,7),'선 한 점을 누르면 대각선으로 이어진 선 끝까지 ('+(s&&s.length)+'칸)');
ok('L2',has(s,6,6)&&has(s,7,7),'색이 조금 다른 진한 갈색 칸도 같이');
ok('L3',has(s,15,6)&&!has(s,16,6),'선에 붙은 선은 따라오고, 노란 면은 안 들어와요');
ok('L4',!has(s,20,25)&&!has(s,2,20),'떨어진 선은 안 들어와요');
await click(4,20);s=await S();ok('L5',s&&has(s,8,20)&&!has(s,4,22)&&!has(s,2,2),'면에 붙은 선도 선만 ('+(s&&s.length)+'칸)');
await click(18,6);s=await S();ok('L6',s&&s.length===36,'면을 누르면 예전처럼 같은 색 면만 ('+(s&&s.length)+'칸)');
await E(()=>{$('wandLine').click()});await click(2,2);s=await S();ok('L7',s&&s.length<5,'끄면 예전 마술봉: 4방향 같은 색만 ('+(s&&s.length)+'칸)');
await E(()=>{$('wandLine').click()});
await E(()=>{const r=$('wandTol');r.value=0;r.dispatchEvent(new Event('input'))});await click(2,2);s=await S();ok('L8',s&&!has(s,6,6)&&has(s,3,3),'비슷한 색 0 = 같은 색만(대각선은 그대로) ('+(s&&s.length)+'칸)');
await E(()=>{const r=$('wandTol');r.value=30;r.dispatchEvent(new Event('input'))});
ok('L9',await E(()=>JSON.parse(localStorage.getItem('dot32:wl')).tol===30&&$('awTol').value==='30'),'설정 저장, 애니메이션 쪽과 같이');
await click(2,2);await E(()=>hideSelMenu());await p.waitForTimeout(150);await p.screenshot({path:'/tmp/wline.png'});
// 애니메이션 마술봉도 같은 규칙
const an=await E(()=>{const A=new Uint8ClampedArray(N*N*4),put=(x,y,c)=>A.set(c,(y*N+x)*4);for(let k=0;k<8;k++)put(2+k,2+k,k===3?[40,26,20,255]:[0,0,0,255]);for(let y=12;y<18;y++)for(let x=12;x<18;x++)put(x,y,[0,0,0,255]);
 const a=wandLineMask(A,2,2,apIn),b=wandLineMask(A,14,14,apIn);return[a?a.reduce((s,v)=>s+v,0):0,b]});
ok('L10',an[0]===8&&an[1]===null,'애니메이션 마술봉: 선 8칸 전체, 두꺼운 면은 원래대로');
ok('Z',!errs.length,'오류 없음 '+errs.join(' | '));
console.log(`\n${R.filter(r=>r[1]).length}/${R.length} 통과`);await br.close()})();
