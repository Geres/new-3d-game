#!/usr/bin/env python3
"""Заставки «Попіл і Присяга»: меню, завантаження, обкладинки для Steam Deck.
Заготовки /tmp/part_*.png знімає сама гра: PopilIPrysiaha -- --check=poster. Далі: python3 art/poster.py [title|loads|steam] """
import cv2, numpy as np, ctypes, os, sys, math, random
A=os.path.dirname(os.path.abspath(__file__)); OUT=os.path.join(A,'..')
os.system(f'gcc -O3 -march=native -ffast-math -fopenmp -shared -fPIC {A}/paint.c -o /tmp/paint.so -lm')
L=ctypes.CDLL('/tmp/paint.so'); F=ctypes.c_float; P=lambda a:a.ctypes.data_as(ctypes.c_void_p)
def sky(W,H,sx,sy,pal,seed,cover):
    o=np.zeros((H,W,3),np.float32); p=np.array(pal,np.float32).ravel()
    L.sky(P(o),W,H,F(sx),F(sy),P(p),seed,F(cover)); return o
def smoke(W,H,sc,ox,oy,seed,lo,hi):
    w,h=W//2,H//2; o=np.zeros((h,w),np.float32); L.smoke(P(o),w,h,F(sc),F(ox),F(oy),seed,F(lo),F(hi)); return cv2.resize(o,(W,H),interpolation=cv2.INTER_CUBIC).clip(0,1)
