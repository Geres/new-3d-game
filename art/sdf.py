"""Ліплення полями відстаней: прості форми плавно зливаються, далі їх обходить marching cubes. Колір, нормалі й затінення беруться з самого поля."""
import numpy as np
from skimage.measure import marching_cubes
A = lambda *a: np.array(a, np.float64)


def ss(a, b, x):
    t = np.clip((x - a) / (b - a), 0, 1); return t * t * (3 - 2 * t)
def rot(x=0, y=0, z=0):
    """Повороти в градусах: спершу z, далі x, далі y."""
    x, y, z = np.radians([x, y, z]); cx, sx, cy, sy, cz, sz = np.cos(x), np.sin(x), np.cos(y), np.sin(y), np.cos(z), np.sin(z)
    return A([cy, 0, sy], [0, 1, 0], [-sy, 0, cy]) @ A([1, 0, 0], [0, cx, -sx], [0, sx, cx]) @ A([cz, -sz, 0], [sz, cz, 0], [0, 0, 1])


# ---------- форми: функція точки -> відстань ----------
def sph(c, r):
    c = A(*c); return lambda p: np.linalg.norm(p - c, axis=1) - r
def ell(c, r, R=None):
    c = A(*c); r = A(*r)
    def f(p):
        q = p - c; q = q @ R if R is not None else q; k = np.linalg.norm(q / r, axis=1); l = np.linalg.norm(q / (r * r), axis=1); return k * (k - 1) / np.maximum(l, 1e-9)
    return f
def cap(a, b, ra, rb=None):
    a, b = A(*a), A(*b); rb = ra if rb is None else rb; ab = b - a; L = max(ab @ ab, 1e-12)
    def f(p):
        t = np.clip(((p - a) @ ab) / L, 0, 1); return np.linalg.norm(p - a - t[:, None] * ab, axis=1) - (ra + (rb - ra) * t)
    return f
cone = cap
def bez(P, r, n):
    """Гладка крива крізь точки (Катмул-Ром) з радіусами."""
    P = np.asarray(P, float); r = np.asarray(r, float); Q = np.concatenate([[2 * P[0] - P[1]], P, [2 * P[-1] - P[-2]]]); o, q = [], []
    for u in np.linspace(0, len(P) - 1 - 1e-9, n):
        i = int(u); t = u - i; a, b, c, d = Q[i:i + 4]; o.append(.5 * (2 * b + (c - a) * t + (2 * a - 5 * b + 4 * c - d) * t * t + (3 * b - a - 3 * c + d) * t ** 3)); q.append(r[i] + (r[min(i + 1, len(r) - 1)] - r[i]) * t)
    return np.array(o), np.array(q)
def curve(P, r, n=0, k=0.):
    """Трубка вздовж ламаної або гладкої кривої (n точок)."""
    P = np.asarray(P, float); r = np.atleast_1d(np.asarray(r, float)); r = np.interp(np.linspace(0, 1, len(P)), np.linspace(0, 1, len(r)), r) if len(r) > 1 else np.full(len(P), r[0])
    if n or len(P) > 2: P, r = bez(P, r, n or (len(P) - 1) * 6 + 1)
    s = [(P[i], P[i + 1] - P[i], r[i], r[i + 1]) for i in range(len(P) - 1)]
    def f(p):
        d = np.full(len(p), 1e9)
        for a, ab, x, y in s:
            t = np.clip(((p - a) @ ab) / max(ab @ ab, 1e-12), 0, 1); d = np.minimum(d, np.linalg.norm(p - a - t[:, None] * ab, axis=1) - (x + (y - x) * t))
        return d
    return f
def box(c, h, R=None, r=.0):
    c = A(*c); h = A(*h) - r
    def f(p):
        q = p - c; q = q @ R if R is not None else q; q = np.abs(q) - h; return np.linalg.norm(np.maximum(q, 0), axis=1) + np.minimum(q.max(1), 0) - r
    return f
def cyl(a, b, r, rb=None, e=.0):
    """Циліндр або зрізаний конус із пласкими торцями."""
    a, b = A(*a), A(*b); rb = r if rb is None else rb; L = np.linalg.norm(b - a); u = (b - a) / L
    def f(p):
        t = (p - a) @ u; w = np.linalg.norm(p - a - t[:, None] * u, axis=1); R = r + (rb - r) * np.clip(t / L, 0, 1); q = np.stack([w - R + e, np.abs(t - L / 2) - L / 2 + e], 1); return np.linalg.norm(np.maximum(q, 0), axis=1) + np.minimum(q.max(1), 0) - e
    return f
