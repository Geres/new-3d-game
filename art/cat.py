"""Лісовий кіт Кеп: модель, смугасте хутро, кістяк і рухи. Записує game/assets/animals/Cat.glb.
Форма складається з округлих частин, що плавно зливаються; кольори рахуються для кожної точки."""
import sys, json, struct, numpy as np
from skimage.measure import marching_cubes
V = lambda *a: np.array(a, float)
BONES = [('hip', None, (0, .225, -.13)), ('chest', 'hip', (0, .225, .02)), ('neck', 'chest', (0, .255, .15)), ('head', 'neck', (0, .315, .21)),
         ('t1', 'hip', (0, .255, -.20)), ('t2', 't1', (0, .275, -.25)), ('t3', 't2', (0, .325, -.29)), ('t4', 't3', (0, .385, -.298)), ('t5', 't4', (0, .44, -.275))]
for s, x in (('L', 1), ('R', -1)):
    BONES += [('f1' + s, 'chest', (x * .045, .20, .12)), ('f2' + s, 'f1' + s, (x * .043, .13, .112)), ('f3' + s, 'f2' + s, (x * .04, .045, .125)),
              ('h1' + s, 'hip', (x * .045, .21, -.13)), ('h2' + s, 'h1' + s, (x * .052, .135, -.09)), ('h3' + s, 'h2' + s, (x * .048, .075, -.165)), ('h4' + s, 'h3' + s, (x * .046, .022, -.145))]
NAME = [b[0] for b in BONES]; POS = {b[0]: V(*b[2]) for b in BONES}
P = []  # частини: кістка, a, ra, b, rb, розтяг
def cap(bone, a, ra, b=None, rb=None, sq=(1, 1, 1), k=.022): P.append((bone, V(*a), ra, V(*(b or a)), rb or ra, V(*sq), k))
cap('chest', (0, .212, .115), .072, (0, .212, 0), .077, (.92, 1, 1), .03)
cap('hip', (0, .214, 0), .077, (0, .222, -.135), .073, (.95, 1, 1), .03)
cap('hip', (0, .185, -.05), .066, (0, .19, .03), .064, k=.03)
cap('neck', (0, .245, .15), .055, (0, .30, .20), .047, k=.03)
cap('head', (0, .336, .232), .050, sq=(1.12, .95, 1), k=.02)
cap('neck', (0, .235, .165), .043, (0, .285, .215), .036, k=.03)
for s in (1, -1):
    L = 'L' if s > 0 else 'R'
    cap('head', (s * .026, .319, .245), .030, k=.018)
    cap('head', (s * .0105, .312, .283), .0155, k=.008)
    cap('f1' + L, (s * .043, .205, .118), .042, (s * .043, .13, .112), .027, k=.026)
    cap('f2' + L, (s * .043, .13, .112), .026, (s * .04, .045, .125), .018, k=.014)
    cap('f3' + L, (s * .04, .022, .128), .020, (s * .04, .018, .15), .0205, k=.012)
    cap('h1' + L, (s * .043, .205, -.125), .058, (s * .05, .14, -.09), .038, k=.03)
    cap('h2' + L, (s * .05, .137, -.095), .034, (s * .047, .075, -.163), .0185, k=.016)
    cap('h3' + L, (s * .047, .075, -.163), .0185, (s * .046, .024, -.145), .017, k=.012)
    cap('h4' + L, (s * .046, .019, -.14), .0185, (s * .046, .018, -.108), .020, k=.012)
cap('head', (0, .299, .275), .0145, k=.010)
cap('head', (0, .345, .262), .015, (0, .325, .291), .0095, k=.014)
TAIL = [(0, .252, -.19), (0, .262, -.222), (0, .29, -.268), (0, .335, -.293), (0, .385, -.298), (0, .43, -.28), (0, .463, -.245), (0, .473, -.215)]
TR = [.024, .023, .024, .026, .0275, .0275, .025, .019]; TB = ['t1', 't1', 't2', 't3', 't4', 't5', 't5']
for i in range(7): cap(TB[i], TAIL[i], TR[i], TAIL[i + 1], TR[i + 1], k=.012)

