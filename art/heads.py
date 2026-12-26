"""Голови героїв: форма, шкіра, волосся. Основа — безликі голови Quaternius (CC0), решта намальована тут."""
import sys
from skinlib import *
from scipy.spatial import cKDTree

OUT = os.path.join(os.path.dirname(__file__), '../game/assets/heroes/')
os.makedirs(OUT, exist_ok=True)
S = 2048
V3 = lambda *a: np.array(a, np.float32)
# мірки двох голів: очі, брови, ніс, рот, підборіддя
FACE = dict(Male=dict(eye=(.0345, 1.699), brow=1.7155, nose=1.655, mouth=1.6245, mw=.0265, chin=1.578, ear=1.68, hair=1.762, top=1.81),
            Female=dict(eye=(.038, 1.6555), brow=1.6745, nose=1.6145, mouth=1.584, mw=.029, chin=1.540, ear=1.64, hair=1.722, top=1.766))

H = dict(
    yaryna=dict(sex='Female', seed=1, skin=(.80, .585, .475), flush=(.79, .36, .30), lips=(.68, .30, .28), brow=(.30, .125, .06), hair=(.40, .125, .045), hair2=(.66, .28, .11), iris=(.20, .42, .30), freckles=1., age=.12, stubble=0,
                scar=None, style='braid', brow_h=.0050, brow_arch=.006,
                morph=[('jaw', -.004), ('lips', .0022), ('nosew', -.0022), ('cheek', .0015), ('eyes', .0016), ('chin', -.001)]),
    ustyna=dict(sex='Female', seed=2, skin=(.68, .47, .355), flush=(.66, .30, .23), lips=(.55, .27, .235), brow=(.075, .045, .03), hair=(.055, .032, .024), hair2=(.20, .115, .07), iris=(.30, .17, .07), freckles=.25, age=.1, stubble=0,
                scar='cheek', style='bob', brow_h=.0056, brow_arch=.004,
                morph=[('jaw', .001), ('lips', .0014), ('nosew', -.001), ('nosel', -.004), ('cheek', .0035), ('eyes', .0012), ('chin', -.0035)]),
    zlata=dict(sex='Male', seed=3, skin=(.74, .565, .47), flush=(.70, .37, .31), lips=(.60, .37, .32), brow=(.42, .40, .38), hair=(.50, .50, .51), hair2=(.84, .84, .85), iris=(.25, .46, .62), freckles=.15, age=.85, stubble=.35,
               scar=None, style='sage', brow_h=.0062, brow_arch=.003,
               morph=[('jaw', -.004), ('nosel', .006), ('nosew', -.002), ('hump', .0035), ('cheek', .004), ('hollow', -.006), ('brow', .002), ('chin', .002), ('lips', -.001)]),
    rohneda=dict(sex='Male', seed=4, skin=(.70, .475, .365), flush=(.70, .32, .25), lips=(.56, .31, .26), brow=(.17, .075, .035), hair=(.20, .075, .028), hair2=(.50, .235, .095), iris=(.30, .33, .30), freckles=.3, age=.5, stubble=1.,
                 scar='brow', style='chief', brow_h=.0085, brow_arch=.001,
                 morph=[('jaw', .009), ('nosew', .006), ('nosel', .002), ('hump', .003), ('brow', .005), ('cheek', .003), ('chin', .004), ('neck', .010), ('bent', .003)]),
)

