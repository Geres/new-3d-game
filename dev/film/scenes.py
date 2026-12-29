from art import *
G=lambda *a: skia.Color4f(*a)
def pines(c,seed,xs,base,hh,col):
    r=random.Random(seed)
    for x in xs: pine(c,x+r.uniform(-20,20),base(x)+25,hh*r.uniform(.7,1.25),col,r.randint(0,9999))
# ---------------- 1. СЬОМА ЗАСТАВА ----------------
R1=[ridge(11,520,95,.52,tilt=30),ridge(12,600,85,.5,tilt=-40),ridge(13,690,80,.48,tilt=20),ridge(14,790,70,.45,tilt=-30),ridge(15,905,55,.42,tilt=35)]
def s1a(c,t,D):
    sky(c,[(0,'#070b1d'),(.35,'#16254c'),(.62,'#3d5a86'),(1,'#6f86a6')]); stars(c,4,t); z=1+.07*t/D
    glow(c,1480,215,520,'#9fc0ff',.30); glow(c,1480,215,150,'#dbe8ff',.55); c.drawCircle(1480,215,52,P('#f3f6ff')); c.drawCircle(1466,205,9,P('#d9e1f2')); c.drawCircle(1498,228,13,P('#dfe6f4'))
    cols=['#41577f','#314668','#233551','#17253c','#0c1526']; f=[(330,0),(790,0),(1290,0),(560,1),(1080,1),(1500,2),(850,3)]
    for i,(p,b) in enumerate(R1):
        c.save(); cam(c,1+(z-1)*(.35+.4*i),-t*(1.5+2.6*i),0,0,W*.55,500);
        for n,(x,l) in enumerate(f):
            if l!=i: continue
            s=(17,17,17,26,26,40,70)[n]; y=b(x)+s*.55; cc=mix(C(cols[i]),C('#050912'),.55); on=ramp(t,.9+n*.85,1.7+n*.85)
            rect(c,x-s*.55,y-s*1.5,s*1.1,s*1.6,P(cc)); poly(c,[(x-s*.8,y-s*1.45),(x,y-s*2.35),(x+s*.8,y-s*1.45)],P(cc)); logs(c,x-s*2.4,x+s*2.4,y,s*.75,s*.16,cc,n)
            fl=.85+.15*sin(t*8+n*3); glow(c,x,y-s*1.15,s*7.5,'#ff9a3c',.62*on*fl); glow(c,x,y-s*1.15,s*2,'#ffd891',.95*on*fl); rect(c,x-s*.17,y-s*1.35,s*.34,s*.42,P(mix(cc,C('#ffe6b0'),on)))
        c.drawPath(p,P(cols[i]))
        if i==4: pines(c,3,[60,190,1500,1640,1790,1930],b,250,C('#070d19'))
        if i in(2,3): pines(c,i,range(-50,1990,58 if i==2 else 90),b,(46,95)[i-2],mix(C(cols[i]),C('#060b16'),.3))
        c.restore(); fog(c,30+i,t,330+i*105,'#8fa9cf',.33-.03*i,14+9*i)
    finish(c)
RH=ridge(21,905,26,.4,tilt=0); RB=ridge(22,640,120,.52); RF=ridge(23,1015,34,.45)
def hill(c,t,D,hot=0.0,lit=1.0,bellang=0,z0=1.0,z1=1.08,broken=0,gate=0,snow='snow'):
    z=z0+(z1-z0)*ease(t/D)
    A=lambda a,b: mix(C(a),C(b),hot)
    sky(c,[(0,A('#0a1029','#1b0508')),(.4,A('#1d2c55','#5c1009')),(.72,A('#4a5f8c','#d2460f')),(1,A('#7d8cad','#ffb046'))])
    if hot<.9: stars(c,8,t,220,.8*(1-hot))
    if hot>0: glow(c,300,640,1150,'#ff5a12',.75*hot,sy=.6); glow(c,240,680,560,'#ffc060',.7*hot*(.9+.1*sin(t*3)),sy=.6)
    fog(c,41,t,40,mix(C('#33456e'),C('#a32a0c'),hot),.55,26,1.25); fog(c,42,t+30,-90,mix(C('#1a2749'),C('#4a0d08'),hot),.7,16,1.4)
    c.save(); cam(c,1+(z-1)*.4,-t*3); c.drawPath(RB[0],P(A('#26365a','#4d1410'))); c.restore(); fog(c,43,t,430,A('#7f97c0','#e0561a'),.35,24)
    c.save(); cam(c,z,-t*2,0,0,W*.52,760)
    if not broken:
        for k in range(16):
            q=(t*.13+k/16)%1; c.drawCircle(700-q*150+18*sin(q*9+k),560-q*330,14+q*60,P(G(.5,.55,.66,.10*(1-q)*(1-hot*.6)),MaskFilter=skia.MaskFilter.MakeBlur(skia.kNormal_BlurStyle,14)))
    pines(c,6,[120,215,300,1560,1650,1745,1840],RH[1],250,A('#141f38','#220a0a'))
    fort(c,930,RH[1](930)+26,205,t,A('#1a2440','#1c0907'),lit,broken,bellang,gate,A('#3f547f','#8a2a10'),hot=hot)
    c.drawPath(RH[0],P(A('#111a30','#160706')))
    # дорога
    rd=skia.Path(); rd.moveTo(890,930); rd.cubicTo(880,985,980,1000,860,1090); rd.lineTo(1160,1090); rd.cubicTo(1090,1000,985,985,975,930); rd.close(); c.drawPath(rd,P(A('#2b3a5c','#4a160c')))
    c.restore()
    return z