def seg(X, a, b, ra, rb, sq):
    q = (X - a) / sq; ab = (b - a) / sq; L = ab @ ab
    t = np.clip(q @ ab / L, 0, 1) if L > 0 else np.zeros(len(X))
    return np.linalg.norm(q - t[:, None] * ab, axis=1) - (ra + (rb - ra) * t)
def ear(X, s):
    # пласке трикутне вухо з заглибиною спереду
    q = X - V(s * .036, .366, .222); up = V(s * .20, 1, -.02); up /= np.linalg.norm(up); side = np.cross(up, V(-s * .25, 0, 1)); side /= np.linalg.norm(side); f = np.cross(side, up)
    h, u, w = q @ up, q @ side, q @ f
    r = np.clip(.026 * (1 - h / .058), 0, .03)
    out = np.maximum(np.maximum(np.hypot(u, w * 1.7) - r, -h - .012), h - .056) * .8
    inn = np.hypot(u, (w - .013) * 1.5) - r * .72
    return np.maximum(out, -inn * .8 * (h > .004) - 1 * (h <= .004))
def field(X):
    d = None
    for bone, a, ra, b, rb, sq, k in P:
        e = seg(X, a, b, ra, rb, sq)
        if d is None: d = e; continue
        h = np.clip(.5 + .5 * (d - e) / k, 0, 1); d = d + (e - d) * h - k * h * (1 - h)
    for s in (1, -1):
        e = ear(X, s); k = .006; h = np.clip(.5 + .5 * (d - e) / k, 0, 1); d = d + (e - d) * h - k * h * (1 - h)
    return d
H = .0058
lo, hi = V(-.115, -.012, -.345), V(.115, .505, .325); n = ((hi - lo) / H).astype(int) + 1
G = np.stack(np.meshgrid(*[lo[i] + H * np.arange(n[i]) for i in range(3)], indexing='ij'), -1).reshape(-1, 3)
D = np.concatenate([field(c) for c in np.array_split(G, 40)]).reshape(n)
v, f, _, _ = marching_cubes(D, 0, spacing=(H,) * 3); v = v + lo
def grad(X, e=.0012): return np.stack([field(X + V(*(e * (np.arange(3) == i)))) - field(X - V(*(e * (np.arange(3) == i)))) for i in range(3)], -1)
v -= (g := grad(v)) / np.maximum(np.linalg.norm(g, axis=1, keepdims=True), 1e-9) * field(v)[:, None] * .7
nr = grad(v); nr /= np.linalg.norm(nr, axis=1, keepdims=True)
a, b, c = v[f[:, 0]], v[f[:, 1]], v[f[:, 2]]
if ((np.cross(b - a, c - a) * nr[f[:, 0]]).sum(1) < 0).mean() > .5: f = f[:, ::-1]

# ---------- ваги кісток ----------
W = np.zeros((len(v), len(BONES)))
for bone, pa, ra, pb, rb, sq, k in P:
    e = np.maximum(seg(v, pa, pb, ra, rb, sq), 0); i = NAME.index(bone); W[:, i] = np.maximum(W[:, i], np.exp(-e / .009))
hd = (v[:, 1] > .355) & (v[:, 2] > .1); W[hd] = 0; W[hd, NAME.index('head')] = 1
# ліва лапа не тягне праву
for i, q in enumerate(NAME):
    if q[-1] in 'LR' and q[0] in 'fh': W[(v[:, 0] * (1 if q[-1] == 'L' else -1)) < -.004, i] = 0
J = np.argsort(-W, axis=1)[:, :4]; w4 = np.take_along_axis(W, J, 1); w4[w4 < .05 * w4[:, :1]] = 0; w4 /= w4.sum(1, keepdims=True)

# ---------- забарвлення ----------
rng = np.random.default_rng(7); T = rng.random((32, 32, 32))
def noise(p):
    i = np.floor(p).astype(int); t = p - i; t = t * t * (3 - 2 * t); r = 0
    for dx in (0, 1):
        for dy in (0, 1):
            for dz in (0, 1):
                r = r + T[(i[:, 0] + dx) % 32, (i[:, 1] + dy) % 32, (i[:, 2] + dz) % 32] * np.abs(1 - dx - t[:, 0]) * np.abs(1 - dy - t[:, 1]) * np.abs(1 - dz - t[:, 2])
    return r