# люди довкола: по три обличчя; волосся й брови фарбує гра, тож тут вони сірі
_g = dict(brow=(.5, .5, .5), hair=(.46, .46, .46), hair2=(.8, .8, .8), style=None, folk=True)
FOLK = dict(
    f1=dict(sex='Female', seed=11, skin=(.79, .585, .475), flush=(.78, .37, .31), lips=(.66, .32, .29), iris=(.24, .36, .50), freckles=.6, age=.15, stubble=0, scar=None, brow_h=.0050, brow_arch=.005, morph=[('jaw', -.002), ('lips', .001), ('nosew', -.001), ('cheek', .002)], **_g),
    f2=dict(sex='Female', seed=12, skin=(.70, .49, .375), flush=(.68, .31, .24), lips=(.57, .28, .24), iris=(.26, .16, .08), freckles=.2, age=.35, stubble=0, scar=None, brow_h=.0056, brow_arch=.003, morph=[('jaw', .003), ('nosel', .002), ('cheek', .003), ('chin', .001)], **_g),
    f3=dict(sex='Female', seed=13, skin=(.75, .56, .46), flush=(.72, .38, .33), lips=(.60, .35, .31), iris=(.30, .38, .26), freckles=.1, age=.85, stubble=0, scar=None, brow_h=.0048, brow_arch=.004, morph=[('hollow', -.003), ('nosel', .003), ('hump', .001), ('lips', -.001)], **_g),
    m1=dict(sex='Male', seed=14, skin=(.72, .51, .40), flush=(.71, .33, .26), lips=(.56, .33, .28), iris=(.26, .38, .48), freckles=.2, age=.3, stubble=.7, scar=None, brow_h=.0068, brow_arch=.003, morph=[('jaw', .002), ('nosew', .001), ('cheek', .002)], **_g),
    m2=dict(sex='Male', seed=15, skin=(.63, .43, .325), flush=(.62, .28, .21), lips=(.49, .28, .23), iris=(.24, .15, .08), freckles=.1, age=.55, stubble=1., scar='brow', brow_h=.0078, brow_arch=.001, morph=[('jaw', .006), ('nosew', .004), ('hump', .003), ('brow', .003), ('chin', .003)], **_g),
    m3=dict(sex='Male', seed=16, skin=(.75, .565, .465), flush=(.73, .38, .32), lips=(.58, .36, .31), iris=(.28, .34, .28), freckles=.2, age=.95, stubble=.4, scar=None, brow_h=.0072, brow_arch=.003, morph=[('hollow', -.005), ('nosel', .005), ('jaw', -.002), ('brow', .002)], **_g))


def g(x, s): return np.exp(-(x / s) ** 2)


def morph(p, h):
    """Риси обличчя: м'які зсуви поверхні."""
    f = FACE[h['sex']]; p = p.copy(); x, y, z = p.T; ax = np.abs(x); sx = np.sign(x); front = ss(-.01, .05, z)
    d = np.zeros_like(p); ex, ey = f['eye']
    for k, v in h['morph']:
        if k == 'jaw':
            m = g(y - (f['mouth'] - .018), .032) * ss(.02, .055, ax) * ss(-.03, .02, z) * ss(f['chin'] - .03, f['chin'] - .005, y); d[:, 0] += sx * v * m
        elif k == 'chin':
            m = g(ax, .024) * g(y - f['chin'] - .004, .02) * front; d[:, 2] += v * m; d[:, 1] -= v * .8 * m
        elif k == 'lips':
            m = g(ax, .024) * front; d[:, 2] += v * m * (g(y - f['mouth'] - .005, .006) + 1.1 * g(y - f['mouth'] + .008, .006))
        elif k == 'nosew':
            m = g(ax - .013, .011) * g(y - f['nose'], .014) * ss(.075, .09, z); d[:, 0] += sx * v * m; d[:, 0] += sx * v * .5 * g(ax - .009, .009) * g(y - f['nose'] - .025, .02) * ss(.08, .09, z)
        elif k == 'nosel':
            m = g(ax, .015) * g(y - f['nose'], .017) * ss(.085, .1, z); d[:, 2] += v * m; d[:, 1] -= v * .35 * m
        elif k == 'hump': d[:, 2] += v * g(ax, .009) * g(y - f['nose'] - .025, .010) * ss(.07, .085, z)
        elif k == 'bent': d[:, 0] += v * g(ax, .014) * g(y - f['nose'] - .012, .014) * ss(.085, .1, z)
        elif k == 'cheek':
            m = g(ax - .05, .018) * g(y - f['eye'][1] + .022, .014) * ss(.02, .05, z); d[:, 0] += sx * v * m; d[:, 2] += v * .8 * m
        elif k == 'hollow':
            m = g(ax - .052, .016) * g(y - f['mouth'] - .012, .017) * ss(.0, .04, z); d[:, 0] += sx * v * m; d[:, 2] += v * .7 * m
        elif k == 'brow': d[:, 2] += v * g(ax - .024, .026) * g(y - f['brow'] - .001, .010) * ss(.04, .07, z)
        elif k == 'neck': d[:, 0] += sx * v * ss(f['chin'] + .01, f['chin'] - .03, y) * ss(.02, .05, ax); d[:, 2] += v * .3 * ss(f['chin'] + .01, f['chin'] - .03, y) * np.sign(z)
        elif k == 'eyes':
            m = g(np.hypot(ax - ex, (y - ey) * 1.0), .016) * front; d[:, 1] += (y - ey) / .008 * v * m * .5
    return (p + d).astype(np.float32)


