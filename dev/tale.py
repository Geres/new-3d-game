#!/usr/bin/env python3
"""Збирає велику історію: dev/tale/*.txt -> rust/data/tale.json, бої в battles.json і сценарій для озвучення.
   python3 dev/tale.py [шлях до SCRIPT.md]
Мова файлів: рядок ВЕЛИКИМИ починає частину, далі `хто: репліка`. Місце пишуть назвою точки землі
(`npc1`, `mid2+6,-4`) або числами (`-22,-80`); точки бере з rust/data/lands/<земля>.json (wild.spots)."""
import json,re,sys,os,random,math
R=os.path.dirname(os.path.dirname(os.path.abspath(__file__))); D=R+'/rust/data/'
ORDER="home salt city pale snow deep drown bog silver under steppe dump sand ashsea cloud rift".split()
LEVEL=dict(home=(1,4),salt=(4,6),city=(6,8),pale=(8,9),snow=(9,11),deep=(11,13),drown=(13,14),bog=(14,16),silver=(16,18),under=(18,19),steppe=(19,21),dump=(21,22),sand=(22,24),ashsea=(24,25),cloud=(25,27),rift=(27,28),fin=(28,30))
j=lambda o: json.dumps(o,ensure_ascii=False,separators=(', ',': '))
U=json.load(open(D+'units.json'))['units']
W=json.load(open(D+'world.json')); LANDS=dict(W['lands'])
if os.path.isdir(D+'lands'):
    for f in os.listdir(D+'lands'):
        if f.endswith('.json'): LANDS[f[:-5]]=json.load(open(D+'lands/'+f))
FIX={}
MOVE=json.load(open(R+'/dev/tale/places.json')) if os.path.exists(R+'/dev/tale/places.json') else {}
warn=[]
FEM=set((open(R+'/dev/tale/fem.ok',encoding='utf8').read() if os.path.exists(R+'/dev/tale/fem.ok') else '').split())
# ---------- сила: та сама формула, що в db::might
def might(v): return (v['hp']*sum(v['dmg'])/2*(1+.05*v['atk'])*(1+.05*v['def']))**.5*(1.25 if v.get('shots') else 1)
def need(l): return 45+35*(l-1)+2.65*(l-1)**2
def hero(l):
    hp=140+24*(l-1); d=20+3.5*(l-1); return (hp*d*(1+.05*(8+l))*(1+.05*(5+l/2)))**.5
def army(l,i): # сила війська свого рівня; i: номер землі (речі й застава додають лідерства)
    L=88+12*(l-1)+8+170*min(1.2,i/12)
    return (4.0*L+hero(l))*(1+.04*(3+.3*l))
def target(l,i,q): # q: наскільки важкий бій (0.35 легкий дикий, 1.0 головний, 1.4 ватажок)
    top=2.1; return army(l,i)*q*(1.6+(top-1.6)*max(0,min(1,(q-.35)/.4)))
CAP={1:10,2:10,3:9,4:6,5:3}
STAND={ # якщо загону ще немає в units.json, силу рахуємо за рангом
 1:14,2:32,3:90,4:260,5:800}
TIER={}
ids='/home/claude/work/par/units-ids.txt'
if os.path.exists(ids):
    for l in open(ids):
        q=[x.strip() for x in l.split('|')]
        if len(q)>2 and q[2].isdigit(): TIER[q[0]]=int(q[2])
def tier(u): return U[u].get('tier',3) if u in U else TIER.get(u,3)
def one(u): return u in U and bool(U[u].get('boss'))
def pw(u): return might(U[u]) if u in U else STAND[tier(u)]
def cap(u): return 1 if one(u) else CAP.get(tier(u),10)
def kindred(h,k): # чи загін у родині свій, а не гість
    race=[u[:3] for u in k if u in TIER]
    return h in k and (not race or h[:3]==race[0])
GONE={k for k,v in U.items() if v.get('retired')}
KIN=[ # родини: від слабших до сильніших; коли повного загону замало, на його місце стає дужчий родич
 'cinders embers ash_slingers ash_walkers ash_archers ash_wolves ash_knights ember_archers fire_archers burnt_oath fire_elementals lava_giant great_fire',
 'militia reapers swords archers halberds knights cavalry molfars black_knight siege_bows dawnspears',
 'stray_wolves foxes wolves werewolves elder_wolves great_eagles yetis aurochs_riders',
 'wasps frogs bog_hoppers drowners bog_snakes bog_spiders bog_witches elder_wolves gb_troll el_oaks',
 'light_spirits clay_golems wind_spirits ice_elementals bronze_guards',
 'shades fog_hounds night_hags weavers fog_guards un_ghosts un_mourners un_knights un_vampires black_knight',
 'frost_archers frost_walkers frost_hounds wolves frost_guards ice_elementals elder_wolves yetis aurochs_riders',
 'sand_vipers glass_spiders fire_archers ember_archers fire_priests burnt_oath fire_drakes fire_elementals lava_giant great_fire bronze_guards']
KIN=[[u for u in k.split() if u in U and u not in GONE] for k in KIN]
GUEST=dict(an='light_spirits wind_spirits great_eagles bronze_guards',dm='ember_archers fire_elementals black_knight great_fire',**{'or':'elder_wolves great_eagles aurochs_riders'})
for p in ('el','dk','gn','or','gb','dm','un','an'): KIN.append(sorted([u for u in U if u.startswith(p+'_') and u in TIER]+GUEST.get(p,'').split(),key=lambda u:tier(u)))
# хто заступає загони, яких у грі більше не наймають і не зустрічають: перший, кого в бою ще немає
HEIR={k:v.split() for k,v in dict(sellswords='knights halberds black_knight swords',warlocks='molfars un_mourners weavers',phantoms='un_ghosts shades weavers',whisperers='un_mourners night_hags un_ghosts',ash_lords='burnt_oath lava_giant ember_archers',great_ice='yetis ice_elementals bronze_guards',trolls='elder_wolves gb_troll werewolves yetis',treants='el_oaks gb_troll bronze_guards',shrooms='bog_witches frogs drowners',stone_trolls='gb_troll yetis bronze_guards',troll_chief='gb_troll yetis',great_ghouls='un_vampires',ghouls='un_guards un_vampires',iron_golems='clay_golems bronze_guards',stone_giants='bronze_guards yetis',aurochs='aurochs_riders elder_wolves',berserks='halberds swords',light_acolytes='light_spirits healers',dawnguard='light_spirits halberds',blades='dk_knives dk_duel').items()}
def living(E,seed='',fresh=True):
    """Замінює зниклі загони й прибирає повтори в одному війську."""
    r=random.Random(seed); out=[]
    for u,n in E:
        have=[x[0] for x in out]
        if u in U and u not in GONE and u not in have: out.append([u,n]); continue
        dup=u in have
        opt=[x for x in HEIR.get(u,[]) if x not in have and x not in [q[0] for q in E]]
        if not opt:
            k=next((k for k in KIN if kindred(u,k)),None) or next((k for k in KIN if any(kindred(x[0],k) for x in E)),KIN[0])
            want=pw(u)*cap(u) if u in U else 300
            opt=sorted([x for x in k if x not in have and x not in [q[0] for q in E] and tier(x)<5],key=lambda x:abs(pw(x)*cap(x)-want))[:2]; r.shuffle(opt)
        if opt: out.append([opt[0],min(cap(opt[0]),n)])
        elif not dup: warn.append(f'{seed}: немає ким замінити {u}')
    return out
