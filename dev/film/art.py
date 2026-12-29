import skia,numpy as np,cv2,math,random
from functools import lru_cache
W,H=1920,1080
sin,cos,pi=math.sin,math.cos,math.pi
def C(h,a=1.0): h=h.lstrip('#'); return skia.Color4f(int(h[:2],16)/255,int(h[2:4],16)/255,int(h[4:6],16)/255,a)
def mix(a,b,k): k=max(0,min(1,k)); return skia.Color4f(*[p+(q-p)*k for p,q in zip((a.fR,a.fG,a.fB,a.fA),(b.fR,b.fG,b.fB,b.fA))])
def P(col,**k): return skia.Paint(Color4f=col if isinstance(col,skia.Color4f) else C(col),AntiAlias=True,**k)
def ease(x): x=max(0,min(1,x)); return x*x*(3-2*x)
def ramp(t,a,b): return ease((t-a)/(b-a))
def fbm1(seed,n,octs=7,rough=.5):
    r=np.random.RandomState(seed); y=np.zeros(n); a=1
    for o in range(octs):
        k=2**o*2+1; y+=a*np.interp(np.linspace(0,k-1,n),np.arange(k),r.uniform(-1,1,k)) if o>1 else a*cv2.resize(r.uniform(-1,1,(1,k)).astype(np.float32),(n,1),interpolation=cv2.INTER_CUBIC)[0]; a*=rough
    return y
@lru_cache(None)
def fbm2(seed,w,h,base=3,octs=6,rough=.55,stretch=1.0):
    r=np.random.RandomState(seed); z=np.zeros((h,w),np.float32); a=1
    for o in range(octs):
        kx,ky=max(2,int(base*2**o)),max(2,int(base*2**o*h/w*stretch)); g=r.uniform(0,1,(ky,kx+1)).astype(np.float32); g[:,-1]=g[:,0]
        z+=a*cv2.resize(g,(w,h),interpolation=cv2.INTER_CUBIC); a*=rough
    z-=z.min(); return z/z.max()
def img(a): return skia.Image.fromarray(np.ascontiguousarray(a),colorType=skia.kRGBA_8888_ColorType)
@lru_cache(None)
def fogimg(seed,w=2600,h=620,lo=.42,hi=.85,stretch=2.2):
    z=np.clip((fbm2(seed,w,h,3,6,.55,stretch)-lo)/(hi-lo),0,1); z*=np.sin(np.linspace(0,pi,h))[:,None]**1.2
    # безшовно по ширині
    k=300; m=np.linspace(0,1,k)[None]; z[:,:k]=z[:,:k]*m+z[:,-k:]*(1-m); z=z[:,:-k]
    a=(z*255).astype(np.uint8); return img(np.dstack([a,a,a,a]))
def fog(c,seed,t,y,col,a=.5,sp=18,sc=1.0,h=620):
    im=fogimg(seed); w=im.width()*sc; x=-((t*sp)%w)
    p=skia.Paint(ColorFilter=skia.ColorFilters.Blend(C(col).toColor() if isinstance(col,str) else col.toColor(),skia.BlendMode.kSrcIn),Alphaf=a)
    while x<W+400: c.drawImageRect(im,skia.Rect.MakeXYWH(x-200,y,w+1,h*sc),skia.SamplingOptions(skia.FilterMode.kLinear),p); x+=w
def sky(c,stops):
    c.drawRect(skia.Rect.MakeWH(W,H),skia.Paint(Shader=skia.GradientShader.MakeLinear([(0,0),(0,H)],[ (C(s[1]) if isinstance(s[1],str) else s[1]).toColor() for s in stops],[s[0] for s in stops]),Dither=True))
def glow(c,x,y,r,col,a=1.0,mode=skia.BlendMode.kPlus,sy=1.0):
    col=C(col) if isinstance(col,str) else col
    if a<=0.003: return
    c.save(); c.translate(x,y); c.scale(1,sy)
    k=lambda q: skia.Color4f(col.fR,col.fG,col.fB,min(1,a*q)).toColor()
    c.drawCircle(0,0,r,skia.Paint(Shader=skia.GradientShader.MakeRadial((0,0),r,[k(1),k(.45),k(.14),k(0)],[0,.22,.55,1]),BlendMode=mode,Dither=True)); c.restore()