ss = lambda a, b, x: (lambda t: t * t * (3 - 2 * t))(np.clip((x - a) / (b - a), 0, 1))
x, y, z = v.T; ax = np.abs(x); nz = noise(v * 60 + 9); n2 = noise(v * 25 + 3)
mix = lambda a, b, t: a + (np.asarray(b) - a) * np.clip(t, 0, 1)[:, None]
BLACK = V(.055, .047, .04)
C = np.tile(V(.375, .335, .275), (len(v), 1)); C = mix(C, V(.29, .265, .225), n2)
part = np.array([P[k][0] for k in np.argmin(np.stack([seg(v, q[1], q[3], q[2], q[4], q[5]) for q in P]), 0)])
ist = np.char.startswith(part, 't'); ish = (part == 'head'); leg = np.isin(np.array([p[:2] for p in part]), ['f1', 'f2', 'f3', 'h1', 'h2', 'h3', 'h4'])
body = ~ist & ~ish
C = mix(C, V(.54, .45, .335), ss(.19, .135, y) * body * ss(.5, -.6, nr[:, 1]) * .8)          # тепле черево
back = ss(.255, .30, y + (nz - .5) * .02) * ss(.05, .02, ax) * ss(.21, .16, z)
st = np.sin(z * 2 * np.pi / .031 + (n2 - .5) * 3.2 + (y - .2) * 9)
C = mix(C, BLACK, ss(-.15, .4, st + (nz - .5) * .5) * (body & ~(leg & (y < .15))) * ss(.13, .19, y) * .88)
rl = np.sin(y * 2 * np.pi / .030 + z * 14 + (n2 - .5) * 1.5)
C = mix(C, BLACK, ss(.1, .55, rl) * (leg & (y < .165)) * ss(.02, .045, y) * .85)
C = mix(C, BLACK, back * body * .93)
C = mix(C, BLACK, ss(.045, .02, y) * ss(-.10, -.135, z) * .8)                               # темні п'яти
# хвіст: кільця й чорний кінчик
seglen = np.cumsum([0] + [np.linalg.norm(V(*TAIL[i + 1]) - V(*TAIL[i])) for i in range(7)]); t = np.zeros(len(v)); best = np.full(len(v), 9.)
for i in range(7):
    a, b = V(*TAIL[i]), V(*TAIL[i + 1]); u = np.clip((v - a) @ (b - a) / ((b - a) @ (b - a)), 0, 1); d = np.linalg.norm(v - a - u[:, None] * (b - a), axis=1); m = d < best
    best[m] = d[m]; t[m] = (seglen[i] + u * (seglen[i + 1] - seglen[i]))[m]
t /= seglen[-1]
C = mix(C, BLACK, ist * np.maximum(ss(.0, .5, np.sin(t * 2 * np.pi * 6.2 + (nz - .5))) * .85, ss(.76, .82, t)))
# мордочка: «М» на лобі, смуги від очей, світлі подушечки
top = ss(.352, .362, y) * ss(.285, .272, z)
C = mix(C, BLACK, ish * top * ss(.25, .7, np.cos(x * 2 * np.pi / .0165)) * .85)
ch = ss(.0045, .0015, np.abs(y - (.336 - (ax - .035) * .25))) * ss(.036, .042, ax) + ss(.0045, .0015, np.abs(y - (.319 - (ax - .03) * .1))) * ss(.036, .043, ax)
C = mix(C, BLACK, ish * ch * .85)
C = mix(C, V(.80, .74, .63), ish * ss(.321, .312, y) * ss(.268, .28, z))
eye = np.hypot(ax - .0235, (y - .3405) * 1.15); C = mix(C, V(.72, .63, .48), ish * ss(.0165, .012, eye) * ss(.255, .265, z)); C = mix(C, BLACK, ish * ss(.0128, .0112, eye) * ss(.255, .262, z))
er = ss(.372, .382, y) * (z > .15) * (z < .3); inner = er * ss(.2, .7, nr[:, 2]); C = mix(C, V(.17, .14, .11), er * (1 - inner) * .75); C = mix(C, V(.62, .47, .40), inner * .8)
C *= (.86 + .28 * nz)[:, None]
lin = lambda c: np.where(np.asarray(c) <= .04045, np.asarray(c) / 12.92, ((np.asarray(c) + .055) / 1.055) ** 2.4)
# довжина хутра: на мордочці, вухах і лапах коротке, на хвості й грудях довге
FUR = np.where(ish, .30, 1.) * np.where(leg & (y < .16), .55, 1.) * np.where(ist, 1.25, 1.)
FUR = np.where(ish, FUR + .5 * ss(.24, .20, z), FUR); FUR = FUR * (1 - er * .75) * (1 - ish * ss(.265, .285, z) * .7) * (1 - ish * ss(.024, .016, eye) * ss(.245, .255, z) * .95)
COL = np.c_[lin(np.clip(C, 0, 1)), np.clip(FUR / 1.25, 0, 1)]