def pack(uv):
    """Нова розгортка: обличчю майже вся карта."""
    u, v = uv.T.copy(); r = uv.copy()
    face = (u < .372) & (v < .36) & ~((u > .36) & (v > .26)); neck = u > .6; low = v > .55; back = ~(face | neck | low)
    r[face] = np.stack([u * 1.92 + .004, v * 1.92 + .004], 1)[face]
    r[back] = np.stack([(u - .235) * .98 + .735, (v - .262) * .98 + .01], 1)[back]
    r[neck] = np.stack([(u - .665) * 1.0 + .01, (v - .08) * 1.0 + .72], 1)[neck]
    r[low] = np.stack([(u - .055) * 1.6 + .40, (v - .585) * 1.6 + .74], 1)[low]
    return r.astype(np.float32)


def strokes(shape, roots, dirs, L, wpx, seed):
    """Волосинки, намальовані мазками прямо в карті."""
    rng = np.random.default_rng(seed); im = np.zeros(shape, np.uint8)
    for (x, y), d in zip(roots, dirs):
        l = L * rng.uniform(.6, 1.1); d = d + rng.normal(0, .16, 2); d /= np.linalg.norm(d) + 1e-9; b = np.array([-d[1], d[0]]) * rng.normal(0, .12)
        pts = np.array([[x, y] + d * l * t + b * l * t * t for t in np.linspace(0, 1, 5)])
        for i in range(4): cv2.line(im, tuple((pts[i] * 16).astype(int)), tuple((pts[i + 1] * 16).astype(int)), int(rng.uniform(150, 255) * (1 - i * .17)), wpx if i < 2 else 1, cv2.LINE_AA, 4)
    return im.astype(np.float32) / 255


def hairline(p, h):
    """1 там, де на голові росте волосся."""
    f = FACE[h['sex']]; x, y, z = p[..., 0], p[..., 1], p[..., 2]; ax = np.abs(x)
    n = (noise(p, 260, 5) - .5) * .008
    peak = dict(sage=.010, chief=.004).get(h['style'], 0.) * g(ax - .035, .018)
    line = f['hair'] + peak - .9 * np.maximum(ax - .045, 0)          # край над чолом і скронями
    side = f['ear'] - .012 + .5 * np.maximum(z + .0, 0) * 1.2           # за вухом нижче
    lim = np.where(z > .035, line, np.where(z > -.005, side + (line - side) * ss(-.005, .035, z) * .55, f['ear'] - .045))
    ear = (np.hypot((y - f['ear'] - .003) / .030, (z + .018) / .024) < 1) & (ax > .066)
    return ss(-.004, .004, y - lim + n) * (~ear)


def beard_zone(p, h):
    f = FACE[h['sex']]; x, y, z = p[..., 0], p[..., 1], p[..., 2]; ax = np.abs(x); n = (noise(p, 300, 9) - .5) * .008
    top = f['mouth'] - .006 + .55 * np.maximum(ax - .022, 0) + .9 * np.maximum(ax - .052, 0)
    j = ss(.004, -.004, y - top + n) * ss(f['chin'] - .040, f['chin'] - .020, y) * ss(-.012, .004, z)
    m = ss(.004, -.002, y - (f['nose'] - .0135) + n * .4) * ss(f['mouth'] + .0005, f['mouth'] + .005, y) * ss(.040, .034, ax)
    corner = ss(.0245, .029, ax) * ss(.045, .037, ax) * ss(f['nose'] - .016, f['nose'] - .022, y) * ss(f['mouth'] - .02, f['mouth'] - .01, y)
    lips = (ax < f['mw'] + .001) & (np.abs(y - f['mouth'] + .002) < .0095 * np.sqrt(np.clip(1 - (ax / (f['mw'] + .001)) ** 2, 0, 1)) + .001)
    return np.clip(np.maximum(np.maximum(j, m), corner), 0, 1) * (~lips) * ss(.0, .03, z + .02)