FULL=lambda u: pw(u)*cap(u)
HARDEST=1.62; SEEN={}
def fit(E,T,swap=False,seed='',keep=0):
    """Пробує кілька складів, доки не знайде такого, якого ще не було."""
    best=None
    for i in range(24 if swap else 1):
        r=fit1(E,T,swap,f'{seed}{i or ""}',keep,i); key=tuple(sorted(u for u,_ in r[0]))
        if best is None: best=r
        if not swap or SEEN.get(key,seed)==seed: SEEN[key]=seed; return r
    return best
def fit1(E,T,swap,seed,keep,extra):
    """Підганяє загони, кількість воїнів і вишкіл так, щоб сила війська була T. Перші `keep` загонів не міняє."""
    E=[[u,n] for u,n in E]; r=random.Random(seed)
    tot=lambda: sum(pw(u)*n for u,n in E)
    room=lambda: sum(FULL(u) for u,_ in E)
    if swap:
        for z in range(14):
            if room()*HARDEST>=T and z>=extra: break
            free=sorted(E[keep:],key=lambda e:FULL(e[0]))
            if not free: break
            if extra: r.shuffle(free)
            for e in free:
                k=next((k for k in KIN if kindred(e[0],k)),[]); have=[x[0] for x in E]
                up=[u for u in k if FULL(u)>FULL(e[0])*1.05 and u not in have and tier(u)<5]
                if up: up.sort(key=FULL); e[0]=up[min(len(up)-1,r.choice([0,0,1] if not extra else [0,1,2,3]))]; e[1]=cap(e[0]); break
            else:
                # родичів дужчих немає: дозволяємо другий такий самий найдужчий загін
                w=free[0]; best=max(E[keep:],key=lambda e:FULL(e[0]))
                # дужчих родичів немає: беремо дужчого з будь-якої родини цього війська
                have=[x[0] for x in E]; more=[u for k in KIN if any(kindred(h,k) for h in have) for u in k if u not in have and tier(u)<5 and FULL(u)>FULL(w[0])*1.05]
                if more: w[0]=r.choice(sorted(set(more),key=FULL)[:3]); w[1]=cap(w[0])
                elif len(E)<5:
                    have=[x[0] for x in E]; more=[u for k in KIN if kindred(best[0],k) for u in k if u not in have and tier(u)<5]
                    if not more: break
                    u=max(more,key=FULL); E.append([u,cap(u)])
                else: break
    for _ in range(4):
        k=T/tot()
        for e in E:
            if not one(e[0]): e[1]=max(1,min(cap(e[0]),round(e[1]*k)))
    h=T/tot(); h=min(2.4,max(.6,h))
    return E,(100 if abs(h-1)<.06 else round(h*100)),tot()*h
# ---------- поля боїв: щоразу інша форма й перешкоди
def field(seed,look):
    r=random.Random(seed); H=11
    shape=r.choice(['oval','oval','wide','pinch','slant','cross','long'])
    rows=[]
    for y in range(H):
        t=(y-5)/5
        if shape=='oval': a=round(2.4*abs(t)**2.2)
        elif shape=='wide': a=1 if abs(t)>.9 else 0
        elif shape=='pinch': a=2 if abs(t)<.25 else (1 if abs(t)<.45 else 0)
        elif shape=='slant': a=None
        elif shape=='cross': a=2 if abs(t)>.7 else (1 if abs(t)>.5 else 0)
        else: a=1
        if a is None:
            l=max(0,round(1.5-y*.35)); k=max(0,round(y*.35-2)); row=[' ']*l+['.']*(11-l-k)
        else: row=[' ']*a+['.']*(11-2*a+(1 if a else 0)-(1 if a==0 and shape=='pinch' else 0))
        rows.append(row[:11])
    marks={'ruin':'wpsr','sea':'lbcr','bone':'prgr','deep':'pgsb','flood':'pwbl','elf':'ttgl','cave':'gprg','steppe':'grlr','dump':'vcbs','ash':'rwgp','cloud':'ppor','rift':'ggrp','field':'hflr','snow':'itgr','bog':'tlgr','sand':'grrp'}[look]
    n=r.randint(7,13); tries=0; free=lambda y,x: 0<=y<H and 0<=x<len(rows[y]) and rows[y][x]=='.'
    while n>0 and tries<200:
        tries+=1; y=r.randint(2,H-3); x=r.randint(1,9)
        if not free(y,x): continue
        m=r.choice(marks); rows[y][x]=m; n-=1
        if r.random()<.45 and m in 'gtiwspv':
            yy,xx=y+r.choice([0,0,1,-1]),x+r.choice([-1,1])
            if 2<=yy<=H-3 and free(yy,xx): rows[yy][xx]=m; n-=1
    return [''.join(q) for q in rows]
# ---------- місця
# Нові землі: коридор, на ньому бої 1..6 і ватажок. `npcN` і `midN` стають на шляху між боями N-1 і N,
# `pocketN` у бічному куті, `camp`, `in`, `out` там, де їх дала земля. Зсув лише розводить сусідів.
for f in ['/home/claude/par/lands/rust/data/lands']:
    if os.path.isdir(f):
        for q in os.listdir(f):
            d=json.load(open(f+'/'+q))
            if q[:-5] not in LANDS and d.get('wild'): LANDS[q[:-5]]=d
