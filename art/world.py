"""Світ: листя, хвоя, трава, кора, каміння й стіни. Розкладка стін лишається від набору Medieval Village (CC0), поверхня намальована наново."""
import sys, json, base64
from ground import *
import ground
A = os.path.join(os.path.dirname(__file__), '../game/assets/'); B = os.path.join(os.path.dirname(__file__), 'base/')


def put(f, im, q=92): cv2.imwrite(A + f, (np.clip(im[..., ::-1] if im.ndim == 3 else im, 0, 1) * 255 + .5).astype(np.uint8), [1, q])


def nmap(h, k):
    a, b = nrm(h.astype(np.float32), k); z = np.sqrt(np.clip(1 - (a * 2 - 1) ** 2 - (b * 2 - 1) ** 2, 0, 1)) * .5 + .5; return np.dstack([a, 1 - b, z])


# ---------- листя ----------
def leaf(im, al, c, ang, L, w, col, rng, curl=.0):
    """Один листок: дві половинки різного тону, жилка, тінь під ним."""
    t = np.linspace(0, 1, 13); wd = w * np.sin(np.pi * t ** .78) ** .9 * (1 - .25 * t); d = np.array([np.cos(ang), np.sin(ang)]); n = np.array([-d[1], d[0]]); mid = c + d * (L * t)[:, None] + n * (curl * L * t * t)[:, None]; P = lambda q: (q * 16).astype(np.int32)
    sh = np.concatenate([mid + n * wd[:, None], (mid - n * wd[:, None])[::-1]]) + (3, 7); cv2.fillPoly(im, [P(sh)], [float(x * .28) for x in col], cv2.LINE_AA, 4)
    for s, k in ((1, 1.12), (-1, .82)):
        q = np.concatenate([mid, (mid + s * n * wd[:, None])[::-1]]); cv2.fillPoly(im, [P(q)], [float(x * k) for x in col], cv2.LINE_AA, 4); cv2.fillPoly(al, [P(q)], 255, cv2.LINE_AA, 4)
        for i in range(2, 11, 2): cv2.line(im, tuple(P(mid[i])), tuple(P(mid[min(i + 2, 12)] + s * n * wd[min(i + 2, 12)] * .85)), [float(x * k * .84) for x in col], 1, cv2.LINE_AA, 4)
    cv2.polylines(im, [P(mid)], False, [float(min(x * 1.45 + .03, 1)) for x in col], 2, cv2.LINE_AA, 4)


def dilate(im, al):
    """Барва тече за край прозорості, щоб здалеку не було темної облямівки."""
    from scipy.ndimage import distance_transform_edt
    i = distance_transform_edt(al < 128, return_distances=False, return_indices=True); return im[i[0], i[1]]


def sprig(name, n, L, col, hue, seed, twigs=9, w=.30):
    """Гілочка від середини картки: прутики й листя довкола."""
    r = np.random.default_rng(seed); im = np.zeros((S, S, 3), np.float32); al = np.zeros((S, S), np.uint8); c = np.array([S / 2, S / 2]); ends = []
    for k in range(twigs):
        a = k * 2 * np.pi / twigs + r.normal(0, .22); R = S * r.uniform(.36, .46); t = np.linspace(0, 1, 8); p = c + np.stack([np.cos(a + .5 * (t - .3) * r.normal(0, 1)), np.sin(a + .5 * (t - .3) * r.normal(0, 1))], 1) * (R * t)[:, None]; ends.append((p, a))
        for i in range(7): cv2.line(im, tuple((p[i] * 16).astype(int)), tuple((p[i + 1] * 16).astype(int)), (.20, .145, .09), max(2, 9 - i), cv2.LINE_AA, 4); cv2.line(al, tuple((p[i] * 16).astype(int)), tuple((p[i + 1] * 16).astype(int)), 255, max(2, 9 - i), cv2.LINE_AA, 4)
    z = np.sort(r.random(n))
    for i in range(n):
        p, a = ends[r.integers(twigs)]; q = r.uniform(.15, 1.); k = q * 7; j = min(int(k), 6); at = p[j] + (p[j + 1] - p[j]) * (k - j); g = (.50 + .62 * z[i]) * r.uniform(.85, 1.15); cc = np.array(col) * g * np.array([1 + r.normal(0, hue), 1 + r.normal(0, hue * .4), 1 + r.normal(0, hue)]); leaf(im, al, at, a + r.choice([-1, 1]) * r.uniform(.25, 1.25), L * r.uniform(.65, 1.15), L * w * r.uniform(.8, 1.15), np.clip(cc, .01, 1), r, r.normal(0, .18))
    im = dilate(im, al); cv2.imwrite(A + f'nature/{name}.png', np.dstack([(np.clip(im[..., ::-1], 0, 1) * 255).astype(np.uint8), al])); print(name, (im * (al[..., None] > 128)).sum((0, 1)) / (al > 128).sum(), (al > 128).mean())