def ridge(seed,y,amp,rough=.5,x0=-300,x1=W+300,tilt=0,octs=8):
    n=700; f=fbm1(seed,n,octs,rough); xs=np.linspace(x0,x1,n); ys=y+f*amp+tilt*np.linspace(-1,1,n)
    p=skia.Path(); p.moveTo(x0,H+400); [p.lineTo(float(a),float(b)) for a,b in zip(xs,ys)]; p.lineTo(x1,H+400); p.close()
    return p,(lambda x: float(np.interp(x,xs,ys)))
def cam(c,z=1.0,dx=0,dy=0,rot=0,cx=W/2,cy=H/2): c.translate(cx+dx,cy+dy); c.scale(z,z); c.rotate(rot); c.translate(-cx,-cy)
def stars(c,seed,t,n=260,a=.9,ymax=620):
    r=random.Random(seed)
    for i in range(n):
        x,y,s,f=r.uniform(-50,W+50),r.uniform(0,1)**1.5*ymax,r.uniform(.5,1.9),r.uniform(.6,3)
        c.drawCircle(x,y,s,P(skia.Color4f(.9,.94,1,a*(1-y/ymax)*(.55+.45*sin(t*f+i)))))
def parts(c,seed,t,n,kind='snow',a=1.0,wind=20,k=1.0):
    r=random.Random(seed)
    for i in range(n):
        x0,y0,d,ph,sp=r.uniform(0,W+400),r.uniform(0,H+100),r.random(),r.uniform(0,6.3),r.uniform(.6,1.4)
        if kind=='ember':
            y=H+40-((y0+t*(60+130*d)*sp)%(H+100)); x=(x0+t*wind*(.6+d)+28*sin(t*1.3*sp+ph))%(W+400)-200; s=(1.1+3.2*d*d)*k
            fl=.55+.45*sin(t*7*sp+ph); col=mix(C('#ff5a14'),C('#ffd27a'),fl*.8); al=a*(.35+.65*fl)*min(1,(y+80)/300)
            glow(c,x,y,s*5.5,col,al*.42); c.drawCircle(x,y,s,skia.Paint(Color4f=skia.Color4f(col.fR,col.fG,col.fB,al),AntiAlias=True,BlendMode=skia.BlendMode.kPlus))
        else:
            y=(y0+t*(45+110*d)*sp)%(H+80)-40; x=(x0+t*wind*(.6+d)+24*sin(t*.9*sp+ph))%(W+400)-200; s=(1.0+3.4*d*d)*k
            g=(.93,.96,1.) if kind=='snow' else (.62,.6,.6)
            if kind=='ash':
                c.save(); c.translate(x,y); c.rotate((t*50*sp+ph*57)%360); c.scale(1,.35+.65*abs(sin(t*1.7+ph))); c.drawRect(skia.Rect.MakeXYWH(-s*1.3,-s*.8,s*2.6,s*1.6),P(skia.Color4f(*g,a*(.35+.5*d)))); c.restore()
            else: c.drawCircle(x,y,s,P(skia.Color4f(*g,a*(.3+.6*d))))
def rays(c,x,y,n,seed,t,col,a,l=1500,spread=(0,360),w=5):
    r=random.Random(seed); col=C(col) if isinstance(col,str) else col
    for i in range(n):
        an=math.radians(r.uniform(*spread)+3*sin(t*.4+i)); ww=math.radians(r.uniform(w*.4,w)); al=a*(.45+.55*sin(t*r.uniform(.5,1.3)+i*2)**2)
        p=skia.Path(); p.moveTo(x,y); p.lineTo(x+l*cos(an-ww),y+l*sin(an-ww)); p.lineTo(x+l*cos(an+ww),y+l*sin(an+ww)); p.close()
        k=lambda q: skia.Color4f(col.fR,col.fG,col.fB,al*q).toColor()
        c.drawPath(p,skia.Paint(Shader=skia.GradientShader.MakeRadial((x,y),l,[k(1),k(.4),k(0)]),BlendMode=skia.BlendMode.kPlus,AntiAlias=True,MaskFilter=skia.MaskFilter.MakeBlur(skia.kNormal_BlurStyle,9)))