def tor(c, R, r, ax=(0, 1, 0), sq=1.):
    c = A(*c); ax = A(*ax) / np.linalg.norm(ax)
    def f(p):
        q = p - c; h = q @ ax; w = np.linalg.norm(q - h[:, None] * ax, axis=1); return np.hypot(w - R, h * sq) - r
    return f
def plate(c, n, out, th, R=None):
    """Пласка плита завтовшки 2·th за обрисом out(x, y) у площині з нормаллю z після повороту R."""
    c = A(*c)
    def f(p):
        q = p - c; q = q @ R if R is not None else q; return np.maximum(out(q[:, 0], q[:, 1]), np.abs(q[:, 2]) - th)
    return f
def mx(f): return lambda p: f(np.stack([np.abs(p[:, 0]), p[:, 1], p[:, 2]], 1))
def at(f, c, R=None, s=1.):
    c = A(*c)
    return lambda p: f(((p - c) @ R if R is not None else p - c) / s) * s
def ring(f, n, ax=1, c=(0, 0, 0), off=0.):
    """Повторює форму n разів довкола осі."""
    c = A(*c); i, j = [k for k in range(3) if k != ax]
    def g(p):
        q = p - c; a = np.arctan2(q[:, j], q[:, i]) - off; s = 2 * np.pi / n; a = (a + s / 2) % s - s / 2; w = np.hypot(q[:, i], q[:, j]); o = q.copy(); o[:, i] = w * np.cos(a); o[:, j] = w * np.sin(a); return f(o)
    return g
def shell(f, t): return lambda p: np.abs(f(p)) - t
def cut(f, *g):
    def h(p):
        d = f(p)
        for q in g: d = np.maximum(d, -q(p))
        return d
    return h
def both(f, g): return lambda p: np.maximum(f(p), g(p))
def half(n, d=0.):
    n = A(*n) / np.linalg.norm(n); return lambda p: p @ n - d
def uni(*g):
    def h(p):
        d = g[0](p)
        for q in g[1:]: d = np.minimum(d, q(p))
        return d
    return h
def lathe(prof, c=(0, 0, 0), ax=1):
    """Тіло обертання: ламана (радіус, висота)."""
    P = np.asarray(prof, float); c = A(*c); i, j = [k for k in range(3) if k != ax]
    def f(p):
        q = p - c; x = np.hypot(q[:, i], q[:, j]); y = q[:, ax]; d = np.full(len(p), 1e9); s = np.ones(len(p)); n = len(P)
        for k in range(n):
            a, b = P[k], P[k - 1]; e = b - a; wx, wy = x - a[0], y - a[1]; t = np.clip((wx * e[0] + wy * e[1]) / max(e @ e, 1e-12), 0, 1); d = np.minimum(d, (wx - e[0] * t) ** 2 + (wy - e[1] * t) ** 2)
            c1, c2, c3 = y >= a[1], y < b[1], e[0] * wy > e[1] * wx; s = np.where((c1 & c2 & c3) | (~c1 & ~c2 & ~c3), -s, s)
        return s * np.sqrt(d)
    return f
def prof(out, xs):  # обрис за точками многокутника
    P = np.asarray(xs, float)
    return poly(P)
def poly(P):
    P = np.asarray(P, float)
    def f(x, y):
        d = np.full(len(x), 1e9); s = np.ones(len(x)); n = len(P)
        for k in range(n):
            a, b = P[k], P[k - 1]; e = b - a; wx, wy = x - a[0], y - a[1]; t = np.clip((wx * e[0] + wy * e[1]) / max(e @ e, 1e-12), 0, 1); d = np.minimum(d, (wx - e[0] * t) ** 2 + (wy - e[1] * t) ** 2)
            c1, c2, c3 = y >= a[1], y < b[1], e[0] * wy > e[1] * wx; s = np.where((c1 & c2 & c3) | (~c1 & ~c2 & ~c3), -s, s)
        return s * np.sqrt(d)
    return f