def s1b(c,t,D):
    z=hill(c,t,D,0,1,3*sin(t*1.2),1.0,1.12)
    c.save(); cam(c,z,-t*2,0,0,W*.52,760)
    for x0,sp,tr in ((520,16,'torch'),(1290,-11,'spear')):
        x=x0+t*sp; y=RH[1](930)+26-205*.90; d=1 if sp>0 else -1
        man(c,x,y,86,t*4.4,P('#0c1424'),'soldier',d,1,.15,tr)
        if tr=='torch': glow(c,x+d*18,y-80,120,'#ff9a3c',.6*(.85+.15*sin(t*11))); c.drawCircle(x+d*18,y-82,5,P('#ffe3a6'))
    logs(c,930-205*3.3,930+205*3.3,RH[1](930)+26,205*.93,205*.115,C('#18223c'),3); c.drawPath(RH[0],P('#111a30')); c.restore()
    # перемальовуємо браму з вежами поверх огорожі
    c.save(); cam(c,z,-t*2,0,0,W*.52,760); c.clipRect(skia.Rect.MakeLTRB(930-215,300,930+215,RH[1](930)+26)); fort(c,930,RH[1](930)+26,205,t,C('#1a2440'),1,0,0,0,C('#3f547f')); c.restore()
    c.save(); cam(c,z,-t*2,0,0,W*.52,760); c.drawPath(RH[0],P('#111a30')); c.restore()
    fog(c,44,t,700,'#8aa3cc',.4,40); c.save(); cam(c,1+(z-1)*2,-t*9); c.drawPath(RF[0],P('#070c18')); pines(c,9,[-20,90,1800,1930],RF[1],520,C('#060a14')); c.restore()
    parts(c,5,t,170,'snow',.85,26); finish(c)
