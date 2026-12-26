"""Волосся пасмами: кожне пасмо — смужка, що росте зі шкіри, стелиться по голові й спадає."""
from skinlib import *
from scipy.spatial import cKDTree
import heads

LITE = False
ONLY = None


def grow(key, h, m):
    src = Src(f"Regular_{h['sex']}_OnlyHead"); names = [src.g['nodes'][j]['name'] for j in src.g['skins'][0]['joints']]; bone = {n: i for i, n in enumerate(names)}
    f = heads.FACE[h['sex']]; rng = np.random.default_rng(h['seed'] * 7)
    P, N, T = m['pos'], m['nrm'], m['tri']; tri = P[T]; ar = np.linalg.norm(np.cross(tri[:, 1] - tri[:, 0], tri[:, 2] - tri[:, 0]), axis=1)
    ii = rng.choice(len(T), 60000, p=ar / ar.sum()); b = rng.dirichlet((1, 1, 1), 60000); Q = (tri[ii] * b[..., None]).sum(1); QN = (N[T[ii]] * b[..., None]).sum(1); QN /= np.linalg.norm(QN, axis=1, keepdims=True); Q0 = (m['pos0'][T[ii]] * b[..., None]).sum(1)
    tree = cKDTree(Q)

    def surf(p):
        i = tree.query(p)[1]; return ((p - Q[i]) * QN[i]).sum(-1), QN[i]
    # плечі й спина, щоб довге волосся лягало зверху
    sh = Src('Female_Ranger' if h['sex'] == 'Female' else 'Male_Peasant'); B = []; BN = []
    for q in sh.g['meshes']:
        if 'Body' in q['name'] and 'Belt' not in q['name'] or 'Pauld' in q['name']:
            for p in sh.prims(q['name']):
                p = subdivide(p, 1); B.append(p['pos']); BN.append(smooth_normals(p['pos'], p['tri']))
    B = np.concatenate(B); BN = np.concatenate(BN); bt = cKDTree(B)

    def body(p):
        i = bt.query(p)[1]; return ((p - B[i]) * BN[i]).sum(-1), BN[i]

    class Cards:
        def __init__(s): s.v = []; s.n = []; s.uv = []; s.t = []; s.c = []; s.o = 0

        def add(s, path, nr, w0, w1, tint, shade=None, col=None, tw=0.):
            if LITE:
                q = np.linspace(0, len(path) - 1, 8 if len(path) > 12 else 6).round().astype(int); path = path[q]; nr = np.asarray(nr)[q]; w0 *= 1.55; w1 *= 1.7
            k = len(path); d = np.gradient(path, axis=0); d /= np.linalg.norm(d, axis=1, keepdims=True) + 1e-9
            t = np.cross(d, nr); t /= np.linalg.norm(t, axis=1, keepdims=True) + 1e-9; n = np.cross(t, d)
            q = np.linspace(0, 1, k); w = (w0 + (w1 - w0) * q) * (1 - .55 * q ** 5); sl = col if col is not None else rng.integers(0, 8)
            if tw: a = tw * q; t = t * np.cos(a)[:, None] + n * np.sin(a)[:, None]
            # пасмо трохи опукле впоперек
            rows = ((-1, 0), (1, 0)) if LITE else ((-1, 0), (0, .16), (1, 0))
            for e, off in rows:
                s.v.append(path + t * (w * e / 2)[:, None] + n * (w * off)[:, None]); nn = n + t * e * .55; s.n.append(nn / np.linalg.norm(nn, axis=1, keepdims=True))
                s.uv.append(np.stack([np.full(k, (sl + .5 + e * .47) / 8), q], 1)); s.c.append(np.stack([q, np.full(k, tint), np.ones(k) if shade is None else shade, np.ones(k)], 1))
            for r in range(len(rows) - 1):
                a0 = s.o + r * k; b0 = a0 + k
                for i in range(k - 1): s.t += [(a0 + i, a0 + i + 1, b0 + i), (b0 + i, a0 + i + 1, b0 + i + 1)]
            s.o += len(rows) * k

        def mesh(s, mat='Hair', hang=None):
            v = np.concatenate(s.v); j = np.zeros((len(v), 4), np.int64); w = np.zeros((len(v), 4), np.float32); j[:, 0] = bone['Head']; j[:, 1] = bone['neck_01']; j[:, 2] = bone['spine_03']
            a = ss(f['chin'] + .015, f['chin'] - .03, v[:, 1]) if hang is None else hang(v); c = ss(f['chin'] - .03, f['chin'] - .11, v[:, 1]) if hang is None else a * 0
            w[:, 0] = 1 - a; w[:, 1] = a * (1 - c); w[:, 2] = a * c
            return dict(mat=mat, pos=v.astype(np.float32), nrm=np.concatenate(s.n).astype(np.float32), uv=np.concatenate(s.uv).astype(np.float32), j=j, w=w, tri=np.array(s.t, np.int64), col=np.concatenate(s.c).astype(np.float32))

    def strand(root, n0, L, flow, lift, steps, grav, rest=True, stiff=.6):
        """Росте за `flow(p)`, тримається над шкірою на `lift` метрів."""
        p = root + n0 * .0015; d = n0 * .55 + flow(root); d /= np.linalg.norm(d); l = L / steps; path = [p.copy()]; nn = [n0]
        for i in range(steps):
            q = (i + 1) / steps; fl = flow(p); fl = fl / (np.linalg.norm(fl) + 1e-9); d = d * stiff + fl * (1 - stiff) + np.array([0, -1, 0]) * grav * q; d /= np.linalg.norm(d); p = p + d * l
            s, n = surf(p); want = lift * min(1., q * 3)
            if s < want: p = p + n * (want - s)
            elif s < lift * 3 and rest and s > want * 1.6: p = p - n * (s - want * 1.6) * .5
            if p[1] < f['chin'] + .01:
                s2, n2 = body(p)
                if s2 < .006: p = p + n2 * (.006 - s2); n = n * .4 + n2 * .6
            path.append(p.copy()); nn.append(n)
        path = np.array(path); nn = np.array(nn); path[1:-1] = path[1:-1] * .5 + (path[:-2] + path[2:]) * .25; nn[1:-1] = nn[1:-1] * .5 + (nn[:-2] + nn[2:]) * .25
        return path, nn / np.linalg.norm(nn, axis=1, keepdims=True)

    def pick(mask, n, dmin):
        if LITE: n = int(n * .42); dmin *= 1.5
        c = rng.permutation(np.nonzero(mask > rng.uniform(.2, .8, len(mask)))[0]); t = []; cell = {}
        for i in c:
            k = tuple((Q[i] / dmin).astype(int)); bad = False
            for u in np.ndindex(3, 3, 3):
                for o in cell.get((k[0] + u[0] - 1, k[1] + u[1] - 1, k[2] + u[2] - 1), ()):
                    if ((Q[i] - Q[o]) ** 2).sum() < dmin * dmin: bad = True; break
                if bad: break
            if not bad: t.append(i); cell.setdefault(k, []).append(i)
            if len(t) >= n: break
        return t
    hm = heads.hairline(Q0.astype(np.float32), h); top = P[:, 1].max(); x0, y0, z0 = Q0.T; out = []; st = h['style']
    cen = np.array([0, f['ear'] + .035, -.012])
    ringc = Cards()

    def part(p, px):  # від проділу вбік і вниз
        s = 1. if p[0] > px else -1.; k = ss(f['hair'] - .01, top, np.float32(p[1])); return np.array([s * (.25 + .9 * k), -.95 + .65 * k, -.35])

    def back(p, up=0.):  # зачесане назад
        k = ss(f['ear'], top, np.float32(p[1])); return np.array([p[0] * 3.5 * (1 - k), up * k - .75 * (1 - k) - .15, -1.0])

    def braid(path, r, n, tint, taper=.55, seg=5):
        """Коса з трьох пасом, сплетених навколо `path`."""
        C = Cards(); s = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(path, axis=0), axis=1))]); K = int(s[-1] / r * 5); u = np.linspace(0, s[-1], K); c = np.stack([np.interp(u, s, path[:, i]) for i in range(3)], 1); n = np.stack([np.interp(u, s, n[:, i]) for i in range(3)], 1)
        d = np.gradient(c, axis=0); d /= np.linalg.norm(d, axis=1, keepdims=True); a = np.cross(d, n); a /= np.linalg.norm(a, axis=1, keepdims=True); b_ = np.cross(a, d); q = u / u[-1]; R = r * (1 - (1 - taper) * q); ph = u / (r * 4.6) * 2 * np.pi
        for i in range(3):
            o = ph + i * 2 * np.pi / 3; pc = c + a * (np.sin(o) * R * .62)[:, None] + b_ * (np.sin(2 * o) * R * .36)[:, None]; dd = np.gradient(pc, axis=0); dd /= np.linalg.norm(dd, axis=1, keepdims=True); e1 = np.cross(dd, b_); e1 /= np.linalg.norm(e1, axis=1, keepdims=True); e2 = np.cross(e1, dd); m_ = 8; base = C.o
            for w in range(m_ + 1):
                th = w / m_ * 2 * np.pi; nn = e1 * np.cos(th) * .85 + e2 * np.sin(th); C.v.append(pc + (e1 * np.cos(th) * .62 + e2 * np.sin(th) * .50) * R[:, None]); C.n.append(nn / np.linalg.norm(nn, axis=1, keepdims=True)); C.uv.append(np.stack([np.full(K, 1.02 + w / m_), u * 14], 1)); C.c.append(np.stack([q, np.full(K, tint + (i - 1) * .12), .55 + .45 * (np.sin(2 * o) * .5 + .5), np.ones(K)], 1))
            for w in range(m_):
                a0 = base + w * K; b0 = a0 + K
                for z in range(K - 1): C.t += [(a0 + z, b0 + z, a0 + z + 1), (b0 + z, b0 + z + 1, a0 + z + 1)]
            C.o += (m_ + 1) * K
        return C, c[-1], d[-1], R[-1]

    def ring(at, d, r, hgt):
        C = ringc; e1 = np.cross(d, [0, 0, 1.]); e1 /= np.linalg.norm(e1); e2 = np.cross(d, e1); pr = [(-.5, 1.), (-.5, 1.16), (-.3, 1.28), (0, 1.2), (.3, 1.28), (.5, 1.16), (.5, 1.)]
        for k, (u, v) in enumerate(pr):
            th = np.linspace(0, 2 * np.pi, 17); o = e1 * np.cos(th)[:, None] + e2 * np.sin(th)[:, None]; C.v.append(at + d * u * hgt + o * r * v); nn = o + d * u * 1.2; C.n.append(nn / np.linalg.norm(nn, axis=1, keepdims=True)); C.uv.append(np.stack([th, np.full(17, u)], 1)); C.c.append(np.ones((17, 4)))
        for k in range(len(pr) - 1):
            a0 = C.o + k * 17; b0 = a0 + 17
            for z in range(16): C.t += [(a0 + z, a0 + z + 1, b0 + z), (b0 + z, a0 + z + 1, b0 + z + 1)]
        C.o += 17 * len(pr)
    if ONLY:  # окрема зачіска для людей довкола
        A = Cards(); o = ONLY; f_ = f['ear']
        if o == 'Hair_Long' and h['sex'] == 'Female':
            for n, dm, L, lf in ((260, .0105, .30, .004), (260, .0105, .34, .010), (150, .013, .33, .015)):
                for i in pick(hm * (y0 > f_ - .035), n, dm):
                    k = np.clip((Q[i][1] - f_) / (top - f_), 0, 1); face = z0[i] > .02
                    def fl(p, lf=lf):
                        sd_ = 1. if p[0] > .008 else -1.; s_, n_ = surf(p); w = np.array([sd_ * .55, -.8, -.55 if p[2] > -.02 else -.1]) if p[1] > f_ - .01 else np.array([sd_ * (.070 - abs(p[0])) * 8, -1., (-.035 - p[2]) * 5 if p[2] > -.03 else 0.])
                        if p[1] > f_ - .035: w = w - n_ * (w @ n_); w /= np.linalg.norm(w) + 1e-6; w = w - n_ * (.5 if s_ > lf * 1.3 else 0)
                        return w
                    p, nn = strand(Q[i], QN[i], L * (.6 + .5 * k) * rng.uniform(.85, 1.08), fl, lf, 16, .10, True, .35); A.add(p, nn, .018, .009, rng.uniform(.1, .8))
        elif o == 'Hair_Bob':
            for n, dm, L, lf in ((230, .0112, .15, .004), (230, .0112, .165, .009), (170, .0125, .16, .014)):
                for i in pick(hm * (y0 > f_ - .03), n, dm): k = np.clip((Q[i][1] - f_) / (top - f_), 0, 1); p, nn = strand(Q[i], QN[i], L * (.52 + .5 * k) * rng.uniform(.88, 1.06), lambda p: part(p, -.02), lf, 9, .24); A.add(p, nn, .018, .009, rng.uniform(.1, .8))
        elif o in ('Hair_SlickBack', 'Hair_Long'):
            long = o == 'Hair_Long'
            for n, dm, L, lf in ((230, .0112, .17 if long else .085, .004), (230, .0112, .21 if long else .10, .008), (120, .0145, .21 if long else .10, .012)):
                for i in pick(hm * (y0 > f_ - (.035 if long else .01)), n, dm): k = np.clip((Q[i][2] + .1) / .17, 0, 1); p, nn = strand(Q[i], QN[i], L * (.62 + .55 * k) * rng.uniform(.85, 1.1), lambda p: back(p, .35), lf, 9, .28 if long else .12); A.add(p, nn, .017, .007, rng.uniform(.1, .8))
        elif o == 'Hair_Balding':
            for n, dm, L, lf in ((230, .0112, .06, .004), (200, .0112, .07, .008)):
                for i in pick(hm * (y0 < f_ + .065) * (y0 > f_ - .035) * (z0 < .04), n, dm): p, nn = strand(Q[i], QN[i], L * rng.uniform(.8, 1.1), lambda p: np.array([p[0] * 3, -1., -.5]), lf, 7, .2); A.add(p, nn, .016, .007, rng.uniform(.1, .8))
        elif o == 'Hair_Buzzed':
            for i in pick(hm, 520, .0075): p, nn = strand(Q[i], QN[i], rng.uniform(.020, .030), lambda p: np.array([p[0] * 4, -.2, .5]), .003, 5, .05); A.add(p, nn, .012, .006, rng.uniform(.1, .8))
        else:
            bz = heads.beard_zone(Q0.astype(np.float32), h); mst = (y0 > f['mouth'] + .001) & (np.abs(x0) < .042) & (z0 > .06); full = o == 'Hair_Beard'
            if full:
                for n, dm, L, lf in ((230, .0072, .045, .004), (210, .0075, .065, .008), (120, .0095, .075, .012)):
                    for i in pick(bz * (~mst), n, dm):
                        k = 1 - ss(.02, .065, np.float32(abs(x0[i]))); p, nn = strand(Q[i], QN[i], L * (.35 + .8 * k) * rng.uniform(.8, 1.1), lambda p: np.array([-p[0] * 5, -1.1, .35 if p[1] > f['chin'] else .02]), lf, 7, .2, False, .55); nn = nn * .55 + np.array([p[-1][0] * 6, .05, .65]); nn /= np.linalg.norm(nn, axis=1, keepdims=True); A.add(p, nn, .011, .0055, rng.uniform(.1, .8))
            for i in pick(bz * mst, 190, .0040): s = np.sign(x0[i]) or 1; p, nn = strand(Q[i], QN[i], rng.uniform(.028, .042) * (1.1 if full else 1.35), lambda p, s=s: np.array([s * (1.2 if abs(p[0]) < .028 or not full else .15), -.5 if abs(p[0]) < .026 else -.9, .2 if abs(p[0]) < .018 else -.1]), .0045, 7, .12, False, .5); A.add(p, nn, .008, .004, rng.uniform(.3, 1))
        return [('Lock', [A.mesh(hang=(lambda v: v[:, 1] * 0) if o in ('Hair_Beard', 'Hair_Moustache') else None)])]
    A = Cards(); extra = []
    if st == 'braid':  # Ярина: проділ, волосся зібране назад у товсту косу через ліве плече
        px = -.012; kn = np.array([.012, f['chin'] + .035, -.088])
        def fl(p):
            to = kn - p; k = ss(f['ear'] - .01, top, np.float32(p[1])); s = 1. if p[0] > px else -1.
            wrap = np.array([s * .9 * k, -.35 - .25 * k, -.55]) if p[2] > -.03 else to / np.linalg.norm(to); return wrap * .75 + to / np.linalg.norm(to) * .45
        for lay, (n, dm, L, lf) in enumerate([(260, .0105, .15, .0035), (260, .0105, .16, .0075), (150, .013, .15, .0105)]):
            for i in pick(hm * (y0 > f['ear'] - .035), n, dm): p, nn = strand(Q[i], QN[i], L * rng.uniform(.8, 1.05) * (.55 if z0[i] < -.05 else 1), fl, lf, 9, .05); A.add(p, nn, .017, .010, rng.uniform(.2, .8) + lay * .08, None)
        # вільні пасма біля обличчя
        for s in (-1, 1):
            for q in range(9):
                i = np.argmin(((Q - np.array([s * (.050 + .0025 * (q % 4)), f['hair'] - .012 - .004 * (q % 3), .052 - .004 * (q // 3)])) ** 2).sum(1)); p, nn = strand(Q[i], QN[i], rng.uniform(.10, .16), lambda p, s=s: np.array([s * (.55 if p[1] > f['ear'] else -.05), -1., .12 * (p[1] > f['ear'])]), .006, 9, .25, False, .7); A.add(p, nn, .008, .003, rng.uniform(.5, 1), tw=.6 * s)
        c = np.array([kn, kn + [.030, -.022, .000], [.078, 1.500, -.050], [.098, 1.465, .005], [.092, 1.420, .062], [.080, 1.36, .108], [.074, 1.29, .122], [.072, 1.20, .118], [.075, 1.12, .112]]); from_ = np.linspace(0, 1, len(c)); t = np.linspace(0, 1, 60)
        from scipy.interpolate import CubicSpline
        path = CubicSpline(from_, c)(t)
        for _ in range(3):
            s2, n2 = body(path); path += n2 * np.maximum(.020 - s2, 0)[:, None]; path[1:-1] = path[1:-1] * .5 + (path[:-2] + path[2:]) * .25
        s2, n2 = body(path); s1, n1 = surf(path); nn = np.where((path[:, 1] > 1.52)[:, None], n1, n2); nn = nn + np.array([0, 0, .001])
        for _ in range(12): nn[1:-1] = (nn[:-2] + nn[1:-1] + nn[2:]) / 3
        B_, e, d, r = braid(path, .021, nn, .45, .62); ring(e, d, r * 1.02, .022); ring(path[3], np.array([.6, -.5, .1]) / np.linalg.norm([.6, -.5, .1]), .020, .012)
        for q in range(16): a = rng.normal(0, .35, 3); p = e + np.linspace(0, 1, 6)[:, None] * (d + a * .35) * rng.uniform(.05, .085); A2 = p; B_.add(A2, np.tile(n2[-1] + a * .6, (6, 1)), .011, .004, rng.uniform(.3, .9))
        extra.append(('Hero_Braid', [B_.mesh()]))
    elif st == 'bob':  # Устина: каре до підборіддя, чубчик набік, дві тонкі косички з намистинами
        px = .022; fl = lambda p: part(p, px) * np.array([1, 1, .55 if p[2] > .02 else 1.])
        for lay, (n, dm, L, lf) in enumerate([(230, .0112, .155, .004), (230, .0112, .17, .009), (170, .0125, .165, .014)]):
            for i in pick(hm * (y0 > f['ear'] - .03), n, dm):
                k = np.clip((Q[i][1] - f['ear']) / (top - f['ear']), 0, 1); fr = z0[i] > .045 and abs(x0[i]) < .055; L_ = L * (.52 + .5 * k) * (.62 if fr else 1)
                def fl2(p, fr=fr):
                    q = fl(p); low = ss(f['ear'] + .01, f['chin'] + .02, np.float32(p[1])); return q + np.array([-np.sign(p[0]) * .7, 0, .25]) * low + (np.array([-.75, -.2, .35]) if fr else 0)
                p, nn = strand(Q[i], QN[i], L_ * rng.uniform(.88, 1.06), fl2, lf, 9, .22); A.add(p, nn, .018, .009, rng.uniform(.1, .75) + lay * .1)
        for s in (-1, 1):
            i = np.argmin(((Q - np.array([s * .060, f['hair'] - .02, .040])) ** 2).sum(1)); p, nn = strand(Q[i], QN[i], .185, lambda p, s=s: np.array([s * (.8 if p[1] > f['ear'] + .02 else .0), -1., .25]), .017, 14, .3, False); B_, e, d, r = braid(p, .0052, nn, .6, .8); ring(e, d, r * 1.25, .012); ring(p[8], np.array([0, -1., 0.]), .0062, .006); A.v += B_.v; A.n += B_.n; A.uv += B_.uv; A.c += B_.c; A.t += [tuple(x + A.o for x in q) for q in B_.t]; A.o += B_.o
    elif st == 'sage':  # Захар: сиве волосся зачесане назад до плечей
        for lay, (n, dm, L, lf) in enumerate([(230, .0112, .17, .004), (230, .0112, .20, .008), (120, .0145, .20, .012)]):
            for i in pick(hm * (y0 > f['ear'] - .035), n, dm): k = np.clip((Q[i][2] + .1) / .17, 0, 1); p, nn = strand(Q[i], QN[i], L * (.62 + .55 * k) * rng.uniform(.85, 1.1), lambda p: back(p, .1), lf, 10, .30); A.add(p, nn, .017, .007, rng.uniform(.1, .8) + lay * .1)
    elif st == 'chief':  # Ростислав: поголені скроні, грива назад, стягнута кільцем
        mane = hm * (np.abs(x0) < .048 + .02 * ss(-.02, -.09, z0)) * (y0 > f['ear'] + .012)
        for lay, (n, dm, L, lf) in enumerate([(170, .0105, .19, .005), (170, .0105, .22, .011), (110, .013, .23, .017)]):
            for i in pick(mane, n, dm): k = np.clip((Q[i][2] + .1) / .17, 0, 1); p, nn = strand(Q[i], QN[i], L * (.55 + .6 * k) * rng.uniform(.85, 1.1), lambda p: back(p, .25) * np.array([-.9, 1, 1]), lf, 11, .22); A.add(p, nn, .017, .008, rng.uniform(.1, .8) + lay * .1)
        for s in (-1, 0, 1):
            pth = np.array([[s * .030, f['ear'] + .035, -.108], [s * .036, f['ear'] - .01, -.120], [s * .040, f['chin'] + .005, -.118], [s * .044, f['chin'] - .05, -.135], [s * .046, f['chin'] - .11, -.155], [s * .046, f['chin'] - .16, -.165]]); from scipy.interpolate import CubicSpline
            pth = CubicSpline(np.linspace(0, 1, 6), pth)(np.linspace(0, 1, 40)); B_, e, d, r = braid(pth, .0105, np.tile([0, .1, -1.], (40, 1)), .4, .7); ring(e, d, r * 1.1, .016); A.v += B_.v; A.n += B_.n; A.uv += B_.uv; A.c += B_.c; A.t += [tuple(x + A.o for x in q) for q in B_.t]; A.o += B_.o
    out.append(('Hero_Hair', [A.mesh()]))
    # коротке волосся під каптуром
    U = Cards(); fl = (lambda p: part(p, -.01)) if h['sex'] == 'Female' else (lambda p: back(p))
    for i in pick(hm * (z0 > .0) * (y0 > f['ear'] + .02), 170, .0105): p, nn = strand(Q[i], QN[i], rng.uniform(.05, .075), fl, .0025, 6, .1); U.add(p, nn, .016, .009, rng.uniform(.2, .9))
    out.append(('Hero_Under', [U.mesh()]))
    if h['sex'] == 'Male':
        bz = heads.beard_zone(Q0.astype(np.float32), h); D = Cards(); long = st == 'sage'; mst = (y0 > f['mouth'] + .001) & (np.abs(x0) < .042) & (z0 > .06)
        def fb(p):
            c = 1. - ss(.0, .05, np.float32(abs(p[0]))); return np.array([-p[0] * (9 if long else 4.), -1.1, .30 + .15 * c if p[1] > f['chin'] else .02])
        for lay, (n, dm, L, lf) in enumerate([(230, .0072, .055, .004), (210, .0075, .08, .008), (120, .0095, .095, .012)]):
            for i in pick(bz * (~mst), n, dm):
                k = 1 - ss(.02, .065, np.float32(abs(x0[i]))); lo = ss(f['mouth'], f['chin'], np.float32(y0[i])); L_ = L * (.30 + .85 * k * (.5 + .5 * lo) * (1.55 if long else 1.15)) * rng.uniform(.8, 1.1); p, nn = strand(Q[i], QN[i], L_, fb, lf, 8, .22, False, .55); nn = nn * .55 + np.array([p[-1][0] * 6, .05, .65]); nn /= np.linalg.norm(nn, axis=1, keepdims=True); D.add(p, nn, .012, .006, rng.uniform(.1, .8) + lay * .1)
        for i in pick(bz * mst, 120, .0042): s = np.sign(x0[i]) or 1; p, nn = strand(Q[i], QN[i], rng.uniform(.030, .046) * (1.25 if long else 1.) * (1.1 if abs(x0[i]) > .012 else .8), lambda p, s=s: np.array([s * (1.1 if abs(p[0]) < .026 else .15), -.55 if abs(p[0]) < .026 else -1.2, .25 if abs(p[0]) < .018 else -.05]), .0045, 7, .15, False, .5); D.add(p, nn, .0085, .004, rng.uniform(.3, 1))
        # брови стирчать
        for i in np.nonzero((np.abs(y0 - f['brow'] - .0015) < h['brow_h'] * .42) & (np.abs(x0) > .010) & (np.abs(x0) < .056) & (z0 > .045))[0][:90]: s = np.sign(x0[i]); p, nn = strand(Q[i], QN[i], rng.uniform(.010, .016), lambda p, s=s: np.array([s * 1., .25 - 14 * (abs(p[0]) - .03), -.1]), .0016, 4, 0, False, .4); D.add(p, nn, .006, .003, rng.uniform(.2, .7))
        if st == 'chief':
            for s in (-1, 1): pth = np.linspace(0, 1, 24)[:, None] * np.array([s * .004, -.098, -.004]) + np.array([s * .017, f['chin'] - .012, .083]); B_, e, d, r = braid(pth, .0085, np.tile([0, 0, 1.], (24, 1)), .55, .7); ring(e, d, r * 1.12, .014); ring(pth[7], np.array([0, -1., 0]), .0098, .008); D.v += B_.v; D.n += B_.n; D.uv += B_.uv; D.c += B_.c; D.t += [tuple(x + D.o for x in q) for q in B_.t]; D.o += B_.o
        out.append(('Hero_Beard', [D.mesh(hang=lambda v: v[:, 1] * 0)]))
    if ringc.o:
        rm = ringc.mesh('Ring', hang=(lambda v: v[:, 1] * 0) if st == 'bob' else None)
        if st == 'chief': rm['w'][:] = 0; front = rm['pos'][:, 2] > 0; rm['w'][:, 0] = front; rm['w'][:, 1] = ~front
        out.append(('Hero_Rings', [rm]))
    return out + extra


def locks():
    """Зачіски для людей довкола: легкі, по кілька тисяч трикутників."""
    global LITE, ONLY
    LITE = True
    for sex, l in (('Female', ('Hair_Long', 'Hair_Bob', 'Hair_Buzzed')), ('Male', ('Hair_SlickBack', 'Hair_Buzzed', 'Hair_Balding', 'Hair_Long', 'Hair_Beard', 'Hair_Moustache', 'Hair_Bob'))):
        src = Src(f'Regular_{sex}_OnlyHead'); m = next(p for q in src.g['meshes'] for p in src.prims(q['name']) if 'Regular' in p['mat']); m['nrm'] = smooth_normals(m['pos'], m['tri']); m = subdivide(m, 1); m['pos0'] = m['pos']
        for o in l:
            ONLY = o; ms = grow(o, dict(sex=sex, seed=5, style='sage' if sex == 'Male' else 'bob', brow_h=.006), m); write_glb(heads.OUT + f'{sex}_{o}.glb', src, ms, [dict(name='Hair')], []); print(sex, o, len(ms[0][1][0]['tri']))
    LITE = False; ONLY = None


def sheet(path, S=1024, seed=1):
    """Карта пасом: вісім смужок у першій половині (u 0..1), прозорість у альфі; щільне плетиво береться з тієї ж карти."""
    rng = np.random.default_rng(seed); a = np.zeros((S, S), np.uint8); l = np.full((S, S), 128, np.uint8); W = S // 8
    for c in range(8):
        n = 46 if c % 4 else 30
        for i in range(n):
            u = np.clip(rng.normal(.5, .23), .06, .94); e = rng.uniform(.72, 1.0) if abs(u - .5) < .3 else rng.uniform(.45, .85); bend = rng.normal(0, .06); t = np.linspace(0, 1, 24); xs = (c + u + bend * t * t + (.5 - u) * .35 * t ** 2 + .012 * np.sin(t * rng.uniform(5, 11) + rng.uniform(0, 6))) * W; ys = t * e * S; pts = (np.stack([xs, ys], 1) * 16).astype(np.int32); v = int(rng.uniform(70, 235))
            for s in range(23):
                w = max(1, int(round((5.2 - 3.6 * t[s]) * rng.uniform(.8, 1.15)))); cv2.line(a, tuple(pts[s]), tuple(pts[s + 1]), 255, w, cv2.LINE_AA, 4); cv2.line(l, tuple(pts[s]), tuple(pts[s + 1]), v, w, cv2.LINE_AA, 4)
    l = cv2.addWeighted(l, .75, cv2.GaussianBlur(l, (3, 1), 0), .25, 0); cv2.imwrite(path, np.dstack([l, l, l, a]))


if __name__ == '__main__': sheet(heads.OUT + 'strands.png')
