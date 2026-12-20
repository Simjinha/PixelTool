let N=32,W=512;
const $=i=>document.getElementById(i);
const ls={get(k){try{return localStorage.getItem(k)}catch(e){return null}},set(k,v){try{localStorage.setItem(k,v)}catch(e){}}};
const clone=o=>JSON.parse(JSON.stringify(o));
const DEF={bg:true,tol:40,bgMode:'edge',pad:1,align:'bottom',method:'edge',thr:40,pal:'auto',k:12,sat:15,con:10,bri:0,outline:'none',olAuto:true,olColor:'#2a1a12',clean:true,raw:false,olW:'1',olCorner:'4',olTone:'one',olThin:false,olJag:false,rawClean:false,edgeCol:false,spike:false,darkUni:false,darkBoost:0,merge:0,lineFix:true,olDark:4,olSat:50,olHue:'cool',exact:false,rawFx:false};
let S={...DEF};
try{Object.assign(S,JSON.parse(ls.get('dot32:set')||'{}'))}catch(e){}
const PAL={
 gb:['#0f380f','#306230','#8bac0f','#9bbc0f'],
 pico:['#000000','#1d2b53','#7e2553','#008751','#ab5236','#5f574f','#c2c3c7','#fff1e8','#ff004d','#ffa300','#ffec27','#00e436','#29adff','#83769c','#ff77a8','#ffccaa'],
 sweetie:['#1a1c2c','#5d275d','#b13e53','#ef7d57','#ffcd75','#a7f070','#38b764','#257179','#29366f','#3b5dc9','#41a6f6','#73eff7','#f4f4f4','#94b0c2','#566c86','#333c57']};
const INK=[41,51,31],PAPER=[194,206,163];
const BGS=[{n:'연두',a:'#c2cea3',b:'#c2cea3',g:'rgba(41,51,31,.14)',g8:'rgba(41,51,31,.3)'},{n:'체크',a:'#ffffff',b:'#e8e2ea',g:'rgba(0,0,0,.08)',g8:'rgba(0,0,0,.22)'},{n:'흰색',a:'#ffffff',b:'#ffffff',g:'rgba(0,0,0,.09)',g8:'rgba(0,0,0,.22)'},{n:'밤',a:'#1d1a22',b:'#1d1a22',g:'rgba(255,255,255,.08)',g8:'rgba(255,255,255,.2)'}];
const HINTS={mode:'칸 안에서 가장 많이 쓰인 색을 골라요. 면이 깔끔해요.',edge:'칸에 어두운 선이 걸쳐 있으면 그 선을 남겨요. 그림 외곽선을 살릴 때 좋아요.',avg:'칸 색을 섞어요. 사진에 부드럽지만 흐릿해질 수 있어요.',center:'칸 한가운데 점의 색을 그대로 써요. 원본이 이미 도트일 때 좋아요.'};
const PARTS=['head','body','armL','armR','legL','legR','earL','earR'];
const PNAME={head:'머리',body:'몸',armL:'왼팔',armR:'오른팔',legL:'왼다리',legR:'오른다리',earL:'왼귀',earR:'오른귀',root:'전체 위치',upper:'상체',arms:'양팔',ears:'양귀'};
const PCOL={head:'#ff3d7f',body:'#2f7bff',armL:'#ffb000',armR:'#ff6a00',legL:'#16b77a',legR:'#7a4dff',earL:'#e040fb',earR:'#00b8d4'};
/* 귀는 머리 뒤에 그려서 귀를 내리면 머리 뒤로 숨어요. 귀는 머리를 따라 움직여요(KIDS). */
const ORDER=['legL','legR','body','earL','earR','head','armL','armR'];
const UPPER=new Set(['head','body','armL','armR','earL','earR']);
const GROUP={root:PARTS,upper:['head','body','armL','armR','earL','earR'],arms:['armL','armR'],ears:['earL','earR']};
const KIDS={head:['earL','earR']};
const FXID=PARTS.length+1;
const OFFKEYS=['root','upper','arms','ears','head','body','armL','armR','legL','legR','earL','earR'];
/* Effects: pixel glyphs in 32-scale cells, placed from the head's top-right corner. */
const FX={z1:{c:'#29331f',p:['XXXX','..X.','.X..','XXXX'],at:[1,1],k:1},z2:{c:'#29331f',p:['XXXX','..X.','.X..','XXXX'],at:[3,-2],k:2},
 heart:{c:'#ff4f7a',p:['.X.X.','XXXXX','XXXXX','.XXX.','..X..'],at:[1,-4],k:1},sweat:{c:'#4aa8ff',p:['.X.','XXX','XXX','.X.'],at:[0,2],k:1},
 note:{c:'#3b2a4a',p:['..XX','..X.','..X.','XXX.','XX..'],at:[2,-4],k:1},bang:{c:'#ff3b30',p:['X','X','X','.','X'],at:[1,-5],k:1}};