def paint(h, m, name):
    f = FACE[h['sex']]; sd = h['seed']; ex, ey = f['eye']
    a = ao([m], 72, .09)[0]
    maps, mask = raster([m], [np.concatenate([m['pos0'], m['nrm'], a, m['pos']], 1)], S)
    ix = near(mask); maps = maps[ix[0], ix[1]]
    p, nrm, A = maps[..., :3], maps[..., 3:6], cv2.GaussianBlur(maps[..., 6], (0, 0), 3)
    x, y, z = p[..., 0], p[..., 1], p[..., 2]; ax = np.abs(x); front = ss(.02, .06, z); age = h['age']
    c = np.ones((S, S, 3), np.float32) * np.array(h['skin'], np.float32); H_ = np.zeros((S, S), np.float32); R = np.full((S, S), .52, np.float32)
    # барва шкіри: рум'янець, прохолодніші й жовтіші місця, плями
    big = noise(p, 45, sd, 3) - .5; mid = noise(p, 180, sd + 1, 3) - .5; fine = noise(p, 900, sd + 2, 2) - .5
    fl = .75 * g(np.hypot(ax - .046, (y - ey + .030) * 1.2), .022) * front + .85 * g(np.hypot(ax, y - f['nose']), .016) * ss(.085, .1, z) + .55 * ss(.068, .08, ax) * g(y - f['ear'], .035) + .3 * g(np.hypot(ax, y - f['chin'] - .008), .018) * front
    fl = np.clip(fl * (.8 + big * 1.4) + .12 + mid * .35, 0, 1); c = mix(c, h['flush'], fl * .42)
    c *= (1 + big * .10 + mid * .09 + fine * .10)[..., None]
    c = mix(c, c * np.array([1.05, 1.0, .88], np.float32), g(y - f['hair'] + .02, .03) * front * .8)
    under = g(np.hypot((ax - ex) / 1.7, y - ey + .0125), .0065) * front; c = mix(c, c * np.array([.80, .70, .74], np.float32), under * (.45 + .4 * age))
    # повіки й лінія вій
    lid = g(np.hypot((ax - ex) / 1.55, (y - ey - .003)), .0095) * front; c = mix(c, c * np.array([.80, .66, .62], np.float32), lid * (.55 if h['sex'] == 'Female' else .4))
    # губи
    t = np.clip(ax / f['mw'], 0, 1); up = (.0062 - .0016 * g(ax, .003) + .0012 * g(ax - .007, .005)) * (1 - t ** 2.2); lo = .0088 * (1 - t ** 2.6); dy = y - f['mouth'] + .0002 * np.cos(x * 900)
    lm = np.where(dy > 0, ss(up + .0009, up - .0011, dy), ss(-lo - .0012, -lo + .0014, dy)) * (ax < f['mw'] + .002) * front * ss(f['mw'] + .002, f['mw'] - .002, ax)
    lc = np.array(h['lips'], np.float32) * (1 + .22 * (noise(p * V3(1, .12, .12), 1500, sd + 3) - .5) + .10 * g(dy + .004, .003))[..., None]; c = mix(c, lc, lm * (.86 if h['sex'] == 'Female' else .62)); R = R - lm * (.16 if h['sex'] == 'Female' else .05)
    H_ -= lm * .35 * ss(.55, .75, noise(p * V3(1, .1, .1), 1700, sd + 4)); mouthline = g(dy, .0011) * (ax < f['mw'] + .003) * front; c *= (1 - .62 * mouthline)[..., None]
    # ніздрі, пори, дрібні зморшки
    po = cells(p, 1050, sd); pore = ss(.32, .05, po[..., 0]); zone = np.clip(.35 + g(np.hypot(ax, y - f['nose'] - .01), .03) + .8 * g(np.hypot(ax - .035, y - f['nose']), .025) + .4 * g(y - f['hair'] + .025, .02), 0, 1.3) * front + .15
    H_ -= pore * zone * .75 * (1 - lm); H_ += (cells(p, 520, sd + 5)[..., 1] - .25) * .35 * (1 - lm); c *= (1 - .10 * pore * zone * (1 - lm))[..., None]
    # вік: чоло, гусячі лапки, носогубна складка
    w = noise(p, 30, sd + 7) - .5; W = np.zeros_like(x)
    fy = (y - f['brow'] - .012); W += ss(.55, .98, np.cos((fy + .0035 * np.cos(ax * 70) + w * .006) * 2 * np.pi / .0088)) * ss(.0, .006, fy) * ss(.040, .028, fy) * ss(.046, .03, ax) * front * .9
    for i in range(4):
        a_ = np.radians(-28 + i * 19); qx, qy = ax - ex - .0195, y - ey + .001; r = qx * np.cos(a_) + qy * np.sin(a_); o = -qx * np.sin(a_) + qy * np.cos(a_) + r * r * 6 * (1 if i < 2 else -1); W += g(o, .0007) * ss(0, .003, r) * ss(.017, .008, r) * front
    nl = ax - (.0185 + (f['nose'] - .004 - y) * .52 + ((f['nose'] - y) ** 2) * -4.); W += 1.3 * g(nl, .0014) * ss(f['nose'] + .004, f['nose'] - .006, y) * ss(f['mouth'] - .010, f['mouth'] + .004, y) * front
    W += .8 * g(ax - .0052 - .2 * np.maximum(y - f['brow'], 0), .0008) * g(y - f['brow'] - .002, .006) * front
    W *= age; H_ -= W * 2.6; c = mix(c, c * np.array([.74, .60, .56], np.float32), np.clip(W, 0, 1) * .75)
    # ластовиння й родимки
    fr = cells(p, 330, sd + 11); lone = noise(np.floor(p * 330) / 330, 330, sd + 12); fk = ss(.30, .12, fr[..., 0]) * ss(.42, .6, noise(p, 120, sd + 13)) * (g(np.hypot(ax - .030, y - f['nose'] - .018), .030) + .35 * g(y - ey, .06)) * front
    c = mix(c, c * np.array([.70, .50, .38], np.float32), np.clip(fk * h['freckles'], 0, 1) * .8)
    # шрам
    if h['scar'] == 'brow': s = g(x - .040 - (y - ey) * .22 + w * .003, .0011) * ss(ey - .036, ey - .026, y) * ss(ey + .042, ey + .032, y) * front * (np.abs(y - ey) > .006)
    elif h['scar'] == 'cheek': s = g((y - (ey - .034)) - (x + .045) * .55 + w * .003, .0008) * ss(-.062, -.056, x) * ss(-.026, -.032, x) * front
    else: s = np.zeros_like(x)
    c = mix(c, np.array(h['skin'], np.float32) * np.array([1.10, .93, .90], np.float32), s * .85); H_ += s * 1.4; R -= s * .1
    # щетина й шкіра під волоссям
    hm = hairline(p, h); hc = np.array(h['hair'], np.float32)
    st = strokes((S, S), [], [], 1, 1, 0)
    if h['stubble']:
        bz = beard_zone(p, h); dots = ss(.36, .12, cells(p, 1500, sd + 21)[..., 0]); c = mix(c, hc * .8 + c * .2, bz * (.42 + .4 * dots) * h['stubble']); H_ += dots * bz * .5
    strandn = noise(p * V3(1, .10, .22), 1900, sd + 30, 2)
    c = mix(c, hc * (.45 + .8 * strandn)[..., None], hm * .94); R = R + hm * .15; H_ += hm * (strandn - .5) * 1.5
    # брови мазками: корені за розгорткою, напрям угору-назовні
    rng = np.random.default_rng(sd); yb = f['brow'] + .0010; bw = .024 if h['sex'] == 'Female' else .027; cx = ex - .001
    u = (ax - (cx - bw)) / (2 * bw); arch = yb + h['brow_arch'] * np.sin(np.clip(u, 0, 1) ** .8 * np.pi * .92) - .004 * ss(.6, 1.05, u) - (.003 if h['sex'] == 'Male' else 0) * ss(.3, 0, u)
    th = h['brow_h'] * (1 - .72 * ss(.45, 1., u)) * ss(-.06, .10, u); bm = ((np.abs(y - arch) < th / 2 * 1.05) & (u > -.02) & (u < 1) & (z > .035) & (mask > 0))
    yy, xx = np.nonzero(bm); n = min(len(yy), 1500 if h['sex'] == 'Male' else 1150); k = rng.choice(len(yy), n, replace=False); roots = np.stack([xx[k], yy[k]], 1).astype(float)
    uu = u[yy[k], xx[k]]; side = np.sign(x[yy[k], xx[k]]); mid_u = S * .355
    d = np.stack([np.where(roots[:, 0] > mid_u, 1., -1.) * (.35 + .75 * uu), -(1.0 - 1.15 * uu)], 1)
    b = strokes((S, S), roots, d, 26 if h['sex'] == 'Male' else 20, 2, sd); b = np.clip(b + .35 * cv2.GaussianBlur(bm.astype(np.float32), (0, 0), 5), 0, 1) * (1 - .9 * np.clip(s * 1.5, 0, 1))
    c = mix(c, np.array(h['brow'], np.float32) * (.75 + .5 * strandn)[..., None], b * .93); H_ += b * .8; R += b * .1
    # підведені очі
    rim = g(np.hypot((ax - ex) / 1.55, (y - ey)) - .0098, .0014) * front; c *= (1 - (.42 if h['sex'] == 'Female' else .25) * rim)[..., None]
    c *= (.60 + .40 * np.clip(A * 1.12, 0, 1) ** 1.1)[..., None] * (1 - .22 * np.array([0, .7, 1.], np.float32) * (1 - np.clip(A * 1.12, 0, 1))[..., None])
    shine = front * (g(np.hypot(ax, y - f['nose'] - .01), .018) + .6 * g(y - f['hair'] + .025, .018) * g(ax, .04)); R = np.clip(R - .10 * shine - .05 * front + .08 * fine, .28, .9)
    small = lambda i, n: cv2.resize(i, (n, n), interpolation=cv2.INTER_AREA)
    # синій канал — де фарбувати під колір волосся
    dye = np.clip(np.maximum(hm, b * .95), 0, 1) if h.get('folk') else np.zeros_like(R); orm = np.stack([np.clip(A * 1.15, 0, 1), R, dye], -1); nm = normal_map(H_, S, 2.1)
    if h.get('folk'): save(OUT + f'{name}_skin.jpg', small(c, 1024), 92); save(OUT + f'{name}_skin_n.jpg', small(nm, 1024), 93); save(OUT + f'{name}_skin_r.jpg', small(orm, 1024), 90)
    else: save(OUT + f'{name}_skin.jpg', c, 93); save(OUT + f'{name}_skin_n.jpg', nm, 94); save(OUT + f'{name}_skin_r.jpg', small(orm, 1024), 90)


