// 웹 rig.js 장 합성과 비교: node anim_harness.js pic.rgba N 'frameJSON' out.rgba
const fs=require('fs'),vm=require('vm');
const [,, rgba, N, frj, outp]=process.argv;
const STUB=new Proxy(function(){},{get:(t,k)=>k===Symbol.toPrimitive?()=>0:STUB,apply:()=>STUB,set:()=>true});
const ctx={console,Math,JSON,Map,Set,Uint8Array,Uint8ClampedArray,Int32Array,Float32Array,Array,Object,Number,String,
 document:{createElement:()=>STUB,getElementById:()=>STUB,querySelectorAll:()=>[],addEventListener(){}},STUB,localStorage:{getItem:()=>null,setItem(){}}};
vm.createContext(ctx);
const W=__dirname+'/../../../web/js/';
const view=fs.readFileSync(W+'view.js','utf8').split('\n');
const a=view.findIndex(l=>l.startsWith('const BONE_PARTS')),b=view.findIndex(l=>l.startsWith('function rotKeys'));
let code=fs.readFileSync(W+'core.js','utf8')+'\n'+fs.readFileSync(W+'convert.js','utf8')+'\n'+fs.readFileSync(W+'rig.js','utf8')+'\n'+view.slice(a,b+1).join('\n')+`
N=${N};fin=new Uint8ClampedArray(__buf);finA=null;rigBy[N]=null;R=null;rigDirty=true;
ensureRig();const C=composite(${frj});__out=C.px;__info=[C.V,rigBy[N].neck,rigBy[N].hip,rigBy[N].armL,rigBy[N].armR,rigBy[N].split].join(' ');`;
ctx.__buf=fs.readFileSync(rgba);
vm.runInContext(code,ctx);
fs.writeFileSync(outp,Buffer.from(ctx.__out.buffer));console.log(ctx.__info);