/* Motion table. Offsets are in 32-scale cells (multiply by size/32). root = whole-sprite position, kept outside the frame unless baked. */
const DEF_ANIMS=[
 {id:'idle',name:'대기',loop:true,frames:[{d:450},{d:450,head:[0,1],arms:[0,1]},{d:450},{d:450,head:[0,1],arms:[0,1]},{d:350,earR:[0,1]},{d:130,eyes:'closed'},{d:350}]},
 {id:'walk',name:'걷기',loop:true,frames:[{d:170,legL:[0,-1],armR:[0,-1]},{d:170,upper:[0,1],earL:[0,1]},{d:170,legR:[0,-1],armL:[0,-1]},{d:170,upper:[0,1],earR:[0,1]}]},
 {id:'joy',name:'기쁨',loop:false,frames:[{d:150,upper:[0,1],eyes:'happy'},{d:110,root:[0,-2],arms:[0,-2],ears:[0,1],eyes:'happy',mouth:'open'},{d:170,root:[0,-4],arms:[0,-2],ears:[0,1],eyes:'happy',mouth:'open'},{d:110,root:[0,-2],arms:[0,-1],eyes:'happy',fx:'heart'},{d:150,upper:[0,1],eyes:'happy',fx:'heart'},{d:320,eyes:'happy'}]},
 {id:'eat',name:'먹기',loop:false,frames:[{d:220,head:[0,1],mouth:'open'},{d:220},{d:220,head:[0,1],mouth:'open'},{d:220},{d:420,eyes:'happy',fx:'note'}]},
 {id:'sleep',name:'잠',loop:true,frames:[{d:650,upper:[0,1],ears:[0,1],eyes:'closed',fx:'z1'},{d:650,upper:[0,1],head:[0,1],ears:[0,1],eyes:'closed',fx:'z2'}]}];
let AN=clone(DEF_ANIMS);
try{const v=JSON.parse(ls.get('dot32:anims')||'null');if(Array.isArray(v)&&v.length&&v.every(a=>a&&typeof a.id==='string'&&Array.isArray(a.frames)&&a.frames.length))AN=v}catch(e){}
const hex=c=>'#'+[0,1,2].map(i=>Math.round(c[i]).toString(16).padStart(2,'0')).join('');
const unhex=h=>[parseInt(h.slice(1,3),16),parseInt(h.slice(3,5),16),parseInt(h.slice(5,7),16),255];
const luma=c=>.299*c[0]+.587*c[1]+.114*c[2];
const lin=v=>{v/=255;return v<=.04045?v/12.92:((v+.055)/1.055)**2.4};
const lab=c=>{const r=lin(c[0]),g=lin(c[1]),b=lin(c[2]);const l=Math.cbrt(.4122214708*r+.5363325363*g+.0514459929*b),m=Math.cbrt(.2119034982*r+.6806995451*g+.1073969566*b),s=Math.cbrt(.0883024619*r+.2817188376*g+.6299787005*b);return[.2104542553*l+.793617785*m-.0040720468*s,1.9779984951*l-2.428592205*m+.4505937099*s,.0259040371*l+.7827717662*m-.808675766*s]};
/* OKLab → RGB (0~255) */
const unlin=v=>Math.round(255*clamp(v<=.0031308?12.92*v:1.055*v**(1/2.4)-.055,0,1));
function labRgb([L,a,b]){const l=(L+.3963377774*a+.2158037573*b)**3,m=(L-.1055613458*a-.0638541728*b)**3,s=(L-.0894841775*a-1.291485548*b)**3;
 return[unlin(4.0767416621*l-3.3077115913*m+.2309699292*s),unlin(-1.2684380046*l+2.6097574011*m-.3413193965*s),unlin(-.0041960863*l-.7034186147*m+1.707614701*s)]}