def eyes(h, name):
    """Очі: райдужка з волокнами, темний обідок, судинки на білку. Зіниця посередині карти."""
    s = 512; yy, xx = np.mgrid[0:s, 0:s].astype(np.float32); dx, dy = (xx + .5) / s - .5, (yy + .5) / s - .497; r = np.hypot(dx, dy); a = np.arctan2(dy, dx); q = np.stack([np.cos(a) * 3, np.sin(a) * 3, r * 4], -1)
    fib = noise(q, 6, h['seed'], 3); w = np.ones((s, s, 3), np.float32) * V3(.80, .775, .745); w = mix(w, V3(.70, .42, .36), ss(.20, .42, r) * .55); v = noise(np.stack([a * 2.2 + noise(q, 3, 4) * 2, r * 3, r * 0], -1), 5, 7); w = mix(w, V3(.72, .36, .32), ss(.60, .68, v) * ss(.13, .3, r) * .35)
    ir = np.array(h['iris'], np.float32); I = ir * (.55 + 1.15 * fib)[..., None]; I = mix(I, ir * 1.5 + .08, g(r - .055, .018) * .5 * fib); I *= (1 - .75 * ss(.082, .104, r))[..., None]
    c = mix(w, I, ss(.107, .100, r)); c = mix(c, V3(.012, .01, .01), ss(.043, .037, r)); c *= (1 - .38 * ss(.0, -.16, dy) * ss(.35, .1, r))[..., None]
    save(OUT + f'{name}_eye.png', c)