# ---------- очі, ніс, вуса ----------
def ball(c, r, nu=14, nv=10):
    U, Q = np.meshgrid(np.linspace(0, 2 * np.pi, nu + 1), np.linspace(0, np.pi, nv + 1)); q = np.stack([np.sin(Q) * np.cos(U), np.cos(Q), np.sin(Q) * np.sin(U)], -1).reshape(-1, 3)
    F = [];
    for i in range(nv):
        for j in range(nu): a = i * (nu + 1) + j; F += [(a, a + 1, a + nu + 1), (a + 1, a + nu + 2, a + nu + 1)]
    m = q / V(*r); return q * V(*r) + V(*c), m / np.linalg.norm(m, axis=1, keepdims=True), np.array(F)
def join(l):
    o = 0; A = []; B = []; F = []
    for q, m, g in l: A.append(q); B.append(m); F.append(g + o); o += len(q)
    return np.concatenate(A), np.concatenate(B), np.concatenate(F)
def hair(a, b):
    a, b = V(*a), V(*b); m = (a + b) / 2 + V(0, .004, 0); q = []; F = []
    for i, (p, r) in enumerate(((a, .0007), (m, .00055), (b, .0001))): q += [p + V(0, r, 0), p - V(0, r, 0)]
    for i in (0, 2): F += [(i, i + 1, i + 2), (i + 1, i + 3, i + 2), (i, i + 2, i + 1), (i + 1, i + 2, i + 3)]
    return np.array(q), np.tile(V(0, 0, 1), (6, 1)), np.array(F)
E1 = join([ball((s * .0238, .3405, .2728), (.0122, .0110, .0092)) for s in (1, -1)])
E2 = join([ball((s * .0246, .3405, .2796), (.0032, .0080, .0034)) for s in (1, -1)])
NO = join([ball((0, .3215, .3005), (.0068, .0046, .0045))])
WH = join([hair((s * .015, .311 + k * .004, .291), (s * (.075 - abs(k) * .006), .306 + k * .016, .272)) for s in (1, -1) for k in (-1, 0, 1)])

# ---------- рухи ----------
def qx(a): return np.array([np.sin(a / 2), 0, 0, np.cos(a / 2)])
def qy(a): return np.array([0, np.sin(a / 2), 0, np.cos(a / 2)])
def qz(a): return np.array([0, 0, np.sin(a / 2), np.cos(a / 2)])
def mul(a, b): (x1, y1, z1, w1), (x2, y2, z2, w2) = a, b; return np.array([w1 * x2 + x1 * w2 + y1 * z2 - z1 * y2, w1 * y2 - x1 * z2 + y1 * w2 + z1 * x2, w1 * z2 + x1 * y2 - y1 * x2 + z1 * w2, w1 * w2 - x1 * x2 - y1 * y2 - z1 * z2])
sin, pi = np.sin, np.pi
def tail(R, p, amp, lift=0.):
    for i in range(1, 6): R[f't{i}'] = mul(qz(amp * sin(p - i * .7)), qx(lift * (1 if i < 3 else -.4)))
def idle(t):
    R = {}; p = 2 * pi * t; tail(R, p * 2, .11); R['head'] = mul(qy(.35 * sin(p) ** 3), qx(.05 * sin(2 * p))); R['neck'] = qx(.03 * sin(p * 2)); return R, V(0, .0015 * sin(p * 3), 0)
