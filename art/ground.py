"""Вісім безшовних поверхонь для землі та кілька для будівель: усе намальовано тут, без чужих карт."""
import os, sys, numpy as np, cv2
from scipy.spatial import cKDTree
S = 1024
OUT = os.path.join(os.path.dirname(__file__), '../game/assets/ground/')


def fnoise(seed, a=1.8, lo=0, hi=1e9, stretch=(1., 1.)):
    """Безшовний шум 0..1: спектр 1/f^a, смуга частот lo..hi."""
    r = np.random.default_rng(seed); f = np.fft.fft2(r.normal(size=(S, S))); y, x = np.meshgrid(np.fft.fftfreq(S) * S * stretch[1], np.fft.fftfreq(S) * S * stretch[0], indexing='ij'); k = np.hypot(x, y); k[0, 0] = 1
    n = np.real(np.fft.ifft2(f * k ** -a * ((k >= lo) & (k <= hi)))); n = (n - n.mean()) / n.std(); return np.clip(n * .2 + .5, 0, 1).astype(np.float32)


yy, xx = np.mgrid[0:S, 0:S].astype(np.float32)


def vor(n, seed, warp=0., relax=0):
    r = np.random.default_rng(seed); p = r.random((n, 2)) * S
    for _ in range(relax):
        g = r.random((n * 60, 2)) * S; i = cKDTree(p, boxsize=S).query(g)[1]; d = (g - p[i] + S / 2) % S - S / 2; m = np.zeros((n, 2)); c = np.bincount(i, minlength=n)[:, None] + 1e-6; np.add.at(m, i, d); p = (p + m / c) % S
    q = np.stack([xx, yy], -1)
    if warp: q = (q + np.stack([fnoise(seed + 5, 1.6, 4) - .5, fnoise(seed + 6, 1.6, 4) - .5], -1) * warp * 2) % S
    d, i = cKDTree(p, boxsize=S).query(q.reshape(-1, 2), k=2); d = d.reshape(S, S, 2).astype(np.float32); i = i.reshape(S, S, 2); a, b = p[i[..., 0]], p[i[..., 1]]; w = np.linalg.norm((b - a + S / 2) % S - S / 2, axis=-1).astype(np.float32)
    return (d[..., 1] ** 2 - d[..., 0] ** 2) / (2 * w + 1e-6), i[..., 0], d[..., 0]


def ss(a, b, x): t = np.clip((x - a) / (b - a), 0, 1); return t * t * (3 - 2 * t)


def lines(pts, cols, ws, hs, im, h):
    """Мазки з перехлестом через край: колір в `im`, висота в `h`."""
    for P, c, w, z in zip(pts, cols, ws, hs):
        lo, hi = P.min(0) - 8, P.max(0) + 8
        for ox in ((0, S) if lo[0] < 0 else (0, -S) if hi[0] > S else (0,)):
            for oy in ((0, S) if lo[1] < 0 else (0, -S) if hi[1] > S else (0,)):
                q = ((P + (ox, oy)) * 16).astype(np.int32); n = len(q) - 1
                for i in range(n):
                    t = i / n; k = .55 + .6 * t; wd = max(1, int(round(w * (1 - .75 * t)))); cv2.line(im, tuple(q[i]), tuple(q[i + 1]), [float(x * k) for x in c], wd, cv2.LINE_AA, 4); cv2.line(h, tuple(q[i]), tuple(q[i + 1]), float(z * (.5 + .5 * t)), wd, cv2.LINE_AA, 4)


def grass(seed=1, dry=.12, n=30000, base=(.10, .13, .04), lean=1.):
    r = np.random.default_rng(seed); im = np.ones((S, S, 3), np.float32) * np.array(base, np.float32) * (.6 + .8 * fnoise(seed, 1.4, 3))[..., None]; h = fnoise(seed + 1, 1.5, 4) * .12; clump = fnoise(seed + 2, 1.6, 2, 40); cp = clump[r.integers(0, S, n), r.integers(0, S, n)]
    x = r.random((n, 2)) * S; order = np.argsort(r.random(n) + clump[x[:, 1].astype(int), x[:, 0].astype(int)] * .8); x = x[order]; ang = r.normal(-np.pi / 2, 1.15, n) + (fnoise(seed + 3, 2., 1, 8)[x[:, 1].astype(int), x[:, 0].astype(int)] - .5) * 5 * lean; L = r.uniform(18, 52, n); bend = r.normal(0, .5, n); z = np.linspace(.25, 1, n); P = []; C = []
    for i in range(n):
        t = np.linspace(0, 1, 4); a = ang[i] + bend[i] * t; P.append(x[i] + np.stack([np.cos(a), np.sin(a)], 1) * (L[i] * t)[:, None]); g = r.uniform(.75, 1.25) * (.55 + .6 * z[i]); C.append(np.array([.42, .36, .16] if r.random() < dry else [.20 + r.uniform(-.05, .06), .33 + r.uniform(-.05, .05), .075]) * g)
    lines(P, C, r.uniform(2.2, 4.4, n), z, im, h); return im, cv2.GaussianBlur(h, (0, 0), .7), np.full((S, S), .9, np.float32)


