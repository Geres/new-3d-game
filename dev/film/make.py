# make.py render <сцена>... | sound <1..3>
import sys,json,subprocess,os,glob; from scenes import *
import soundfile as sf
sys.path.insert(0,'/home/claude/kit'); from post import load,squeeze
FPS=30; SR=44100; V='/home/claude/vo/hra3/intro/'
L={k:t for k,d,t in json.load(open('/home/claude/kit/intro.json'))}
pick=json.load(open('pick.json')) if os.path.exists('pick.json') else {}
SC=dict(s1a='1a',s1b='1b',s1c='1c',s2a='2a',s2b='2b',s2c='2c',s2d='2d',s3a='3a',s3b='3b',s3c='3c',s3d='3d')
LEAD=dict(s1a=1.6,s2a=1.2,s2b=1.6,s2c=1.0,s2d=1.6,s3a=1.8,s3b=1.8,s3d=1.4); TAIL=dict(s1c=2.4,s2b=1.6,s2c=2.2,s2d=2.6,s3c=1.8,s3d=6.0,s3b=2.4)
def voice(k):
    x=squeeze(load(f'{V}{k}-{pick.get(k,1)}.wav'),.55); d=len(x)/SR; cps=len(L[k])/d; t=min(1.12,max(1.0,10.2/cps))
    if t>1.01: x=squeeze(load(f'{V}{k}-{pick.get(k,1)}.wav',f'atempo={t}'),.55)
    N=1024; e=np.array([(x[i:i+N]**2).mean() for i in range(0,len(x)-N,N)]); v=np.sqrt(e[e>e.max()*.02].mean()); return x*(.14/v)
def times(n): 
    d=len(voice(SC[n]))/SR; a=LEAD.get(n,.9); return a,d,round((a+d+TAIL.get(n,1.3))*FPS)/FPS
def render(n):
    a,d,D=times(n); f=round(D*FPS); out=f'{n}.part.mp4'
    p=subprocess.Popen(['ffmpeg','-v','error','-y','-f','rawvideo','-pix_fmt','bgra','-s',f'{W}x{H}','-r',str(FPS),'-i','-','-c:v','libx264','-crf','16','-preset','veryfast','-pix_fmt','yuv420p','-color_primaries','bt709','-color_trc','bt709','-colorspace','bt709',out],stdin=subprocess.PIPE)
    s=skia.Surface(W,H); c=s.getCanvas()
    first,last=n in('s1a','s2a','s3a'),n in('s1c','s2d','s3d')
    for i in range(f):
        t=i/FPS; c.resetMatrix(); c.save(); ALL[n](c,t,D); c.restore()
        cap=L[SC[n]]; caption(c,cap,ramp(t,a-.25,a+.15)*(1-ramp(t,a+d+.35,a+d+.8)))
        k=max(1-ramp(t,0,.9 if first else .3),ramp(t,D-(1.0 if last else .3),D-.03))
        if k>0: c.drawRect(skia.Rect.MakeWH(W,H),P(skia.Color4f(0,0,0,k)))
        p.stdin.write(s.makeImageSnapshot().tobytes())
    p.stdin.close(); assert p.wait()==0; os.rename(out,f'{n}.mp4'); print(n,round(D,2),flush=True)
def sfx(name,af='anull'): return load(f'/home/claude/repo/game/assets/{name}.ogg',af)
def bellhit(f=.42): 
    x=sfx('sfx/impactBell_heavy_000',f'asetrate={int(44100*f)},aresample=44100'); n=int(SR*5); y=np.zeros(n,np.float32); y[:min(n,len(x))]=x[:n]; t=np.arange(n)/SR
    b=sum(a*np.sin(2*np.pi*q*98*t)*np.exp(-t*d) for q,a,d in((1,.5,.7),(2,.55,.9),(2.4,.4,1.2),(3,.3,1.6),(4.1,.22,2.3),(5.4,.12,3.2)))*(1-np.exp(-t*400)); return (.9*y/max(1e-4,abs(y).max())*.5+b*.42).astype(np.float32)
def loop(x,n): 
    k=SR//2; r=x[:]; 
    while len(r)<n: r=np.concatenate([r[:-k],r[-k:]*np.linspace(1,0,k)+x[:k]*np.linspace(0,1,k),x[k:]])
    return r[:n]