def arms(h, name):
    """Шкіра рук і тіла в розгортці спільних моделей: пори, жилки, волосся на передпліччях, червонуваті суглоби."""
    ms = []
    for q in (('Male_Peasant', 'Male_Wizard') if h['sex'] == 'Male' else ('Female_Ranger', 'Female_Peasant')):
        s = Src(q)
        for m in s.g['meshes']: ms += [dict(p, nrm=smooth_normals(p['pos'], p['tri'])) for p in s.prims(m['name'], 'MI_Regular_' + h['sex'])]
    if not ms: return
    K = 1024; a = ao(ms, 48, .05); mp, mask = raster(ms, [np.concatenate([m['pos'], m['nrm'], x], 1) for m, x in zip(ms, a)], K); ix = near(mask); mp = mp[ix[0], ix[1]]; p, A = mp[..., :3], cv2.GaussianBlur(mp[..., 6], (0, 0), 1.5); sd = h['seed']; ax = np.abs(p[..., 0])
    c = np.ones((K, K, 3), np.float32) * np.array(h['skin'], np.float32); mid = noise(p, 90, sd, 3) - .5; big = noise(p, 22, sd + 1, 3) - .5
    hand = ss(.66, .72, ax); knk = hand * ss(.55, .8, noise(p, 60, sd + 3, 2)); c = mix(c, h['flush'], np.clip(.10 + mid * .4 + big * .3 + knk * .55 + (1 - A) * .5, 0, .6)); c *= (1 + big * .12 + mid * .12)[..., None]
    v = np.abs(noise(p * V3(.35, 1, 1), 55, sd + 5, 2) - .5); vein = ss(.045, .01, v) * ss(.45, .6, ax) * (1 if h['sex'] == 'Male' else .3); c = mix(c, c * V3(.86, .93, 1.0), vein * .6); H_ = vein * 1.3
    cl = cells(p, 420, sd); H_ += (cl[..., 1] - .25) * .8
    if h['sex'] == 'Male':
        r = np.random.default_rng(sd); fz = (ss(.40, .52, ax) * ss(.70, .64, ax) * mask).astype(np.float32); y, x = np.nonzero(fz > r.random((K, K))); k = r.choice(len(y), min(len(y), 5200), replace=False)
        gx = cv2.Sobel(ax, cv2.CV_32F, 1, 0, ksize=5); gy = cv2.Sobel(ax, cv2.CV_32F, 0, 1, ksize=5); d = np.stack([gx[y[k], x[k]], gy[y[k], x[k]]], 1); d /= np.linalg.norm(d, axis=1, keepdims=True) + 1e-9; b = strokes((K, K), np.stack([x[k], y[k]], 1).astype(float), d + r.normal(0, .35, d.shape), 13, 1, sd); c = mix(c, np.array(h['hair'], np.float32) * 1.4, b * (.55 if name == 'rohneda' else .3)); H_ += b * .5
    c *= (.62 + .38 * np.clip(A * 1.1, 0, 1))[..., None]; save(OUT + f'{name}_arm.jpg', c, 92); save(OUT + f'{name}_arm_n.jpg', normal_map(H_, K, 1.6), 93); save(OUT + f'{name}_arm_r.jpg', np.stack([np.clip(A * 1.1, 0, 1), np.full((K, K), .55, np.float32), np.zeros((K, K), np.float32)], -1)[::2, ::2], 90)