@lru_cache(None)
def paper():
    z=fbm2(77,W,H,6,7,.7); g=np.random.RandomState(5).normal(0,1,(H,W)); g=cv2.GaussianBlur(g,(0,0),.8)
    v=np.clip(128+(z-.5)*70+g*13,0,255).astype(np.uint8); return img(np.dstack([v,v,v,np.full_like(v,255)]))
@lru_cache(None)
def vig():
    y,x=np.mgrid[0:H,0:W]; d=np.sqrt(((x-W/2)/(W*.62))**2+((y-H/2)/(H*.66))**2); a=(np.clip((d-.55)/.75,0,1)**1.5*215).astype(np.uint8); return img(np.dstack([a*0,a*0,a*0,a]))
def finish(c,fade=0.0,g=.35):
    c.drawImage(paper(),0,0,skia.SamplingOptions(),skia.Paint(BlendMode=skia.BlendMode.kSoftLight,Alphaf=g)); c.drawImage(vig(),0,0)
    if fade>0: c.drawRect(skia.Rect.MakeWH(W,H),P(skia.Color4f(0,0,0,min(1,fade))))
# ---------- дерева й будівлі ----------
def pine(c,x,y,h,col,seed=0):
    r=random.Random(seed); p=skia.Path(); n=9; p.moveTo(x,y-h); L=[];R=[]
    for i in range(1,n+1):
        k=i/n; w=h*.23*k**.9; yy=y-h*(1-k*.92); L.append((x-w*r.uniform(.85,1.12),yy+h*.02)); L.append((x-w*.5,yy-h*.012)); R.append((x+w*r.uniform(.85,1.12),yy+h*.02)); R.append((x+w*.5,yy-h*.012))
    [p.lineTo(*q) for q in L]; p.lineTo(x-h*.018,y-h*.08); p.lineTo(x-h*.018,y+20); p.lineTo(x+h*.018,y+20); p.lineTo(x+h*.018,y-h*.08); [p.lineTo(*q) for q in R[::-1]]; p.close(); c.drawPath(p,P(col))
def poly(c,pts,paint): p=skia.Path(); p.moveTo(*pts[0]); [p.lineTo(*q) for q in pts[1:]]; p.close(); c.drawPath(p,paint)
def rect(c,x,y,w,h,paint): c.drawRect(skia.Rect.MakeXYWH(x,y,w,h),paint)
def logs(c,x0,x1,y,h,w,col,seed,broken=0,edge=None):
    r=random.Random(seed); x=x0
    while x<x1:
        hh=h*r.uniform(.94,1.05)
        if r.random()<broken: hh*=r.uniform(.12,.75)
        k=r.uniform(.8,1.0); cc=skia.Color4f(col.fR*k,col.fG*k,col.fB*k,1)
        poly(c,[(x,y),(x,y-hh+w*.8),(x+w*.5+r.uniform(-3,3)*(broken>0),y-hh),(x+w,y-hh+w*.8),(x+w,y)],P(cc))
        if edge: c.drawLine(x+w*.12,y,x+w*.12,y-hh+w*.8,P(edge,Style=skia.Paint.kStroke_Style,StrokeWidth=w*.11))
        x+=w*.97
def window(c,x,y,w,h,t,i=0,a=1.0,col='#ffc46a'):
    if a<=0: return
    f=a*(.85+.15*sin(t*5.1+i)*sin(t*3.3+i*2)); glow(c,x+w/2,y+h/2,w*5.5,'#ff9a3c',.34*f); rect(c,x,y,w,h,P(mix(C('#1a1210'),C(col),f)))
    p=P('#2a1a10',Style=skia.Paint.kStroke_Style,StrokeWidth=max(1.2,w*.12)); c.drawLine(x+w/2,y,x+w/2,y+h,p); c.drawLine(x,y+h/2,x+w,y+h/2,p)
