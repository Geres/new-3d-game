"""Перебудова перших п'яти земель. Серце землі лишається рукотворним, довкола нього коридори з landkit.
Усе, що стояло на старих кілометрах (бої, оселі, скрині, завдання), переїжджає сюди з dev/old_lands.json за сталими правилами."""
import json, math, random
from collections import deque
import numpy as np
from landkit import Land, AUTO, R, bend, heading

SRC = json.load(open(R + '/dev/old_lands.json'))
S2 = 2; N = 768 // S2 + 1
_ax = np.arange(N) * S2 - 384.0
GX, GZ = np.meshgrid(_ax, _ax)
CORE = 118

class Old(Land):
    def __init__(s, id, n, kin, liquid='', heart=(-108, -120, 108, 112), base=5.0, amp=5.0, floor=1.4):
        s.src = SRC['lands'][id]
        super().__init__(id, s.src['title'], kin, id, 'rock', n, liquid)
        for k in ('title', 'town', 'riding', 'music', 'cycle', 'stone_base', 'pref'): s.d[k] = s.src[k]
        s.w['heart'] = list(map(float, heart)); s.w.pop('tone', None)
        s.base, s.amp, s.low = base, amp, floor
        p = random.Random('горби ' + id); s.ph = [p.uniform(0, 6.28) for _ in range(5)]
        s.sides = {k: dict(v, spots=[list(q) for q in v['spots']]) for k, v in SRC['side'].items() if v['land'] == id}
        s.G = np.full((N, N), 90.0); s.D = np.full((N, N), 99.0); s.P = np.full((N, N), 90.0); s._at = [0, 0, 0, 0]
        s.pois = {}; s.stones = {}; s.camps = {}; s.want = []; s.cores = []; s.loose = set()
    # --- висота, поля
    def Y(s, x, z):
        a, b, c, d, e = s.ph
        v = .55 * math.sin(x / 91 + a) * math.cos(z / 77 + b) + .3 * math.sin((x + z) / 123 + c) + .25 * math.sin((x - z) / 61 + d)
        return max(s.low, s.base + s.amp * v)
    @staticmethod
    def _seg(a, b):
        dx, dz = b[0] - a[0], b[1] - a[1]; l2 = dx * dx + dz * dz or 1e-6
        def f(X, Z):
            t = np.clip(((X - a[0]) * dx + (Z - a[1]) * dz) / l2, 0, 1)
            return np.hypot(X - a[0] - dx * t, Z - a[1] - dz * t), t
        return f
    @staticmethod
    def _win(x0, z0, x1, z1, r):
        c = lambda v: int(min(max((v + 384) // S2, 0), N - 1))
        return slice(c(z0 - r), c(z1 + r) + 2), slice(c(x0 - r), c(x1 + r) + 2)
    def sync(s):
        """Дораховує поля для нових доріг, зал, розколин і мостів."""
        for c in s.curves[s._at[0]:]:
            for a, b in zip(c, c[1:]):
                w = s._win(min(a[0], b[0]), min(a[1], b[1]), max(a[0], b[0]), max(a[1], b[1]), 70)
                d, t = s._seg(a, b)(GX[w], GZ[w]); s.G[w] = np.minimum(s.G[w], d - (a[3] + (b[3] - a[3]) * t))
                if not getattr(c, 'dry', False): s.D[w] = np.minimum(s.D[w], d)
        s._at[0] = len(s.curves)
        for x0, z0, rx, rz, yaw, y, rect in s.w['halls'][s._at[1]:]:
            r = max(rx, rz) * 1.45 + 60; w = s._win(x0, z0, x0, z0, r); X, Z = GX[w] - x0, GZ[w] - z0
            c, q = math.cos(math.radians(yaw)), math.sin(math.radians(yaw)); X, Z = X * c - Z * q, X * q + Z * c
            if rect: dx, dz = abs(X) - rx, abs(Z) - rz; g = np.hypot(np.maximum(dx, 0), np.maximum(dz, 0)) + np.minimum(np.maximum(dx, dz), 0)
            else: g = (np.hypot(X / rx, Z / rz) - 1) * min(rx, rz)
            s.G[w] = np.minimum(s.G[w], g)
        s._at[1] = len(s.w['halls'])
        for c in s.w['cuts'][s._at[2]:]:
            for a, b in zip(c['p'], c['p'][1:]):
                w = s._win(min(a[0], b[0]), min(a[1], b[1]), max(a[0], b[0]), max(a[1], b[1]), 60)
                s.P[w] = np.minimum(s.P[w], s._seg(a, b)(GX[w], GZ[w])[0] - c['w'] - c['soft'])
        s._at[2] = len(s.w['cuts'])
        for d in s.w['decks'][s._at[3]:]:
            a, b = (d['a'][0], d['a'][2]), (d['b'][0], d['b'][2]); w = s._win(min(a[0], b[0]), min(a[1], b[1]), max(a[0], b[0]), max(a[1], b[1]), 60)
            s.P[w] = np.minimum(s.P[w], s._seg(a, b)(GX[w], GZ[w])[0] - d['w'] / 2)
        s._at[3] = len(s.w['decks'])
    def _get(s, A, x, z):
        s.sync(); fx, fz = min(max((x + 384) / S2, 0), N - 1.001), min(max((z + 384) / S2, 0), N - 1.001); i, j = int(fx), int(fz); u, v = fx - i, fz - j
        return (A[j, i] * (1 - u) + A[j, i + 1] * u) * (1 - v) + (A[j + 1, i] * (1 - u) + A[j + 1, i + 1] * u) * v
    def gap(s, x, z): return float(s._get(s.G, x, z))
    def road(s, x, z): return float(s._get(s.D, x, z))
    def hole(s, x, z, r=0): return float(s._get(s.P, x, z)) < r + 1.3
    def grid(s, step=3.0, edge=-3.0):
        s.sync(); m = (s.G < edge) & (s.P > 1.9) & (np.maximum(abs(GX), abs(GZ)) < 350) & ~s.core(GX, GZ)
        return [(float(a), float(b)) for a, b in zip(GX[m], GZ[m])][::2]
    def core(s, x, z): x0, z0, x1, z1 = s.w['heart']; return (x > x0) & (x < x1) & (z > z0) & (z < z1)
    def inner(s, x, z): x0, z0, x1, z1 = s.w['heart']; return x0 <= x <= x1 and z0 <= z <= z1
    # --- дороги
    def go(s, pts, hw=10.0, main=False, road=True):
        """Дорога без висот: (x, z[, півширина[, висота]])."""
        l = [(p[0], p[1], p[3] if len(p) > 3 else s.Y(p[0], p[1]), p[2] if len(p) > 2 and p[2] else hw) for p in pts]
        return s.lane(l, hw, main, road)
    def room(s, x, z, rx, rz=None, y=None, rect=0, yaw=0.0, name=None):
        s.w['halls'].append([float(x), float(z), float(rx), float(rz or rx), float(yaw), float(s.Y(x, z) if y is None else y), float(rect)])
        if name: s.names[name] = (x, z, s.w['halls'][-1][5], rx, rz or rx)
    def river(s, pts, w=3.4, to=-2.3, soft=7.0):
        s.w['cuts'].append(dict(p=[[float(a), float(b)] for a, b in pts], w=w, to=to, soft=soft)); s.water = pts, w + soft
    def ford(s, x, z, dx, dz, kind='wood', w=5.0, arc=.8, need=None, half=None):
        """Міст через річку: середина й напрям дороги."""
        l = math.hypot(dx, dz); dx, dz = dx / l, dz / l; h = (half or s.water[1]) + 2.0
        s.room(x, z, h + 7, 9.5, max(1.9, s.low), yaw=math.degrees(math.atan2(-dz, dx)))
        s.deck((x - dx * h, z - dz * h), (x + dx * h, z + dz * h), w, kind, arc, need)
    # --- серце
    def heart(s, halls, roads, hw=8.5):
        """Рукотворна середина: зали довкола того, що там стоїть, і місце під кожну знахідку."""
        for h in halls: s.room(h[0], h[1], h[2], h[3] if len(h) > 3 else None, 4, h[4] if len(h) > 4 else 0)
        for l in roads: s.lane([(a, b, 4) for a, b in l], hw, road=False)
        ok = s.inner; src = s.src; c = []
        for q in src['sites']:
            if ok(q['x'], q['z']): s.d['sites'].append(q); c.append((q['x'], q['z'], 17.5)); s.take(q['x'], q['z'], 15.5)
        for i, p in enumerate(src['pois']):
            if ok(p['x'], p['z']): s.pois[i] = p; c.append((p['x'], p['z'], dict(school=11).get(p['kind'], 8))); s.take(p['x'], p['z'], 8)
        for i, p in enumerate(src['stones']):
            if ok(p['x'], p['z']): s.stones[i] = p; c.append((p['x'], p['z'], 7)); s.take(p['x'], p['z'], 3.4)
        for b in src['boxes']:
            if ok(b['x'], b['z']): s.d['boxes'].append(b); c.append((b['x'], b['z'], 5.5)); s.take(b['x'], b['z'], 3)
        for k, q in s.sides.items():
            for x, z in ([(q['x'], q['z'])] if not q['by'] else []) + [p for i, p in enumerate(q['spots']) if (k, i) not in s.loose]:
                if ok(x, z): c.append((x, z, 5.5)); s.take(x, z, 2.5)
        # кристал чи записка поза залами переїжджає, а не тягне за собою стежку крізь мур
        s.old_finds = [(k, x, z) for k, x, z in src['finds']]; s.kept = [ok(x, z) and s.gap(x, z) < -2.5 for _, x, z in s.old_finds]
        for x, z, r in c:
            if s.gap(x, z) > -r * .6: s.room(x, z, r, r, 4)
        s.cores = c
    def knit(s, start, hw=4.5):
        """Прив'язує до серця все, що від нього відірвалося."""
        for x, z, r in sorted(s.cores, key=lambda c: math.dist(c[:2], start)):
            seen = s.flood(start)
            if s.at(seen, x, z): continue
            m = seen & (np.maximum(abs(GX), abs(GZ)) < CORE + 12); d = np.where(m, np.hypot(GX - x, GZ - z), 1e9); j, i = np.unravel_index(np.argmin(d), d.shape)
            q = (float(GX[j, i]), float(GZ[j, i])); l = math.dist(q, (x, z)) or 1; u = ((q[0] - x) / l, (q[1] - z) / l)
            s.lane([(x, z, 4), (q[0] + u[0] * 4, q[1] + u[1] * 4, 4)], hw, road=False)
    @staticmethod
    def at(A, x, z): return bool(A[int(round((z + 384) / S2)), int(round((x + 384) / S2))])
    def flood(s, start, edge=-1.2, far=False):
        """Куди можна дійти; `far` повертає відстані."""
        s.sync(); free = (s.G < edge) & (np.maximum(abs(GX), abs(GZ)) < 358)
        P = np.full((N, N), 90.0)
        for c in s.w['cuts']:
            for a, b in zip(c['p'], c['p'][1:]): P = np.minimum(P, s._seg(a, b)(GX, GZ)[0] - c['w'] - c['soft'] * .45)
        for d in s.w['decks']: P = np.where(s._seg((d['a'][0], d['a'][2]), (d['b'][0], d['b'][2]))(GX, GZ)[0] < d['w'] / 2 + .5, 90, P)
        free &= P > 0
        for x, z, w, _ in getattr(s, 'spans', []): free |= (abs(GX - x) < w) & (abs(GZ - z) < _)
        D = np.full((N, N), -1, int); q = deque(); i, j = int(round((start[0] + 384) / S2)), int(round((start[1] + 384) / S2)); D[j, i] = 0; q.append((j, i)); free[j, i] = True
        while q:
            j, i = q.popleft()
            for a, b in ((1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (1, -1), (-1, 1), (-1, -1)):
                k, l = j + a, i + b
                if 0 <= k < N and 0 <= l < N and free[k, l] and D[k, l] < 0: D[k, l] = D[j, i] + 1; q.append((k, l))
        return D if far else D >= 0
    def way(s, a, b):
        """Найкоротший шлях між двома місцями: точки через 2 м."""
        D = s.flood(a, far=True); i, j = int(round((b[0] + 384) / S2)), int(round((b[1] + 384) / S2)); out = []
        if D[j, i] < 0: raise SystemExit(f'{s.id}: немає шляху {a} → {b}')
        while D[j, i] > 0:
            out.append((float(GX[j, i]), float(GZ[j, i])))
            j, i = min(((j + p, i + q) for p in (-1, 0, 1) for q in (-1, 0, 1) if 0 <= j + p < N and 0 <= i + q < N and D[j + p, i + q] >= 0), key=lambda k: (D[k], s.D[k]))
        return out[::-1]
    # --- переселення
    def to(s, x, z):
        """Куди приблизно з'їжджає старе місце: сторона світу та сама, ближче до середини."""
        m = max(abs(x), abs(z))
        if s.inner(x, z): return x, z
        f = (128 + max(0, m - CORE) * (342 - 128) / (440 - CORE)) / m; return x * f, z * f
    def fight(s, id, x, z, r=18.5, yaw=None):
        """Бій зі старої землі на новому місці."""
        if s.gap(x, z) > -r * .85: s.room(x, z, r, r, s.level(x, z))
        s.site(id, x, z, yaw if yaw is not None else s.look(x, z))
    def level(s, x, z):
        s.sync(); return s.floor(x, z) if s.gap(x, z) < 30 else s.Y(x, z)
    def look(s, x, z):
        """Обличчям туди, звідки приходять: до найближчої дороги."""
        c = min((q for l in s.curves for q in l), key=lambda q: abs(math.dist(q[:2], (x, z)) - 8)); return heading(x - c[0], z - c[1]) if math.dist(c[:2], (x, z)) > 1 else 0.0
    def move(s, i, x, z, yaw=None, r=None, **k):
        """Місце зі старого списку: номер зберігається, бо за ним пам'ятають дарунки."""
        p = dict(s.src['pois'][i], **k); kind = p['kind']
        near = min((q for l in s.curves for q in l), key=lambda q: math.dist(q[:2], (x, z)))
        side = dict(hamlet=21, altar=12, shrine=11, mark=13, well=8, school=12).get(kind, 0)
        if math.dist(near[:2], (x, z)) < side - 3:
            # дорога не має йти крізь хату чи вежу: місце відсувається вбік, туди, де вільніше
            best = None
            for k in range(48):
                a = k * math.pi / 24; u, v = near[0] + math.cos(a) * side, near[1] + math.sin(a) * side; w = min(s.road(u, v), side) * 2 + min(s.gap(u, v), 12) * .5 - math.dist((u, v), (x, z)) * .15 - 30 * (not s.free(u, v, 8)) - 30 * s.hole(u, v, 12) - 30 * (max(abs(u), abs(v)) > 338)
                if best is None or w > best[0]: best = (w, u, v)
            x, z = best[1:]; yaw = None if yaw is None or kind != 'mark' else yaw
        r = r or dict(hamlet=20, altar=12, shrine=11, mark=12.5, well=7, view=9, school=11)[kind]
        if s.gap(x, z) > -r * .8: s.room(x, z, r, r, s.level(x, z))
        if yaw is None: c = min((q for l in s.curves for q in l), key=lambda q: math.dist(q[:2], (x, z)) + (9 if math.dist(q[:2], (x, z)) < 4 else 0)); yaw = math.degrees(math.atan2(c[0] - x, c[1] - z))
        p.update(x=round(x, 1), z=round(z, 1), yaw=round(yaw % 360)); s.pois[i] = p; q = dict(hamlet=18.5, altar=8, shrine=6.8, well=3.4, view=3.5, school=7.5).get(kind, 9)
        s.take(x, z, q); s.flat(x, z, dict(hamlet=18, altar=8, shrine=6, mark=8, school=7).get(kind, 3))
    def rock(s, i, x, z):
        p = dict(s.src['stones'][i]);
        if s.gap(x, z) > -3 or not s.free(x, z, 2.4) or s.road(x, z) < 4: x, z = s.pick(x, z, 3.2, 4.6); s.busy.pop()
        p.update(x=round(x, 1), z=round(z, 1)); s.stones[i] = p; s.take(x, z, 3.2); s.flat(x, z, 2.5, 2)
    def tent(s, i, x, z, yaw=None):
        if yaw is None: c = min((q for l in s.curves for q in l), key=lambda q: math.dist(q[:2], (x, z)) + (9 if math.dist(q[:2], (x, z)) < 4 else 0)); yaw = math.degrees(math.atan2(c[0] - x, c[1] - z))
        if s.gap(x, z) > -10: s.room(x, z, 12.5, 12.5, s.level(x, z))
        s.camps[i] = dict(x=round(x, 1), z=round(z, 1), yaw=round(yaw)); s.take(x, z, 8.5); s.flat(x, z, 8)
    def drift(s, r=18.0, push=(13, 15.5)):
        """Решта диких загонів: ніші вздовж усіх доріг, рівномірно, кожен якнайближче до свого давнього краю."""
        done = {q['id'] for q in s.d['sites']}; left = [q for q in s.src['sites'] if q['id'] not in done]; cand = []
        for c in s.curves:
            for i in range(3, len(c) - 3, 2):
                dx, dz = c[i+1][0] - c[i-1][0], c[i+1][1] - c[i-1][1]; l = math.hypot(dx, dz) or 1
                for e in (1, -1):
                    for p in push:
                        o = c[i][3] + p; x, z = c[i][0] - dz / l * o * e, c[i][1] + dx / l * o * e
                        if max(abs(x), abs(z)) > 338 or (abs(x) < 128 and -138 < z < 130): continue
                        if s.gap(x, z) < p - 4 or not s.free(x, z, 17) or s.hole(x, z, 14): continue
                        cand.append((x, z, c[i][2], heading(-dz / l * e, dx / l * e)))
        got = []; far = [(q['x'], q['z']) for q in s.d['sites']]
        while cand and len(got) < len(left):
            q = max(cand, key=lambda q: min(math.dist(q[:2], g) for g in far) + s.rng.random()); far.append(q[:2]); got.append(q)
            cand = [p for p in cand if math.dist(p[:2], q[:2]) > 2 * r + 5]
        if len(got) < len(left): raise SystemExit(f'{s.id}: бракує місць для боїв, {len(got)} із {len(left)}')
        for q in left:
            h = s.to(q['x'], q['z']); b = min(got, key=lambda g: math.dist(g[:2], h)); got.remove(b)
            s.room(b[0], b[1], r, r, b[2]); s.site(q['id'], b[0], b[1], b[3])
    def coves(s, every=46, r=(8, 14)):
        """Затоки: коридор то ширшає, то звужується, у глибині лишається місце для знахідки."""
        side = 1
        for c in s.curves:
            if any(s.inner(q[0], q[1]) for q in (c[len(c) // 2],)): continue
            run = s.rng.uniform(0, every)
            for i in range(3, len(c) - 3):
                run += math.dist(c[i][:2], c[i-1][:2])
                if run < every: continue
                run = s.rng.uniform(-every * .3, every * .2); side = -side; q = s.rng.uniform(*r); dx, dz = c[i+1][0] - c[i-1][0], c[i+1][1] - c[i-1][1]; l = math.hypot(dx, dz) or 1; o = c[i][3] + q * .35
                x, z = c[i][0] - dz / l * o * side, c[i][1] + dx / l * o * side
                if max(abs(x), abs(z)) < 340 and not s.inner(x, z) and not s.hole(x, z, q + 5): s.room(x, z, q, q * s.rng.uniform(.75, 1.2), c[i][2] + s.rng.uniform(-.4, .9), 0, s.rng.uniform(0, 180))
    def rest(s, sacks=48, flags=48):
        """Скрині, знахідки, завдання: усе, що ще не має місця."""
        s.quests()
        left = [b for b in s.src['boxes'] if not s.inner(b['x'], b['z'])]; got = s.fill(len(left), 3.0, 34, 4.4, True)
        for b in left:
            h = s.to(b['x'], b['z']); q = min(got, key=lambda g: math.dist(g, h)); got.remove(q); c = min((p for l in s.curves for p in l), key=lambda p: math.dist(p[:2], q))
            s.d['boxes'].append(dict(b, x=round(q[0], 1), z=round(q[1], 1), yaw=round(math.degrees(math.atan2(c[0] - q[0], c[1] - q[1])))))
        s.d['boxes'].sort(key=lambda b: [q['key'] for q in s.src['boxes']].index(b['key']))
        # номер кристала чи записки пам'ятає збереження; торби й прапорці заповнюють решту номерів
        O = s.old_finds; out = {}; loose = [i for i, q in enumerate(O) if q[0] in ('gem', 'note') and not s.kept[i]]
        for i, q in enumerate(O):
            if q[0] in ('gem', 'note') and s.kept[i]: out[i] = q; s.take(q[1], q[2], 2)
        for i, q in zip(loose, s.fill(len(loose), 2.0, 40, 3.0, True)): out[i] = (O[i][0], *q)
        for k, n in (('sack', sacks), ('flag', flags)):
            own = [q for q in O if q[0] == k and s.inner(*q[1:]) and s.gap(q[1], q[2]) < -2.5]; l = [q[1:] for q in own][:n]
            for q in l: s.take(*q, 1.5)
            for q in list(l) + s.fill(n - len(l), 1.8, 26, 2.6, k == 'flag'):
                i = next(i for i in range(9999) if i not in out and not (i < len(O) and O[i][0] in ('gem', 'note'))); out[i] = (k, *q)
        m = max(out); s.d['finds'] = [dict(kind=out[i][0], x=round(out[i][1], 1), z=round(out[i][2], 1)) for i in range(m + 1)]
    def quests(s):
        """Побічні завдання: речі лягають поруч із давнім місцем, а сліди тягнуться дорогою до бою."""
        start = s.start; W = {q['id']: (q['x'], q['z']) for q in s.d['sites']}; used = []
        for k, q in s.sides.items():
            if not q['by'] and not s.inner(q['x'], q['z']):
                # людина стоїть біля своєї оселі з того ж боку
                i, p = min(((i, p) for i, p in enumerate(s.src['pois']) if p['kind'] == 'hamlet'), key=lambda t: math.dist((t[1]['x'], t[1]['z']), (q['x'], q['z'])))
                if math.dist((p['x'], p['z']), (q['x'], q['z'])) < 40: n = s.pois[i]; near = s.pick(n['x'] + q['x'] - p['x'], n['z'] + q['z'] - p['z'], 1.6, 2.0)
                else: near = s.pick(*s.to(q['x'], q['z']), 1.6, 2.4)
                q['x'], q['z'] = near
                c = min((p for l in s.curves for p in l), key=lambda p: math.dist(p[:2], near)); q['yaw'] = round(math.degrees(math.atan2(c[0] - near[0], c[1] - near[1])) % 360)
            out = [i for i, p in enumerate(q['spots']) if not s.inner(*p) or (k, i) in s.loose]
            if not out: continue
            if q['battle'] and q['battle'] in W and (q['trail'] or k.startswith('e_')):
                i0 = out[0]; a = q['spots'][i0 - 1] if i0 else ((q['x'], q['z']) if not (q['by'] or q['hunt']) else start); b = W[q['battle']]; w = s.way(tuple(a), b); w = [p for p in w if math.dist(p, b) > 19] or w
                l = [p for p in w if not s.inner(*p)] or w; l = l if len(l) > 24 else w
                for n, i in enumerate(out): p = l[min(len(l) - 1, int(len(l) * (n + (1 if len(out) < 3 else .7)) / (len(out) + (1 if len(out) < 3 else .4))))]; q['spots'][i] = list(s.pick(p[0], p[1], 1.5, 0))
            else:
                for i in out: h = s.to(*q['spots'][i]); q['spots'][i] = list(s.pick(h[0], h[1], 2.0, 3.2, 14))
    def pick(s, x, z, r, road=0, apart=0):
        """Найближче вільне місце всередині коридору."""
        l = getattr(s, '_pick', []);
        for k in range(26000):
            a, d = k * 2.399, .55 * math.sqrt(k); u, v = x + d * math.cos(a), z + d * math.sin(a)
            if max(abs(u), abs(v)) < 345 and s.gap(u, v) < -3 and not s.hole(u, v, 1.2) and s.free(u, v, r) and s.road(u, v) >= road and all(math.dist(p, (u, v)) > apart for p in l):
                s.take(u, v, r + .8); s._pick = l + [(u, v)]; return round(u, 1), round(v, 1)
        raise SystemExit(f'{s.id}: ніде поставити біля {x:.0f},{z:.0f}')
    def causeway(s, c, long=26, every=2):
        """Гать: прямий дощатий настил на вузьких прямих шматках дороги, край якої у воді."""
        i = 4
        while i < len(c) - 12:
            j = i + int(long / 4); a, b = c[i], c[j]; m = c[(i + j) // 2]
            bent = max(math.dist(s._mid(a, b, k / (j - i)), c[i + k][:2]) for k in range(j - i + 1))
            if bent < 1.0 and all(s.free(q[0], q[1], 3.5) for q in c[i:j + 1]) and not s.inner(m[0], m[1]): s.deck(a[:2], b[:2], 4.2, 'wood'); i = j + 14 * every
            else: i += 2
    @staticmethod
    def _mid(a, b, t): return a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t
    # --- стіни
    def zone(s, kind, x, z, r, up=9, look=None, **k):
        """Край довкола доріг. Барва ґрунту береться та сама, що й у terrain.rs."""
        s.out(kind, x, z, r, **dict(dict(up=up, soft=6.5, rough=3.5, peak=14, step=0, floor=.5, tint=look or LOOK.get(kind, [0, 0, 0, 0])), **k))
    def wood(s, kind, names, size, tint, n, far=230, **k):
        """Ліс краю: густо по стінах, зрідка в самому коридорі."""
        for i, m in enumerate(names):
            m = m if m[0] == '@' or '/' in m else 'nature/' + m; t = dict(tint=tint) if tint else {}
            s.strew(m, max(1, n // len(names)), size, (.8, 34), zones=[kind] if kind else [], far=far, flat=.45, **t, **k)
    def done(s, sides=None):
        n = len(s.src['pois']); miss = [(i, p['kind'], p['name']) for i, p in enumerate(s.src['pois']) if i not in s.pois]
        for i in [i for i, _, _ in miss]:
            p = s.src['pois'][i]; h = s.to(p['x'], p['z'])
            if p['kind'] == 'well': q = s.pick(h[0], h[1], 4, 4.6); s.busy.pop(); s.move(i, *q, yaw=0, r=7)
            else: raise SystemExit(f'{s.id}: без місця {miss}')
        s.d['pois'] = [s.pois[i] for i in range(n)] + s.d['pois']
        for i, p in enumerate(s.src['stones']):
            if i not in s.stones: raise SystemExit(f'{s.id}: камінь {i} {p["name"]} без місця')
        s.d['stones'] = [s.stones[i] for i in range(len(s.src['stones']))] + s.d['stones']
        s.d['camps'] = [s.camps[i] for i in range(len(s.src['camps']))]
        if len(s.d['sites']) != len(s.src['sites']): raise SystemExit(f'{s.id}: боїв {len(s.d["sites"])} із {len(s.src["sites"])}')
        s.d['sites'].sort(key=lambda q: [p['id'] for p in s.src['sites']].index(q['id']))
        # знахідки не стоять на чужому місці, усе досяжне від початку
        seen = s.flood(s.start); bad = []
        for k in ('sites', 'pois', 'stones', 'boxes', 'camps', 'finds'):
            for q in s.d[k]:
                if not any(s.at(seen, q['x'] + a, q['z'] + b) for a in (-2, 0, 2) for b in (-2, 0, 2)): bad.append((k, q.get('id') or q.get('key') or q.get('name') or q.get('kind'), q['x'], q['z']))
        for k, q in s.sides.items():
            for p in ([] if q['by'] else [(q['x'], q['z'])]) + q['spots']:
                if not any(s.at(seen, p[0] + a, p[1] + b) for a in (-2, 0, 2) for b in (-2, 0, 2)): bad.append(('завдання', k, *p))
        for k in ('gate_in', 'gate_out'):
            if not s.at(seen, *s.w[k]): bad.append((k, *s.w[k]))
        if bad: print(f'  {s.id}: НЕДОСЯЖНО', bad)
        s.w['spots'].setdefault('in', s.w['gate_in']); s.w['spots'].setdefault('out', s.w['gate_out'])
        # головна дорога: від брами до брами крізь серце
        w = (s.way(tuple(s.w['gate_in']), s.start) if math.dist(s.start, s.w['gate_in']) > 5 else []) + s.way(s.start, tuple(s.w['gate_out'])); w = [w[0]] + w[7:-6:9] + [tuple(s.w['gate_out'])]
        s.main = [[x, z, 0., 8.] for x, z in w]; s.w['path'] = [[round(x, 1), round(z, 1)] for x, z in w]
        super().done(); return s.sides

# барви з terrain.rs::look: щоб нові стіни й трава були тих самих країв
LOOK = dict(autumn=[.34, .2, .06, .62], pine=[.1, .14, .06, .5], taiga=[.1, .14, .06, .5], flowers=[.24, .34, .1, .45], burnt=[.1, .09, .09, .85], stones=[.32, .3, .27, .75], lake=[.16, .26, .09, .4], birch=[.3, .34, .1, .5],
    meadow=[.32, .3, .12, .45], quarter=[.2, .2, .22, .6], orchard=[.13, .2, .09, .5], dead=[.17, .15, .13, .7], ice=[.36, .56, .7, .55], spring=[.2, .27, .12, .92], shroom=[.17, .12, .2, .6], reeds=[.22, .22, .07, .5], dunes=[.5, .36, .17, .35],
    salt=[.72, .7, .66, .85], oasis=[.16, .25, .07, .85], glass=[.13, .2, .2, .75], moss=[.08, .18, .05, .7])

def write_sides(all_):
    """Нові координати завдань у world.json: міняються лише числа, решта рядка лишається як була."""
    import re
    p = R + '/rust/data/world.json'; l = open(p).read().split('\n')
    f = lambda v: json.dumps(round(float(v), 1))
    for i, t in enumerate(l):
        m = re.match(r'\s*\{"id": "(\w+)", ', t)
        if not m or m[1] not in all_ or '"spots"' not in t: continue
        q = all_[m[1]]; d = json.loads(t.rstrip().rstrip(','))
        if d.get('land') != q['land']: raise SystemExit(m[1])
        a, b = t.split('"spots": [', 1) if '"spots": [' in t else (t, None)
        if not q['by']:
            a = re.sub(r'"x": [-\d.]+', f'"x": {f(q["x"])}', a, count=1); a = re.sub(r'"z": [-\d.]+', f'"z": {f(q["z"])}', a, count=1); a = re.sub(r'"yaw": [-\d.]+', f'"yaw": {f(q["yaw"])}', a, count=1)
        if b is not None:
            for x, z in q['spots']:
                b = re.sub(r'"x": [-\d.]+, "z": [-\d.]+', f'"X": {f(x)}, "Z": {f(z)}', b, count=1)
            b = b.replace('"X":', '"x":').replace('"Z":', '"z":'); t = a + '"spots": [' + b
        else: t = a
        e = json.loads(t.rstrip().rstrip(','))
        if len(e.get('spots', [])) != len(q['spots']) or any([s['x'], s['z']] != [round(float(a), 1), round(float(b), 1)] for s, (a, b) in zip(e.get('spots', []), q['spots'])): raise SystemExit(f'не вдалося оновити {m[1]}')
        l[i] = t
    open(p, 'w').write('\n'.join(l))