def stones(im, h, seed, n, r0, r1, col, var=.25, top=.5):
    r = np.random.default_rng(seed); rough = fnoise(seed + 9, 1.2, 12)
    for _ in range(n):
        R = r0 + (r1 - r0) * r.random() ** 2.6; c = r.random(2) * S; a = r.uniform(0, np.pi); e = r.uniform(.6, 1.); m = int(R * 1.5) + 2; Y, X = np.mgrid[-m:m + 1, -m:m + 1].astype(np.float32); u = X * np.cos(a) + Y * np.sin(a); v = (-X * np.sin(a) + Y * np.cos(a)) / e; th = np.arctan2(v, u); d = np.hypot(u, v) / (R * (1 + .13 * np.sin(th * 3 + a * 7) + .08 * np.sin(th * 5 + a * 3))); k = ss(1.0, .86, d); dome = np.sqrt(np.clip(1 - d * d, 0, 1)); iy = (int(c[1]) + np.arange(-m, m + 1)) % S; ix = (int(c[0]) + np.arange(-m, m + 1)) % S; g = np.ix_(iy, ix); sh = ss(1.45, .95, d) * (1 - k); im[g] *= (1 - .45 * sh)[..., None]; q = np.array(col) * r.uniform(1 - var, 1 + var) * np.array([1, r.uniform(.96, 1.03), r.uniform(.92, 1.06)]); im[g] = im[g] * (1 - k[..., None]) + (q * (.62 + .5 * dome[..., None]) * (.8 + .4 * rough[g][..., None])) * k[..., None]; h[g] = np.maximum(h[g] * (1 - k), k * (h[g] * .3 + top * (R / r1) ** .6 * dome + .12))


def dirt(seed=21):
    b = fnoise(seed, 1.5, 2); f = fnoise(seed + 1, .9, 30); m = fnoise(seed + 2, 1.3, 8, 90); im = np.array([.36, .26, .17], np.float32) * (.62 + .5 * b + .3 * (f - .5) + .25 * (m - .5))[..., None]; h = b * .30 + m * .12 + f * .07; e, _, _ = vor(150, seed, 26); cr = ss(2.6, .4, e) * ss(.5, .66, fnoise(seed + 3, 1.7, 2)); im *= (1 - .45 * cr)[..., None]; h -= cr * .10; stones(im, h, seed, 1500, 2, 9, (.42, .36, .29), top=.28); stones(im, h, seed + 1, 46, 9, 26, (.40, .36, .32), top=.45); r = np.random.default_rng(seed); n = 260; x = r.random((n, 2)) * S; a = r.uniform(0, 6.28, n); lines([x[i] + np.stack([np.cos(a[i] + np.linspace(0, r.normal(0, .6), 4)), np.sin(a[i] + np.linspace(0, r.normal(0, .6), 4))], 1) * np.linspace(0, r.uniform(14, 40), 4)[:, None] for i in range(n)], [np.array([.46, .38, .20]) * r.uniform(.6, 1.1) for _ in range(n)], r.uniform(1.5, 3, n), np.full(n, .5), im, h); return im, h, np.clip(.96 - .1 * b, 0, 1)