def bell(c,x,y,s,ang,col,rim=None,clap=0):
    c.save(); c.translate(x,y); c.rotate(ang)
    c.save(); c.rotate(clap); c.drawLine(0,s*.2,0,s*1.12,P(col,Style=skia.Paint.kStroke_Style,StrokeWidth=s*.05)); c.drawCircle(0,s*1.16,s*.09,P(col)); c.restore()
    p=skia.Path(); p.moveTo(-s*.12,0); p.cubicTo(-s*.42,s*.04,-s*.36,s*.55,-s*.47,s*.82); p.quadTo(-s*.52,s*.96,-s*.62,s*1.02); p.lineTo(s*.62,s*1.02); p.quadTo(s*.52,s*.96,s*.47,s*.82); p.cubicTo(s*.36,s*.55,s*.42,s*.04,s*.12,0); p.close(); c.drawPath(p,P(col))
    rect(c,-s*.07,-s*.18,s*.14,s*.2,P(col))
    if rim:
        c.save(); c.clipPath(p,skia.ClipOp.kIntersect,True); q=P(rim,Style=skia.Paint.kStroke_Style,StrokeWidth=s*.09,MaskFilter=skia.MaskFilter.MakeBlur(skia.kNormal_BlurStyle,s*.035)); c.drawPath(p,q)
        for yy in (.74,.8,.93): c.drawLine(-s*.6,s*yy,s*.6,s*yy,P(rim,Style=skia.Paint.kStroke_Style,StrokeWidth=s*.012))
        c.restore()
    c.restore()
def flag(c,x,y,h,t,col,pole): 
    c.drawLine(x,y,x,y-h,P(pole,Style=skia.Paint.kStroke_Style,StrokeWidth=max(2,h*.03))); p=skia.Path(); p.moveTo(x,y-h); n=14; L=h*.75
    up=[(x+L*i/n,y-h+h*.05*sin(t*5-i*.7)*i/n) for i in range(n+1)]; [p.lineTo(*q) for q in up]; p.lineTo(up[-1][0]-L*.16,up[-1][1]+h*.17); [p.lineTo(a,b+h*.34*(1-.18*i/n)) for i,(a,b) in reversed(list(enumerate(up)))]; p.close(); c.drawPath(p,P(col))