def leg_(p, stance, fwd, back, fold):
    """Кут лапи вперед і згин: поки лапа на землі, вона відходить назад, у повітрі складається й летить уперед."""
    p %= 1
    if p < stance: q = p / stance; return fwd + (-back - fwd) * q, 0., q
    q = (p - stance) / (1 - stance); e = q * q * (3 - 2 * q); return -back + (fwd + back) * e, fold * sin(pi * q ** .8), 1 - q
def gait(t, stance, fwd, back, fold, ph, arch, bob, tl):
    # rot x: плюс відводить лапу назад, мінус виносить уперед
    R = {}; a = -np.cos(2 * pi * t); fl = arch * (.45 + a) if arch > .1 else arch * sin(4 * pi * t)
    hip = -fl * .45; R['hip'] = qx(hip); R['chest'] = qx(fl); R['neck'] = qx(-(hip + fl) * .75); R['head'] = qx(-(hip + fl) * .25)
    for L in 'LR':
        th, b, q = leg_(t + ph['f' + L], stance, fwd, back, fold)
        R['f1' + L] = qx(-th - (hip + fl) - b * .25); R['f2' + L] = qx(b * 1.15); R['f3' + L] = qx(b * .55 - .15 * (1 - q) * (b == 0))
        th, b, q = leg_(t + ph['h' + L], stance, fwd, back, fold)
        push = max(0, -th / max(back, .01)) * (.35 if arch > .1 else .12)
        R['h1' + L] = qx(-th - hip - b * .35); R['h2' + L] = qx(b * .95 - push); R['h3' + L] = qx(-b * .85 + push * 1.1); R['h4' + L] = qx(b * .5)
    for i in range(1, 6): R[f't{i}'] = mul(qz((.05 if arch > .1 else .09) * sin(2 * pi * t - i * .7)), qx(tl * (1.2 if i < 4 else .5) + .07 * sin(2 * pi * t - i * .6) * (arch > .1)))
    return R, V(0, bob * np.cos(4 * pi * t) - bob * .4, 0)
walk = lambda t: gait(t, .60, .42, .42, .62, dict(hL=0, fL=.75, hR=.5, fR=.25), .02, .002, -.03)
run = lambda t: gait(t, .36, .95, .80, 1.25, dict(fL=.04, fR=.96, hL=.54, hR=.47), .30, .012, -.24)
def hit(t):
    R = {}; e = lambda a, b: np.clip((t - a) / (b - a), 0, 1); s = lambda q: q * q * (3 - 2 * q)
    up = s(e(0, .3)) * (1 - s(e(.72, 1))); sw = s(e(.3, .45)) * (1 - s(e(.72, 1)))
    R['hip'] = qx(-.30 * up); R['chest'] = qx(-.22 * up + .28 * sw); R['neck'] = qx(.25 * up); R['head'] = qx(.2 * up)
    R['f1L'] = mul(qx(-1.5 * up + .9 * sw), qz(-.35 * sw)); R['f2L'] = qx(-.9 * up + .9 * sw); R['f3L'] = qx(.6 * up - .8 * sw); R['f1R'] = qx(-.75 * up + .5 * sw); R['f2R'] = qx(-.6 * up + .5 * sw)
    for L in 'LR': R['h1' + L] = qx(.30 * up)
    tail(R, t * 9, .18, -.2 * up); return R, V(0, .012 * up, .05 * sw)
ANIM = [('Idle', 5.0, 60, idle), ('Walk', .85, 24, walk), ('Gallop', .5, 24, run), ('Attack', .85, 26, hit)]

# ---------- запис ----------
bin_ = bytearray(); acc = []; bv = []
def put(a, typ, ct, target=None, mm=False):
    while len(bin_) % 4: bin_.append(0)
    a = np.ascontiguousarray(a); d = dict(buffer=0, byteOffset=len(bin_), byteLength=a.nbytes)
    if target: d['target'] = target
    bin_.extend(a.tobytes()); bv.append(d); q = dict(bufferView=len(bv) - 1, componentType=ct, count=len(a), type=typ)
    if mm: q['min'] = np.atleast_1d(a.min(0)).tolist(); q['max'] = np.atleast_1d(a.max(0)).tolist()
    acc.append(q); return len(acc) - 1
