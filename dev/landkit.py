"""Креслярня земель: з короткого опису робить rust/data/lands/<id>.json. Усе випадкове має стале зерно.
Земля = головна дорога через зали + кишені обабіч + стіни довкола. Ворогів, скрині, торби й решту розкладає сам,
перевіряючи, щоб нічого не стояло на дорозі, у стіні чи одне на одному. Самі землі описано в dev/lands.py."""
import json, math, random, os
R = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
AUTO = -999.0

def lerp(a, b, t): return a + (b - a) * t
def bend(l):
    """Та сама крива, що й у rust/src/wild.rs: точки x, z, висота, півширина через ~4 м."""
    out = []; at = lambda i: l[max(0, min(len(l) - 1, i))]
    for i in range(len(l) - 1):
        p0, p1, p2, p3 = at(i - 1), at(i), at(i + 1), at(i + 2)
        n = max(1, math.ceil(math.dist(p1[:2], p2[:2]) / 4))
        for k in range(n):
            t = k / n; q = []
            for e in range(4):
                if e > 1: q.append(lerp(p1[e], p2[e], t)); continue
                m1, m2 = (p2[e] - p0[e]) * .5, (p3[e] - p1[e]) * .5
                q.append((2*t**3 - 3*t*t + 1) * p1[e] + (t**3 - 2*t*t + t) * m1 + (3*t*t - 2*t**3) * p2[e] + (t**3 - t*t) * m2)
            out.append(q)
    out.append(list(l[-1])); return out
def seg_dist(x, z, a, b):
    dx, dz = b[0] - a[0], b[1] - a[1]; l2 = dx*dx + dz*dz or 1e-6
    t = max(0, min(1, ((x - a[0]) * dx + (z - a[1]) * dz) / l2))
    return math.hypot(x - a[0] - dx * t, z - a[1] - dz * t), t
def heading(dx, dz): return math.degrees(math.atan2(-dx, -dz))