def pine():
    """Соснова лапа: стрижень, бічні прутики й густа хвоя."""
    r = np.random.default_rng(3); im = np.zeros((S, S, 3), np.float32); al = np.zeros((S, S), np.uint8); col = np.array([.17, .30, .07])
    def ndl(p, a, L, g): q = p + np.array([np.cos(a), np.sin(a)]) * L; c = [float(x) for x in np.clip(col * g * (1 + r.normal(0, .12, 3)), .01, 1)]; cv2.line(im, tuple((p * 16).astype(int)), tuple((q * 16).astype(int)), c, 4, cv2.LINE_AA, 4); cv2.line(al, tuple((p * 16).astype(int)), tuple((q * 16).astype(int)), 255, 4, cv2.LINE_AA, 4)
    base = np.array([S * .5, S * .97]); top = np.array([S * .5, S * .03]); tw = []
    for i in range(30):
        t = .04 + .92 * i / 29; p = base + (top - base) * t; s = 1 if i % 2 else -1; Ln = S * .30 * np.sin(np.pi * min(t * .93 + .16, 1)) ** .8 + 20; tw.append((p, -np.pi / 2 + s * r.uniform(.72, 1.0), Ln, t))
    for lay in (0, 1, 2):
        for p, a, Ln, t in tw + [(base, -np.pi / 2, S * .92, .5)]:
            m = int(Ln / 5.2); g = (.55, .85, 1.18)[lay]
            for j in range(m):
                u = (j + r.random()) / m; q = p + np.array([np.cos(a + .25 * u * np.sign(a + np.pi / 2)), np.sin(a + .25 * u * np.sign(a + np.pi / 2))]) * Ln * u; s = r.choice([-1, 1]); ndl(q + r.normal(0, 2, 2), a + s * r.uniform(.35, .95), r.uniform(26, 50) * (1 - .35 * u), g * r.uniform(.75, 1.25) * (.85 + .3 * u))
            if lay == 0:
                e = p + np.array([np.cos(a), np.sin(a)]) * Ln; cv2.line(im, tuple((p * 16).astype(int)), tuple((e * 16).astype(int)), (.19, .13, .08), 7, cv2.LINE_AA, 4); cv2.line(al, tuple((p * 16).astype(int)), tuple((e * 16).astype(int)), 255, 7, cv2.LINE_AA, 4)
    im = dilate(im, al); cv2.imwrite(A + 'nature/Leaf_Pine_C.png', np.dstack([(np.clip(im[..., ::-1], 0, 1) * 255).astype(np.uint8), al])); print('pine', (al > 128).mean())