def rock(seed=41):
    b = fnoise(seed, 1.7, 1); st = fnoise(seed + 1, 1.7, 2, 1e9, (.35, 1.)); lay = np.abs(((st * 5.5 + b * 1.2) % 1) - .5) * 2; e1, i1, _ = vor(26, seed, 46); e2, i2, _ = vor(160, seed + 1, 22); r = np.random.default_rng(seed); t1 = r.random(26)[i1]; t2 = r.random(160)[i2]; f = fnoise(seed + 2, 1.05, 18); c1 = ss(7, .5, e1); c2 = ss(3, .3, e2) * ss(.45, .6, fnoise(seed + 5, 1.8, 2)); gx = r.normal(0, 1, (160, 2))[i2]; tilt = ((xx % 90 - 45) * gx[..., 0] + (yy % 90 - 45) * gx[..., 1]) * 0
    h = t1 * .38 + t2 * .16 + lay * .13 + b * .22 + f * .15 - c1 * .34 - c2 * .18 + tilt; v = .55 + .30 * t1 + .14 * t2 + .26 * (lay - .5) + .42 * (f - .5) + .25 * (b - .5) - .38 * c1 - .25 * c2; im = np.array([.42, .405, .385], np.float32) * v[..., None]; li = ss(.60, .72, fnoise(seed + 7, 1.5, 3)) * ss(.4, .6, f) * (1 - c1); im = im * (1 - .5 * li[..., None]) + np.array([.33, .35, .22], np.float32) * (.6 + .7 * f)[..., None] * .5 * li[..., None]; return im, h, np.clip(.86 - .12 * (f - .5), 0, 1)


def sand(seed=61):
    w = fnoise(seed, 2.2, 1, 12); ph = (yy * 13 / S + (w - .5) * 3.2 + (fnoise(seed + 1, 2., 1, 6) - .5) * 2) * 2 * np.pi; ph = np.round(13) * yy / S * 2 * np.pi + (w - .5) * 20; rip = np.sin(ph) * .5 + .5; rip = rip ** 1.6; g = fnoise(seed + 2, .15, 60); b = fnoise(seed + 3, 1.6, 2); im = np.array([.60, .43, .23], np.float32) * (.70 + .22 * rip + .30 * (g - .5) + .22 * b)[..., None]; h = rip * .42 + b * .15 + g * .07; stones(im, h, seed, 240, 1.5, 5, (.55, .42, .28), top=.2); return im, h, np.full((S, S), .93, np.float32)


def snow(seed=71):
    b = fnoise(seed, 2.0, 1); m = fnoise(seed + 1, 1.6, 6, 70); g = fnoise(seed + 2, .2, 80); cr = np.abs(fnoise(seed + 3, 1.8, 3) - .5); h = b * .5 + m * .26 + g * .05 + ss(.02, .0, cr) * .05; v = .82 + .16 * (b - .5) + .14 * (m - .5) + .10 * (g - .5); im = np.stack([v * .93, v * .965, v * 1.02], -1).astype(np.float32); return im, h, np.clip(.72 - .25 * (g > .74), 0, 1).astype(np.float32)


def moss(seed=81):
    im, h, _ = grass(seed, .05, 21000, (.085, .10, .035), .4); im = im * np.array([.88, .92, .9], np.float32); w = fnoise(seed + 5, 1.8, 2); wet = ss(.52, .64, w); mud = np.array([.15, .115, .07], np.float32) * (.6 + .7 * fnoise(seed + 6, 1.3, 6))[..., None]; im = im * (1 - wet[..., None]) + mud * wet[..., None]; h = h * (1 - wet) * .9 + wet * fnoise(seed + 7, 1.6, 6) * .10; stones(im, h, seed, 60, 3, 9, (.22, .2, .13), top=.2); r = np.random.default_rng(seed); n = 420; x = r.random((n, 2)) * S; a = r.uniform(0, 6.28, n); lines([x[i] + np.stack([np.cos(a[i]) * np.linspace(0, 16, 3), np.sin(a[i]) * np.linspace(0, 16, 3)], 1) for i in range(n)], [np.array([.36, .22, .08]) * r.uniform(.5, 1.1) for _ in range(n)], np.full(n, 7), np.full(n, .4), im, h); return im, h, 1 - .62 * wet


def cobble(seed=91):
    e, i, d = vor(150, seed, 7, 6); r = np.random.default_rng(seed); t = r.random(150)[i]; hu = r.random(150)[i]; k = ss(2.2, 7.5, e); dome = np.clip(e / 34, 0, 1) ** .45; f = fnoise(seed + 2, 1.15, 14); b = fnoise(seed + 3, 1.6, 2); st = np.array([.40, .40, .41], np.float32) * (.68 + .5 * t[..., None] + .5 * (f[..., None] - .5)) * np.stack([.97 + .08 * hu, np.ones_like(hu), 1.05 - .08 * hu], -1); gap = np.array([.17, .15, .11], np.float32) * (.5 + .8 * f)[..., None]; im = gap * (1 - k[..., None]) + st * (.72 + .3 * dome[..., None]) * k[..., None]; mo = ss(.56, .7, b) * (1 - k * .75); im = im * (1 - .6 * mo[..., None]) + np.array([.15, .20, .07], np.float32) * .6 * mo[..., None]; h = k * (.30 + dome * .45 + t * .14) + f * .10; return im, h, np.clip(.86 - .24 * k * dome, 0, 1)