TAKEN={}
def busy(land):
    if land in TAKEN: return TAKEN[land]
    d=LANDS[land]; l=[]
    for q in d['sites']: l.append((q['x'],q['z'],18.5))
    for k,r in [('pois',7),('stones',4),('boxes',4),('finds',3),('camps',6)]:
        for q in d.get(k,[]): l.append((q['x'],q['z'],r))
    for k in('gate_in','gate_out'):
        q=d['wild'].get(k)
        if q: l.append((q[0],q[1],7))
    TAKEN[land]=l; return l
def walk(path):
    s=[0]
    for a,b in zip(path,path[1:]): s.append(s[-1]+math.dist(a,b))
    return s
def along(path,s,t):
    t=max(0,min(s[-1],t))
    for i in range(len(path)-1):
        if t<=s[i+1]:
            k=(t-s[i])/((s[i+1]-s[i]) or 1); a,b=path[i],path[i+1]
            n=math.dist(a,b) or 1
            return a[0]+(b[0]-a[0])*k,a[1]+(b[1]-a[1])*k,(b[1]-a[1])/n,-(b[0]-a[0])/n
    return path[-1][0],path[-1][1],1,0
def where(path,s,p): # як далеко шляхом лежить точка
    best=None
    for i in range(len(path)-1):
        a,b=path[i],path[i+1]; L2=math.dist(a,b)**2 or 1
        k=max(0,min(1,((p[0]-a[0])*(b[0]-a[0])+(p[1]-a[1])*(b[1]-a[1]))/L2))
        q=(a[0]+(b[0]-a[0])*k,a[1]+(b[1]-a[1])*k); d=math.dist(q,p)
        if best is None or d<best[0]: best=(d,s[i]+k*math.dist(a,b))
    return best[1]
def put(land,x,z,gap=4.5,keep=True):
    """Найближче вільне місце довкола точки."""
    l=busy(land)
    for k in range(260):
        r=1.1*math.sqrt(k); a=k*2.4; q=(x+r*math.cos(a),z+r*math.sin(a))
        if all(math.dist(q,(u[0],u[1]))>max(u[2],gap if u[2]<7 else 0) for u in l):
            if keep: l.append((q[0],q[1],gap))
            return [round(q[0],1),round(q[1],1)]
    warn.append(f'{land}: тісно біля {x:.0f},{z:.0f}'); return [round(x,1),round(z,1)]
def spot(land,t):
    t=t.strip()
    if t in FIX.get(land,{}): return FIX[land][t]
    m=re.match(r'^(-?[\d.]+),(-?[\d.]+)$',t)
    if m: return [float(m[1]),float(m[2])]
    if t.startswith('@'):
        for q in (LANDS.get(land) or {}).get('sites',[]):
            if q['id']==t[1:]: return [q['x'],q['z']]
        warn.append(f'{land}: немає місця бою {t}'); return None
    m=re.match(r'^([a-z]+)(\d*)(?:([+-][\d.]+),([+-]?[\d.]+))?$',t)
    if not m: raise SystemExit(f'{land}: не розумію місця «{t}»')
    d=LANDS.get(land)
    if not d or not d.get('wild'):
        warn.append(f'{land}: ще немає землі'); return None
    w=d['wild']; S=w['spots']; k,n=m[1],int(m[2] or 0); dx,dz=float(m[3] or 0),float(m[4] or 0)
    if k in('npc','mid'):
        path=w['path']; s=walk(path); site={q['id']:q for q in d['sites']}
        pos=lambda i: where(path,s,S['camp']) if i==0 else where(path,s,(site[f'{land}_{i}']['x'],site[f'{land}_{i}']['z'])) if i<7 else where(path,s,S['boss'])
        a,b=pos(n-1),pos(n)
        if b<a: a,b=b,a
        r=random.Random(land+t).random()
        # перехожі стоять ближче до початку відтинку, знахідки далі
        lo,hi=(.12,.5) if k=='npc' else (.4,.88)
        a+=20 if n>1 else 0; b-=20
        x,z,nx,nz=along(path,s,a+max(0,b-a)*(lo+(hi-lo)*r)); side=(3.5+3*abs(dx)/10)*(1 if dx+dz>0 else -1)
        if t==f'mid{n}': side=0
        return put(land,x+nx*side,z+nz*side)
    q=S.get(m[1]+m[2])
    if not q: warn.append(f'{land}: немає точки {m[1]}{m[2]}'); return None
    if k=='pocket':
        path=w['path']; s=walk(path); near=along(path,s,where(path,s,q)); v=math.dist(near[:2],q) or 1
        f=17.5 if any(math.dist(q,(u['x'],u['z']))<12 for u in d['sites']) else 3
        return put(land,q[0]+(near[0]-q[0])/v*f+dx*.5,q[1]+(near[1]-q[1])/v*f+dz*.5)
    return put(land,q[0]+dx,q[1]+dz)
def opts(t):
    o={}
    for q in t.split():
        if '=' in q: k,v=q.split('=',1); o[k]=v
    return o
# ---------- читання
ITEMS=json.load(open(D+'items.json'))['items']
# ---------- артефакти історії
WHO=dict(all='Усі загони',melee='Ближній бій',ranged='Стрільці',magic='Чарівні загони',beast='Звірі й вершники',heal='Цілителі',hero='{Героїня~Герой}')
HOW=dict(dmg='шкода +%%',hp="здоров'я +%%",res='отримують на %% менше шкоди',crit='шанс сильного удару +%%',block='шанс блоку +%%',drain="%% шкоди вертається здоров'ям",mend="щораунду відновлюють %% здоров'я",init='черга +%',spd='хід +%',range='дальність +%',shots='пострілів +%',retal='ще % відповідь за раунд',regen='загоєння +% за раунд',heal='лікують на %% краще',save='займають на %% менше лідерства')
SK=dict(d_aid='Після перемоги повертається ще %% полеглих',d_learn='Досвіду за бої на %% більше',m_pow='Закляття сильніші на %%',m_flow='Щораунду повертає % мани',s_vet='Загони отримують на %% більше досвіду',d_line='У першому раунді військо отримує на %% менше шкоди',s_run='Кожен гекс розгону додає ще %% шкоди',s_close='Загін, поруч із яким стоїть свій, отримує на %% менше шкоди',d_trade='Найм і крам дешевші на %%',d_heal='Усе лікування сильніше на %%',d_find='Золота в скринях і торбах на %% більше',m_two='Ще % закляття за раунд',p_claw="По велетнях і ватажках військо б'є на %% сильніше",p_toll='Перший раунд кожного бою починається з удару дзвона: вороги завдають на %% менше шкоди',p_core='Раз за бій загін, який мав би загинути весь, лишає в строю одного воїна',p_forge="Хто б'є твоє військо зблизька, обпікається: %% завданої шкоди вертається йому",
 p_light='Перші % раунди вороги не вживають умінь: світло б\'є їм в очі',p_call='На початку третього раунду все військо чує поклик і загоює %% здоров\'я',p_keep='Щораунду найслабший твій загін під захистом: отримує на %% менше шкоди',p_count="З кожним раундом військо б'є на %% сильніше, щонайбільше вп'ятеро")