/* 화면에 나올 수 있는 색이 될 때까지 색 진하기만 줄여요(밝기·색조는 그대로). 그냥 잘라 내면 색조가 틀어지거나 탁해져요. */
function labFit(L,C,h){const ok=c=>{const a=c*Math.cos(h),b=c*Math.sin(h),l=(L+.3963377774*a+.2158037573*b)**3,m=(L-.1055613458*a-.0638541728*b)**3,s=(L-.0894841775*a-1.291485548*b)**3,
  R=4.0767416621*l-3.3077115913*m+.2309699292*s,G=-1.2684380046*l+2.6097574011*m-.3413193965*s,B=-.0041960863*l-.7034186147*m+1.707614701*s,e=1e-4;return R>=-e&&G>=-e&&B>=-e&&R<=1+e&&G<=1+e&&B<=1+e};
 if(!ok(C)){let lo=0,hi=C;for(let i=0;i<14;i++){const mid=(lo+hi)/2;if(ok(mid))lo=mid;else hi=mid}C=lo}return labRgb([L,C*Math.cos(h),C*Math.sin(h)])}
const dist=(a,b)=>(a[0]-b[0])**2+(a[1]-b[1])**2+(a[2]-b[2])**2;
const clamp=(v,a,b)=>Math.max(a,Math.min(b,v));
const sc=()=>Math.max(1,Math.round(N/32));
/* 여백 칸 수: 32는 1칸씩, 64·128은 2칸씩까지만 늘려요(128에서 4칸은 그림이 너무 작아져요). */
const padN=()=>S.pad*Math.min(sc(),2);

let src=null,srcIm=null,srcName='chibi',isSample=true,bgFound=null,rawInfo=null;
/* srcPx = 직접 푼 원본 픽셀(PNG, 캔버스를 안 거쳐 반투명 색이 그대로), srcFile = 불러온 파일 그대로(작업에 저장), srcInfo = 불러올 때 살펴본 내용.
   convXf = 변환 때 칸과 원본 픽셀의 대응(비교 화면 정렬용): 칸 (cx,cy) ↔ 원본 (bb.x0+(cx-ox)*k, bb.y0+(cy-oy)*k). */
let srcPx=null,srcFile=null,srcInfo=null,convXf=null,convColors=0;
/* 보호 칸: 크기마다 따로. 칸 번호 → 보호할 때의 바탕 색(RGBA). 같은 크기의 자동 보정(색상 정리·변환 다시 하기·색 조정·고립 점 지우기)에서 그대로 둬요. */
const protBy={32:new Map(),64:new Map(),128:new Map()};
/* vers = 이 작업에 보관한 버전들, qsVer = 빠른 저장 번호(작업마다 따로) */
let vers=[],qsVer=0;
/* 자동 색 처리(팔레트 합치기·색 줄이기·색 바꾸기·어둡게/밝게 등)의 결과 B에서 보호 칸만 처리 전 A로 되돌려요. */
function protKeep(B,A){for(const i of protBy[N].keys())if(i<N*N)B.set(A.subarray(i*4,i*4+4),i*4);return B}
const srcCanvas=document.createElement('canvas');
let base=new Uint8ClampedArray(N*N*4),fin=new Uint8ClampedArray(N*N*4);
/* finA = 동작 파츠로 쓰는 벡터 레이어를 뺀 그림(골격·동작은 이걸 부위로 나누고, 벡터 파츠는 장마다 따로 그려 얹어요). 없으면 fin과 같아요. */
let finA=null;const finR=()=>finA||fin;
/* ---------- 칸 지도 CellMap ----------
   손본 칸(edits)·레이어 칸(l.d)을 담는 Map 모양 저장소: 칸 번호 → [r,g,b,a]. 4096칸씩 묶어 typed array에 담아서
   큰 캔버스(4160×3520)를 다 칠해도 가볍고, 복사(new CellMap(m))는 묶음을 같이 쓰다가 고칠 때만 그 묶음을 복사해요(되돌리기 기록이 가벼워요).
   get()은 새 배열을 돌려줘요(받은 배열을 고쳐도 저장된 색은 안 바뀌어요). 순회는 칸 번호 순서. 빠른 순회는 eachCell(m,f) → f(i,p,q): p[q..q+3]이 색. */