def prim(p, m, fc, mt, j, wt, col=None):
    at = dict(POSITION=put(p.astype('<f4'), 'VEC3', 5126, 34962, True), NORMAL=put(m.astype('<f4'), 'VEC3', 5126, 34962), JOINTS_0=put(j.astype('<u2'), 'VEC4', 5123, 34962), WEIGHTS_0=put(wt.astype('<f4'), 'VEC4', 5126, 34962))
    if col is not None: at['COLOR_0'] = put(col.astype('<f4'), 'VEC4', 5126, 34962)
    return dict(attributes=at, indices=put(fc.astype('<u4').reshape(-1), 'SCALAR', 5125, 34963), material=mt)
def rigid(q): h = NAME.index('head'); return np.tile([h, 0, 0, 0], (len(q), 1)), np.tile([1., 0, 0, 0], (len(q), 1))
prims = [prim(v, nr, f, 0, J, w4, COL)] + [prim(q, m, g, i, *rigid(q)) for i, (q, m, g) in ((1, E1), (2, E2), (3, NO), (4, WH))]
mt = lambda n, c, r=.4, e=0, two=False: {'name': n, 'doubleSided': two, 'emissiveFactor': [float(q * e) for q in lin(c)], 'pbrMetallicRoughness': dict(baseColorFactor=[*map(float, lin(c)), 1], metallicFactor=0, roughnessFactor=r)}
mats = [mt('Fur', (1, 1, 1), .95), mt('Eye_Yellow', (.80, .84, .30), .15, .25), mt('Eye_Black', (.02, .02, .02), .1), mt('Nose', (.50, .27, .22), .35), mt('Teeth_Whisker', (.95, .94, .9), .6)]
kids = {b[0]: [i for i, q in enumerate(BONES) if q[1] == b[0]] for b in BONES}
nodes = [dict(name=b[0], translation=(POS[b[0]] - (POS[b[1]] if b[1] else 0)).tolist(), **({'children': kids[b[0]]} if kids[b[0]] else {})) for b in BONES]
nb = len(BONES); nodes += [dict(name='Cat', mesh=0, skin=0), dict(name='CatArmature', children=[0, nb])]
ibm = np.stack([np.array([[1, 0, 0, 0], [0, 1, 0, 0], [0, 0, 1, 0], [*(-POS[b]), 1]]) for b in NAME]).astype('<f4').reshape(-1, 16)
anims = []
for name, dur, k, fn in ANIM:
    ts = np.linspace(0, dur, k + 1); fr = [fn(i / k) for i in range(k + 1)]; ti = put(ts.astype('<f4'), 'SCALAR', 5126, None, True); sm = []; chn = []
    for i, bn in enumerate(NAME):
        q = np.array([r.get(bn, np.array([0, 0, 0, 1.])) for r, _ in fr])
        sm.append(dict(input=ti, output=put(q.astype('<f4'), 'VEC4', 5126), interpolation='LINEAR')); chn.append(dict(sampler=len(sm) - 1, target=dict(node=i, path='rotation')))
    tr = np.array([POS['hip'] + o for _, o in fr]); sm.append(dict(input=ti, output=put(tr.astype('<f4'), 'VEC3', 5126), interpolation='LINEAR')); chn.append(dict(sampler=len(sm) - 1, target=dict(node=0, path='translation')))
    anims.append(dict(name=name, samplers=sm, channels=chn))
ib = put(ibm, 'MAT4', 5126)
doc = dict(asset=dict(version='2.0', generator='art/cat.py'), scene=0, scenes=[dict(nodes=[nb + 1])], nodes=nodes, meshes=[dict(name='Cat', primitives=prims)], materials=mats, skins=[dict(joints=list(range(nb)), skeleton=0, inverseBindMatrices=ib)], animations=anims, accessors=acc, bufferViews=bv, buffers=[dict(byteLength=len(bin_))])
j = json.dumps(doc, separators=(',', ':')).encode(); j += b' ' * (-len(j) % 4); bin_ += b'\0' * (-len(bin_) % 4)
out = sys.argv[1]; open(out, 'wb').write(struct.pack('<III', 0x46546C67, 2, 28 + len(j) + len(bin_)) + struct.pack('<II', len(j), 0x4E4F534A) + j + struct.pack('<II', len(bin_), 0x004E4942) + bytes(bin_))
print(len(v), 'точок', len(f), 'граней', len(bin_) // 1024, 'КБ')
