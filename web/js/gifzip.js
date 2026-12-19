/* ---------- GIF · ZIP 만들기 (외부 라이브러리 없이) ----------
   encodeGIF(w,h,frames[{px:RGBA,d:ms}]) → Uint8Array. 도트 그림이라 색이 255개 이하면 손실 없음(넘치면 색 비트를 줄여요).
   반투명 칸은 알파 128 기준으로 보이거나 투명. 투명 = 색 번호 0, 장마다 지우고 다시 그려요(disposal 2).
   makeZip([{name,data:Uint8Array}]) → Blob (압축 없이 저장, CRC32는 pngio.js crc32). */
function gifPalette(frames){let sh=0;for(;sh<5;sh++){const m=new Map();let over=false;
  for(const f of frames){const p=f.px;for(let i=0;i<p.length;i+=4){if(p[i+3]<128)continue;const k=(p[i]>>sh)<<16|(p[i+1]>>sh)<<8|(p[i+2]>>sh);if(!m.has(k)){m.set(k,m.size+1);if(m.size>255){over=true;break}}}if(over)break}
  if(!over)return{m,sh}}return null}
function lzw(idx,minBits){const out=[];let cur=0,nb=0;const put=(c,n)=>{cur|=c<<nb;nb+=n;while(nb>=8){out.push(cur&255);cur>>>=8;nb-=8}};
 const CLR=1<<minBits,EOI=CLR+1;let dict=new Map(),next=EOI+1,size=minBits+1;put(CLR,size);let w=idx[0];
 for(let i=1;i<idx.length;i++){const k=idx[i],key=w*4096+k;const v=dict.get(key);if(v!==undefined){w=v;continue}put(w,size);
  if(next<4096){dict.set(key,next++);if(next>(1<<size)&&size<12)size++}else{put(CLR,size);dict=new Map();next=EOI+1;size=minBits+1}w=k}
 put(w,size);put(EOI,size);if(nb)out.push(cur&255);return out}
function encodeGIF(w,h,frames){const P=gifPalette(frames)||{m:new Map(),sh:8};const pal=[[0,0,0]];for(const [k] of P.m){const s=P.sh,f=v=>s?((v<<s)|(v<<s>>8)):v;pal.push([f(k>>16&255),f(k>>8&255),f(k&255)])}
 let bits=1;while((1<<bits)<pal.length)bits++;const minBits=Math.max(2,bits),b=[];const u16=v=>{b.push(v&255,v>>8&255)};
 b.push(...[71,73,70,56,57,97]);u16(w);u16(h);b.push(0xf0|(bits-1),0,0);for(let i=0;i<(1<<bits);i++){const c=pal[i]||[0,0,0];b.push(c[0],c[1],c[2])}
 if(frames.length>1){b.push(0x21,0xff,11,...[...'NETSCAPE2.0'].map(c=>c.charCodeAt(0)),3,1,0,0,0)}
 for(const f of frames){const idx=new Uint8Array(w*h),p=f.px;for(let i=0;i<w*h;i++){const q=i*4;if(p[q+3]<128)continue;const k=(p[q]>>P.sh)<<16|(p[q+1]>>P.sh)<<8|(p[q+2]>>P.sh);idx[i]=P.m.get(k)||0}
  const d=Math.max(2,Math.round((f.d||100)/10));b.push(0x21,0xf9,4,0x09);u16(d);b.push(0,0);
  b.push(0x2c);u16(0);u16(0);u16(w);u16(h);b.push(0,minBits);const data=lzw(idx,minBits);for(let i=0;i<data.length;i+=255){const n=Math.min(255,data.length-i);b.push(n);for(let k=0;k<n;k++)b.push(data[i+k])}b.push(0)}
 b.push(0x3b);return new Uint8Array(b)}
function makeZip(files){const enc=new TextEncoder(),parts=[],cen=[];let off=0;
 const u16=v=>[v&255,v>>8&255],u32=v=>[v&255,v>>8&255,v>>16&255,v>>>24&255];
 for(const f of files){const nm=enc.encode(f.name),d=f.data,crc=crc32(d,0,d.length);
  const h=new Uint8Array([...u32(0x04034b50),...u16(20),...u16(0x0800),...u16(0),...u16(0),...u16(0x21),...u32(crc),...u32(d.length),...u32(d.length),...u16(nm.length),...u16(0)]);
  parts.push(h,nm,d);cen.push(new Uint8Array([...u32(0x02014b50),...u16(20),...u16(20),...u16(0x0800),...u16(0),...u16(0),...u16(0x21),...u32(crc),...u32(d.length),...u32(d.length),...u16(nm.length),...u16(0),...u16(0),...u16(0),...u16(0),...u32(0),...u32(off)]),nm);
  off+=h.length+nm.length+d.length}
 const cs=cen.reduce((s,a)=>s+a.length,0),n=files.length;
 return new Blob([...parts,...cen,new Uint8Array([...u32(0x06054b50),...u16(0),...u16(0),...u16(n),...u16(n),...u32(cs),...u32(off),...u16(0)])],{type:'application/zip'})}
/* 정수 배율로 늘리기(최근접) */
function scalePx(w,h,px,k){if(k===1)return px;const W2=w*k,o=new Uint8ClampedArray(W2*h*k*4);for(let y=0;y<h*k;y++)for(let x=0;x<W2;x++){const s=((y/k|0)*w+(x/k|0))*4;o.set(px.subarray(s,s+4),(y*W2+x)*4)}return o}