def fort(c,x,y,s,t,col,lit=1.0,broken=0,bellang=0,gate=0.0,edge=None,flagcol='#7a1f1a',hot=0):
    """Застава: x — середина брами, y — земля, s — висота стіни."""
    k=lambda q: skia.Color4f(col.fR*q,col.fG*q,col.fB*q,1)
    # дзвіниця позаду
    bx=x+s*1.25; bh=s*2.35 if not broken else s*1.7
    poly(c,[(bx-s*.27,y),(bx-s*.2,y-bh),(bx+s*.2,y-bh),(bx+s*.27,y)],P(k(.9)))
    if edge: c.drawLine(bx-s*.255,y,bx-s*.195,y-bh,P(edge,Style=skia.Paint.kStroke_Style,StrokeWidth=s*.02))
    if not broken:
        for q in (-.19,.19): rect(c,bx+s*q-s*.03,y-bh-s*.5,s*.06,s*.52,P(k(.9)))
        poly(c,[(bx-s*.36,y-bh-s*.46),(bx,y-bh-s*.98),(bx+s*.36,y-bh-s*.46)],P(k(.8))); c.drawLine(bx,y-bh-s*.9,bx,y-bh-s*1.14,P(k(.8),Style=skia.Paint.kStroke_Style,StrokeWidth=s*.03))
        glow(c,bx,y-bh-s*.2,s*.55,'#ffae5a' if hot<.5 else '#ff5a20',.35*lit); bell(c,bx,y-bh-s*.4,s*.26,bellang,k(.45))
        window(c,bx-s*.05,y-bh+s*.45,s*.1,s*.15,t,7,lit)
    # хата всередині
    if not broken:
        poly(c,[(x-s*2.1,y-s*1.0),(x-s*1.75,y-s*1.62),(x-s*.75,y-s*1.62),(x-s*.45,y-s*1.0)],P(k(.75))); rect(c,x-s*1.0,y-s*1.85,s*.14,s*.4,P(k(.7)))
    logs(c,x-s*3.3,x+s*3.3,y,s,s*.115,k(1),3,broken,edge)
    # вежі
    for i,tx in enumerate((x-s*.95,x+s*.6)):
        th=s*1.62*(1 if not broken else (.55,1.15)[i])
        poly(c,[(tx,y),(tx+s*.02,y-th),(tx+s*.36,y-th),(tx+s*.38,y)],P(k(1.12)))
        if edge: c.drawLine(tx+s*.015,y,tx+s*.03,y-th,P(edge,Style=skia.Paint.kStroke_Style,StrokeWidth=s*.022))
        if not broken:
            rect(c,tx-s*.07,y-th-s*.03,s*.52,s*.2,P(k(1.05))); poly(c,[(tx-s*.12,y-th-s*.26),(tx+s*.19,y-th-s*.66),(tx+s*.5,y-th-s*.26)],P(k(.85)))
            for q in (.0,.36): rect(c,tx+s*q,y-th-s*.28,s*.03,s*.27,P(k(.9)))
            window(c,tx+s*.13,y-th+s*.34,s*.12,s*.16,t,i,lit)
            flag(c,tx+s*.19,y-th-s*.62,s*.42,t+i,mix(C(flagcol),k(1),.35),k(.8))
    # перекладина брами й сама брама
    if not broken: rect(c,x-s*.62,y-s*1.17,s*1.26,s*.2,P(k(1.15)))
    gw=s*.95; gx=x-gw*.5
    if gate>0:
        rect(c,gx,y-s*.98,gw,s*.98,P(mix(C('#120806'),C('#ff7a2a'),gate)))
    else:
        rect(c,gx,y-s*.98,gw,s*.98,P(k(.72)))
        for i in range(9): c.drawLine(gx+gw*i/8,y,gx+gw*i/8,y-s*.98,P(k(.5),Style=skia.Paint.kStroke_Style,StrokeWidth=s*.012))
        for q in (.25,.72): rect(c,gx,y-s*q,gw,s*.05,P(k(.5)))
    if lit>0 and not broken:
        for q in (-.7,.7):
            f=.8+.2*sin(t*9+q*5); glow(c,x+s*q,y-s*.86,s*.95,'#ff9030',.42*lit*f); c.drawCircle(x+s*q,y-s*.86,s*.035*f,P('#ffe0a0'))
# ---------- люди ----------
def limb(c,pts,w,p): 
    q=skia.Path(); q.moveTo(*pts[0]); q.quadTo(*pts[1],*pts[2]) if len(pts)==3 else q.lineTo(*pts[1]); c.drawPath(q,skia.Paint(Color4f=p.getColor4f(),AntiAlias=True,Style=skia.Paint.kStroke_Style,StrokeWidth=w,StrokeCap=skia.Paint.kRound_Cap,StrokeJoin=skia.Paint.kRound_Join))
