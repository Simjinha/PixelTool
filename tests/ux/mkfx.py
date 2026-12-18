from PIL import Image, ImageDraw
import numpy as np, random
# 1) 1254x1254 transparent character with antialiasing (stand-in for 4835.png)
S=1254; im=Image.new('RGBA',(S*2,S*2),(0,0,0,0)); d=ImageDraw.Draw(im); k=2*S/420
def E(cx,cy,rx,ry,fill,w=7):
    d.ellipse([ (cx-rx)*k,(cy-ry)*k,(cx+rx)*k,(cy+ry)*k ],fill=fill,outline=(58,36,22,255),width=int(w*k))
def R(x,y,w,h,fill):
    d.rounded_rectangle([x*k,y*k,(x+w)*k,(y+h)*k],radius=12*k,fill=fill,outline=(58,36,22,255),width=int(7*k))
R(158,316,38,62,(61,79,145,255));R(224,316,38,62,(61,79,145,255))
E(176,384,22,12,(90,52,24,255));E(244,384,22,12,(90,52,24,255))
R(86,250,34,64,(255,213,176,255));R(300,250,34,64,(255,213,176,255))
R(150,232,120,96,(73,179,166,255))
E(210,150,118,104,(255,214,170,255))
d.pieslice([92*k,40*k,328*k,180*k],180,360,fill=(138,90,53,255),outline=(58,36,22,255),width=int(7*k))
E(168,172,13,18,(42,26,18,255),1);E(252,172,13,18,(42,26,18,255),1);E(164,165,5,5,(255,255,255,255),0);E(248,165,5,5,(255,255,255,255),0)
E(138,202,18,10,(255,120,150,200),0);E(282,202,18,10,(255,120,150,200),0)
im=im.resize((S,S),Image.LANCZOS)
a=np.array(im); rng=np.random.default_rng(7); n=rng.integers(-4,5,a.shape[:2]); 
for c in range(3): a[...,c]=np.clip(a[...,c].astype(int)+n,0,255)*(a[...,3]>0)
Image.fromarray(a).save('fx/char1254.png')
# 2) opaque JPG version on light background
bg=Image.new('RGB',(S,S),(234,240,247)); bg.paste(Image.fromarray(a),(0,0),Image.fromarray(a)); bg.save('fx/char_opaque.jpg',quality=92)
# 3) 128x128 dot with alphas 0,1,127,254,255 and similar colors
b=np.zeros((128,128,4),np.uint8)
rng=np.random.default_rng(3)
base=[(200,60,60),(203,62,58),(198,59,63),(60,120,200),(62,118,203),(30,30,30),(33,31,29),(240,220,180)]
for y in range(16,112):
    for x in range(24,104):
        c=base[((x//6)+(y//9))%len(base)]; b[y,x,:3]=c; b[y,x,3]=255
for i,al in enumerate([1,127,254]):
    b[4:12,10+i*10:18+i*10,:3]=(10+i*40,200,90); b[4:12,10+i*10:18+i*10,3]=al
b[120,5]=(255,0,0,255)          # isolated pixel
b[118,60]=(0,255,0,255); b[119,61]=(0,255,0,255)  # diagonal pair
b[0,127]=(9,9,9,0) # hidden rgb in transparent
Image.fromarray(b,'RGBA').save('fx/dot128.png')
# 4) 32x32 dot scaled 4x -> 128 (upscaled dot)
s=np.zeros((32,32,4),np.uint8); s[8:28,8:24]=(120,80,40,255); s[10:14,10:14]=(250,250,250,255)
Image.fromarray(s,'RGBA').resize((128,128),Image.NEAREST).save('fx/dot32x4.png')
Image.fromarray(s,'RGBA').save('fx/dot32.png')
# 64
s6=np.zeros((64,64,4),np.uint8); s6[10:60,20:44]=(30,150,90,255); s6[20:24,25:30]=(10,10,10,128)
Image.fromarray(s6,'RGBA').save('fx/dot64.png')
# 5) non-supported small dot 40x52
s7=np.zeros((52,40,4),np.uint8); s7[5:50,5:35]=(200,100,50,255); Image.fromarray(s7,'RGBA').save('fx/dot40x52.png')
open('fx/broken.png','wb').write(b'\x89PNG\r\n\x1a\n'+b'garbage'*50)
print('ok')