let cmSeq=1;
class CellMap extends Map{
 constructor(src){super();this._c=[];this._n=0;this._id=cmSeq++;
  if(src instanceof CellMap){src._id=cmSeq++;this._c=src._c.slice();this._n=src._n}
  else if(src)for(const [i,c] of src)this.set(i,c)}
 get size(){return this._n}
 _w(k){let c=this._c[k];if(!c)return this._c[k]={o:this._id,n:0,p:new Uint8ClampedArray(16384),h:new Uint8Array(4096)};
  if(c.o!==this._id){c={o:this._id,n:c.n,p:c.p.slice(),h:c.h.slice()};this._c[k]=c}return c}
 has(i){const c=i>=0&&this._c[i>>12];return !!c&&c.h[i&4095]===1}
 get(i){const c=i>=0&&this._c[i>>12];if(!c)return undefined;const j=i&4095;if(!c.h[j])return undefined;const q=j*4,p=c.p;return[p[q],p[q+1],p[q+2],p[q+3]]}
 set(i,v){i=+i;if(!(i>=0))return this;const c=this._w(i>>12),j=i&4095,q=j*4;if(!c.h[j]){c.h[j]=1;c.n++;this._n++}c.p[q]=v[0];c.p[q+1]=v[1];c.p[q+2]=v[2];c.p[q+3]=v[3]??255;return this}
 delete(i){if(!this.has(i))return false;const k=i>>12,c=this._w(k);c.h[i&4095]=0;c.n--;this._n--;if(!c.n)this._c[k]=undefined;return true}
 clear(){this._c=[];this._n=0}
 each(f){const C=this._c;for(let k=0;k<C.length;k++){const c=C[k];if(!c||!c.n)continue;const h=c.h,p=c.p,b=k<<12;for(let j=0;j<4096;j++)if(h[j])f(b+j,p,j*4)}}
 *entries(){const C=this._c;for(let k=0;k<C.length;k++){const c=C[k];if(!c||!c.n)continue;const h=c.h,p=c.p,b=k<<12;for(let j=0;j<4096;j++)if(h[j]){const q=j*4;yield[b+j,[p[q],p[q+1],p[q+2],p[q+3]]]}}}
 [Symbol.iterator](){return this.entries()}
 *keys(){const C=this._c;for(let k=0;k<C.length;k++){const c=C[k];if(!c||!c.n)continue;const h=c.h,b=k<<12;for(let j=0;j<4096;j++)if(h[j])yield b+j}}
 *values(){for(const e of this.entries())yield e[1]}
 forEach(f,t){for(const [i,c] of this.entries())f.call(t,c,i,this)}}
const CM=src=>new CellMap(src);
function eachCell(m,f){if(m.each)m.each(f);else for(const [i,c] of m)f(i,c,0)}
/* 저장용: CellMap은 묶음의 typed array를 그대로 넘겨요(IndexedDB가 같은 배열은 한 번만 저장해요). 넘긴 뒤 원래 지도는 고칠 때 묶음을 복사해요. */
function cmEnc(m){if(!(m instanceof CellMap))return[...m];m._id=cmSeq++;const k=[],p=[],h=[];m._c.forEach((c,i)=>{if(c&&c.n){k.push(i);p.push(c.p);h.push(c.h)}});return{cm:1,k,p,h}}
function cmDec(x){const m=new CellMap();if(!x)return m;if(x.cm&&Array.isArray(x.k)){x.k.forEach((k,j)=>{const h=x.h[j],p=x.p[j];if(!h||!p||h.length!==4096||p.length!==16384)return;let n=0;for(let t=0;t<4096;t++)if(h[t])n++;if(n){m._c[k]={o:0,n,p,h};m._n+=n}});return m}
 if(Array.isArray(x))for(const [i,c] of x)if(Array.isArray(c))m.set(i,c);return m}