def perk(ef):
    out=[]; last=None
    for k,v in ef.items():
        r,q=k.split('.',1)
        if r=='sk': out.append(SK[q].replace('%%',f'{v}%').replace('%',str(v),1) if '%%' not in SK[q] else SK[q].replace('%%',f'{v}%')); last=None
        else:
            x=HOW[q]; x=x.replace('%%',f'{v}%') if '%%' in x else x.replace('%',str(v))
            if last==r: out[-1]+=', '+x
            else: out.append(f'{WHO[r]}: {x}')
            last=r
    return '. '.join(out)
if os.path.exists(R+'/dev/tale/items.txt'):
    raw=open(D+'items.json',encoding='utf8').read(); whole=json.loads(raw); names=set(whole['stat_names'] if 'stat_names' in whole else [])
    nums=lambda s:{x.split(':')[0].strip():int(x.split(':')[1]) for x in s.split(',')}
    mine={}
    for l in open(R+'/dev/tale/items.txt',encoding='utf8'):
        if not l.strip() or l.startswith('//'): continue
        q=[x.strip() for x in l.split('|')]; slot,_,like=q[2].partition('=')
        st,ef=nums(q[4]),nums(q[5])
        v=dict(name=q[1],slot=slot,rar=int(q[3]),price={2:600,3:1100,4:3000}[int(q[3])],icon=q[6],stats=st,eff=ef,perk=perk(ef),text=q[7])
        for k in('weapon','wear'):
            if like and whole['items'][like].get(k): v[k]=whole['items'][like][k]
        for k in st:
            if k not in names: raise SystemExit(f'{q[0]}: немає показника {k}')
        mine[q[0]]=v
    if any(whole['items'].get(k)!=v for k,v in mine.items()):
        whole['items'].update(mine)
        # лише дописуємо свої рядки, чужих не чіпаємо
        for k in mine: raw=re.sub(r',\n\s*"'+k+r'": \{.*\}(?=,?\n)','',raw)
        m=re.search(r'\n\s*\},?\n\s*"sets"',raw)
        raw=raw[:m.start()]+''.join(f',\n  "{k}": {j(v)}' for k,v in mine.items())+raw[m.start():]
        assert json.loads(raw)['items'].keys()>=mine.keys()
        open(D+'items.json','w',encoding='utf8').write(raw)
    ITEMS=whole['items']
