/* ---------- PNG 직접 읽고 쓰기 ----------
   캔버스를 거치면 반투명 칸의 색이 '미리 곱한 알파' 때문에 조금씩 바뀌어요(알파 1인 칸은 색이 거의 사라져요).
   그래서 원래 크기 PNG는 직접 만들고, 불러올 때도 PNG면 직접 풀어서 RGBA를 그대로 써요.
   압축은 브라우저의 CompressionStream('deflate' = zlib)을 써요. 없거나 못 푸는 파일이면 null → 캔버스 방식으로 넘어가요. */
const CRC_T=(()=>{const t=new Uint32Array(256);for(let n=0;n<256;n++){let c=n;for(let k=0;k<8;k++)c=c&1?0xedb88320^(c>>>1):c>>>1;t[n]=c>>>0}return t})();
function crc32(b,s,e){let c=0xffffffff;for(let i=s;i<e;i++)c=CRC_T[(c^b[i])&255]^(c>>>8);return(c^0xffffffff)>>>0}
const pngIOok=typeof CompressionStream==='function'&&typeof DecompressionStream==='function';
async function zlibIO(data,inflate){const st=inflate?new DecompressionStream('deflate'):new CompressionStream('deflate');
 return new Uint8Array(await new Response(new Blob([data]).stream().pipeThrough(st)).arrayBuffer())}
/* RGBA 8비트 PNG. 완전 투명 칸도 숨은 색을 그대로 적어요. */
async function encodePNG(w,h,rgba){
 const row=w*4+1,raw=new Uint8Array(row*h);for(let y=0;y<h;y++)raw.set(rgba.subarray(y*w*4,(y+1)*w*4),y*row+1);
 const z=await zlibIO(raw,false);
 const chunk=(type,data)=>{const b=new Uint8Array(12+data.length),dv=new DataView(b.buffer);dv.setUint32(0,data.length);for(let i=0;i<4;i++)b[4+i]=type.charCodeAt(i);b.set(data,8);dv.setUint32(8+data.length,crc32(b,4,8+data.length));return b};
 const ih=new Uint8Array(13),dv=new DataView(ih.buffer);dv.setUint32(0,w);dv.setUint32(4,h);ih[8]=8;ih[9]=6;
 return new Blob([new Uint8Array([137,80,78,71,13,10,26,10]),chunk('IHDR',ih),chunk('IDAT',z),chunk('IEND',new Uint8Array(0))],{type:'image/png'})}
/* PNG → {w,h,data(RGBA)}. 비월(interlace) 파일이나 너무 큰 파일은 null. */
async function decodePNG(buf){try{
 const b=new Uint8Array(buf);if(b.length<33||b[0]!==137||b[1]!==80||b[2]!==78||b[3]!==71)return null;
 let p=8,w=0,h=0,bd=0,ct=0,il=0,pal=null,trns=null;const idat=[];
 while(p+12<=b.length){const dv=new DataView(b.buffer,b.byteOffset+p,8),len=dv.getUint32(0),type=String.fromCharCode(b[p+4],b[p+5],b[p+6],b[p+7]),d=b.subarray(p+8,p+8+len);p+=12+len;
  if(type==='IHDR'){const x=new DataView(d.buffer,d.byteOffset,13);w=x.getUint32(0);h=x.getUint32(4);bd=d[8];ct=d[9];il=d[12]}
  else if(type==='PLTE')pal=d;else if(type==='tRNS')trns=d;else if(type==='IDAT')idat.push(d);else if(type==='IEND')break}
 const CH={0:1,2:3,3:1,4:2,6:4}[ct];if(!w||!h||!CH||il||w*h>4096*4096||![1,2,4,8,16].includes(bd))return null;
 let tot=0;for(const d of idat)tot+=d.length;const z=new Uint8Array(tot);{let o=0;for(const d of idat){z.set(d,o);o+=d.length}}
 const raw=await zlibIO(z,true),bpp=Math.max(1,(CH*bd)>>3),stride=Math.ceil(w*CH*bd/8);if(raw.length<(stride+1)*h)return null;
 const px=new Uint8Array(stride*h);
 for(let y=0;y<h;y++){const f=raw[y*(stride+1)],s=y*(stride+1)+1,o=y*stride;
  for(let x=0;x<stride;x++){const a=x>=bpp?px[o+x-bpp]:0,up=y?px[o-stride+x]:0,c=x>=bpp&&y?px[o-stride+x-bpp]:0;let v=raw[s+x];
   if(f===1)v+=a;else if(f===2)v+=up;else if(f===3)v+=(a+up)>>1;else if(f===4){const q=a+up-c,pa=Math.abs(q-a),pb=Math.abs(q-up),pc=Math.abs(q-c);v+=pa<=pb&&pa<=pc?a:pb<=pc?up:c}
   px[o+x]=v&255}}
 const out=new Uint8ClampedArray(w*h*4),mx=(1<<bd)-1;
 const smp=(y,k)=>{/* k번째 표본(행 안) */if(bd===8)return px[y*stride+k];if(bd===16)return px[y*stride+k*2]<<8|px[y*stride+k*2+1];const bit=k*bd,by=px[y*stride+(bit>>3)];return(by>>(8-bd-(bit&7)))&mx};
 const to8=v=>bd===16?v>>8:bd===8?v:Math.round(v*255/mx);
 const tr=trns&&trns.length>=2?(ct===0?[trns[0]<<8|trns[1]]:ct===2&&trns.length>=6?[trns[0]<<8|trns[1],trns[2]<<8|trns[3],trns[4]<<8|trns[5]]:null):null;
 for(let y=0;y<h;y++)for(let x=0;x<w;x++){const q=(y*w+x)*4;
  if(ct===3){const i=smp(y,x);if(!pal||i*3+2>=pal.length)return null;out[q]=pal[i*3];out[q+1]=pal[i*3+1];out[q+2]=pal[i*3+2];out[q+3]=trns&&i<trns.length?trns[i]:255}
  else if(ct===0||ct===4){const g=smp(y,x*CH);out[q]=out[q+1]=out[q+2]=to8(g);out[q+3]=ct===4?to8(smp(y,x*2+1)):tr&&g===tr[0]?0:255}
  else{const r=smp(y,x*CH),g=smp(y,x*CH+1),bb=smp(y,x*CH+2);out[q]=to8(r);out[q+1]=to8(g);out[q+2]=to8(bb);out[q+3]=ct===6?to8(smp(y,x*4+3)):tr&&r===tr[0]&&g===tr[1]&&bb===tr[2]?0:255}}
 return{w,h,data:out}}catch(e){console.warn('PNG 직접 읽기 실패',e);return null}}
/* 지금 그림(fin)을 원래 크기 PNG Blob으로. 직접 만들 수 없으면 캔버스로. */
async function png1Blob(){if(pngIOok){try{const [w,h]=cwh();return await encodePNG(w,h,cropFin())}catch(e){console.warn(e)}}return new Promise(r=>pngCanvas(1).toBlob(r,'image/png'))}