/* 기본 크기 STD + 직접 정한 크기(캔버스 크기 창). 그리기 칸은 늘 N×N 정사각형이고, 가로·세로가 다르면 ly.rect = {w,h} 바깥을 막아 둬요(왼쪽 위 기준). */
const STD=[32,64,128];
/* 캔버스 크기 한도(가로 × 세로) */
const MAXW=4160,MAXH=3520;
const SIZES=[32,64,128],editsBy={32:CM(),64:CM(),128:CM()},undoBy={32:[],64:[],128:[]},rigBy={32:null,64:null,128:null};
/* 레이어: 바탕(변환 결과 + 손본 칸) 위에 크기마다 따로 쌓는 레이어. L[0]이 바탕 바로 위. act = 지금 그리는 레이어('base' 또는 id). */
const newLy=()=>({bv:true,act:'base',L:[]}),lyBy={32:newLy(),64:newLy(),128:newLy()};let ly=lyBy[32];
function ensureSize(n){if(!SIZES.includes(n)){SIZES.push(n);SIZES.sort((a,b)=>a-b)}if(!editsBy[n])editsBy[n]=CM();if(!undoBy[n])undoBy[n]=[];if(!(n in rigBy))rigBy[n]=null;if(!lyBy[n])lyBy[n]=newLy();if(!protBy[n])protBy[n]=new Map()}
function resetSizes(){for(const n of SIZES.slice())if(!STD.includes(n)){delete editsBy[n];delete undoBy[n];delete rigBy[n];delete lyBy[n];delete protBy[n]}SIZES.length=0;SIZES.push(...STD)}
/* 쓸 수 있는 영역(가로·세로)과 이름표 */
const rectOf=n=>{const r=lyBy[n]&&lyBy[n].rect;return r?[clamp(r.w,1,n),clamp(r.h,1,n)]:[n,n]};
/* rectOverride: 불러오기 창 미리보기처럼 잠깐 다른 영역으로 계산할 때 */
let rectOverride=null,rectNext=null;/* rectNext: 새 이미지를 지금 작업에 넣을 때 정할 영역 */
const cwh=()=>rectOverride||rectOf(N);
const szL=n=>rectOf(n).join('×');
/* fin(N×N)을 쓸 수 있는 영역만큼 잘라요(내보내기용) */
function cropFin(px){const [w,h]=cwh();px=px||fin;if(w===N&&h===N)return new Uint8ClampedArray(px);const o=new Uint8ClampedArray(w*h*4);for(let y=0;y<h;y++)o.set(px.subarray(y*N*4,(y*N+w)*4),y*w*4);return o}
const stored=ls.get('dot32:step');
let edits=editsBy[32],undoSt=undoBy[32],tool='pen',cur=[59,35,22,255],cur2=[255,255,255,255],mode=['convert','rig','anim'].includes(stored)?stored:'convert';
/* 다시 실행 기록: 단계(그리기·골격·동작)마다 따로. 새로 고치면 비워요. */
let redoSt=[],rigRedo=[],aRedo=[];
/* 애니메이션 공간의 도구: pose = 부위 옮기기, pen·erase·pick = 이 장 칸 고치기 */
let aTool='pose';
let rigUndo=[],rsel=null,gCand=null,R=null,rigDirty=true,pending=null,dragG=null,dragE=null,dragA=null,dragJ=null,dragR=null,anim=AN[0].id,selK='head',aUndo=[];
const view={bg:1,grid:true,orig:false,parts:true,onion:true,bones:true};
const lcd=$('lcd'),lx=$('lcdV').getContext('2d');