class Land:
    def __init__(s, id, title, kin, base, walls, n, liquid='', cycle=True, music='map1', town=None):
        s.id, s.n = id, n; s.rng = random.Random('земля ' + id)
        s.d = dict(title=title, town=None, riding=True, music=music, cycle=cycle, stone_base=600 + 100 * n, pref='z_' + id + '_',
                   sites=[], stones=[], finds=[], boxes=[], flats=[], roads=[], lakes=[], zones=[], pois=[], camps=[])
        s.w = dict(base=base, kin=kin, walls=walls, size=384, liquid=liquid, water=-0.15 if liquid else None, path=[], lanes=[], halls=[], outs=[], cuts=[], mounds=[], decks=[], spots={}, decor=[], scatter=[], lamps=[])
        s.town = town; s.names = {}; s.curves = []; s.busy = []; s.main = []; s.mids = []; s.shut = []; s.doors = []
    # --- рельєф
    def lane(s, pts, hw=10.0, main=False, road=True):
        """Дорога: точки (x, z, висота[, півширина])."""
        l = [[float(p[0]), float(p[1]), float(p[2]), float(p[3] if len(p) > 3 else hw)] for p in pts]
        c = bend(l); s.curves.append(c)
        s.w['lanes'].append([[round(v, 2) for v in p] for p in l])
        if main:
            s.main = c; s.w['path'] = [[p[0], p[1]] for p in l]
        if road: s.d['roads'].append([[round(p[0], 1), round(p[1], 1)] for p in l])
        return c
    def paths(s, names, ring=(), k=.5):
        """Стежки там, де земля з островів: від мосту до мосту через кожну залу; у залах `ring` ще й коло."""
        for n in names:
            x, z, y, rx, rz = s.names[n]; ends = []
            for d in s.w['decks']:
                for p in (d['a'], d['b']):
                    if math.hypot((p[0] - x) / (rx + 7), (p[2] - z) / (rz + 7)) < 1.05 and s.gap(p[0], p[2]) < 6: ends.append((p[0], p[2]))
            if n in ring: s.d['roads'].append([[round(x + math.cos(a * math.pi / 8) * rx * k, 1), round(z + math.sin(a * math.pi / 8) * rz * k, 1)] for a in range(17)])
            for p in ends:
                e = (x, z)
                if n in ring:
                    a = math.atan2((p[1] - z) / rz, (p[0] - x) / rx); e = (x + math.cos(a) * rx * k, z + math.sin(a) * rz * k)
                m = ((p[0] + e[0]) / 2 + (p[1] - e[1]) * .08, (p[1] + e[1]) / 2 - (p[0] - e[0]) * .08)
                s.d['roads'].append([[round(v, 1) for v in q] for q in (p, m, e)])
    def walk(s, pts):
        """Головна дорога там, де земля з островів: сама лінія, без насипу."""
        s.main = bend([[p[0], p[1], p[2] if len(p) > 2 else 0., 5.] for p in pts]); s.w['path'] = [[float(p[0]), float(p[1])] for p in pts]
    def hall(s, name, x, z, rx, rz, y, rect=0, yaw=0.0):
        s.w['halls'].append([float(x), float(z), float(rx), float(rz), float(yaw), float(y), float(rect)]); s.names[name] = (x, z, y, rx, rz); return (x, z)
    def out(s, kind, x, z, r, **k):
        s.d['zones'].append(dict(x=x, z=z, r=r, kind=kind)); s.w['outs'].append(dict(dict(x=x, z=z, r=r, soft=6, tint=[0, 0, 0, 0]), **k))
    def cut(s, pts, w, to, soft=4.0): s.w['cuts'].append(dict(p=[[float(a), float(b)] for a, b in pts], w=w, to=to, soft=soft))
    def mound(s, x, z, r, h, steep=.8): s.w['mounds'].append([x, z, r, h, steep])
    def deck(s, a, b, w=4.5, kind='wood', arc=0.0, need=None, lap=None):
        a = [a[0], a[2] if len(a) > 2 else AUTO, a[1]]; b = [b[0], b[2] if len(b) > 2 else AUTO, b[1]]
        s.w['decks'].append(dict(a=[float(v) for v in a], b=[float(v) for v in b], w=float(w), kind=kind, arc=float(arc), **(dict(need=need) if need else {}), **(dict(lap=lap) if lap else {})))
    def short(s, pts, need, hw=5.0, at=.8, kind=None):
        """Зріз між двома місцями: вузька ущелина, завалена, доки не здолано `need`. Точки (x, z, висота), завал на частці `at`."""
        c = s.lane(pts, hw, road=False); i = int(len(c) * at); a, b = c[i], c[min(i + 1, len(c) - 1)]
        s.w.setdefault('seals', []).append(dict(x=round(a[0], 1), z=round(a[1], 1), yaw=round(heading(b[0] - a[0], b[1] - a[1]), 1), w=hw, need=f'{s.id}_{need}', kind=kind or '@crag')); s.take(a[0], a[1], hw + 3)
    def near(s, x, z):
        """Найближча точка головної дороги: x, z, висота, напрям."""
        i = min(range(len(s.main) - 1), key=lambda i: math.dist(s.main[i][:2], (x, z)))
        a, b = s.main[max(0, i - 1)], s.main[min(len(s.main) - 1, i + 2)]; l = math.dist(a[:2], b[:2]) or 1
        return s.main[i][0], s.main[i][1], s.main[i][2], ((b[0] - a[0]) / l, (b[1] - a[1]) / l), i
    def bridge(s, x, z, gap, kind='wood', w=5.0, arc=0.0, to=-7.0, wide=60.0, soft=4.0, bendy=.25, lane=None):
        """Розколина впоперек дороги й міст над нею. gap — її ширина."""
        keep = s.main
        if lane is not None: s.main = lane
        px, pz, _, (dx, dz), _ = s.near(x, z); s.main = keep
        n = (-dz, dx); h = gap / 2 + soft + 1.5
        s.deck((px - dx * h, pz - dz * h), (px + dx * h, pz + dz * h), w, kind, arc)
        c = [(px + n[0] * t * wide + dx * bendy * gap * math.sin(t * 5), pz + n[1] * t * wide + dz * bendy * gap * math.sin(t * 5)) for t in (-1, -.55, -.2, 0, .2, .55, 1)]
        s.cut(c, gap / 2, to, soft); return px, pz
    # --- де вільно
    def gap(s, x, z):
        g = 90.0
        for c in s.curves:
            for a, b in zip(c, c[1:]):
                if abs(a[0] - x) > 80 or abs(a[1] - z) > 80: continue
                d, t = seg_dist(x, z, a, b); g = min(g, d - lerp(a[3], b[3], t))
        for x0, z0, rx, rz, yaw, y, rect in s.w['halls']:
            c, q = math.cos(math.radians(yaw)), math.sin(math.radians(yaw)); X, Z = x - x0, z - z0; X, Z = X * c - Z * q, X * q + Z * c
            if rect:
                dx, dz = abs(X) - rx, abs(Z) - rz; g = min(g, math.hypot(max(dx, 0), max(dz, 0)) + min(max(dx, dz), 0))
            else: g = min(g, (math.hypot(X / rx, Z / rz) - 1) * min(rx, rz))
        return g
    def floor(s, x, z):
        """Висота найближчої дороги чи зали."""
        b = (99, 0)
        for c in s.curves:
            for q in c: b = min(b, (math.dist(q[:2], (x, z)) - q[3], q[2]))
        for h in s.w['halls']: b = min(b, (math.dist(h[:2], (x, z)) - max(h[2], h[3]), h[5]))
        return b[1]
    def road(s, x, z):
        d = 99.0
        for c in ([s.main] if not s.curves else s.curves):
            for a, b in zip(c, c[1:]):
                if abs(a[0] - x) < 60 and abs(a[1] - z) < 60: d = min(d, seg_dist(x, z, a, b)[0])
        return d
    def hole(s, x, z, r=0):
        """Чи не прірва тут і чи не міст."""
        for c in s.w['cuts']:
            if any(seg_dist(x, z, a, b)[0] < c['w'] + c['soft'] + r + 1.5 for a, b in zip(c['p'], c['p'][1:])): return True
        return any(seg_dist(x, z, (d['a'][0], d['a'][2]), (d['b'][0], d['b'][2]))[0] < d['w'] / 2 + r + 1.2 for d in s.w['decks'])
    def free(s, x, z, r): return all(math.dist((x, z), q[:2]) > q[2] + r for q in s.busy)
    def take(s, x, z, r): s.busy.append((x, z, r))
    def flat(s, x, z, r, fall=3.0): s.d['flats'].append([round(x, 1), round(z, 1), r, fall, AUTO])
    # --- місця
    def gates(s, a, b):
        s.w['gate_in'], s.w['gate_out'] = list(map(float, a)), list(map(float, b))
        for p in (a, b):
            if s.gap(*p) > -7: s.doors.append(len(s.w['halls'])); s.w['halls'].append([float(p[0]), float(p[1]), 9.5, 9.5, 0., s.near(*p)[2] if s.gap(*p) > 4 else s.floor(*p), 0.])
            s.take(*p, 7); s.flat(*p, 5)
    def site(s, id, x, z, yaw=None):
        if yaw is None:
            _, _, _, (dx, dz), _ = s.near(x, z); yaw = heading(dx, dz)
        s.d['sites'].append(dict(id=id, x=round(x, 1), z=round(z, 1), yaw=round(yaw, 1))); s.take(x, z, 15.5); s.flat(x, z, 16)
    def arena(s, k, x, z, r=18.5):
        """Бій просто на дорозі: місце розширюється до кола."""
        px, pz, y, _, _ = s.near(x, z)
        if s.gap(px, pz) > -16: s.w['halls'].append([px, pz, r, r, 0., y, 0.])
        s.site(f'{s.id}_{k}', px, pz); s.mids.append((px, pz))
    def boss(s, x, z, yaw=None): s.site(s.id + '_boss', x, z, yaw); s.spot('boss', x, z, 0)
    def spot(s, k, x, z, r=2.6):
        s.w['spots'][k] = [round(x, 1), round(z, 1)]
        if r: s.take(x, z, r); s.flat(x, z, 2.5, 2)
    def poi(s, kind, x, z, name, text='', key='', yaw=None):
        if kind == 'view' and name in s.MON: s.mon(*s.MON[name], x, z)
        r = dict(hamlet=17.5, altar=8, school=7.5, shrine=6.8, well=3.4, view=3)[kind]
        if yaw is None:
            px, pz, *_ = s.near(x, z); yaw = math.degrees(math.atan2(px - x, pz - z)) if math.dist((px, pz), (x, z)) > 3 else 0
        s.d['pois'].append(dict(kind=kind, x=round(x, 1), z=round(z, 1), yaw=round(yaw), name=name, text=text, key=key))
        s.take(x, z, r); s.flat(x, z, r - 1 if r > 5 else 3)
        if kind == 'hamlet' and not s.d['town']: s.d['town'] = dict(name=name, x=x, z=z)
    def hamlet(s, k, x, z, name, who, words, body='Male_Peasant', hair='Hair_Beard', hc='0.35,0.25,0.18', tint='0.9,0.85,0.75', yaw=None):
        s.poi('hamlet', x, z, name, f'{who}|{words}', f'ham_{s.id}{k}|recruits_{s.id}|{body}|{hair}|{hc}|{tint}', yaw)
    def camp(s, x, z, yaw=None):
        if yaw is None: px, pz, *_ = s.near(x, z); yaw = math.degrees(math.atan2(px - x, pz - z))
        if s.gap(x, z) > -9: s.w['halls'].append([float(x), float(z), 12.5, 12.5, 0., s.near(x, z)[2], 0.])
        s.d['camps'].append(dict(x=round(x, 1), z=round(z, 1), yaw=round(yaw))); s.take(x, z, 8.5); s.flat(x, z, 8)
    def stone(s, x, z, name):
        if s.gap(x, z) > -2.5: s.w['halls'].append([float(x), float(z), 6., 6., 0., s.near(x, z)[2], 0.])
        s.d['stones'].append(dict(x=round(x, 1), z=round(z, 1), name=name)); s.take(x, z, 3.2); s.flat(x, z, 2.5, 2)
    # --- оздоба
    def put(s, kind, x, z, yaw=0.0, k=1.0, dy=0.0, r=None, **e):
        s.w['decor'].append(dict(dict(kind=kind, x=round(x, 1), z=round(z, 1), yaw=round(yaw, 1), s=round(k, 2), dy=dy), **e))
        if r is not None and r > 0: s.take(x, z, r)
    # назва напису → (вид, розмір, відстань від середини до напису, радіус); None замість відстані: проходять наскрізь, стоїть на дорозі
    MON = {}
    def mon(s, kind, k, front, solid, x, z):
        """Пам'ятник за написом: лицем до дороги, спиною до стіни."""
        px, pz, _, (dx, dz), _ = s.near(x, z)
        if front is None:
            s.put(kind, px, pz, math.degrees(math.atan2(-dx, -dz)), k); return
        if front == 0: s.put(kind, x, z, math.degrees(math.atan2(px - x, pz - z)), k); return
        l = math.dist((px, pz), (x, z)) or 1; ux, uz = (x - px) / l, (z - pz) / l
        # якщо позаду тісно, шукаємо бік, де ґрунту більше
        d = front * k + 3.2; best = None
        for a in range(0, 360, 12):
            c, q = math.cos(math.radians(a)), math.sin(math.radians(a)); vx, vz = ux * c - uz * q, ux * q + uz * c
            X, Z = x + vx * d, z + vz * d
            if s.road(X, Z) < solid * k + 3.5: continue
            v = max(0, s.gap(X, Z) + solid * k * .7) * 2 + (180 - abs(180 - a)) * .06 + (0 if s.free(X, Z, solid * k) else 60) + (50 if s.hole(X, Z, solid * k) else 0)
            if best is None or v < best[0]: best = (v, X, Z)
        if best is None: print('  немає місця:', kind, x, z); return
        _, X, Z = best; s.put(kind, X, Z, math.degrees(math.atan2(x - X, z - Z)), k, r=solid * k + .8); s.flat(X, Z, max(4, solid * k), 4)
    def big(s, x, z, yaw, k, r, *say):
        """Головний пам'ятник і напис поруч."""
        s.put(s.w['kin'] + '_big', x, z, yaw, k, r=r)
    def flank(s, kind, every, off, k=1.0, a=0.0, b=1.0, face=0, lane=None, both=True):
        """Речі обабіч дороги через кожні `every` метрів."""
        c = lane or s.main; run = 0.0; side = 1
        tot = sum(math.dist(p[:2], q[:2]) for p, q in zip(c, c[1:])); done = 0.0
        for p, q in zip(c, c[1:]):
            l = math.dist(p[:2], q[:2]); run += l; done += l
            if run < every or not a <= done / tot <= b: continue
            run = 0.0; dx, dz = (q[0] - p[0]) / (l or 1), (q[1] - p[1]) / (l or 1)
            for e in ((1, -1) if both else (side,)):
                x, z = q[0] - dz * off * e, q[1] + dx * off * e
                if s.gap(x, z) < -.8 and s.free(x, z, 1.4) and not s.hole(x, z, 1) and s.road(x, z) > off - 1.2:
                    s.put(kind, x, z, heading(dx, dz) + face + (0 if e > 0 else 180), k, r=1.2)
            side = -side
    def rim(s, name, kinds, n, inset=5.0, k=(1, 1), a0=0.0, r=2.0, span=360.0, face=True):
        """Речі по краю зали, обличчям до середини."""
        x0, z0, y, rx, rz = s.names[name]
        for i in range(n):
            a = math.radians(a0 + span * i / n + s.rng.uniform(-6, 6))
            x, z = x0 + math.cos(a) * (rx - inset), z0 + math.sin(a) * (rz - inset)
            if s.free(x, z, r) and s.road(x, z) > r + 2.6 and s.gap(x, z) < -1 and not s.hole(x, z, 1):
                s.put(kinds[i % len(kinds)], x, z, math.degrees(math.atan2(x0 - x, z0 - z)) if face else s.rng.uniform(0, 360), s.rng.uniform(*k), r=r)
    def strew(s, kind, n, size, band, **k): s.w['scatter'].append(dict(dict(kind=kind, n=n, s=list(size), band=list(band)), **k))
    def lamp(s, x, y, z, c, e=2.0, r=12.0): s.w['lamps'].append([x, y, z, *c, e, r])
    # --- розкладка решти
    def pockets(s, l, hw=6.0):
        """Кишені: (назва, x, z, радіус, висота, звідки x, z). Дорога туди звивиста й вужча."""
        for i, (x, z, r, y, fx, fz) in enumerate(l):
            px, pz, py, _, _ = s.near(fx, fz)
            mx, mz = (px + x) / 2, (pz + z) / 2; l_ = math.dist((px, pz), (x, z)) or 1; w = min(9, l_ * .12) * (1 if i % 2 else -1)
            s.lane([(px, pz, py, hw), (mx - (z - pz) / l_ * w, mz + (x - px) / l_ * w, (py + y) / 2, hw), (x, z, y, hw)], hw)
            s.hall(f'p{i+1}', x, z, r, r * .92, y)
    def bays(s, n, r=18.0, keep=lambda x, z: True, push=14.5):
        """Дикі загони: ніші обабіч дороги, рівномірно вздовж неї."""
        c = s.main; tot = [0.0]
        for a, b in zip(c, c[1:]): tot.append(tot[-1] + math.dist(a[:2], b[:2]))
        got = []; cand = []
        for i in range(8, len(c) - 6, 2):
            dx, dz = c[i+1][0] - c[i-1][0], c[i+1][1] - c[i-1][1]; l = math.hypot(dx, dz) or 1
            for e in (1, -1):
                for p in (push, push + 5):
                    o = c[i][3] + p; x, z = c[i][0] - dz / l * o * e, c[i][1] + dx / l * o * e
                    if max(abs(x), abs(z)) > 338 or not keep(x, z): continue
                    g = s.gap(x, z)
                    if g < push - 4 or not s.free(x, z, 17) or s.hole(x, z, 13): continue
                    cand.append((tot[i], x, z, c[i][2], heading(-dz / l * e, dx / l * e)))
        # щоразу беремо те, що найдалі від уже взятих
        while cand and len(got) < n:
            q = max(cand, key=lambda q: min([math.dist(q[1:3], g[1:3]) for g in got] + [abs(q[0] - tot[-1] * .5) + 1 if not got else 1e9]) + s.rng.random())
            if got and min(math.dist(q[1:3], g[1:3]) for g in got) < 2 * r + 5: cand.remove(q); continue
            got.append(q); cand = [p for p in cand if math.dist(p[1:3], q[1:3]) > 2 * r + 5]
        got.sort()
        for t, x, z, y, yaw in got:
            s.w['halls'].append([round(x, 1), round(z, 1), r, r, 0., y, 0.])
        k = len([q for q in s.d['sites'] if q['id'].startswith('r_')])
        for i, (t, x, z, y, yaw) in enumerate(got): s.site(f'r_{s.id}{k+i+1}', x, z, yaw)
        return len(got)
    def wilds(s, l):
        """Дикі загони там, де сказано."""
        k = len([q for q in s.d['sites'] if q['id'].startswith('r_')])
        for i, (x, z) in enumerate(l): s.site(f'r_{s.id}{k+i+1}', x, z)
    def grid(s, step=3.0, edge=-3.0):
        if getattr(s, '_g', None) and s._g[0] == len(s.w['halls']) + len(s.curves): return s._g[1]
        l = []; k = int(350 / step)
        for i in range(-k, k + 1):
            for j in range(-k, k + 1):
                x, z = i * step, j * step
                if s.gap(x, z) < edge and not s.hole(x, z, .6): l.append((x, z))
        s._g = (len(s.w['halls']) + len(s.curves), l); return l
    def fill(s, n, r, space, road=3.2, side=False, edge=-3.0):
        """n вільних точок, розкиданих якнайдалі одна від одної; side — ближче до стін."""
        l = [(x + s.rng.uniform(-1, 1), z + s.rng.uniform(-1, 1)) for x, z in s.grid()]
        l = [q for q in l if s.free(*q, r) and s.road(*q) > road and s.gap(*q) < edge and not s.hole(*q, .8)]
        if side: l.sort(key=lambda q: -s.gap(*q)); l = l[:max(60, len(l) // 2)]
        s.rng.shuffle(l); out = []; same = getattr(s, '_same', [])
        while l and len(out) < n:
            q = max(l[:900], key=lambda q: min([math.dist(q, g) for g in out] + [90.]) + .5 * min([math.dist(q, g[:2]) for g in s.busy] + [60.]))
            out.append(q); s.take(*q, r); l = [p for p in l if math.dist(p, q) > space]
        return out
    def scatter_finds(s, boxes=12, sacks=14, flags=6, gems=8, notes=4, gold=(150, 220)):
        for i, (x, z) in enumerate(s.fill(boxes, 3.0, 30, 4.4, True)):
            px, pz, *_ = s.near(x, z)
            s.d['boxes'].append(dict(key=f'n{s.id}{i}', x=round(x, 1), z=round(z, 1), yaw=round(math.degrees(math.atan2(px - x, pz - z))), gold=int(s.rng.uniform(*gold) // 10 * 10), items=[], gems=1 + (i % 3 == 0)))
        for kind, n in (('note', notes), ('gem', gems), ('flag', flags), ('sack', sacks)):
            for x, z in s.fill(n, 2.0, 24, 2.6, kind != 'sack'): s.d['finds'].append(dict(kind=kind, x=round(x, 1), z=round(z, 1)))
    def npcs(s, l):
        for i, (x, z) in enumerate(l): s.spot(f'npc{i+1}', x, z)
    # --- запис
    # у скільки разів густіше дрібне наповнення залів там, де зали найбільші й лишалися порожніми
    DENSE = dict(salt=3.0, cloud=3.4)
    def done(s):
        k = s.DENSE.get(s.id, 1)
        for q in s.w['scatter']:
            if q['band'][0] <= -20 and q['band'][1] <= -1.4: q['n'] = round(q['n'] * (min(1.5, k) if q.get('gap', 0) >= 20 else k))
        # майданчик брами лежить на висоті дороги, що до неї веде (її могли додати й після брами)
        for i in s.doors:
            h = s.w['halls'][i]; q = min((q for c in s.curves for q in c), key=lambda q: math.dist(q[:2], h[:2]), default=None)
            if q and math.dist(q[:2], h[:2]) < 14: h[5] = round(q[2], 2)
        s.spot('in', *s.near(*s.w['gate_in'])[:2], 0); i = min(4, len(s.main) - 1); s.w['spots']['in'] = [round(s.main[i][0], 1), round(s.main[i][1], 1)]
        s.spot('out', *s.main[-4][:2], 0)
        for i, (x, z) in enumerate(s.mids[:6]): s.w['spots'][f'mid{i+1}'] = [round(x, 1), round(z, 1)]
        for i in range(1, 7):
            if f'p{i}' in s.names and f'pocket{i}' not in s.w['spots']: s.w['spots'][f'pocket{i}'] = list(map(float, s.names[f'p{i}'][:2]))
        if s.d['camps'] and 'camp' not in s.w['spots']: s.w['spots']['camp'] = [s.d['camps'][0]['x'] + 4, s.d['camps'][0]['z'] + 4]
        if s.town: s.d['town'] = dict(name=s.town[0], x=float(s.town[1]), z=float(s.town[2]))
        s.w['npc_spots'] = {k[3:]: v for k, v in s.w['spots'].items() if k.startswith('npc')}
        s.d['wild'] = s.w
        t = json.dumps(s.d, ensure_ascii=False, separators=(',', ':'))
        for k in ('"sites"', '"stones"', '"finds"', '"boxes"', '"flats"', '"roads"', '"zones"', '"pois"', '"camps"', '"wild"', '"tone"', '"lanes"', '"halls"', '"outs"', '"cuts"', '"decks"', '"spots"', '"decor"', '"scatter"', '"lamps"'): t = t.replace(',' + k + ':', ',\n' + k + ':')
        open(f'{R}/rust/data/lands/{s.id}.json', 'w').write(t + '\n')
        d = s.d; c = len(d['sites']) + len(d['stones']) + len(d['finds']) + len(d['boxes']) + len(d['pois']) + len(d['camps'])
        L = sum(math.dist(a[:2], b[:2]) for a, b in zip(s.main, s.main[1:]))
        print(f"{s.id:7} місць {c:3} (бої {len(d['sites'])}, скрині {len(d['boxes'])}, знахідки {len(d['finds'])}, місця {len(d['pois'])}, камені {len(d['stones'])}) дорога {L:.0f} м, оздоби {len(s.w['decor'])}, {len(t)//1024} КБ")
    def vista(s, only=None):
        """Точки для знімків: вхід, міст, усі пам'ятники й кінець. Рядки для out/vista.json."""
        out = []; look = lambda x, z, tx, tz: round(math.atan2(-(tx - x), -(tz - z)), 2)
        i = min(6, len(s.main) - 8); a, b = s.main[i], s.main[i + 7]; out.append((a[0], a[1], look(a[0], a[1], b[0], b[1])))
        def to(tx, tz, d, face=None):
            best = None
            for r in (d, d * 1.25, d * .8):
                for g in range(0, 360, 15):
                    x, z = tx + r * math.cos(math.radians(g)), tz + r * math.sin(math.radians(g))
                    if s.gap(x, z) > -3 or s.hole(x, z, 1): continue
                    # по дорозі до цілі нічого не заступає
                    v = sum(max(0, q[2] + 1.6 - seg_dist(q[0], q[1], (x, z), (tx, tz))[0]) for q in s.busy if q[2] < 14 and math.dist(q[:2], (tx, tz)) > q[2] + 1) + s.road(x, z) * .15 + abs(r - d) * .05
                    # пам'ятник знімаємо з лиця, а не зі спини, і не з середини чужого війська
                    if face is not None: v += 7 * (1 - math.cos(math.atan2(x - tx, z - tz) - math.radians(face)))
                    v += sum(6 for q in s.d['sites'] if math.dist((q['x'], q['z']), (x, z)) < 9) + sum(max(0, 7 - math.dist((q['x'], q['z']), (x, z))) * 3 for q in s.w['decor'] if 'house' in q['kind'] or 'chapel' in q['kind'])
                    if best is None or v < best[0]: best = (v, x, z)
            if best: out.append((best[1], best[2], look(best[1], best[2], tx, tz)))
        big = [(q['x'], q['z'], q['s'], q['yaw']) for q in s.w['decor'] if any(q['kind'] == m[0] and (m[2] is None or m[2] > 3) for m in s.MON.values()) and not q.get('float')]
        for x, z, k, a in big: to(x, z, 15 + 9 * k, a)
        for d in s.w['decks'][1:2] + s.w['decks'][-3:-2]:
            m = (d['a'][0] + d['b'][0]) / 2, (d['a'][2] + d['b'][2]) / 2; to(*m, 17)
        for n, (x, z, y, rx, rz) in list(s.names.items())[1:4]: to(x, z, min(rx, rz) * .8)
        return [[s.id, round(x, 1), round(z, 1), w, f'{s.id}{i}', .42] for i, (x, z, w) in enumerate(out) if only is None or i in only]
    def plan(s, path):
        """Креслення землі для ока."""
        from PIL import Image, ImageDraw
        K = 2; im = Image.new('RGB', (768 * K // 1, 768 * K // 1), (60, 62, 66)); p = im.load()
        S = 768 * K; P = lambda x, z: ((x + 384) * K, (z + 384) * K); dr = ImageDraw.Draw(im)
        for i in range(0, 768, 4):
            for j in range(0, 768, 4):
                x, z = i - 382, j - 382; o = min(s.w['outs'], key=lambda o: math.hypot(x - o['x'], z - o['z']) / o['r']); g = s.gap(x, z)
                c = (205, 195, 170) if g < 0 else ((70, 95, 120) if 'to' in o else tuple(int(95 + 12 * (hash(o['x']) % 4)) for _ in range(3)))
                if g < 0 and s.hole(x, z, -4): c = (150, 90, 70)
                dr.rectangle([i * K, j * K, i * K + 4 * K, j * K + 4 * K], fill=c)
        for c in s.curves + [s.main]: dr.line([P(a[0], a[1]) for a in c], fill=(120, 90, 60), width=3)
        for d in s.w['decks']: dr.line([P(d['a'][0], d['a'][2]), P(d['b'][0], d['b'][2])], fill=(150, 60, 20), width=int(d['w'] * K))
        for d in s.w['decor']: x, z = P(d['x'], d['z']); dr.ellipse([x - 5, z - 5, x + 5, z + 5], outline=(40, 40, 160), width=2)
        for q in s.d['sites']:
            x, z = P(q['x'], q['z']); r = 15 * K; dr.ellipse([x - r, z - r, x + r, z + r], outline=(200, 30, 30) if not q['id'].startswith('r_') else (220, 130, 40), width=4); dr.text((x - 14, z - 6), q['id'].replace(s.id, ''), fill=(120, 0, 0))
        for k, col in (('boxes', (180, 130, 0)), ('finds', (30, 120, 60)), ('stones', (0, 110, 200)), ('camps', (160, 0, 160))):
            for q in s.d[k]: x, z = P(q['x'], q['z']); dr.rectangle([x - 5, z - 5, x + 5, z + 5], fill=col)
        for q in s.d['pois']: x, z = P(q['x'], q['z']); dr.text((x - 10, z - 5), q['kind'][:3] + ' ' + q['name'], fill=(0, 0, 90)); dr.ellipse([x - 8, z - 8, x + 8, z + 8], outline=(0, 0, 200), width=3)
        for k, q in s.w['spots'].items(): x, z = P(*q); dr.ellipse([x - 4, z - 4, x + 4, z + 4], fill=(0, 0, 0)); dr.text((x + 5, z - 5), k, fill=(0, 0, 0))
        im.resize((1000, 1000), Image.LANCZOS).save(path)
