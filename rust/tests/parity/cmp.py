import sys
from PIL import Image
a=open(sys.argv[1],'rb').read(); b=Image.open(sys.argv[2]).convert('RGBA').tobytes(); n=int(sys.argv[3])
diff=[i for i in range(n*n) if a[i*4:i*4+4]!=b[i*4:i*4+4] and not (a[i*4+3]==0 and b[i*4+3]==0)]
print('diff cells',len(diff), 'of', sum(1 for i in range(n*n) if a[i*4+3]))
for i in diff[:5]: print(i%n,i//n,tuple(a[i*4:i*4+4]),tuple(b[i*4:i*4+4]))
big=[i for i in diff if a[i*4+3]!=b[i*4+3] or max(abs(a[i*4+k]-b[i*4+k]) for k in range(3))>3]
print('big diff',len(big))
for i in big[:8]: print(i%n,i//n,tuple(a[i*4:i*4+4]),tuple(b[i*4:i*4+4]))