out=dict(side=[],notes={},sites={},finale={},last={},titles=[],scenes={}); script=[]; battles={}
ALL={}
def new(): return dict(name='',arrive=[],npcs=[],steps=[],grants=[],road=[],end=[],opens=None)
def load(path):
    key=os.path.basename(path)[:-4]
    land=key[4:] if key.startswith('fin_') else ('home' if key in('last','scenes') else key)
    L=new(); lo,hi=LEVEL['fin' if key!=land else land]; idx=16 if key!=land else ORDER.index(land)
    cur=L['arrive']; S=None; side=None
    names={}; who=lambda k: names.get(k,k)
    head=[]
    def line(k,t): cur.append([k,t])
    steps=0
    raw=open(path,encoding='utf8').read().split('\n')
    total=sum(1 for l in raw if l.startswith('STEP '))
    T=json.loads('{}')
    for no,l in enumerate(raw,1):
        l=l.rstrip()
        if not l or l.startswith('//'): continue
        w=l.split(' ',1)[0]; w='FIND' if w=='FIND:' else w; a=[x.strip() for x in l[len(w):].lstrip(':').split('|')]
        try:
            if w=='NAME': L['name']=a[0]
            elif w=='OPENS': L['opens']=a[0]
            elif w=='LEVEL': idx=idx
            elif w=='NPC':
                q=dict(id=a[0],name=a[1],look=a[2].replace('/','|')); p=spot(land,a[3])
                if p: q['x'],q['z']=p
                else: q['spot']=a[3]
                q['yaw']=float(a[4] or 0) if len(a)>4 else 0
                q['anim']='Idle_Talking'
                if len(a)>5 and a[5]: q['on']=[int(x) for x in a[5].split('-')]
                q['idle']=[x.strip() for x in a[6].split('//')] if len(a)>6 and a[6] else []
                if q['look'].startswith('='): q['same']=q['look'][1:]
                names[a[0]]=a[1]; ALL.setdefault(a[0],a[1]); L['npcs'].append(q)
            elif w=='STEP':
                o=opts(a[4]) if len(a)>4 else {}
                S=dict(id=a[0],kind=a[1],goal=a[3]); side=None
                S['at']=a[2] if a[1] in('talk','battle') else None
                if a[1]=='reach': S['at']=spot(land,a[2]) or {'spot':a[2]}
                if a[1]=='gather':
                    q=[spot(land,x) for x in a[2].split(';')]; S['at']={'spot':a[2]}
                    S['n']=[x for x in q if x]; S['bits']=[]
                if len(a)>5: S['label']=a[5]
                if 'thing' in o: S['thing']=o['thing']
                l1=lo+(hi-lo)*steps/max(1,total-1); q=need(l1)
                boss=a[2].endswith('_boss') or a[2].startswith('fin_') or a[2]=='last'
                S['xp']=int(o.get('xp',round(q*(.10 if a[1]!='battle' else .06)/5)*5 or 5))
                S['gold']=int(o.get('gold',0 if a[1]=='talk' and 'gold' not in o else round((40+22*l1)/10)*10 if a[1]!='battle' else 0))
                for k in('gems',): 
                    if k in o: S[k]=int(o[k])
                for k in('gain','join','leave'):
                    if k in o: S[k]=o[k]
                if 'unlock' in o: S['unlock']=o['unlock'].split(',')
                if 'stat' in o: S['stat']={x.split(':')[0]:int(x.split(':')[1]) for x in o['stat'].split(',')}
                S['lines']=[]; S['before']=[]; cur=S['lines']; L['steps'].append(S); steps+=1
            elif w=='BEFORE': cur=S['before']
            elif w=='AFTER': cur=S['lines']
            elif w=='BIT': S['bits'].append(a[0])
            elif w=='END': cur=L['end']; S=None
            elif w=='ROAD': L['road'].append([a[0],int(a[1]),a[2]])
            elif w=='GRANT': L['grants'].append(dict(units=a[1].split(),at=int(a[0])))
            elif w=='NOTE': out['notes'].setdefault(land,[]).append([a[0],a[1]])
            elif w=='TITLE': out['titles'].append(a[0])
            elif w=='SCENE': cur=out['scenes'].setdefault(a[0],[])
            elif w=='SIDE':
                o=opts(a[6]) if len(a)>6 else {}
                p=spot(land,a[4])
                l1=lo+(hi-lo)*(len([q for q in out['side'] if q['land']==land])+1)/11
                side=dict(id=a[0],land=land,name=a[1],who=a[2],look=a[3].replace('/','|'),x=(p or [0,0])[0],z=(p or [0,0])[1],yaw=random.Random(a[0]).randint(0,359),anim='Idle_Talking',intro=[],ask='',goal=a[5],spots=[],done='',choices=[])
                if not p: side['at']=a[4]
                for k in('battle','after'):
                    if k in o: side[k]=o[k]
                if o.get('trail'): side['trail']=True
                c=dict(label='',text='',gold=int(o.get('gold',0)),xp=int(o.get('xp',round(need(l1)*.22/5)*5)))
                if 'gold' not in o and not any(k in o for k in('item','units','stat')): c['gold']=round((120+42*l1)/10)*10
                if 'item' in o: c['item']=o['item']
                if 'units' in o: c['units']=[o['units'].split(':')[0],int(o['units'].split(':')[1])]
                if 'spell' in o: c['spell']=o['spell']
                if 'hp' in o: c['hp']=int(o['hp'])
                if 'stat' in o: c['stat']={x.split(':')[0]:int(x.split(':')[1]) for x in o['stat'].split(',')}
                side['choices']=[c]; out['side'].append(side); S=None
            elif w=='FIND':
                p=spot(land,a[3]); side['spots'].append(dict(x=(p or [0,0])[0],z=(p or [0,0])[1],label=a[0],text=a[1],look=a[2],**({} if p else {'at':a[3]})))
            elif w in('INTRO:','ASK:','DONE:','OK:'):
                t=l[len(w):].strip()
                if w=='INTRO:': side['intro']=[x.strip() for x in t.split('//')]
                elif w=='ASK:': side['ask']=t
                elif w=='DONE:': side['done']=t
                else: x=t.split('|'); side['choices'][0].update(label=x[0].strip(),text=x[1].strip())
            elif w=='BATTLE':
                # BATTLE id | назва | поле | рівень 0..1 | важкість | загони | вступ | опції
                lv=lo+(hi-lo)*float(a[3]); T=target(lv,idx,float(a[4]))
                E=living([[q.split()[0],int(q.split()[1])] for q in a[5].split(',')],a[0])
                chief=E[0][0] if a[0].endswith('_boss') or a[0]=='last' else None
                if chief: E=E[1:]
                E,h,tot=fit(E,T*(.72 if chief else 1),True,a[0],int(opts(a[7]).get('keep',0)) if len(a)>7 else 0); o=opts(a[7]) if len(a)>7 else {}
                q=float(a[4]); n=need(lv)
                B=dict(name=a[1],enemies=E,gold=int(T*.20/10+.5)*10,xp=int(n*(.12+.30*q)*.5/5+.5)*5,intro=a[6],map=field(a[0],a[2]))
                if chief:
                    B['enemies']=[[chief,1]]+E; B['phase2']={'might':max(100,round(T*.28/pw(chief)/h*1e4))}
                if h!=100: B['hard']=h
                g=0 if q<.6 else 1 if q<1 else 2 if q<1.25 else 3
                if g: B['gems']=g
                if o.get('again') or a[0].startswith('r_'): B['again']=True
                if 'loot' in o: B['loot']=o['loot']
                if 'at' in o:
                    p=spot(land,o['at'])
                    if p: out['sites'].setdefault(land,[]).append(dict(id=a[0],x=p[0],z=p[1],yaw=float(o.get('yaw',0))))
                B['might_']=T; battles[a[0]]=B
                if chief: B['phase2']['name']=a[8] if len(a)>8 else a[1]
            elif w=='GOAL':
                # GOAL kind | раундів | кого берегти | слова | раунд загін n, ...
                B=list(battles.values())[-1]; q={'kind':a[0],'n':int(a[1] or 0),'text':a[3]}
                if a[2]: q['who']=[a[2].split()[0],int(a[2].split()[1])]
                if len(a)>4 and a[4]: q['waves']=[[int(x.split()[0]),x.split()[1],int(x.split()[2])] for x in a[4].split(',')]
                B['goal']=q
            elif w=='PHASE': # PHASE at | репліка | кого кличе | лють, загоєння
                o=opts(a[3]) if len(a)>3 else {}
                B=list(battles.values())[-1]
                s=living([[q.split()[0],int(q.split()[1])] for q in a[2].split(',')],'p'+str(no)) if a[2] else []
                k=B['might_']*.16
                t=sum(pw(u)*n for u,n in s) or 1
                s=[[u,max(1,min(cap(u),round(n*k/t/(B.get('hard',100)/100))))] for u,n in s]
                B['phase2']={**B.get('phase2',{}),'at':int(a[0]),'say':a[1],'summon':s,'buff':{x:int(y) for x,y in o.items()}}
            else:
                m=re.match(r"^(\*?[^:]{1,40}): ?(.*)$",l)
                if not m: raise ValueError('не розумію рядка')
                line(m[1],m[2])
        except Exception as e: raise SystemExit(f'{path}:{no}: {l[:90]}\n   {type(e).__name__}: {e}')
    if key=='last': out['last']=L
    elif key.startswith('fin_'): out['finale'][land]=L
    elif key!='scenes': out[key]=L
    # сценарій
    if key=='scenes':
        for k,ls in out['scenes'].items():
            script.append(f'\n# Сцена після бою {k}\n'); script.extend((f'- *[{a[1:]} {t}]*' if a in('*bell','*cam','*music','*wait','*snd') else f'- `scene.{k}.{i}` **{"ГЕРОЙ" if a=="hero" else a}**: {t}') for i,(a,t) in enumerate(ls))
        return
    title=LANDS.get(land,{}).get('title',land)
    s=[f'\n# {key}: {title}. «{L["name"]}»\n']
    def talk(h,ls,k,sub=names):
        if not ls: return
        s.append(f'\n## {h}')
        for i,(a,t) in enumerate(ls):
            if a in('*bell','*cam','*music','*wait','*snd'): s.append(f'- *[{a[1:]} {t}]*'); continue
            s.append(f'- `{k}.{i}` **{"ГЕРОЙ" if a=="hero" else "ТЕКСТ НА ТЕМНОМУ" if a=="*card" else MATES.get(a,sub.get(a,a))}**: {t}')
    talk('Перша хвилина',L['arrive'],f'{key}.arrive')
    for i,q in enumerate(L['steps']):
        talk(f'{i+1}. {q["goal"]} (перед боєм)',q['before'],f'{key}.{q["id"]}.pre')
        if q.get('bits'):
            s.append(f'\n## {i+1}. {q["goal"]} (знахідки)'); s+= [f'- `{key}.{q["id"]}.bit{n}` **ГЕРОЙ**: {t}' for n,t in enumerate(q['bits'])]
        talk(f'{i+1}. {q["goal"]}',q['lines'],f'{key}.{q["id"]}')
    talk('Кінець землі',L['end'],f'{key}.'+('end' if key.startswith('fin_') else 'fin'))
    if any(n['idle'] for n in L['npcs']):
        s.append('\n## Поза завданням')
        for n in L['npcs']: s+=[f'- `{key}.{n["id"]}.idle{i}` **{n["name"]}**: {t}' for i,t in enumerate(n['idle'])]
    if L['road']: s.append('\n## У дорозі'); s+=[f'- `{key}.way.{i}` **{MATES.get(q[0],q[0])}**: {q[2]}' for i,q in enumerate(L['road'])]
    mine=[q for q in out['side'] if q['land']==land] if key==land else []
    if mine:
        s.append('\n## Побічні завдання')
        for q in mine: s.append(f'\n### {q["name"]} ({q["who"]})'); s+=[f'- **{q["who"]}**: {t}' for t in q['intro']+[q['ask'],q['done'],q['choices'][0]['text']]]
    if out['notes'].get(land) and key==land: s.append('\n## Записки'); s+=[f'- *{a}*: {b}' for a,b in out['notes'][land]]
    script.append('\n'.join(s))