@lru_cache(None)
def planks(seed,w,h,n,c0,c1):
    z=fbm2(seed,w,h,14,5,.6,.09); y,x=np.mgrid[0:h,0:w]; pw=w/n; i=(x//pw).astype(int); r=np.random.RandomState(seed); br=r.uniform(.78,1.12,n+1)[i]; e=np.abs((x%pw)/pw-.5)*2; gr=(.6+.55*np.sin(z*46+i*9)*.35+.3*z)*br*(1-.72*np.clip((e-.93)/.07,0,1)); a,b=np.array(c0,float),np.array(c1,float); o=a+(b-a)*np.clip(gr,0,1.25)[...,None]
    return img(np.dstack([np.clip(o,0,255).astype(np.uint8),np.full((h,w),255,np.uint8)]))
def lightmap(c,fn,dark):
    """Множимо кадр на карту світла."""
    s=skia.Surface(W//4,H//4); q=s.getCanvas(); q.clear(dark.toColor()); q.scale(.25,.25); fn(q)
    c.drawImageRect(s.makeImageSnapshot(),skia.Rect.MakeWH(W,H),skia.SamplingOptions(skia.FilterMode.kLinear),skia.Paint(BlendMode=skia.BlendMode.kModulate))
def doors(c,op=0.0,bar=True,hot=0,t=0):
    """Брама зсередини: дві стулки на весь кадр, op 0..1 — відчинено."""
    im=planks(31,900,1200,7,(26,16,10),(120,78,46))
    for sd in(-1,1):
        w=560*(1-.80*op); x=W/2+(sd*560-(w if sd>0 else 0)); x=W/2+560-w if sd>0 else W/2-560
        y0,y1=110,960; sk=70*op
        m=skia.Path(); 
        if sd>0: pts=[(x,y0+sk),(x+w,y0),(x+w,y1),(x,y1+sk*.6)]
        else: pts=[(x,y0),(x+w,y0+sk),(x+w,y1+sk*.6),(x,y1)]
        c.save(); mm=skia.Matrix(); mm.setPolyToPoly([skia.Point(0,0),skia.Point(900,0),skia.Point(900,1200),skia.Point(0,1200)],[skia.Point(*q) for q in pts]); c.concat(mm); c.drawImage(im,0,0,skia.SamplingOptions(skia.FilterMode.kLinear))
        for yy in(190,600,1010):
            rect(c,0,yy,900,62,P('#17130f')); rect(c,0,yy+2,900,5,P('#55483a'))
            for k in range(9): c.drawCircle(55+k*98,yy+31,11,P('#5e5142')); c.drawCircle(53+k*98,yy+28,5,P('#8d7b62'))
        c.restore()
def frame(c):
    im=planks(33,700,1200,4,(18,12,9),(78,52,33)); 
    for x in(W/2-560-250,W/2+560): c.drawImageRect(im,skia.Rect.MakeXYWH(x,0,250,H),skia.SamplingOptions(skia.FilterMode.kLinear))
    c.drawImageRect(planks(34,1200,300,2,(18,12,9),(84,56,36)),skia.Rect.MakeXYWH(0,-40,W,155),skia.SamplingOptions(skia.FilterMode.kLinear))
    for x in(0,W-150): c.drawImageRect(planks(35,500,1200,4,(14,10,8),(56,40,28)),skia.Rect.MakeXYWH(x,115,160,H),skia.SamplingOptions(skia.FilterMode.kLinear))
@lru_cache(None)
def log_img(): return img(np.ascontiguousarray(np.rot90(planks(36,150,1500,1,(44,26,14),(168,112,64)).toarray(colorType=skia.kRGBA_8888_ColorType))))
def beam(c,x,y,w,h,rot=0):
    c.save(); c.translate(x+w/2,y+h/2); c.rotate(rot); c.save(); c.rotate(0)
    im=log_img(); c.drawImageRect(im,skia.Rect.MakeXYWH(-w/2,-h/2,w,h),skia.SamplingOptions(skia.FilterMode.kLinear)); rect(c,-w/2,-h/2,w,h*.1,P(G(1,.86,.62,.25))); rect(c,-w/2,h*.36,w,h*.14,P(G(0,0,0,.45)))
    for q in(-.46,.44): rect(c,q*w,-h/2,w*.022,h,P('#1c1713'))
    c.restore(); c.restore()
def s1c(c,t,D):
    z=1.0+.13*ease(t/D); hot=ramp(t,D-3.2,D-.8); sw=11*sin(t*1.35); lx=1400+sin(math.radians(sw))*-260; ly=115+cos(math.radians(sw))*260
    c.clear(C('#0a0705').toColor()); c.save(); cam(c,z,0,0,0,W/2,600); frame(c); doors(c)
    beam(c,W/2-700,505,1400,112)
    for x in(W/2-420,W/2+330): rect(c,x,470,92,190,P('#1d1814')); rect(c,x+6,476,8,178,P('#6a5945')); rect(c,x,610,92,50,P('#120f0c')); [c.drawCircle(x+46,q,9,P('#6a5945')) for q in(492,)]
    def L(q):
        q.save(); f=.92+.08*sin(t*9)*sin(t*5.3); 
        for r,a in((1250,.75),(620,.6)): glow(q,lx,ly+70,r,'#ffa65a',a*f)
        glow(q,W/2,560,620,'#ff3a10',.55*hot); q.restore()
    lightmap(c,L,G(.13,.12,.16,1))
    if hot>0:
        a=hot*(.75+.25*sin(t*7)); 
        c.drawLine(W/2,125,W/2,955,P(G(1,.45,.14,a),Style=skia.Paint.kStroke_Style,StrokeWidth=7,MaskFilter=skia.MaskFilter.MakeBlur(skia.kNormal_BlurStyle,5),BlendMode=skia.BlendMode.kPlus)); c.drawLine(W/2,125,W/2,955,P(G(1,.85,.55,a),Style=skia.Paint.kStroke_Style,StrokeWidth=2.4)); glow(c,W/2,540,330,'#ff5a18',.45*a,sy=1.9); rays(c,W/2,970,9,3,t,'#ff5a18',.16*hot,800,(20,160),9)
    # ліхтар
    c.save(); c.translate(1400,115); c.rotate(sw); c.drawLine(0,0,0,232,P('#0d0a08',Style=skia.Paint.kStroke_Style,StrokeWidth=6)); poly(c,[(-46,262),(0,226),(46,262)],P('#120e0b')); rect(c,-38,262,76,98,P('#3a2412')); rect(c,-31,266,62,90,P('#ffd48a')); [rect(c,q,262,6,98,P('#120e0b')) for q in(-38,-3,32)]; rect(c,-46,356,92,14,P('#120e0b')); c.restore()
    glow(c,lx,ly+70,330,'#ffb060',.75); c.restore()
    parts(c,17,t,60,'snow',.16,8,.7); finish(c,0,.28)
# ---------------- 2. НІЧ, КОЛИ ГОРІЛО НЕБО ----------------
def s2a(c,t,D):
    hot=ramp(t,.6,D*.8); z=hill(c,t,D,hot,1-.75*hot,22*sin(t*3.1)*ramp(t,D*.55,D*.7),1.1,1.0)
    fog(c,46,t,650,mix(C('#8aa3cc'),C('#ff6a1c'),hot),.38,60)
    c.save(); cam(c,1.06-.05*t/D,-t*5); c.drawPath(RF[0],P(mix(C('#070c18'),C('#0b0303'),hot)))
    rim=mix(C('#3f547f'),C('#ff7a2a'),hot)
    for x,h,k,a,ph in((1330,330,'soldier','spear',.3),(1500,318,'smith','axe',.9),(1190,300,'old',None,1.6)):
        y=RF[1](x)+14; shadowed(c,lambda p: man(c,x,y,h,ph+.05*sin(t),p,k,-1,.25,.16+.06*sin(t*2+ph),a),mix(C('#05080f'),C('#090202'),hot),rim)
    pines(c,9,[60,1840],RF[1],560,mix(C('#060a14'),C('#080202'),hot)); c.restore()
    parts(c,6,t,int(260*hot),'ember',hot,70); parts(c,5,t,int(150*(1-hot)),'snow',.8*(1-hot),26); finish(c)
def redsky(c,t,k=1.0):
    sky(c,[(0,mix(C('#000000'),C('#2a0606'),k)),(.45,mix(C('#000000'),C('#96210a'),k)),(.8,mix(C('#000000'),C('#f0701c'),k)),(1,mix(C('#000000'),C('#ffc266'),k))]); fog(c,51,t,20,C('#c23a10'),.6*k,60,1.35); fog(c,52,t+9,180,C('#3a0906'),.75*k,38,1.4)
def s2b(c,t,D):
    # два плани: дзвін, потім коваль
    cut=D*.47
    if t<cut:
        redsky(c,t); w=2.6; ang=25*sin(t*w)*ramp(t,0,.5); glow(c,W/2,620,1100,'#ff8a2c',.55)
        for n in range(8):
            th=(n+.5)*pi/w-.02; q=t-th
            if 0<q<1.6:
                for d in(0,.14): 
                    if q>d: c.drawCircle(W/2,560,250+(q-d)*900,P(G(1,.72,.4,.30*(1-(q)/1.6)),Style=skia.Paint.kStroke_Style,StrokeWidth=26*(1-q/1.7)+3,MaskFilter=skia.MaskFilter.MakeBlur(skia.kNormal_BlurStyle,7)))
        c.save(); sh=5*max(0,1-((t*w/pi-.5)%1)*4)*sin(t*70); cam(c,1.02+.05*t/cut,sh*.6,sh); d=P('#0c0403')
        for x in(150,1620): rect(c,x,0,150,H,d); 
        rect(c,0,-20,W,150,d); poly(c,[(300,130),(300,330),(520,130)],d); poly(c,[(1620,130),(1620,330),(1400,130)],d)
        for x in(300,1620): c.drawLine(x,0,x,H,P('#ff7a2a',Style=skia.Paint.kStroke_Style,StrokeWidth=4))
        c.drawLine(300,130,1620,130,P('#ff7a2a',Style=skia.Paint.kStroke_Style,StrokeWidth=4)); rect(c,900,120,120,46,d)
        aa=math.radians(ang); ex,ey=W/2+330*cos(aa),165+330*sin(aa); q=P('#0c0403',Style=skia.Paint.kStroke_Style,StrokeWidth=26,StrokeCap=skia.Paint.kRound_Cap); c.drawLine(W/2,165,ex,ey,q); q.setStrokeWidth(9); c.drawLine(ex,ey,W/2+350,H+20,q); bell(c,W/2,175,520,ang,C('#120504'),C('#ff8a36'),-ang*.5+6*sin(t*w+1.2)); c.restore()
        parts(c,8,t,170,'ember',1,90,1.2); finish(c,1-ramp(t,0,.35))
    else:
        u=t-cut; L=D-cut; redsky(c,t); glow(c,330,700,900,'#ffa040',.75,sy=.7); c.save(); cam(c,1.03,-u*6); c.drawPath(RB[0],P('#3a0d08')); c.restore(); fog(c,43,t,470,C('#ff6a1c'),.4,40)
        c.save(); cam(c,.62,-200,120,0,300,900); fort(c,480,900,170,t,C('#1c0705'),.5,0,24*sin(t*3.1),0,C('#ff7a2a'),hot=1); c.restore()
        g=ridge(27,890,22,.4,tilt=-22); c.save(); cam(c,1+.05*u/L,0,0,0,1250,800); c.drawPath(g[0],P('#0b0302'))
        st=1-ramp(u,L*.32,L*.5); x=1480-150*(u if u<L*.32 else L*.32+(u-L*.32)*.35 if u<L*.5 else L*.383)*.72; y=g[1](x)+10; ph=min(u,L*.45)*5.2
        shadowed(c,lambda p: man(c,x,y,400,ph,p,'smith',-1,max(.12,st),0,'sack',lean=.05*st),'#080201','#ff8a36',(-3,-1.5)); pines(c,14,[1790,1900],g[1],620,C('#080201')); c.restore()
        lp=skia.Paint(Shader=skia.GradientShader.MakeLinear([(0,0),(W,0)],[G(1,.5,.15,.22).toColor(),G(1,.4,.1,0).toColor()]),BlendMode=skia.BlendMode.kPlus); c.drawRect(skia.Rect.MakeWH(W,H),lp)
        parts(c,9,t,200,'ember',1,95); finish(c)
@lru_cache(None)
def tally():
    r=random.Random(92); o=[]; i=0
    for row in range(3):
        for g in range(7 if row<2 else 5):
            x0=250+g*212+(0 if row<2 else 200); y0=215+row*225
            for k in range(5):
                if i>=92: break
                if k<4: a=(x0+k*33+r.uniform(-4,4),y0+r.uniform(-8,8)); b=(x0+k*33+r.uniform(-7,7),y0+150+r.uniform(-9,9))
                else: a=(x0-28+r.uniform(-5,5),y0+122); b=(x0+128+r.uniform(-6,6),y0+26)
                o.append((a,b,r.uniform(5.5,9))); i+=1
    return o
def s2c(c,t,D):
    c.clear(C('#080504').toColor()); c.save(); cam(c,1.0+.07*t/D); c.drawImageRect(planks(61,1500,900,8,(30,19,13),(110,74,48)),skia.Rect.MakeWH(W,H),skia.SamplingOptions(skia.FilterMode.kLinear))
    T=tally(); N=len(T); tt=D*.50
    for i,(a,b,w) in enumerate(T):
        at=.25+tt*(1-(1-i/N)**1.0) if i<N-1 else D*.60; k=(t-at)/.09
        if k<=0: continue
        k=min(1,k); b=(a[0]+(b[0]-a[0])*k,a[1]+(b[1]-a[1])*k); age=max(0,1-(t-at)/1.5); last=i==N-1
        c.drawLine(a[0]+3,a[1]+3,b[0]+3,b[1]+3,P(G(0,0,0,.7),Style=skia.Paint.kStroke_Style,StrokeWidth=w+2,StrokeCap=skia.Paint.kRound_Cap)); base=mix(C('#d8c3a0'),C('#ffce7a'),age); 
        if last: base=mix(C('#d8c3a0'),C('#ff5a1e'),.9)
        c.drawLine(*a,*b,P(base,Style=skia.Paint.kStroke_Style,StrokeWidth=w,StrokeCap=skia.Paint.kRound_Cap))
        if age>0 or last: c.drawLine(*a,*b,P(G(1,.45,.1,.8*(age if not last else .55+.25*sin(t*4))),Style=skia.Paint.kStroke_Style,StrokeWidth=w*3.4,MaskFilter=skia.MaskFilter.MakeBlur(skia.kNormal_BlurStyle,12),BlendMode=skia.BlendMode.kPlus))
    dim=ramp(t,D*.62,D*.95)
    lightmap(c,lambda q: (glow(q,560,430,1300,'#ff9a50',(.95-.6*dim)*(.92+.08*sin(t*10))),glow(q,1450,700,900,'#ff7030',.45*(1-dim))),G(.13,.09,.09,1)); c.restore()
    parts(c,12,t,90,'ash',.5,15,1.3); finish(c,0,.25)
def s2d(c,t,D):
    op=.06+.94*ramp(t,.5,D*.62); z=1.0+.16*ease(t/D); c.clear(C('#0a0302').toColor()); c.save(); cam(c,z,0,0,0,W/2,650)
    c.save(); c.clipRect(skia.Rect.MakeLTRB(W/2-560,110,W/2+560,975)); redsky(c,t); glow(c,W/2,760,900,'#ffb050',.95,sy=.8); g=ridge(29,840,20,.4); c.drawPath(g[0],P('#4a1208')); fog(c,55,t,560,C('#ff8a30'),.6,70); fog(c,56,t,690,C('#2a0806'),.6,45)
    rd=skia.Path(); rd.moveTo(W/2-40,845); rd.lineTo(W/2+30,845); rd.lineTo(W/2+330,1000); rd.lineTo(W/2-330,1000); rd.close(); c.drawPath(rd,P('#7a2410')); parts(c,15,t,130,'ember',1,60); c.restore()
    frame(c); doors(c,op)
    # підлога двору
    fl=skia.Paint(Shader=skia.GradientShader.MakeLinear([(0,955),(0,H+60)],[C('#5a2a18').toColor(),C('#241009').toColor()])); c.drawRect(skia.Rect.MakeLTRB(-200,955,W+200,H+200),fl)
    lp=skia.Path(); s=560*op; lp.moveTo(W/2-s*.9,957); lp.lineTo(W/2+s*.9,957); lp.lineTo(W/2+s*1.7,H+120); lp.lineTo(W/2-s*1.7,H+120); lp.close(); c.drawPath(lp,P(G(1,.42,.12,.42),BlendMode=skia.BlendMode.kPlus,MaskFilter=skia.MaskFilter.MakeBlur(skia.kNormal_BlurStyle,18)))
    lightmap(c,lambda q: (glow(q,W/2,620,1150,'#ff9048',.35+.75*op),glow(q,1560,900,520,'#ffb070',.35+.25*op)),G(.17,.10,.10,1))
    # засув під стіною, накритий рушником
    c.save(); c.translate(1500,775); c.rotate(-5); c.scale(.92,.92); [limb(c,[(x,50),(x+d,262-x*.09)],20,P('#2a1a10')) for x in(-235,335) for d in(-46,46)]; beam(c,-330,-10,760,86); 
    tw=skia.Path(); tw.moveTo(-60,-16); tw.lineTo(190,-16); tw.cubicTo(196,40,182,110,192,168); tw.lineTo(-52,176); tw.cubicTo(-70,110,-50,50,-60,-16); tw.close(); c.drawPath(tw,P('#cdb9a0')); c.save(); c.clipPath(tw,skia.ClipOp.kIntersect,True)
    for y in(118,150): rect(c,-90,y,320,6,P('#9e2417'))
    for k in range(9): 
        x=-50+k*28; poly(c,[(x,134),(x+12,122),(x+24,134),(x+12,146)],P('#9e2417'))
    for x in(0,62,130): c.drawLine(x,-16,x-6,176,P(G(0,0,0,.18),Style=skia.Paint.kStroke_Style,StrokeWidth=12,MaskFilter=skia.MaskFilter.MakeBlur(skia.kNormal_BlurStyle,6)))
    c.restore(); c.restore()
    rays(c,W/2,800,12,4,t,'#ff7a28',.13*op,1500,(8,172),7); c.restore(); parts(c,16,t,120,'ember',.4+.6*op,40); finish(c,0,.28)
# ---------------- 3. РАНОК ІЗ ПОПЕЛУ ----------------
def greysky(c,t,k=0.0):
    A=lambda a,b: mix(C(a),C(b),k); sky(c,[(0,A('#3a424e','#2c3550')),(.45,A('#7b828b','#8a7f95')),(.75,A('#b9b3aa','#f0b98a')),(1,A('#cfc3b2','#ffdca6'))]); fog(c,61,t,-60,A('#4b525c','#5a5570'),.7,18,1.5); fog(c,62,t+20,120,A('#d8d2c8','#ffd9b0'),.5,26,1.3)
def s3a(c,t,D):
    z=1.0+.06*t/D; greysky(c,t); glow(c,1350,560,800,'#ffe2ba',.35)
    c.save(); cam(c,1.01,-t*2); c.drawPath(RB[0],P('#7f8489')); c.restore(); fog(c,63,t,420,'#d6d0c6',.6,20)
    c.save(); cam(c,z,-t*3-250,0,0,900,760); y=RH[1](930)+26
    for k,(x,b) in enumerate(((430,1.2),(820,1),(1190,1.5),(1360,.8))):
        for q in range(18): 
            f=(t*.09+q/18+k*.13)%1; c.drawCircle(x+90*f*b+26*sin(f*7+k+q),y-120-f*520,16+f*120*b,P(G(.22,.22,.24,.15*(1-f)),MaskFilter=skia.MaskFilter.MakeBlur(skia.kNormal_BlurStyle,20)))
    fort(c,930,y,205,t,C('#3a3a3f'),0,.45,0,.0001,C('#83807c')); rect(c,930-97,y-200,195,200,P('#8f8a84')); poly(c,[(930-97,y),(930-97,y-205),(930-60,y-190),(930-52,y)],P('#2b2b30')); c.save(); c.translate(1185,y-20); c.rotate(78); c.translate(0,-120); bell(c,0,0,90,0,C('#232328'),C('#8a8580')); c.restore()
    for x in(520,700,1100,1260): glow(c,x,y-20,60,'#ff6a20',.4+.2*sin(t*6+x)); 
    c.drawPath(RH[0],P('#55555a')); rd=skia.Path(); rd.moveTo(890,930); rd.cubicTo(880,985,980,1000,860,1090); rd.lineTo(1160,1090); rd.cubicTo(1090,1000,985,985,975,930); rd.close(); c.drawPath(rd,P('#85817c')); c.restore()
    fog(c,64,t,700,'#cfc9c0',.45,34)
    c.save(); cam(c,1.02,0); g=ridge(24,985,20,.4); c.drawPath(g[0],P('#2e2e33')); 
    grp=((0,390,'hero','sword'),(-190,372,'woman',None),(-275,240,'girl',None),(-430,380,'old',None),(-600,392,'soldier','spear'))
    X=1010+t*58
    for i,(dx,h,k,a) in enumerate(grp):
        x=X+dx+(520 if i==0 else 0)*0; shadowed(c,lambda p: man(c,x,g[1](x)+16,h,t*4.3+i*1.7,p,k,1,.8,.16 if k!='hero' else .22+.05*sin(t*2),a,lean=.04),'#17171b','#b9b0a4',(2.5,-2))
    c.restore(); parts(c,21,t,260,'ash',.95,30,1.35); parts(c,22,t,24,'ember',.5,30,.8); finish(c,1-ramp(t,0,.8))
def s3b(c,t,D):
    sky(c,[(0,'#191a22'),(.5,'#45444c'),(.8,'#8a7468'),(1,'#b98a62')]); fog(c,71,t,-40,'#23232b',.8,14,1.5); glow(c,W/2,760,1000,'#ff8a40',.30,sy=.5); c.save(); cam(c,1.02,-t*2); c.drawPath(RB[0],P('#3a3a42')); c.restore(); fog(c,72,t,420,'#8d8078',.5,24)
    c.save(); cam(c,1.0+.12*ease(t/D),0,0,0,W/2,780)
    r=random.Random(7)
    def rank(n,y0,h0,seed,delay,col,rim):
        rr=random.Random(seed); g=ridge(seed,y0,14,.45); 
        L=[]
        for i in range(n):
            x=(i+.5)/n*(W+100)-50+rr.uniform(-38,38); L.append((x,h0*rr.uniform(.92,1.1),rr.choice(['ash','ash2','ash','soldier']),rr.choice(['spear','sword','axe','spear']),delay+rr.uniform(0,D*.28),rr.uniform(0,6)))
        for x,h,k,a,at,ph in L:
            u=ramp(t,at,at+1.9); w=ramp(t,D*.66,D*.74); 
            if u<=0: continue
            y=g[1](x)+14+(1-u)*h*1.02; e=ramp(t,at+1.5,at+2.0); c.save(); c.clipRect(skia.Rect.MakeLTRB(-400,-400,W+400,g[1](x)+20)); sc=1+.07*max(0,t-D*.7)/(D*.3)
            shadowed(c,lambda p: man(c,x+sin(t*2+ph)*3*w,y,h*sc,ph+t*3.4*w,p,k,1 if x<W/2 else -1,.14+.55*w,.12,a,lean=(1-u)*.35),col,rim,(0,-2.5)); 
            hx,hy=x+(.012*h*sc if x<W/2 else -.012*h*sc),y-.90*h*sc
            if e>0:
                fl=e*(.85+.15*sin(t*6+ph)); 
                for q in(-.02,.022): c.drawOval(skia.Rect.MakeXYWH(hx+q*h-h*.011,hy-h*.006,h*.022,h*.013),P(G(1,.80,.42,fl)))
                glow(c,hx,hy,h*.22,'#ff6a1c',.75*fl)
            c.restore()
            if 0<u<1: 
                for q in range(10): f=(t*1.4+q*.1)%1; c.drawCircle(x+(q-4.5)*h*.06,g[1](x)+6-f*50,5+f*22,P(G(.5,.47,.45,.28*(1-f)),MaskFilter=skia.MaskFilter.MakeBlur(skia.kNormal_BlurStyle,8)))
        c.drawPath(g[0],P(mix(C(col),C('#6a5f5a'),.25)))
    rank(13,790,230,81,D*.18,'#2a282d','#8f7a6c'); fog(c,73,t,560,'#a08a7c',.42,36); rank(7,930,430,82,D*.05,'#121115','#c98a58')
    c.restore(); fog(c,74,t,760,'#3a3434',.6,50); parts(c,23,t,170,'ash',.8,24,1.2); parts(c,24,t,90,'ember',.8,30); finish(c)
def s3c(c,t,D):
    k=.35+.65*ramp(t,0,D*.8); greysky(c,t,k); sy=660-40*t/D; glow(c,1500,sy,1100,'#ffc27a',.75*k); glow(c,1500,sy,300,'#fff0cc',.8*k); c.drawCircle(1500,sy,60,P(G(1,.96,.85,k))); rays(c,1500,sy,10,6,t,'#ffd9a0',.10*k,1500,(180,360),6)
    c.save(); cam(c,1.01,-t*3); c.drawPath(RB[0],P(mix(C('#6f747c'),C('#8a7a88'),k))); c.restore()
    # заграва й попільні вогники позаду, ліворуч
    glow(c,60,690,560,'#ff5a1a',.55,sy=.5); fog(c,81,t,440,'#ffe0bd',.45,22)
    m=ridge(26,760,30,.42,tilt=26); c.save(); cam(c,1.02,-t*6); c.drawPath(m[0],P('#4d4857')); r=random.Random(3)
    for i in range(46): x=r.uniform(-40,520); y=m[1](x)+r.uniform(-4,24); f=.6+.4*sin(t*4+i); poly(c,[(x-5,y+10),(x-4,y-12),(x+4,y-12),(x+5,y+10)],P('#2c2630')); glow(c,x,y-10,16,'#ff7a2a',.95*f)
    # Вільшанка
    for i,(x,s) in enumerate(((1300,42),(1385,54),(1490,46),(1580,62),(1690,50),(1775,44))):
        y=m[1](x)+16; cc='#2e2834'; rect(c,x-s*.7,y-s*.8,s*1.4,s*.9,P(cc)); poly(c,[(x-s,y-s*.75),(x-s*.1,y-s*1.7),(x+s*.1,y-s*1.7),(x+s,y-s*.75)],P('#241f2a')); window(c,x-s*.15,y-s*.52,s*.26,s*.3,t,i,1)
        for q in range(10): f=(t*.1+q/10+i*.2)%1; c.drawCircle(x+s*.4+f*46+8*sin(f*8+i),y-s*1.6-f*150,4+f*22,P(G(.95,.9,.86,.16*(1-f)),MaskFilter=skia.MaskFilter.MakeBlur(skia.kNormal_BlurStyle,7)))
    c.restore(); fog(c,82,t,620,'#ffe4c4',.4,34)
    g=ridge(25,950,24,.4,tilt=-34); c.save(); cam(c,1.03,-t*4); c.drawPath(g[0],P('#17141c')); X=600+t*66
    for i in range(420): x=-40+i*5.1; y=g[1](x); r2=random.Random(i); hh=r2.uniform(8,30); c.drawLine(x,y+4,x+7*sin(t*1.6+i*.35)+r2.uniform(-6,6),y-hh,P('#17141c',Style=skia.Paint.kStroke_Style,StrokeWidth=2.2))
    rim='#ffcf94'; ph=t*4.2
    shadowed(c,lambda p: man(c,X+300,g[1](X+300)+14,410,ph,p,'hero',1,.85,.34+.07*sin(t*2.2),'sword',lean=.04),'#0f0d13',rim,(3,-2)); shadowed(c,lambda p: horse(c,X-60,g[1](X-60)+14,330,ph*.9,p),'#0f0d13',rim,(3,-2))
    for i,(dx,h,kd,a) in enumerate(((-360,385,'soldier','spear'),(-500,372,'woman',None),(-585,240,'girl',None),(-720,378,'old',None))): 
        x=X+dx; shadowed(c,lambda p: man(c,x,g[1](x)+14,h,ph+i*1.6+1,p,kd,1,.8,.15,a,lean=.05),'#0f0d13',rim,(3,-2))
    c.restore(); parts(c,25,t,90,'ash',.6,40); finish(c)
LOGO=skia.Image.open('/home/claude/repo/game/assets/logo.png')
def s3d(c,t,D):
    q=D*.52
    c.clear(0xFF000000)
    if t<q+.6:
        a=1-ramp(t,q,q+.6); w=2+46*ramp(t,.2,q); x=W/2
        glow(c,x,520,700*a+1,'#ff5a18',.55*a*ramp(t,0,1.2),sy=1.15); p=P(G(1,.62,.25,a),MaskFilter=skia.MaskFilter.MakeBlur(skia.kNormal_BlurStyle,6)); rect(c,x-w/2,90,w,800,p); rect(c,x-w*.3,95,w*.6,790,P(G(1,.9,.66,a)))
        fp=skia.Path(); fp.moveTo(x-w/2,890); fp.lineTo(x+w/2,890); fp.lineTo(x+w*2.6,H+20); fp.lineTo(x-w*2.6,H+20); fp.close(); c.drawPath(fp,P(G(1,.45,.14,.4*a),MaskFilter=skia.MaskFilter.MakeBlur(skia.kNormal_BlurStyle,16))); parts(c,31,t,60,'ember',.8*a,14)
    if t>q:
        k=ramp(t,q+.35,q+1.5); u=t-q; s=1.02+.04*u; glow(c,W/2,H/2,900,'#b83a0c',.5*k,sy=.7); w=960*s; h=LOGO.height()/LOGO.width()*w; c.drawImageRect(LOGO,skia.Rect.MakeXYWH(W/2-w/2,H/2-h/2-20,w,h),skia.SamplingOptions(skia.CubicResampler.Mitchell()),skia.Paint(Alphaf=k)); parts(c,32,t,150,'ember',k,30,1.1)
    c.drawImage(vig(),0,0); f=ramp(t,D-.9,D-.05)
    if f>0: c.drawRect(skia.Rect.MakeWH(W,H),P(G(0,0,0,f)))
ALL=dict(s1a=s1a,s1b=s1b,s1c=s1c,s2a=s2a,s2b=s2b,s2c=s2c,s2d=s2d,s3a=s3a,s3b=s3b,s3c=s3c,s3d=s3d)
