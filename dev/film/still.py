import sys,time; from scenes import *
from PIL import Image
D=dict(s1a=9,s1b=10,s1c=9,s2a=9.5,s2b=9.5,s2c=7.5,s2d=9,s3a=9,s3b=9,s3c=9.5,s3d=8)
S=[(a.split('@')[0],float(a.split('@')[1])) for a in sys.argv[2:]]; ims=[]
for n,k in S:
    s=skia.Surface(W,H); c=s.getCanvas(); q=time.time(); ALL[n](c,k*D[n],D[n]); a=s.makeImageSnapshot().toarray(colorType=skia.kRGBA_8888_ColorType)[...,:3]; q=time.time()-q; ims.append(Image.fromarray(a).resize((960,540))); print(n,k,round(q,2))
o=Image.new('RGB',(1920,540*((len(ims)+1)//2))); [o.paste(m,(960*(i%2),540*(i//2))) for i,m in enumerate(ims)]; o.save(sys.argv[1],quality=88)