MATES={k:v['name'] for k,v in json.load(open(D+'camp.json'))['mates'].items()}
P=R+'/dev/tale/'
files=[l+'.txt' for l in ORDER]+['fin_'+l+'.txt' for l in ORDER[:8]]+['last.txt','scenes.txt']
for f in files:
    if os.path.exists(P+f): load(P+f)
    else: warn.append('немає файлу '+f)
for b_ in battles.values(): b_.pop('might_',None)
# хто говорить, але живе в іншій землі: замість ключа його ім'я
def voices(L):
    own={n['id'] for n in L['npcs']}
    for ls in [L['arrive'],L['end']]+[s[k] for s in L['steps'] for k in('before','lines')]:
        for q in ls:
            if q[0][0]=='*' or q[0]=='hero' or q[0] in own or q[0] in MATES or not q[0].isascii(): continue
            if q[0] in ALL: q[0]=ALL[q[0]]
            else: warn.append(f'хто такий {q[0]}?')
for l in list(ORDER): voices(out[l])
for l in list(out['finale'].values())+[out['last']]: voices(l)
# супутник говорить лише там, де він уже поруч
JOIN=dict(taras='home',mriana='city',hnat='snow',kvitka='bog',iskra='sand')
for l in ORDER:
    own={n['id'] for n in out[l]['npcs']}
    said_={q[0] for ls in [out[l]['arrive'],out[l]['end']]+[s[k] for s in out[l]['steps'] for k in('before','lines')] for q in ls}|{r[0] for r in out[l]['road']}
    for m,j_ in JOIN.items():
        if m in said_ and m not in own and (ORDER.index(l)<ORDER.index(j_) or m=='taras' and l in('under','steppe','dump','sand','ashsea')): warn.append(f'{l}: {m} говорить, а його тут іще (вже) немає')
# місця, які перевірка tale_spots попросила пересунути
for l,m in MOVE.items():
    for k,xz in m.items():
        q=k.split(':'); hit=0
        for L in [out.get(l),out['finale'].get(l)]:
            if not L: continue
            for n in L['npcs']:
                if q[0]=='npc' and n['id']==q[1]: n['x'],n['z']=xz; hit=1
            for s in L['steps']:
                if q[0]=='step' and s['id']==q[1]:
                    if len(q)>2 and len(s.get('n',[]))>int(q[2]): s['n'][int(q[2])]=xz
                    elif len(q)==2 and s['kind']=='reach': s['at']=xz
                    hit=1
        for d in out['side']:
            if q[0]=='side' and d['id']==q[1]:
                x=d if len(q)<3 else d['spots'][int(q[2])]; x['x'],x['z']=xz; hit=1
        if not hit: warn.append(f'places.json: {l} {k} вже немає')
# перевірки тексту
def every(o):
    if isinstance(o,str): yield o
    elif isinstance(o,dict):
        for v in o.values(): yield from every(v)
    elif isinstance(o,list):
        for v in o: yield from every(v)
for t in every(out):
    for a,b in [('—','тире'),('–','тире'),('...','')]:
        if a in t and b: warn.append(f'{b}: {t[:80]}')
    if re.search('[ыэъё]',t): warn.append('не українська літера: '+t[:80])
    if t.count('{')!=t.count('}') or t.count('{')!=t.count('~'): warn.append('дужки роду: '+t[:80])
def said(o,h=False):
    if isinstance(o,dict):
        for k,v in o.items():
            if k=='bits': yield from v
            else: yield from said(v)
    elif isinstance(o,list):
        if len(o)==2 and o[0]=='hero' and isinstance(o[1],str): yield o[1]
        else:
            for v in o: yield from said(v)