# ---------- трава ----------
def tufts():
    """Чотири пучки в одній карті та легкі моделі з вигнутих карток."""
    r = np.random.default_rng(9); W, Hh = 1024, 1024; im = np.zeros((Hh, W, 3), np.float32); al = np.zeros((Hh, W), np.uint8); sp = [(80, 11, .45, .80), (46, 7.5, .55, .98), (90, 10, .38, .60), (30, 6.5, .62, .98)]
    for v, (n, w, lo, hi) in enumerate(sp):
        cx = (v + .5) * 256
        for i in range(n):
            z = i / n; x = cx + r.normal(0, 40); x = np.clip(x, v * 256 + 22, v * 256 + 234); L = Hh * r.uniform(lo, hi); lean = r.normal(0, .42) + (x - cx) / 256 * 1.1; t = np.linspace(0, 1, 9); px = np.clip(x + lean * L * .42 * t ** 2.1 + r.normal(0, 10) * np.sin(t * 3), v * 256 + 5, v * 256 + 251); py = Hh - 1 - L * t * (1 - .10 * abs(lean) * t); d = r.random(); c = np.array([.62, .56, .27]) if d < .16 else np.array([.31 + r.uniform(-.04, .08), .46 + r.uniform(-.05, .05), .12]); c = c * (.55 + .65 * z)
            for j in range(8):
                k = .58 + .6 * t[j]; wd = max(1, int(round(w * (1 - t[j] ** 2 * .85)))); a, b = (int(px[j] * 16), int(py[j] * 16)), (int(px[j + 1] * 16), int(py[j + 1] * 16)); cv2.line(im, a, b, [float(q * k) for q in c], wd, cv2.LINE_AA, 4); cv2.line(al, a, b, 255, wd, cv2.LINE_AA, 4)
                if wd > 3: cv2.line(im, (a[0] - 12, a[1]), (b[0] - 12, b[1]), [float(min(1, q * k * 1.35)) for q in c], 1, cv2.LINE_AA, 4)
            if v in (1, 3) and r.random() < .5:
                for q in range(9): e = np.array([px[-1] - (px[-1] - px[-2]) * q * .16, py[-1] + q * 9]); cv2.ellipse(im, (int(e[0] * 16), int(e[1] * 16)), (3 * 16, 6 * 16), r.uniform(-30, 30), 0, 360, [float(x) for x in np.array([.52, .43, .22]) * r.uniform(.7, 1.1)], -1, cv2.LINE_AA, 4); cv2.ellipse(al, (int(e[0] * 16), int(e[1] * 16)), (3 * 16, 6 * 16), 0, 0, 360, 255, -1, cv2.LINE_AA, 4)
    im = dilate(im, al); cv2.imwrite(A + 'nature/Tufts.png', np.dstack([(np.clip(im[..., ::-1], 0, 1) * 255).astype(np.uint8), al]))
    # моделі: висоти як у колишніх, щоб розсип не міняти
    for name, H, wd, cards, vs in (('Grass_Common_Short', 1.31, 1.15, 5, (0, 2)), ('Grass_Common_Tall', 1.6, 1.2, 5, (0, 1)), ('Grass_Wispy_Short', 1.2, 1.1, 4, (1, 3)), ('Grass_Wispy_Tall', 1.64, 1.15, 5, (1, 3))):
        P, N, U, T = [], [], [], []
        for c in range(cards):
            a = c * np.pi / cards + r.uniform(-.2, .2); d = np.array([np.cos(a), 0, np.sin(a)]); n = np.array([-d[2], 0, d[0]]); off = n * r.uniform(-.16, .16) + d * r.uniform(-.1, .1); v = vs[c % 2]; lean = r.uniform(-.22, .22); h = H / .98 * (1. if c % 2 else 1.05); o = len(P)
            for i, t in enumerate((0, .5, 1.)):
                for s in (-1, 1): P.append(off + d * s * wd / 2 * (.85 + .25 * t) + n * lean * t * t + np.array([0, h * t - .03, 0])); N.append((n * .25 + np.array([0, 1, 0])) / 1.03); U.append(((v + .5 + s * .485) / 4, 1 - t * .985))
            for i in range(2): k = o + i * 2; T += [(k, k + 1, k + 2), (k + 1, k + 3, k + 2)]
        P, N, U, T = np.array(P, np.float32), np.array(N, np.float32), np.array(U, np.float32), np.array(T, np.uint16).reshape(-1); b = P.tobytes() + N.tobytes() + U.tobytes() + T.tobytes(); L = [P.nbytes, N.nbytes, U.nbytes, T.nbytes]; off = np.cumsum([0] + L)
        g = dict(asset=dict(version='2.0', generator='art/world.py'), scene=0, scenes=[dict(nodes=[0])], nodes=[dict(name=name, mesh=0)], meshes=[dict(name=name, primitives=[dict(attributes=dict(POSITION=0, NORMAL=1, TEXCOORD_0=2), indices=3, material=0)])], materials=[dict(name='Grass', doubleSided=True, alphaMode='MASK', pbrMetallicRoughness=dict(baseColorTexture=dict(index=0), metallicFactor=0))], textures=[dict(source=0)], images=[dict(uri='Tufts.png')],
                 accessors=[dict(bufferView=0, componentType=5126, count=len(P), type='VEC3', min=P.min(0).tolist(), max=P.max(0).tolist()), dict(bufferView=1, componentType=5126, count=len(P), type='VEC3'), dict(bufferView=2, componentType=5126, count=len(P), type='VEC2'), dict(bufferView=3, componentType=5123, count=len(T), type='SCALAR')], bufferViews=[dict(buffer=0, byteOffset=int(off[i]), byteLength=L[i]) for i in range(4)], buffers=[dict(uri=name + '.bin', byteLength=len(b))])
        open(A + f'nature/{name}.gltf', 'w').write(json.dumps(g)); open(A + f'nature/{name}.bin', 'wb').write(b); print(name, len(T) // 3)


# ---------- кора й камінь ----------
def bark(name, mean, seed, fis=70, lich=.4, stretch=.16):
    r = np.random.default_rng(seed); p = r.random((fis, 2)) * S; q = np.stack([xx + (fnoise(seed, 1.9, 2, 40) - .5) * 70, yy * stretch], -1); q = np.stack([q[..., 0] % S, q[..., 1] % (S * stretch)], -1); P = p * (1, stretch); d, i = cKDTree(P, boxsize=(S, S * stretch)).query(q.reshape(-1, 2), k=2); d = d.reshape(S, S, 2).astype(np.float32); i = i.reshape(S, S, 2)[..., 0]; e = d[..., 1] - d[..., 0]; ridge = ss(0, 26, e) ** .7; t = r.random(fis)[i]; f = fnoise(seed + 1, 1.05, 14, 1e9, (.22, 1.)) ; f = fnoise(seed + 1, 1.05, 14, 1e9, (1., .22)) * 0 + f; b = fnoise(seed + 2, 1.7, 2); cr = ss(.62, .72, fnoise(seed + 3, 1.3, 8, 1e9, (1., 3.))) * .5; h = ridge * (.62 + .2 * t) + f * .28 - cr * .22
    v = (.34 + .62 * ridge) * (.8 + .4 * t) * (.70 + .6 * f) * (1 - .35 * cr); v = v.mean() + (v - v.mean()) * .72; im = np.array(mean, np.float32) / .60 * v[..., None]; li = ss(.60, .74, b) * lich * ss(.35, .6, f); im = im * (1 - li[..., None]) + np.array([.42, .45, .34], np.float32) * (.55 + .7 * f)[..., None] * li[..., None]; put(f'nature/{name}.jpg', im); put(f'nature/{name}_Normal.jpg', nmap(cv2.GaussianBlur(h, (0, 0), .9), 17), 94); print(name, im.mean((0, 1)))


def stone():
    """Скеля: світліший камінь із шарами, тріщинами й трохи моху в заглибинах."""
    im, h, _ = rock(); e, k, _ = vor(34, 77, 40); r = np.random.default_rng(77); face = r.uniform(.80, 1.18, 34)[k].astype(np.float32); face = cv2.GaussianBlur(face, (0, 0), 1.2); cr = ss(5, .6, e); st = fnoise(210, 1.6, 2, 1e9, (.3, 1.)); band = np.abs(((st * 7) % 1) - .5) * 2; f = fnoise(211, 1.0, 20)
    v = im.mean(-1, keepdims=True); im = v + (im - v) * .8; im = im * 1.62 * face[..., None] * (.88 + .24 * band)[..., None] * (.86 + .30 * f)[..., None] * np.array([1.03, 1.0, .95], np.float32); im = im * (1 - .5 * cr)[..., None]; rim = ss(16, 5, e) * (1 - cr) * .16; im = im * (1 + rim)[..., None]
    mo = ss(.56, .70, fnoise(200, 1.7, 2)) * ss(.4, .6, fnoise(201, 1.0, 10)) * .42; im = im * (1 - mo[..., None]) + np.array([.27, .32, .13], np.float32) * (.6 + .8 * fnoise(202, .9, 20))[..., None] * mo[..., None]; h = h + face * .35 - cr * .3
    put('nature/Rocks_Diffuse.jpg', im); put('nature/PathRocks_Diffuse.jpg', im * np.array([1.02, 1., .95], np.float32)); put('nature/Rocks_Normal.jpg', nmap(cv2.GaussianBlur(h, (0, 0), .9), 15), 94); print('rocks', im.mean((0, 1)))
    d = im.mean(-1, keepdims=True) * np.array([1.38, 1.02, .66], np.float32); cv2.imwrite(A + 'nature/Rocks_Desert_Diffuse.png', (np.clip(d[..., ::-1], 0, 1) * 255).astype(np.uint8))


def canvas():
    """Полотно наметів і наметових дашків: лляне плетиво, шви, складки, вишита кайма."""
    x, y = xx / S, yy / S; w = (np.sin(x * 2 * np.pi * 128) * np.sin(y * 2 * np.pi * 128) * .5 + .5); th = fnoise(301, .8, 40, 1e9, (.05, 1.)) * .5 + fnoise(302, .8, 40, 1e9, (1., .05)) * .5
    fold = fnoise(303, 1.7, 1, 12, (.9, 3.2)); st = ss(.58, .78, fnoise(304, 1.6, 2)); seam = np.minimum(np.abs(x - .5), np.minimum(x, 1 - x)) * S; sh = ss(9, 3, seam); stitch = ss(2.4, 1., np.abs(seam - 8)) * (np.sin(y * 2 * np.pi * 46) > -.2)
    h = w * .10 + th * .25 + fold * 1.3 + sh * .5; v = (.80 + .10 * w + .16 * (th - .5) + .38 * (fold - .5)) * (1 - .22 * ss(14, 8, seam) * (1 - sh)); im = np.array([1., .975, .93], np.float32) * v[..., None]; im = im * (1 - .16 * st[..., None] * np.array([.6, .9, 1.4], np.float32)); im = im * (1 - .4 * stitch)[..., None]
    put('props/Canvas_BaseColor.jpg', im); put('props/Canvas_Normal.jpg', nmap(cv2.GaussianBlur(h.astype(np.float32), (0, 0), 1.), 9), 92)
    # кайма: ромби, хрести й зубці, усе власне
    W, H_ = 1024, 256; b = np.zeros((H_, W, 3), np.float32) + (.86, .80, .68); red = (.60, .09, .07); dk = (.16, .10, .08); n = 8; q = W / n
    for i in range(n + 1):
        c = (i * q, H_ / 2)
        for r, col in ((74, red), (52, (.86, .80, .68)), (34, dk), (17, (.80, .56, .22))): cv2.fillConvexPoly(b, np.array([[c[0], c[1] - r], [c[0] + r * .8, c[1]], [c[0], c[1] + r], [c[0] - r * .8, c[1]]], np.float32).astype(np.int32), col, cv2.LINE_AA)
        m = (c[0] + q / 2, c[1])
        for a in (-1, 1): cv2.line(b, (int(m[0] - 16), int(m[1] - 16 * a)), (int(m[0] + 16), int(m[1] + 16 * a)), red, 7, cv2.LINE_AA)
        for k in range(4):
            u = c[0] + k * q / 4
            for yy0, d in ((26, 1), (H_ - 26, -1)): cv2.fillConvexPoly(b, np.array([[u, yy0], [u + q / 4, yy0], [u + q / 8, yy0 + 22 * d]], np.float32).astype(np.int32), red, cv2.LINE_AA)
    b[8:18] = dk; b[-18:-8] = dk; th2 = cv2.resize(th, (W, H_)); ww = cv2.resize(w, (W, H_)); b = b * (.82 + .18 * ww + .25 * (th2 - .5))[..., None]; put('props/Canvas_Hem.jpg', b); print('canvas', im.mean((0, 1)))


# ---------- стіни й дахи ----------
def height(n):
    """Висоти з карти нормалей: розв'язує градієнт через Фур'є (карта безшовна)."""
    gx = -(n[..., 0] * 2 - 1); gy = (n[..., 1] * 2 - 1); gx -= gx.mean(); gy -= gy.mean(); s = n.shape[0]; w = np.fft.fftfreq(s) * 2 * np.pi; X, Y = np.meshgrid(w, w); d = X * X + Y * Y; d[0, 0] = 1; h = np.real(np.fft.ifft2((-1j * X * np.fft.fft2(gx) - 1j * Y * np.fft.fft2(gy)) / d)); lo, hi = np.percentile(h, (1, 99)); return np.clip((h - lo) / (hi - lo + 1e-6), 0, 1).astype(np.float32)


def rd(f, s=2048): i = cv2.imread(B + f)[..., ::-1]; return cv2.resize(i, (s, s), interpolation=cv2.INTER_CUBIC).astype(np.float32) / 255


def wall(folder, name, norm, rough, k=9., sat=.72, wet=0., out=None):
    """Нова поверхня на старій розкладці: матеріал упізнаємо за барвою."""
    ground.S = 2048; ground.yy, ground.xx = np.mgrid[0:2048, 0:2048].astype(np.float32); sd = sum(map(ord, name)); b = rd(f'{folder}/{name}_BaseColor.png'); n = rd(f'{folder}/{norm}_Normal.png'); R = rd(f'{folder}/{rough}.png'); H = height(n); hsv = cv2.cvtColor(b, cv2.COLOR_RGB2HSV); hue, st, vl = hsv[..., 0], hsv[..., 1], hsv[..., 2]
    soft = cv2.bilateralFilter(b, 9, .10, 7); g = lambda q, s=2.: cv2.GaussianBlur(q.astype(np.float32), (0, 0), s); wood = ss(.4, .6, g((hue > 12) & (hue < 38) & (st > .48), 6)) * (0 if 'Tiles' in name or 'RedBrick' in name or 'Uneven' in name or 'Plaster' in name else 1); stone_ = 1 - wood
    grain = cv2.GaussianBlur(fnoise(sd, 1.25, 12, 1e9, (1., .05)), (31, 1), 0); grain = np.clip((grain - grain.mean()) / grain.std() * .16 + .5, 0, 1); ring = fnoise(sd + 1, 1.5, 3, 60, (1., .05)); lines_ = np.abs(((ring * 9) % 1) - .5) * 2; pit = ss(.66, .80, fnoise(sd + 2, .75, 60)); f = fnoise(sd + 3, 1.05, 24); bl = fnoise(sd + 4, 1.7, 2); mid_ = fnoise(sd + 5, 1.3, 10, 160); crack = ss(.66, .73, fnoise(sd + 6, 1.25, 14, 1e9, (1., .035)))
    h = H * 1. + wood * (grain * .05 + lines_ * .02 - crack * .07) + stone_ * (f * .17 + mid_ * .10 - pit * .11)
    ao = np.clip(1 - 3.2 * np.maximum(cv2.GaussianBlur(H, (0, 0), 14) - H, 0), .25, 1) * np.clip(1 - 2.4 * np.maximum(cv2.GaussianBlur(H, (0, 0), 5) - H, 0), .4, 1); c = soft; lum = (c @ np.array([.3, .59, .11], np.float32))[..., None]; c = lum + (c - lum) * sat
    c = c * (1 + wood * ((grain - .5) * .52 + (lines_ - .5) * .12) * 1. + stone_ * ((f - .5) * .34 + (mid_ - .5) * .26))[..., None] * (1 - .28 * wood * crack - .22 * stone_ * pit)[..., None] * (.80 + .40 * bl)[..., None]
    old = wood * ss(.52, .74, bl) * .42; c = c * (1 - old[..., None]) + (np.array([.47, .44, .40], np.float32) * (.5 + grain)[..., None]) * old[..., None] * 1.
    li = stone_ * ss(.60, .74, fnoise(sd + 8, 1.6, 3)) * ss(.42, .60, f) * (.35 if 'Plaster' not in name else .0); c = c * (1 - li[..., None]) + np.array([.36, .38, .25], np.float32) * (.6 + .6 * f)[..., None] * li[..., None]
    if 'Tiles' in name:
        # черепиця: рівний глиняний тон, кожна трохи інша, край світліший, мох приглушений
        gm = g(((hue > 44) & (hue < 170) & (st > .3)).astype(np.float32), 5)[..., None]; c = c * (1 - gm) + np.array([.36, .26, .15], np.float32) * (.6 + .7 * f)[..., None] * gm
        cell = (np.floor(ground.xx / 2048 * 6).astype(int) * 7 + np.floor((ground.yy / 2048 + .115) * 4).astype(int) * 13) % 24; rr = np.random.default_rng(4); tn = cv2.GaussianBlur(rr.uniform(.86, 1.13, 24)[cell].astype(np.float32), (0, 0), 3)[..., None]; hu = rr.uniform(-.04, .05, 24)[cell]; c = c * tn * np.stack([1 + hu * .3, 1 + hu, 1 + hu * 1.6], -1).astype(np.float32)
        so = ss(.56, .78, fnoise(sd + 9, 1.6, 2)); c = c * (1 - .16 * so)[..., None]; run = ss(.55, .8, fnoise(sd + 13, 1.4, 6, 1e9, (3., .35))); c = c * (1 - .12 * run)[..., None]
        lip = np.clip((cv2.GaussianBlur(H, (0, 0), 2) - cv2.GaussianBlur(H, (0, 0), 12)) * 3.2, 0, .5); c = c * (1.12 + lip)[..., None] + np.array([.05, .03, .015], np.float32) * lip[..., None]
    if 'UnevenBrick' in name:
        # камінь світліший за глину, кожен камінь свого відтінку
        mo = ss(.10, .2, st)[..., None]; mo = g(mo[..., 0], 2)[..., None]; big = fnoise(sd + 14, 1.8, 3, 14)[..., None]; c = c * (1 - mo) * (1.06 + .55 * (big - .5)) * np.array([1.05, 1.02, .97], np.float32) * 1.22 + c * mo * np.array([1.16, 1.08, .95], np.float32) * 1.05
    if 'Plaster' in name: e, _, _ = vor2(sd); cr = ss(3., .5, e) * ss(.56, .66, fnoise(sd + 11, 1.8, 2)); h = h - cr * .5; c *= (1 - .32 * cr)[..., None]; dr = ss(.6, .8, fnoise(sd + 12, 1.5, 2, 1e9, (3., .3))); c = c * (1 - .10 * dr)[..., None]; m0 = c.mean((0, 1)); c = m0 + (c - m0) * .62; c = c * np.array([1.24, 1.20, 1.10], np.float32)
    c = c * (.42 + .58 * ao)[..., None]; q = out or f'{folder}/{name}'; put(q + '_BaseColor.jpg', c, 90)
    if norm == name: put(q + '_Normal.jpg', nmap(cv2.GaussianBlur(h.astype(np.float32), (0, 0), .8), k * 2), 92)
    rr = R[..., 1] if 'ORM' in rough else R[..., 0]; rr = np.clip(rr * .5 + .42 + (f - .5) * .15 * stone_ - .10 * wood * grain, .2, 1); small = lambda i: cv2.resize(i, (1024, 1024), interpolation=cv2.INTER_AREA)
    if rough.startswith(name) and 'ORM' in rough: put(f'{folder}/{rough}.jpg', small(np.dstack([ao, rr, R[..., 2]]).astype(np.float32)), 90)
    elif rough.startswith(name): put(f'{folder}/{rough}.jpg', small(np.dstack([rr] * 3).astype(np.float32)), 90)
    ground.S = 1024; ground.yy, ground.xx = np.mgrid[0:1024, 0:1024].astype(np.float32); print(name)


def vor2(sd): return vor(60, sd, 60)


if __name__ == '__main__':
    w = sys.argv[1:] or ['leaves', 'tufts', 'bark', 'stone', 'canvas', 'walls']
    if 'leaves' in w: sprig('Leaves_NormalTree_C', 185, 146, (.37, .47, .11), .10, 1); sprig('Leaves_TwistedTree_C', 260, 104, (.68, .16, .12), .12, 2, 11, .34); pine()
    if 'tufts' in w: tufts()
    if 'bark' in w: bark('Bark_NormalTree', (.52, .36, .27), 31); bark('Bark_DeadTree', cv2.imread(B + 'nature/Bark_DeadTree.png')[..., ::-1].mean((0, 1)) / 255, 32, 60, .25); bark('Bark_TwistedTree', cv2.imread(B + 'nature/Bark_TwistedTree.png')[..., ::-1].mean((0, 1)) / 255, 33, 80, .5, .3)
    if 'stone' in w: stone()
    if 'canvas' in w: canvas()
    if 'roofs' in w:
        for t in ('UnevenBrick', 'RoundTiles'): wall('village', f'T_{t}', f'T_{t}', f'T_{t}_Roughness', sat=.80 if t == 'RoundTiles' else .78)
        wall('village', 'T_Plaster', 'T_Plaster', 'T_Plaster_ORM')
    if 'walls' in w:
        for t in ('Brick', 'UnevenBrick', 'RoundTiles', 'WoodTrim'): wall('village', f'T_{t}', f'T_{t}', f'T_{t}_Roughness', sat=.80 if t == 'RoundTiles' else .78)
        wall('village', 'T_RedBrick', 'T_Brick', 'T_Brick_Roughness', sat=.66)
        for t in ('Plaster', 'RockTrim'): wall('village', f'T_{t}', f'T_{t}', f'T_{t}_ORM')
        for t in ('Furniture', 'Props'): wall('props', f'T_Trim_{t}', f'T_Trim_{t}', f'T_Trim_{t}_ORM')