def ash(seed=101):
    b = fnoise(seed, 1.5, 2); f = fnoise(seed + 1, .8, 30); e, i, _ = vor(230, seed, 24); cr = ss(3.2, .4, e); im = np.array([.24, .225, .22], np.float32) * (.55 + .55 * b + .45 * (f - .5))[..., None]; h = b * .32 + f * .10 - cr * .16; im *= (1 - .55 * cr)[..., None]; stones(im, h, seed, 420, 2, 12, (.12, .11, .11), .5, .32); r = np.random.default_rng(seed); n = 160; x = r.random((n, 2)) * S; a = r.uniform(0, 6.28, n); lines([x[i] + np.stack([np.cos(a[i]) * np.linspace(0, r.uniform(20, 60), 4), np.sin(a[i]) * np.linspace(0, r.uniform(20, 60), 4)], 1) for i in range(n)], [np.array([.07, .062, .06]) * r.uniform(.6, 1.4) for _ in range(n)], r.uniform(3, 8, n), np.full(n, .5), im, h); return im, h, np.full((S, S), .95, np.float32)


def nrm(h, k):
    p = np.pad(h, 2, mode='wrap'); gx = cv2.Sobel(p, cv2.CV_32F, 1, 0, ksize=3)[2:-2, 2:-2] / 8 * k; gy = cv2.Sobel(p, cv2.CV_32F, 0, 1, ksize=3)[2:-2, 2:-2] / 8 * k; l = np.sqrt(gx ** 2 + gy ** 2 + 1); return -gx / l * .5 + .5, -gy / l * .5 + .5


LAYERS = [('grass', grass, 9), ('dirt', dirt, 14), ('rock', rock, 16), ('sand', sand, 9), ('snow', snow, 11), ('moss', moss, 10), ('cobble', cobble, 13), ('ash', ash, 14)]
IMP = '''[remap]

importer="2d_array_texture"
type="CompressedTexture2DArray"

[deps]

source_file="res://assets/ground/{f}"

[params]

compress/mode=2
compress/high_quality=false
compress/lossy_quality=0.7
compress/uastc_level=0
compress/rdo_quality_loss=0.0
compress/hdr_compression=1
compress/channel_pack=1
mipmaps/generate=true
mipmaps/limit=-1
slices/horizontal=4
slices/vertical=2
'''
if __name__ == '__main__':
    C = np.zeros((S * 2, S * 4, 3), np.float32); N = np.zeros_like(C)
    for i, (n, fn, k) in enumerate(LAYERS):
        im, h, ro = fn(); h = h.astype(np.float32); im = np.clip(im, 0, 1).astype(np.float32); m = im.reshape(-1, 3).mean(0); print(n, m.round(3), h.min().round(2), h.max().round(2))
        # барву зводимо до середньої 0.5: колір місцевості додає гра
        l = im @ np.array([.3, .59, .11], np.float32); d = np.clip((im / m * .5 + (l / l.mean())[..., None] * .5) * .42, 0, 1); a, b = nrm(cv2.GaussianBlur(h, (0, 0), .8), k); h = (h - h.min()) / (np.percentile(h, 99.5) - h.min()); s = np.s_[i // 4 * S:(i // 4 + 1) * S, i % 4 * S:(i % 4 + 1) * S]; C[s] = d; N[s] = np.dstack([a, b, np.clip(h, 0, 1)])
    for f, x in (('ground_c.jpg', C), ('ground_n.jpg', N)): cv2.imwrite(OUT + f, (x[..., ::-1] * 255 + .5).astype(np.uint8), [1, 93]); open(OUT + f + '.import', 'w').write(IMP.format(f=f))
    v = np.vstack([np.hstack([cv2.resize((C[r * S:(r + 1) * S, c * S:(c + 1) * S, ::-1] * 255).astype(np.uint8), (480, 480), interpolation=cv2.INTER_AREA) for c in range(4)]) for r in range(2)]); cv2.imwrite('/tmp/m.jpg', v)