# ---------- шум ----------
def _h(i):
    i = i.astype(np.int64); n = (i[:, 0] * 374761393 + i[:, 1] * 668265263 + i[:, 2] * 1442695041 + 1274126177) & 0xffffffff; n = ((n ^ (n >> 13)) * 1274126177) & 0xffffffff; return ((n ^ (n >> 16)) & 0xffff) / 65535.
def noise(p, f=10., seed=0):
    q = p * f + seed * 17.3 + 500; i = np.floor(q); u = q - i; u = u * u * (3 - 2 * u); r = 0
    for a in (0, 1):
        for b in (0, 1):
            for c in (0, 1): r = r + _h(i + [a, b, c]) * (u[:, 0] if a else 1 - u[:, 0]) * (u[:, 1] if b else 1 - u[:, 1]) * (u[:, 2] if c else 1 - u[:, 2])
    return r
def bump(f, amp, fr, seed=0): return lambda p: f(p) + (noise(p, fr, seed) - .5) * 2 * amp


# ---------- складання ----------
def col4(c): return A(*c, 1.) if len(c) == 3 else A(*c)
def add(f, c, k=.0, shade=None): return ('+', f, col4(c), k, shade)
def sub(f, k=.0, c=None): return ('-', f, None if c is None else col4(c), k, None)
def paint(f, c, k=.01): return ('p', f, col4(c), k, None)
METAL, GLOSS, GLOW = .76, .5, .0
def field(L, p, color=False):
    d = np.full(len(p), 1e9); C = np.ones((len(p), 4))
    for op, f, c, k, sh in L:
        e = f(p)
        if op == '+':
            if k > 0: h = np.clip(.5 + .5 * (d - e) / k, 0, 1); n = np.where(d > 1e8, e, d + (e - d) * h - k * h * (1 - h))
            else: h = (e < d) * 1.; n = np.minimum(d, e)
            if color:
                q = np.tile(c, (len(p), 1))
                if sh is not None: v = sh(p); q[:, :3] *= v[:, None] if v.ndim == 1 else v
                h = h if k > 0 else (e < d) * 1.; C += (q - C) * h[:, None]
            d = n
        elif op == '-':
            e = -e
            if k > 0: h = np.clip(.5 - .5 * (d - e) / k, 0, 1); n = d + (e - d) * h + k * h * (1 - h)
            else: h = (e > d) * 1.; n = np.maximum(d, e)
            if color and c is not None: C += (c - C) * np.clip(h, 0, 1)[:, None]
            d = n
        elif color: C += (c - C) * ss(k, -k, e)[:, None]
    return (d, C) if color else d