def man(c,x,y,h,ph,p,kind='soldier',d=1,walk=1.0,wind=0.0,arm=None,eyes=0,lean=0.0):
    c.save(); c.translate(x,y+abs(sin(ph))*h*.012*walk); c.scale(h*d,h); c.rotate(lean*57.3)
    sw=.13*walk*sin(ph); sk=kind in('woman','girl')
    if not sk:
        for q,wd in ((sw,.085),(-sw,.09)):
            lift=max(0,cos(ph)*(1 if q==sw else -1))*.05*walk; limb(c,[(0,-.5),(q*.35+.035,-.26),(q,-.02-lift)],wd,p); limb(c,[(q-.005,-.02-lift),(q+.055,-.012-lift)],.05,p)
    b=skia.Path()
    if sk: b.moveTo(-.1,-.8); b.cubicTo(-.12,-.6,-.1,-.5,-.17+.02*sin(ph),-.03); b.quadTo(0,.01,.16+.02*sin(ph),-.03); b.cubicTo(.1,-.5,.12,-.6,.1,-.8)
    else: b.moveTo(-.115,-.81); b.cubicTo(-.15,-.66,-.09,-.55,-.13,-.36); b.quadTo(0,-.33,.12,-.36); b.cubicTo(.09,-.55,.14,-.66,.11,-.81)
    b.close(); c.drawPath(b,p); limb(c,[(-.085,-.79),(.085,-.79)],.075,p); limb(c,[(0,-.8),(.008,-.87)],.06,p)
    c.save(); c.translate(.012,-.893); c.drawOval(skia.Rect.MakeXYWH(-.052,-.064,.106,.13),p)
    if kind in('soldier','ash','ash2','hero0'): 
        poly(c,[(-.066,.01),(-.062,-.05),(-.03,-.092),(.0,-.115),(.03,-.092),(.064,-.05),(.068,.01)],p)
        if kind=='ash2': 
            for q in(-1,1): poly(c,[(q*.05,-.05),(q*.12,-.09),(q*.125,-.17),(q*.075,-.1),(q*.03,-.08)],p)
    if kind in('smith',): c.drawOval(skia.Rect.MakeXYWH(-.03,.0,.1,.12),p); limb(c,[(-.07,-.035),(.075,-.035)],.03,p)
    if kind in('woman','old'): poly(c,[(-.066,.06),(-.07,-.03),(-.03,-.085),(.03,-.085),(.064,-.03),(.05,.05),(-.02,.12)],p)
    if kind=='hero': poly(c,[(-.05,-.05),(-.13,-.02),(-.16,.09+.01*sin(ph)),(-.11,.07),(-.05,.03)],p)
    if eyes>0: 
        for q in(-.018,.028): c.drawOval(skia.Rect.MakeXYWH(q-.011,-.018,.022,.013),P(skia.Color4f(1,.62,.2,eyes)))
    c.restore()
    if kind in('hero','soldier','old','ash'):
        w=wind; L=.62 if kind=='hero' else .5; q=skia.Path(); q.moveTo(.05,-.83); q.lineTo(-.1,-.82); q.cubicTo(-.17-w*.3,-.62,-.17-w*.8+.03*sin(ph*1.3),-.82+L*.72,-.16-w*1.15+.05*sin(ph*1.1+1),-.82+L*(1-w*.35)); q.lineTo(-.04-w*.7,-.82+L*(1.06-w*.3)+.02*sin(ph)); q.cubicTo(-.03,-.5,.02,-.6,.05,-.83); q.close(); c.drawPath(q,p)
    a=arm
    if a is None: limb(c,[(.075,-.77),(.1-sw*.3,-.62),(.09-sw,-.46)],.055,p); limb(c,[(-.085,-.77),(-.1+sw*.3,-.62),(-.08+sw,-.46)],.055,p)
    elif a=='spear': limb(c,[(.08,-.77),(.15,-.66),(.18,-.6)],.055,p); limb(c,[(.18,.0),(.18,-1.3)],.018,p); poly(c,[(.155,-1.28),(.18,-1.42),(.205,-1.28)],p)
    elif a=='sword': limb(c,[(.08,-.77),(.14,-.62),(.15,-.48)],.055,p); limb(c,[(.15,-.5),(.2,-.02)],.022,p); limb(c,[(.11,-.455),(.2,-.465)],.02,p)
    elif a=='sack': limb(c,[(.06,-.77),(.1,-.7),(-.03,-.8)],.055,p); c.save(); c.translate(-.15,-.66); c.rotate(-12); c.drawOval(skia.Rect.MakeXYWH(-.15,-.17,.27,.36),p); c.restore(); limb(c,[(-.06,-.84),(-.02,-.79)],.05,p)
    elif a=='torch': limb(c,[(.08,-.77),(.16,-.7),(.2,-.78)],.05,p); limb(c,[(.2,-.72),(.215,-.92)],.022,p)
    elif a=='axe': limb(c,[(.08,-.77),(.15,-.66),(.17,-.55)],.055,p); limb(c,[(.12,-.25),(.24,-1.02)],.022,p); poly(c,[(.21,-1.04),(.35,-1.1),(.36,-.86),(.23,-.92)],p)
    c.restore()