if __name__ == '__main__':
    who = sys.argv[1:] or list(H) + list(FOLK) + ['locks']
    for k in who:
        if k == 'locks':
            import hairs
            hairs.locks(); continue
        h = {**H, **FOLK}[k]; src = Src(f"Regular_{h['sex']}_OnlyHead"); skin = eye = hairm = None
        for q in src.g['meshes']:
            for p in src.prims(q['name']):
                if 'Regular' in p['mat']: skin = p
                elif 'Eyes' in p['mat']: eye = p
                else: hairm = p
        skin['nrm'] = smooth_normals(skin['pos'], skin['tri']); m = subdivide(skin, 0 if h.get('folk') else 1); m['pos0'] = m['pos']; m['pos'] = morph(m['pos0'], h); m['nrm'] = smooth_normals(m['pos'], m['tri']); m['uv'] = pack(m['uv']); m['mat'] = 'Skin'
        eye['pos'] = morph(eye['pos'], h); eye['mat'] = 'Eye'
        paint(h, m, k); eyes(h, k); arms(h, k)
        # вії лишаються з основи, брови — мазками
        y0 = FACE[h['sex']]['brow'] - .009; top = hairm['pos'][:, 1]; kp = (top[hairm['tri']] < y0 + .001).all(1); lash = dict(hairm, tri=hairm['tri'][kp], mat='Lash'); lash['pos'] = morph(lash['pos'], h)
        ms = [('Hero_Head', [m]), ('Hero_Eyes', [eye])] + ([('Hero_Lashes', [lash])] if kp.any() else [])
        import hairs
        ms += hairs.grow(k, h, m) if h['style'] else []
        mats = [dict(name=n, pbrMetallicRoughness=dict(metallicFactor=0)) for n in ('Skin', 'Eye', 'Lash', 'Hair', 'Ring')]
        write_glb(OUT + f'{k}.glb', src, ms, mats, []); print(k, [(n, sum(len(q['tri']) for q in l)) for n, l in ms])