THIN = .60   # частка трикутників від задуманого: на екрані різниці не видно, а файли вдвічі легші
def mesh(L, lo, hi, step, tri=0, ao=.05, dirt=.12, seed=0):
    """Обходить поле сіткою: спершу грубо, далі дрібно лише біля поверхні."""
    lo, hi = A(*lo), A(*hi); n = np.maximum(np.ceil((hi - lo) / step).astype(int) + 1, 4)
    big = 4; m = (n + big - 1) // big + 1; ax = [lo[i] + np.arange(m[i]) * step * big for i in range(3)]; G = np.stack(np.meshgrid(*ax, indexing='ij'), -1).reshape(-1, 3)
    D = np.concatenate([field(L, G[i:i + 200000]) for i in range(0, len(G), 200000)]).reshape(m); N = (m - 1) * big + 1
    F = np.full(N, np.nan, np.float32); near = np.abs(D) < step * big * 2.6
    # клітини, біля яких є поверхня
    c = near[:-1, :-1, :-1]
    for a in (0, 1):
        for b in (0, 1):
            for e in (0, 1): c = c | near[a:a + c.shape[0], b:b + c.shape[1], e:e + c.shape[2]]
    mask = np.zeros(N, bool); I = np.argwhere(c)
    for x, y, z in I: mask[x * big:x * big + big + 1, y * big:y * big + big + 1, z * big:z * big + big + 1] = True
    ix = np.argwhere(mask); P = lo + ix * step; v = np.concatenate([field(L, P[i:i + 200000]) for i in range(0, len(P), 200000)]) if len(P) else np.zeros(0)
    F[mask] = v; coarse = np.repeat(np.repeat(np.repeat(D, big, 0), big, 1), big, 2)[:N[0], :N[1], :N[2]]; F = np.where(np.isnan(F), coarse, F)
    V, T, _, _ = marching_cubes(F, 0.); V = V * step + lo; T = T[:, ::-1]
    tri = int(tri * THIN) if tri > 1200 else int(tri * .85)
    if tri and len(T) > tri:
        import fast_simplification as fs
        V, T = fs.simplify(V.astype(np.float32), T.astype(np.int32), target_reduction=1 - tri / len(T), agg=3); V = V.astype(np.float64)
    # точки знову на поверхню
    e = step * .5; E = np.eye(3) * e
    def grad(p): return np.stack([field(L, p + E[i]) - field(L, p - E[i]) for i in range(3)], 1) / (2 * e)
    for _ in range(2):
        q = grad(V); l = np.maximum(np.linalg.norm(q, axis=1), .3); d = field(L, V); V = V - q * np.clip(d / l ** 2, -step, step)[:, None]
    fn = np.cross(V[T[:, 1]] - V[T[:, 0]], V[T[:, 2]] - V[T[:, 0]]); q = grad(V); ln = np.linalg.norm(q, axis=1, keepdims=True); q = q / np.maximum(ln, 1e-9)
    # орієнтація трикутників за полем
    if (np.einsum('ij,ij->i', fn, q[T[:, 0]]) > 0).mean() < .5: T = T[:, ::-1]
    _, C = field(L, V, True); O = np.zeros(len(V)); 
    for k, s in enumerate((.25, .6, 1.2)): O += np.clip(field(L, V + q * ao * s) / (ao * s), 0, 1) / 3
    C = C.copy(); lit = C[:, 3] < .2; w = np.where(lit, 1., .42 + .58 * O ** .9)
    C[:, :3] *= (w * (1 - dirt + 2 * dirt * noise(V, 5 / max((hi - lo).max(), .1) * 3, seed)) if True else w)[:, None]
    return dict(v=V, n=q, c=np.clip(C, 0, 1), f=T)


def leaves(Q, size, cols, r, out=None, droop=.35):
    """Листя картками: кожен листок із чотирьох трикутників, зігнутий уздовж жилки. Q: точки; out: центр крони, від нього світло."""
    v, n, c, f = [], [], [], []
    for q in Q:
        s = size * r.uniform(.7, 1.3); d = np.asarray(q) - out if out is not None else r.normal(0, 1, 3); d = d / max(np.linalg.norm(d), 1e-6); t = r.normal(0, 1, 3) + d * .7 - V_ * droop; t /= np.linalg.norm(t); b = np.cross(t, r.normal(0, 1, 3)); b /= np.linalg.norm(b); m = np.cross(b, t); k = np.asarray(cols[r.integers(len(cols))]) * r.uniform(.7, 1.3); o = len(v)
        v += [q, q + t * s * .5 + b * s * .30 - m * s * .06, q + t * s, q + t * s * .5 - b * s * .30 - m * s * .06, q + t * s * .5 + m * s * .05]; g = d * .75 + m * .4 * np.sign(m @ d or 1); g /= np.linalg.norm(g); n += [g] * 5; sh = np.clip(.55 + .6 * d[1], .35, 1.1); c += [np.append(k * sh * w, 1.) for w in (.55, 1., 1.15, 1., .8)]; f += [[o, o + 1, o + 4], [o + 1, o + 2, o + 4], [o + 2, o + 3, o + 4], [o + 3, o, o + 4]]
    return dict(v=np.array(v), n=np.array(n), c=np.clip(np.array(c), 0, 1), f=np.array(f))
V_ = np.array([0, 1., 0])
def join(*l):
    o = 0; v, n, c, f = [], [], [], []
    for m in l: v.append(m['v']); n.append(m['n']); c.append(m['c']); f.append(m['f'] + o); o += len(m['v'])
    return dict(v=np.concatenate(v), n=np.concatenate(n), c=np.concatenate(c), f=np.concatenate(f))
def move(m, c=(0, 0, 0), R=None, s=1.):
    s = A(*s) if np.ndim(s) else A(s, s, s); v = m['v'] * s; n = m['n'] / s; n /= np.maximum(np.linalg.norm(n, axis=1, keepdims=True), 1e-9); f = m['f'][:, ::-1] if np.prod(s) < 0 else m['f']
    if R is not None: v = v @ R.T; n = n @ R.T
    return dict(v=v + A(*c), n=n, c=m['c'], f=f)