def sound(i):
    ns=[n for n in SC if n[1]==str(i)]; T=[times(n) for n in ns]; S=[]; q=0
    for x in T: S.append(q); q+=x[2]
    n=int(q*SR); tt=np.arange(n)/SR; mix_=np.zeros(n,np.float32); vo=np.zeros(n,np.float32)
    def put(b,x,at,g=1.0):
        k=int(at*SR); m=min(len(x),n-k); 
        if m>0: b[k:k+m]+=x[:m]*g
    for s,nm,x in zip(S,ns,T): put(vo,voice(SC[nm]),s+x[0])
    env=lambda pts: np.interp(tt,[a for a,_ in pts],[b for _,b in pts]).astype(np.float32); norm=lambda x: x/max(1e-4,np.sqrt((x**2).mean()))
    M={1:('music/dark',.0),2:('music/boss',.0),3:('music/dark',30.)}[i]
    mu=norm(sfx(M[0],f'atrim=start={M[1]},asetpts=PTS-STARTPTS'))*.05; mu=loop(mu,n); wind=norm(loop(sfx('sfx/loop_wind'),n)); fire=norm(loop(sfx('sfx/loop_fire'),n)); bh=bellhit()
    if i==1: mix_+=mu*env([(0,.0),(2,1),(q-1.6,1),(q,0)])+wind*.022*env([(0,1),(q,1)])+fire*.012*env([(0,0),(S[2],0),(q-3,.4),(q-1,2.2),(q,0)])
    if i==2:
        mix_+=mu*env([(0,0),(3,.8),(S[2]-.3,1.15),(S[2]+T[2][2]*.6,.5),(S[2]+T[2][2]*.66,0),(S[3]+.5,0),(S[3]+2,.55),(q-1.2,.6),(q,0)])+wind*.02+fire*.03*env([(0,0),(3,.3),(S[1],1),(S[2],.8),(S[3],.5),(S[3]+2,1.3),(q-1,1.2),(q,0)])
        a=S[1]-T[0][2]*.45; w=pi/2.6
        while a<S[1]: put(mix_,bh,a,.10); a+=w
        for k in range(12):
            h=S[1]+(k+.5)*w-.02
            if h<S[2]: put(mix_,bh,h,.42 if h<S[1]+T[1][2]*.47 else .16)
        D=T[2][2]; ts=[.25+D*.5*j/92 for j in range(91)]
        for j,h in enumerate(ts):
            if j%4==0: put(mix_,bh,S[2]+h,.10+.0006*j)
        put(mix_,bellhit(.33),S[2]+D*.60,.75)
    if i==3: mix_+=mu*env([(0,0),(2,.8),(S[1],1),(S[2],1.0),(S[3]-.4,.9),(S[3]+.4,.25),(S[3]+T[3][2]*.52,.3),(S[3]+T[3][2]*.55,1.5),(q-2,1.3),(q,0)])+wind*.026*env([(0,1),(S[3],1),(q,.3)])+fire*.016*env([(0,.5),(S[1],1),(S[2],.3),(q,.5)])
    if i==3: put(mix_,bellhit(.33),S[3]+T[3][2]*.53,.7)
    # голос веде: решта тихіша під ним
    e=cv2.GaussianBlur((abs(vo)>.004).astype(np.float32)[::441].reshape(1,-1),(0,0),14)[0]; duck=1-.5*np.interp(np.arange(n),np.arange(len(e))*441,np.clip(e*1.3,0,1))
    rv=np.zeros(n,np.float32); r=np.random.RandomState(1); ir=(r.normal(0,1,int(SR*1.1))*np.exp(-np.arange(int(SR*1.1))/SR*5.5)).astype(np.float32); m=1<<int(np.ceil(np.log2(n+len(ir)))); rv=np.fft.irfft(np.fft.rfft(vo,m)*np.fft.rfft(ir,m),m)[:n]; rv=rv/max(1e-6,np.sqrt((rv**2).mean()))*np.sqrt((vo**2).mean())
    y=np.tanh((vo+rv*.10+mix_*duck)*1.25)*.86; sf.write(f'a{i}.wav',np.stack([y,y],1),SR)
    open(f'l{i}.txt','w').write(''.join(f"file '{x}.mp4'\n" for x in ns)); 
    subprocess.run(['ffmpeg','-v','error','-y','-f','concat','-safe','0','-i',f'l{i}.txt','-i',f'a{i}.wav','-map','0:v','-map','1:a','-c:v','copy','-c:a','aac','-b:a','192k','-shortest','-movflags','+faststart',f'intro{i}.mp4'],check=True); print('ролик',i,round(q,1),'с')
if __name__=='__main__':
    if sys.argv[1]=='render': [render(n) for n in sys.argv[2:]]
    elif sys.argv[1]=='time': [print(n,times(n)) for n in SC]
    else: [sound(int(x)) for x in sys.argv[2:]]