for t in said(out): # жіночий рід у словах героя поза дужками
    for m in re.findall(r"\b[а-щьюяєіїґ']+(?:ла|лася|ена|ана|ита)\b|\bсама\b",re.sub(r'\{[^}]*\}','',t.lower())):
        if m not in FEM: warn.append(f'рід? {m}: {t[:70]}')
for t in every(out): # те саме, коли до героя звертаються
    q=re.sub(r'\{[^}]*\}','',t)
    for m in re.findall(r"\b[Тт]и\b[^.!?:;«»]{0,45}?\b([а-щьюяєіїґ']+(?:ла|лася|ена|ана|ита)|сама|одна|рада|готова|жива|мертва)\b",q)+re.findall(r"\b([Кк]апітанка|[Дд]очко|[Дд]івчино)\b",q):
        if m not in FEM and t[:40]+m not in FEM: warn.append(f'рід до героя? {m}: {t[:110]}')
used=set()
for q in out['side']:
    c=q['choices'][0]
    for k in('item',):
        if c.get(k):
            if c[k] not in ITEMS: warn.append(f'{q["id"]}: немає речі {c[k]}')
            if c[k] in used: warn.append(f'{q["id"]}: річ {c[k]} вже дали')
            used.add(c[k])
    if q.get('battle') and q['battle'] not in battles: warn.append(f'{q["id"]}: немає бою {q["battle"]}')
    if not q['done'] or not q['ask'] or not c['label'] or not (q['spots'] or q.get('battle')): warn.append(f'{q["id"]}: неповне завдання')
seen={}
for k,b in battles.items():
    s=tuple(sorted(map(tuple,b['enemies'])))
    if s in seen: warn.append(f'однакове військо: {k} і {seen[s]}')
    seen[s]=k
    for u,_ in b['enemies']+b.get('phase2',{}).get('summon',[])+[x[1:] for x in b.get('goal',{}).get('waves',[])]+([b['goal']['who']] if b.get('goal',{}).get('who') else []):
        if u not in U and u not in TIER: warn.append(f'{k}: немає загону {u}')
for l in out['finale'].values():
    if l['opens'] is None: l.pop('opens')
# ---------- досвід: земля піднімає з першого свого рівня до першого рівня наступної.
# Рахуємо, що гравець пройде всю головну історію, 60% завдань і боїв та третину диких.
def span(l):
    a,b=LEVEL[l]; return sum(need(x) for x in range(a,b))
five=lambda x: max(5,int(x/5+.5)*5)
def level_out(keys,want,steps,sides,wild):
    main={s['at'] for s in steps if s['kind']=='battle'}
    have=sum(s['xp'] for s in steps)+sum(battles[k]['xp']*(1 if k in main else .33 if k in wild else .6) for k in keys)+.6*sum(q['choices'][0]['xp'] for q in sides)
    k=want/max(1,have)
    for s in steps: s['xp']=five(s['xp']*k)
    for q in keys: battles[q]['xp']=five(battles[q]['xp']*k)
    for q in sides: q['choices'][0]['xp']=five(q['choices'][0]['xp']*k)
OLD=('home','city','snow','bog','sand')
for l in ORDER:
    if l in OLD: 
        for s in out[l]['steps']: s['xp']=five(span(l)*.03)
        continue
    keys=[k for k in battles if re.match(rf'^(r_)?{l}[_\d]',k)]
    level_out(keys,span(l),out[l]['steps'],[q for q in out['side'] if q['land']==l],{k for k in keys if k.startswith('r_')})
keys=[k for k in battles if k.startswith('fin_') or k=='last']
level_out(keys,span('fin'),[s for q in list(out['finale'].values())+[out['last']] for s in q['steps']],[],set())
def rows(o,ind=1):
    p=' '*ind
    return '{\n'+',\n'.join(p+json.dumps(k)+': '+(rows(v,ind+1) if ind<3 and isinstance(v,dict) and v and k not in('battles',) else ('[\n'+',\n'.join(p+' '+j(x) for x in v)+'\n'+p+']' if isinstance(v,list) and v and isinstance(v[0],(dict,list)) else j(v))) for k,v in o.items())+'\n'+' '*(ind-1)+'}'