def horse(c,x,y,h,ph,p,d=1,pack=True):
    c.save(); c.translate(x,y+abs(sin(ph))*h*.012); c.scale(h*d,h)
    for bx,q in ((-.42,0),(-.36,pi*1.0),(.3,pi*.5),(.36,pi*1.5)):
        s=.12*sin(ph+q); l=max(0,cos(ph+q))*.05; limb(c,[(bx,-.6),(bx+s*.3-.02,-.32),(bx+s,-.03-l)],.075,p); limb(c,[(bx+s,-.02-l),(bx+s+.03,-.015-l)],.06,p)
    b=skia.Path(); b.moveTo(-.5,-.78); b.cubicTo(-.3,-.86,-.1,-.76,.12,-.8); b.cubicTo(.26,-.84,.34,-1.0,.46,-1.2); b.lineTo(.5,-1.29); b.lineTo(.535,-1.21); b.cubicTo(.62,-1.17,.7,-1.05,.735,-.98); b.cubicTo(.74,-.93,.68,-.92,.65,-.95); b.cubicTo(.58,-1.0,.54,-1.0,.52,-.96); b.cubicTo(.47,-.78,.45,-.62,.36,-.54); b.cubicTo(.1,-.46,-.2,-.48,-.38,-.52); b.cubicTo(-.52,-.56,-.55,-.7,-.5,-.78); b.close(); c.drawPath(b,p)
    m=skia.Path(); m.moveTo(.48,-1.26); m.cubicTo(.34,-1.16,.26,-.98,.12,-.82); m.lineTo(.2,-.78); m.cubicTo(.32,-.9,.42,-1.05,.5,-1.2); m.close(); c.drawPath(m,p)
    q=skia.Path(); q.moveTo(-.48,-.77); q.cubicTo(-.62,-.72,-.62+.03*sin(ph),-.45,-.58+.04*sin(ph*.8),-.24); q.cubicTo(-.54,-.4,-.52,-.55,-.44,-.7); q.close(); c.drawPath(q,p)
    if pack: c.drawOval(skia.Rect.MakeXYWH(-.24,-.98,.32,.26),p); c.drawOval(skia.Rect.MakeXYWH(-.2,-.8,.24,.3),p)
    c.restore()
def shadowed(c,fn,dark,rim=None,off=(-2.5,-1.5)):
    """Силует із тонкою світлою облямівкою з боку світла."""
    if rim is not None: c.save(); c.translate(*off); fn(P(rim)); c.restore()
    fn(P(dark))
_F={}
def font(sz,name='AlegreyaSans-Medium'):
    if name not in _F: _F[name]=skia.Typeface.MakeFromFile(f'/home/claude/repo/game/assets/fonts/{name}.ttf')
    return skia.Font(_F[name],sz)
def caption(c,txt,a,y=985,sz=42):
    if a<=0 or not txt: return
    f=font(sz); words=txt.split(); lines=['']
    for w in words:
        if f.measureText(lines[-1]+' '+w)>1450: lines.append(w)
        else: lines[-1]=(lines[-1]+' '+w).strip()
    y-=(len(lines)-1)*52
    for l in lines:
        x=(W-f.measureText(l))/2
        c.drawString(l,x,y,f,P(skia.Color4f(0,0,0,a*.9),MaskFilter=skia.MaskFilter.MakeBlur(skia.kNormal_BlurStyle,7))); c.drawString(l,x+1,y+2,f,P(skia.Color4f(0,0,0,a*.9))); c.drawString(l,x,y,f,P(skia.Color4f(.97,.93,.85,a))); y+=52
