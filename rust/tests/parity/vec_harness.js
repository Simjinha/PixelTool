// 웹 vector.js 래스터 · dscale.js 도트→벡터와 비교
// node vec_harness.js raster N 'layerJSON' out.rgba
// node vec_harness.js trace N pic.rgba smooth(0|1) out.rgba   (트레이스한 선을 다시 찍은 결과 + 선 수 출력)
const fs=require('fs'),vm=require('vm');
const [,,mode,N,arg,a4,a5]=process.argv;
const STUB=new Proxy(function(){},{get:(t,k)=>k===Symbol.toPrimitive?()=>0:STUB,apply:()=>STUB,set:()=>true});
const ctx={console,Math,JSON,Map,Set,Uint8Array,Uint8ClampedArray,Int32Array,Float32Array,Array,Object,Number,String,Date,
 document:{createElement:()=>STUB,getElementById:()=>STUB,querySelectorAll:()=>[],addEventListener(){}},STUB,localStorage:{getItem:()=>null,setItem(){}}};
vm.createContext(ctx);
const W=__dirname+'/../../../web/js/';
const vec=fs.readFileSync(W+'vector.js','utf8').split('\n'),ve=vec.findIndex(l=>l.startsWith('const vSync'));
const ds=fs.readFileSync(W+'dscale.js','utf8').split('\n'),d0=ds.findIndex(l=>l.startsWith('function dtLoops')),d1=ds.findIndex(l=>l.startsWith('function vecFromPx'));
let code=fs.readFileSync(W+'core.js','utf8')+'\n'+vec.slice(0,ve+1).join('\n')+'\n'+ds.slice(d0,d1).join('\n')+`
N=${N};globalThis.__o=new Uint8Array(N*N*4);globalThis.__n=0;
const __put=d=>{for(const [i,c] of d){__o.set([c[0],c[1],c[2],c[3]],i*4)}};
if(__mode==='raster')__put(vRaster(JSON.parse(__arg)));
else{const P=dtTrace(new Uint8ClampedArray(__buf),null,__sm);globalThis.__n=P.length;__put(vRaster({paths:P}))}`;
ctx.__mode=mode;ctx.__arg=arg;
if(mode==='trace'){ctx.__buf=fs.readFileSync(arg);ctx.__sm=a4==='1'}
vm.runInContext(code,ctx);
fs.writeFileSync(mode==='trace'?a5:a4,Buffer.from(ctx.__o.buffer));if(mode==='trace')console.log(ctx.__n);