def blur(a,s):
    # широке розмиття рахуємо на чверті розміру
    if s<6: return cv2.GaussianBlur(a,(0,0),s)
    h,w=a.shape[:2]; k=4 if s<40 else 8
    b=cv2.GaussianBlur(cv2.resize(a,(w//k,h//k),interpolation=cv2.INTER_AREA),(0,0),s/k); return cv2.resize(b,(w,h),interpolation=cv2.INTER_LINEAR)
def paint(img,R):
    g=cv2.cvtColor(img,cv2.COLOR_RGB2GRAY).astype(np.float32)/255; gx,gy=cv2.Scharr(g,cv2.CV_32F,1,0),cv2.Scharr(g,cv2.CV_32F,0,1)
    E,G,K=[cv2.GaussianBlur(q,(0,0),R*.9) for q in (gx*gx,gy*gy,gx*gy)]
    t=np.sqrt((E-G)**2+4*K*K); ang=(0.5*np.arctan2(2*K,E-G)+np.pi/2).astype(np.float32); coh=(t/(E+G+1e-4)).astype(np.float32)
    o=np.empty_like(img); L.brush(P(img),P(o),img.shape[1],img.shape[0],P(ang),P(coh),R); return o
def part(n,_c={}):
    if n not in _c: _c[n]=_part(n)
    return _c[n]
def _part(n):
    a=cv2.imread(f'/tmp/part_{n}.png',cv2.IMREAD_UNCHANGED); a=cv2.cvtColor(a,cv2.COLOR_BGRA2RGBA).astype(np.float32)/255
    # іскри навколо постаті домалюємо самі: лишаємо тільки великі частини
    k,lab,st,_=cv2.connectedComponentsWithStats((a[...,3]>.03).astype(np.uint8)); keep=np.isin(lab,[i for i in range(1,k) if st[i,4]>900]); a=a*keep[...,None]
    ys,xs=np.where(a[...,3]>.03); return a[ys.min():ys.max()+1,xs.min():xs.max()+1]
def put(dst,src,cx,base,hh,fix=None,flip=False,ang=0):
    """src стає hh заввишки, низом на base, серединою на cx. Повертає маску."""
    k=hh/src.shape[0]; s=cv2.resize(src,(max(1,int(src.shape[1]*k)),max(1,int(hh))),interpolation=cv2.INTER_AREA if k<1 else cv2.INTER_CUBIC)
    if flip: s=s[:,::-1]
    if ang:
        h,w=s.shape[:2]; r=int(math.hypot(h,w)); M=cv2.getRotationMatrix2D((w/2,h),ang,1); M[0,2]+=r-w/2; M[1,2]+=r-h; s=cv2.warpAffine(s,M,(2*r,r)); 
    s=s.clip(0,1); h,w=s.shape[:2]; H,W=dst.shape[:2]; x0,y0=int(cx-w/2),int(base-h)
    X0,Y0,X1,Y1=max(0,x0),max(0,y0),min(W,x0+w),min(H,y0+h); m=np.zeros((H,W),np.float32)
    if X1<=X0 or Y1<=Y0: return m
    q=s[Y0-y0:Y1-y0,X0-x0:X1-x0]; a=q[...,3:]; c=q[...,:3]
    if fix is not None: c=fix(c,X0,Y0,X1,Y1)
    dst[Y0:Y1,X0:X1]=dst[Y0:Y1,X0:X1]*(1-a)+c*a; m[Y0:Y1,X0:X1]=a[...,0]; return m
hx=lambda s:[(int(s[i:i+2],16)/255)**1.25 for i in (0,2,4)]
# барви земель: ядро сонця, тепле, середнє, темне, світло хмар, тінь хмар
PAL={'home':[hx(c) for c in ('fff0c0','ff9a3c','a83a24','1c1118','ffb765','2a1a22')],
 'city':[hx(c) for c in ('d8fff4','58c0bb','2c5a78','0b1120','8fd6cf','141f33')],
 'crypt':[hx(c) for c in ('e6d8ff','8a6ad0','43306e','0b0814','a690dc','171028')],
 'snow':[hx(c) for c in ('ffffff','a8d8f8','4a80b4','101c34','dcefff','2c4668')],
 'bog':[hx(c) for c in ('f4ffb8','a8bc48','4a6a38','0c140e','bccb76','18251a')],
 'sand':[hx(c) for c in ('fff4c4','ffb040','c4581c','2a0f12','ffc874','4a1c18')]}
# володар землі: заготовка, висота відносно картини, низ, серпанок, чи світяться очі
LORD={'home':('ash_lord',1.06,1.13,.17),'city':('fog_lady',1.12,1.10,.34),'crypt':('king_door',1.5,1.62,.28),'snow':('frost_prince',1.08,1.13,.30),'bog':('mire_lord',.98,.93,.3),'sand':('king_fire',.80,.84,.26)}
def scene(W,H,land,heroes,sun=(.18,.40),lord=.18,size=1.0,hero=.37,hill=.835,seed=7,only_bg=False,flip=False,low=None):
    rnd=random.Random(seed); pal=PAL[land]; mid=np.array(pal[2],np.float32); warm=np.array(pal[1],np.float32); dark=np.array(pal[3],np.float32); core=np.array(pal[0],np.float32)
    im=sky(W,H,sun[0],sun[1],pal,seed,.375); SX,SY=W*.5+sun[0]*H,sun[1]*H
    yy,xx=np.mgrid[0:H,0:W].astype(np.float32); dist=np.hypot(xx-SX,(yy-SY)*1.1)/H
    # далекі гори й обгорілі вежі
    for k,(base,amp,mixv) in enumerate([(.70,.10,.62),(.755,.075,.42)]):
        x=np.arange(W)/H; n=sum(np.sin(x*f*2.1+seed*1.7+k*4+p)*a for f,p,a in ((3,0,.5),(7.3,1,.27),(15.1,2,.13),(33,3,.06),(71,1,.03)))
        top=(base-amp*(n*.6+.35))*H; m=((yy-top[None])/2.5).clip(0,1)[...,None]
        im=im*(1-m)+(im*mixv*.55+(dark*.75+mid*.25)*(1-mixv)+warm*np.exp(-dist*3.2)[...,None]*.12)*m
    # велет: димна постать, крізь яку світить сонце
    nm,bh,bb,haze=LORD[land]; a=part(nm); lx=W*.5+lord*H
    halo=np.exp(-((xx-lx)**2+(yy-H*.36)**2)/(H*.40)**2)[...,None]; im=im+(warm*.36+core*.08)*halo
    layer=np.zeros((H,W,3),np.float32)
    def fix(c,X0,Y0,X1,Y1):
        l=c.max(2,keepdims=True); hot=((l-.62)/.38).clip(0,1)
        tone=c*.55+(c.mean(2,keepdims=True)*(mid*.5+warm*.5)*1.1)*.3
        hz=(haze+.5*((yy[Y0:Y1,X0:X1]/H-.40)/.5).clip(0,1))[...,None]
        return tone*(1-hz)+(mid*.55+dark*.35+warm*.10)*hz+c*hot*.55
    al=put(layer,a,lx,H*(low or bb),H*bh*size,fix,flip=flip)
    n1=smoke(W,H,2.3,seed*.37,1.7,seed+31,.30,.62); fade=((yy/H-.46)/.42).clip(0,1); eat=(1-(fade*1.25*(.35+n1))).clip(0,1)
    rim=(blur(al,H*.004)-al).clip(0,1); al2=(al*eat)[...,None]
    im=im+(warm*1.1+core*.5)*(rim*eat*np.exp(-dist*1.0))[...,None]*1.5
    im=im*(1-al2)+layer*al2
    hot=((layer.max(2)-.66)/.34).clip(0,1)*al*eat; g=layer*hot[...,None]
    im=im+blur(g,H*.012)*1.5+blur(g,H*.045)*1.6
    # дим навколо плечей
    n2=smoke(W,H,3.1,2+seed,.4,seed+77,.40,.74); band=np.exp(-((yy/H-.70)/.17)**2)*np.exp(-((xx-lx)/(H*.95))**2)
    sc=(dark*.55+mid*.45)*(1-np.exp(-dist*1.6)[...,None]*.5)+warm*np.exp(-dist*2.2)[...,None]*.55
    s=(n2*band*.9).clip(0,1)[...,None]; im=im*(1-s)+sc*s
    # промені з-за постаті
    small=cv2.resize(im,(W//4,H//4),interpolation=cv2.INTER_AREA); br=(small-.62).clip(0,1); acc=np.zeros_like(br); q=br
    for i in range(36):
        z=1+i*.028; M=np.float32([[z,0,SX/4*(1-z)],[0,z,SY/4*(1-z)]]); acc+=cv2.warpAffine(br,M,(W//4,H//4))*(1-i/36)
    im=im+cv2.resize(acc/18,(W,H))*.62
    # пагорб
    x=np.arange(W)/H; cxh=.5*W/H+lord
    def crest(px): u=px/H-cxh; return (hill+.030*u*u*1.6+.012*np.sin(px/H*9+seed)+.006*np.sin(px/H*23))*H
    top=crest(np.arange(W,dtype=np.float32)); m=((yy-top[None])/2).clip(0,1); dep=((yy-top[None])/(H*(1-hill)+1)).clip(0,1)
    tex=smoke(W,H,9,3,1,seed+5,.2,.8); gcol=(dark*.55+mid*.13)[None,None]*(.5+tex[...,None]*.8)*(1-.6*dep[...,None])+warm*(np.exp(-dep*11)*np.exp(-abs(xx-SX)/(H*.55))*.5*(.4+tex))[...,None]
    im=im*(1-m[...,None])+gcol*m[...,None]
    def dim(k,lit):
        def f(c,X0,Y0,X1,Y1):
            t=c*(mid*.35+warm*.4+.35)
            return (c*(1-lit)+t*lit)*k
        return f
    # трава й зброя полеглих
    blades=np.zeros((H,W),np.float32)
    def grass(n,lo,hi,hmin,hmax,val):
        ov=np.zeros((H,W),np.uint8); lt=np.zeros((H,W),np.uint8)
        for _ in range(n):
            px=rnd.uniform(0,W); d=rnd.uniform(lo,hi); by=crest(np.float32(px))+d*H*(1-hill); hh=rnd.uniform(hmin,hmax)*H*(.6+d); b=rnd.gauss(.35,.5)*hh*.7
            pts=np.array([[px,by+3],[px+b*.25,by-hh*.55],[px+b,by-hh]]); t=np.linspace(0,1,7)[:,None]; c=(1-t)**2*pts[0]+2*t*(1-t)*pts[1]+t*t*pts[2]
            wd=max(1,int(H*.0011*(1+d*1.6))); cv2.polylines(ov,[np.int32(c*16)],False,255,wd,cv2.LINE_AA,4); 
            if rnd.random()<.5: cv2.polylines(lt,[np.int32(c[3:]*16)],False,255,max(1,wd-1),cv2.LINE_AA,4)
        return ov.astype(np.float32)/255,lt.astype(np.float32)/255
    def lay(o,l,k):
        nonlocal im
        im=im*(1-o[...,None])+(dark*.42+mid*.07)*k*o[...,None]
        im=im+(warm*.75+core*.25)*(l*np.exp(-np.abs(xx-SX)/(H*.6))*np.exp(-dep*3.2))[...,None]*.75
    arms=['arm1','arm0','arm4','arm1','arm2','arm1']; dead=[]
    for i in range(26 if not only_bg else 20):
        d=rnd.uniform(-.02,.42); px=rnd.uniform(.02,.98)*W
        if any(abs(px-(W*.5+h[1]*H))<H*.10 for h in heroes): continue
        dead.append((d,px,arms[i%len(arms)],rnd.uniform(-17,17)))
    for d,px,n,an in sorted(dead):
        s=part(n)
        if n!='arm4': s=s[::-1] if n!='arm2' else s
        cut=s[:int(s.shape[0]*(.84 if n!='arm4' else .9))]
        put(im,cut,px,crest(np.float32(px))+d*H*(1-hill),H*(.17 if n!='arm4' else .30)*(.75+d*.9),dim(.42+.2*(1-d),.7),ang=an)
    o,l=grass(int(1500*W/H),0,.25,.012,.032,1); lay(o,l,1)
    # героїні
    for n,x0,sc in heroes:
        s=part(n); px=W*.5+x0*H; base=crest(np.float32(px))+H*.022; hh=H*hero*sc*(1.18 if n=='zlata' else 1.02 if n=='rohneda' else 1.0)
        sh=np.exp(-(((xx-px)/(hh*.42))**2+((yy-base)/(hh*.05))**2))[...,None]; im=im*(1-sh*.6)
        mk=put(im,s,px,base,hh,lambda c,*_:c*.93+c*warm*.22)
        r=(mk-np.roll(blur(mk,H*.0035),(int(H*.0025),int(np.sign(px-SX)*H*.002)),(0,1))).clip(0,1); im=im+(warm*.7+core*.4)*(r*np.exp(-dist*.7))[...,None]*.75
    o,l=grass(int(1100*W/H),.04,.5,.018,.045,.8); lay(o,l,.8)
    # імла при землі
    n3=smoke(W,H,4.4,9,seed,seed+13,.42,.8)*np.exp(-((yy/H-hill+.01)/.05)**2); im=im*(1-n3[...,None]*.5)+(warm*.35+mid*.4)*n3[...,None]*.5
    o,l=grass(int(300*W/H),.7,1.25,.05,.12,.5); lay(blurs(o,H*.0016),l*0,.5)
    # жарини або сніг
    sp=np.zeros((H//2,W//2,3),np.float32); cc=(core*.5+warm*.8); 
    if land=='snow': cc=np.array([.9,.96,1.],np.float32)
    for i in range(int(190*W/H)):
        z=rnd.random()**2.2; px,py=rnd.uniform(0,W/2),H/2*(1-rnd.random()**1.25*1.02); r=H*(.0005+z*.0016)/1.0
        e=(.5+rnd.random()*.9)*(.4 if r>H*.0016 else 1); c=tuple(float(v)*e for v in cc); an=rnd.uniform(-1.1,-.3)
        cv2.line(sp,(int(px*16),int(py*16)),(int((px+math.cos(an)*r*2.5)*16),int((py+math.sin(an)*r*2.5)*16)),c,max(1,int(r*1.1)),cv2.LINE_AA,4)
    sp=cv2.resize(sp,(W,H),interpolation=cv2.INTER_LINEAR); im=im+blur(sp,H*.006)*1.6
    # світіння, крива, мазки
    im=im+blur((im-.72).clip(0,2),H*.02)*.45
    im=1-np.exp(-im*1.32); im=im.clip(0,1)**1.12
    v=1-.52*(((xx/W-.5)/.62)**2+((yy/H-.48)/.66)**2).clip(0,1)**1.4; im=im*v[...,None]
    g=im.mean(2,keepdims=True); im=(g+(im-g)*1.14).clip(0,1); im=(im-.018).clip(0,1)/.982
    b=(im*255).astype(np.uint8); R=max(3,round(H/300)); p=paint(b,R)
    # лиця, знаки й лезо лишаються чіткими: там мазок тонший
    f=p.astype(np.float32)*.86+b.astype(np.float32)*.14
    cv=(smoke(W,H,60,1,1,3,.2,.8)-.5)*7; f=f+cv[...,None]; sh=f+(f-blur(f,H*.0011))*.7; sh=255-(255-sh.clip(0,255))*(1-(sp*.85).clip(0,1))
    return sh.clip(0,255).astype(np.uint8)
def blurs(a,s): return cv2.GaussianBlur(a,(0,0),max(.6,s))
ALL=[('ustyna',-.36,.95),('yaryna',-.115,1.05),('zlata',.135,.98),('rohneda',.37,1.0)]
at=lambda c,k=1.0:[(n,c+x*k,s) for n,x,s in ALL]
def save(im,p,q=90):
    os.makedirs(os.path.dirname(p),exist_ok=True); cv2.imwrite(p,cv2.cvtColor(im,cv2.COLOR_RGB2BGR),[cv2.IMWRITE_JPEG_QUALITY,q]); print(p,im.shape,os.path.getsize(p)//1024,'КБ',flush=True)
def logo(W):
    """Назва золотом із розжареним низом на прозорому тлі."""
    from PIL import Image,ImageDraw,ImageFont
    H=int(W*.50); m=Image.new('L',(W,H),0); d=ImageDraw.Draw(m); fp=os.path.join(OUT,'game/assets/fonts/Alegreya.ttf')
    def font(sz):
        f=ImageFont.truetype(fp,sz)
        try: f.set_variation_by_axes([850])
        except Exception: pass
        return f
    def line(t,y,w,track):
        sz=int(W*.3)
        while True:
            f=font(sz); ws=[f.getlength(c) for c in t]; full=sum(ws)+track*sz*(len(t)-1)
            if full<=w: break
            sz-=2
        x=(W-full)/2
        for c,q in zip(t,ws): d.text((x,y),c,font=f,fill=255,anchor='lm'); x+=q+track*sz
        return sz
    line('ПОПІЛ',H*.25,W*.66,.05); line('ПРИСЯГА',H*.75,W*.92,.03)
    f=font(int(W*.075)); d.text((W/2,H*.485),'і',font=f,fill=255,anchor='mm')
    for s0 in (-1,1): d.polygon([(W/2+s0*W*.035,H*.497),(W/2+s0*W*.06,H*.488),(W/2+s0*W*.30,H*.497),(W/2+s0*W*.06,H*.506)],fill=255)
    a=np.asarray(m,np.float32)/255; y=(np.mgrid[0:H,0:W][0]/H).astype(np.float32)
    n=smoke(W,H,5,2,2,11,.2,.8); L2=lambda t:np.array(hx(t),np.float32)**(1/1.25)
    # кожен рядок: угорі світле золото, внизу жар
    v=np.where(y<.5,(y-.08)/.34,(y-.59)/.33).clip(0,1); v=(v+(n-.5)*.25).clip(0,1)[...,None]
    col=L2('fff3cf')*(1-(v*2).clip(0,1))+L2('f0b451')*(v*2).clip(0,1); u=(v*2-1).clip(0,1); col=col*(1-u)+L2('c8401a')*u
    e=cv2.GaussianBlur(a,(0,0),W*.0022); lit=((e-np.roll(e,int(W*.0025),0))*2.2)[...,None]; col=(col+lit*.8).clip(0,1)
    glow=blur(a,W*.018)*.9; sh=cv2.dilate(a,np.ones((max(3,W//260),)*2)); sh=np.maximum(blurs(sh,W*.003),blur(a,W*.012)*.85).clip(0,1)
    A=a+(1-a)*sh*.88; rgb=(col*a[...,None]+(L2('e0571c')*glow[...,None]*.55+L2('140808')*.6)*(1-a[...,None])*sh[...,None]*.88)/np.maximum(A,1e-3)[...,None]
    return (np.dstack([rgb.clip(0,1),A.clip(0,1)])*255).astype(np.uint8)
def stamp(im,lg,cx,cy,w):
    s=cv2.resize(lg,(int(w),int(w*lg.shape[0]/lg.shape[1])),interpolation=cv2.INTER_AREA).astype(np.float32); h,w=s.shape[:2]; x,y=int(cx-w/2),int(cy-h/2); a=s[...,3:]/255
    im=im.copy(); im[y:y+h,x:x+w]=(im[y:y+h,x:x+w]*(1-a)+s[...,:3]*a).astype(np.uint8); return im
def png(im,p):
    os.makedirs(os.path.dirname(p),exist_ok=True); cv2.imwrite(p,cv2.cvtColor(im,cv2.COLOR_RGBA2BGRA if im.shape[2]==4 else cv2.COLOR_RGB2BGR)); print(p,im.shape,os.path.getsize(p)//1024,'КБ',flush=True)
if __name__=='__main__':
    w=sys.argv[1] if len(sys.argv)>1 else 'all'; z=float(os.environ.get('Z','1')); G=os.path.join(OUT,'game/assets'); S=os.path.join(OUT,'steamdeck/art')
    if w=='try':
        l=os.environ.get('LAND','home'); save(scene(int(2560*z),int(1600*z),l,at(.24) if l=='home' else [('yaryna',.2,1.1)],sun=(.24,.33),lord=.24),'/tmp/try.jpg')
    if w in ('all','title'): save(scene(2560,1600,'home',at(.24),sun=(.24,.33),lord=.24),G+'/title.jpg',88)
    if w in ('all','loads'):
        for l in LORD:
            for h in ('yaryna','ustyna','zlata','rohneda'): save(scene(1920,1200,l,[(h,-.17,1.12)],sun=(.26,.33),lord=.24,seed=7+list(LORD).index(l)*3),f'{G}/loads/{l}_{h}.jpg',84)
    if w in ('all','steam'):
        lg=logo(1600); png(cv2.resize(lg,(960,480),interpolation=cv2.INTER_AREA),G+'/logo.png'); png(cv2.resize(lg,(1280,640),interpolation=cv2.INTER_AREA),S+'/logo.png')
        two=[('yaryna',-.03,1.0)]
        c=scene(1200,1800,'home',[(n,x*.63-.005,s*.72) for n,x,s in ALL],sun=(.02,.42),lord=.0,size=.72,hill=.86,hero=.33); c=stamp(c,lg,600,300,1060); png(cv2.resize(c,(600,900),interpolation=cv2.INTER_AREA),S+'/cover.png')
        b=scene(1920,1200,'home',at(.24),sun=(.24,.33),lord=.24); b=stamp(b,lg,430,470,760); png(cv2.resize(b,(1280,800),interpolation=cv2.INTER_AREA),os.path.join(OUT,'game/splash.png'))
        c=scene(1840,860,'home',at(.46,.95),sun=(.46,.33),lord=.46); c=stamp(c,lg,520,400,800); png(cv2.resize(c,(920,430),interpolation=cv2.INTER_AREA),S+'/wide.png')
        png(scene(1920,620,'home',at(.55,1.0),sun=(.55,.33),lord=.55),S+'/hero.png')
        # значок: шолом Воєводи Попелу
        c=scene(1024,1024,'home',[],sun=(0,.42),lord=.03,size=2.15,hill=1.4,only_bg=True,low=2.33); png(cv2.resize(c,(256,256),interpolation=cv2.INTER_AREA),os.path.join(OUT,'game/icon.png'))