open(D+'tale.json','w',encoding='utf8').write(rows(out)+'\n')
# бої: свої ставимо в кінець, решту не чіпаємо
t=open(D+'battles.json',encoding='utf8').read(); B=json.loads(t)['battles']
ours=lambda k: k in battles or re.match(r'^(r_)?(salt|pale|deep|drown|silver|under|steppe|dump|ashsea|cloud|rift)(_|\d)|^fin_|^last$',k)
keep={k:v for k,v in B.items() if not ours(k)}
miss=[k for k,b in battles.items() if any(u not in U for u,_ in b['enemies']+b.get('phase2',{}).get('summon',[]))]
keep.update({k:b for k,b in battles.items() if k not in miss or '--force' in sys.argv})
if miss: warn.append(f'боїв не записано: {len(miss)}, у units.json ще немає їхніх загонів')
if '--balance' in sys.argv: # старі землі: та сама складність відносно нових рівнів
    import subprocess
    git=lambda f: json.loads(subprocess.check_output(['git','-C',R,'show','7e76de1:rust/data/'+f]))
    B0=git('battles.json')['battles']; W0=git('world.json')
    main={'n_field':(2,.5),'farm':(3,.5),'n_wood':(5,.6),'q_den':(4,.55),'bridge':(6,.72),'fort':(9,.95),'a_home':(11,1.1),'c_gate':(11,.8),'c_stairs':(13,.88),'c_crypt':(14,.9),'c_lady':(16,1.05),'a_city':(17,1.1),'q_ravine':(18,.7),'s_pass':(17,.82),'s_lake':(18,.92),'s_wall':(20,.55),'s_yard':(20,.62),'s_throne':(21,.8),'a_snow':(22,1.15),'b_dam':(22,.85),'b_nest':(23,.92),'b_heart':(25,1.1),'a_bog':(26,1.15),'d_salt':(26,.9),'d_glass':(27,.95),'d_gate':(29,.6),'d_wyrm':(29,.7),'d_queen':(30,.9),'a_sand':(30,1.2),'q_oasis':(27,.75),'x_mill':(5,.7),'x_quarry':(7,.8),'x_grove':(8,.85),'x_watch':(9,.95),'x_cem':(12,.8),'x_stage':(13,.85),'x_dye':(14,.95),'x_gallows':(12,.6),'x_ossuary':(14,.75),'x_archive':(15,.85),'x_deep':(17,1.1),'x_graves':(18,.8),'x_cave':(19,.9),'x_herd':(20,.95),'x_beacon':(21,1.0),'x_drown':(22,.8),'x_ferry':(23,.88),'x_stump':(24,.95),'x_witch':(25,1.05),'x_caravan':(27,.85),'x_nest':(28,.95),'x_tower':(29,1.0),'x_kiln':(30,1.05),'hunt_fang':(7,.95),'hunt_stag':(10,1.05),'hunt_bell':(15,1.05),'hunt_tusk':(20,1.05),'hunt_scale':(22,1.1),'hunt_mire':(25,1.1),'hunt_phoen':(28,1.1),'hunt_night':(30,1.2),'reg_home2':(9,.85),'reg_home3':(11,1.05),'reg_city2':(15,.9),'reg_city3':(17,1.1),'reg_snow2':(20,.9),'reg_snow3':(22,1.12),'reg_bog2':(24,.95),'reg_bog3':(26,1.15),'reg_sand2':(28,.95),'reg_sand3':(31,1.2)}
    rng=dict(home=(1,11),city=(11,17),crypt=(11,17),snow=(16,22),bog=(21,26),sand=(25,31)); up=lambda l:'city' if l=='crypt' else l
    ramp=[.33,.4,.4,.48,.5,.6,.66,.72,.78,.85,.95,1.05,1.15,1.25]
    story={'farm','bridge','fort','c_gate','c_stairs','c_crypt','c_lady','s_pass','s_lake','s_wall','s_yard','s_throne','b_dam','b_nest','b_heart','d_salt','d_glass','d_gate','d_wyrm','d_queen'}
    where_={}; 
    for l,d in W0['lands'].items():
        S={s['id']:s for s in d['sites']}; c=d['town']
        r=sorted([k for k in S if k.startswith('r_')],key=lambda k:(S[k]['x']-c['x'])**2+(S[k]['z']-c['z'])**2)
        for i,k in enumerate(r): a,b=rng[l]; main[k]=(a+(b-a)*(i/13)**1.1,ramp[i])
        for k in S: where_[k]=l
    xp={l:0 for l in OLD}
    for k,l in where_.items():
        if k in B0: xp[up(l)]+=B0[k]['xp']*(1 if k in story else .33 if k.startswith('r_') else .6)
    for q in W0['side']: xp[up(q['land'])]+=.6*(q['choices'][0]['xp'] if q['choices'] else q['hunt']['xp'])
    K={l:span(l)*.88/xp[l] for l in OLD}
    for k,(lv,q) in main.items():
        l=where_.get(k)
        if k not in keep or not l: continue
        a,b=rng[l]; lo,hi=LEVEL[up(l)]; lv=lo+(hi-lo)*max(0,min(1,(lv-a)/(b-a)))
        d=keep[k]; src=B0[k]['enemies'] if k in B0 else d['enemies']; d['enemies']=living(src,k); T=target(lv,ORDER.index(up(l)),q); E,h,tot=fit(d['enemies'],T,True,k,1 if any(one(e[0]) for e in d['enemies']) or d.get('goal') else 0); d['enemies']=E; d.pop('hard',None)
        if h!=100: d['hard']=h
        d['gold']=int(T*.22/10+.5)*10; d['xp']=five(B0[k]['xp']*K[up(l)])
        q=d.get('goal') or {}
        if q.get('who'): q['who']=living([q['who']],k)[0]
        if q.get('waves'): q['waves']=[[w[0]]+living([w[1:]],k+str(i))[0] for i,w in enumerate(q['waves'])]
    for k,d in keep.items():
        for u,_ in d['enemies']:
            if u in GONE: warn.append(f'{k}: зниклий загін {u}')
        ids=[u for u,_ in d['enemies']]
        if len(set(ids))<len(ids) and not d.get('drill'): warn.append(f'{k}: загони повторюються')
    # досвід за завдання старих земель
    S0={q['id']:q for q in W0['side']}; lines=open(D+'world.json',encoding='utf8').read().split('\n')
    for i,x in enumerate(lines):
        m=re.match(r'^(\s*)(\{"id": "(\w+)", "land": .*\})(,?)$',x)
        if not m or m[3] not in S0: continue
        q=json.loads(m[2]); z=S0[m[3]]; k=K[up(q['land'])]
        for c,c0 in zip(q.get('choices',[]),z['choices']): c['xp']=five(c0['xp']*k)
        if q.get('hunt'): q['hunt']['xp']=five(z['hunt']['xp']*k)
        lines[i]=m[1]+json.dumps(q,ensure_ascii=False)+m[4]
    open(D+'world.json','w',encoding='utf8').write('\n'.join(lines))
    lv=1; pool=0
    for l in ORDER: print(' ',l,LEVEL[l],'треба досвіду',round(span(l)),'рівень війська',round(army(LEVEL[l][0],ORDER.index(l))),round(army(LEVEL[l][1],ORDER.index(l))))
open(D+'battles.json','w',encoding='utf8').write('{\n "battles": {\n'+',\n'.join(f'  "{k}": {j(v)}' for k,v in keep.items())+'\n }\n}\n')
a=[x for x in sys.argv[1:] if not x.startswith('-')]
if a: open(a[0],'w',encoding='utf8').write('# Сценарій «Попіл і Присяга»\n\nКлюч біля репліки: назва звукового файлу `game/assets/voice/<ключ>.ogg` (для чоловічого роду, де слова різняться, `<ключ>.m.ogg`). `{а~б}`: жіночий і чоловічий рід. ГЕРОЙ: обрана героїня чи герой.\n'+'\n'.join(script)+'\n')
from collections import Counter
print({k:len(out[k]['steps']) for k in ORDER if k in out},'фінал',{k:len(v['steps']) for k,v in out['finale'].items()},'останнє',len(out['last'].get('steps',[])))
print('завдань',Counter(q['land'] for q in out['side']),'записок',{k:len(v) for k,v in out['notes'].items()},'боїв',len(battles))
print('реплік у сценарії',sum(s.count('\n- `') for s in script),'знаків',sum(len(t) for t in every(out)))
for q in sorted(set(warn)): print(' !',q)
