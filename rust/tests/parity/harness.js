const fs=require('fs'),vm=require('vm');
const [,, rgba, sw, sh, N, outp, setj]=process.argv;
const STUB=new Proxy(function(){},{get:(t,k)=>k===Symbol.toPrimitive?()=>0:STUB,apply:()=>STUB,set:()=>true});
const ctx={console,Math,JSON,Map,Set,Uint8Array,Uint8ClampedArray,Int32Array,Float32Array,Array,Object,Number,String,
 document:{createElement:()=>STUB,getElementById:()=>STUB,querySelectorAll:()=>[],addEventListener(){}},STUB,localStorage:{getItem:()=>null,setItem(){}}};
vm.createContext(ctx);
const W='/home/user/pixeltool/web/js/';
let code=fs.readFileSync(W+'core.js','utf8')+'\n'+fs.readFileSync(W+'convert.js','utf8')+'\n'+fs.readFileSync(W+'edit.js','utf8').split('\n').slice(281,284).join('\n')+`
N=${N};Object.assign(S,DEF,${setj||'{}'});
src={w:${sw},h:${sh},data:new Uint8ClampedArray(__buf)};

let out=new Uint8ClampedArray(N*N*4);
{const d=new Uint8ClampedArray(src.data);
 bgFound=S.bg?removeBg(d,src.w,src.h):null;
 const bb=bbox(d,src.w,src.h);
 if(bb){if(S.raw){rawInfo=rawFit(d,src.w,src.h,bb,out);if(S.rawClean)cleanUp(out)}else{if(!(S.method==='edge'&&S.lineFix&&lineFit(d,src.w,src.h,bb,out)))downscale(d,src.w,src.h,bb,out);adjust(out);quantize(out);if(S.clean)cleanUp(out)}finishLines(out)}
}
if(S.outline!=='none'){for(const [i,c] of outlineCells(out))out.set(c,i*4)}
__out=out;`;
ctx.__buf=fs.readFileSync(rgba);
vm.runInContext(code,ctx);
fs.writeFileSync(outp,Buffer.from(ctx.__out.buffer));
