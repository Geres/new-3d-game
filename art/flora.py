"""Рослини: купки листя для крон і кущів, пучки трави, квіти, очерет. Усе намальовано тут."""
import sys, os, numpy as np, cv2
from world import leaf, dilate, A

LEAF = (.37, .47, .11)


def save(name, im, al):
    im = dilate(im, al); cv2.imwrite(A + f'nature/{name}.png', np.dstack([(np.clip(im[..., ::-1], 0, 1) * 255 + .5).astype(np.uint8), al])); print(name, im.shape, (al > 128).mean().round(3))


def line(im, al, p, w0, w1, col, lo=.62, hi=1.15):
    """Стеблина з точок `p`, що тоншає й світлішає догори."""
    n = len(p) - 1
    for i in range(n):
        t = i / n; wd = max(1, int(round(w0 + (w1 - w0) * t))); a, b = tuple(int(v * 16) for v in p[i]), tuple(int(v * 16) for v in p[i + 1]); k = lo + (hi - lo) * t
        cv2.line(im, a, b, [float(min(1, q * k)) for q in col], wd, cv2.LINE_AA, 4); cv2.line(al, a, b, 255, wd, cv2.LINE_AA, 4)


# ---------- крони ----------
def crown():
    """Чотири пухкі купки: кілька кульок листя, знизу темніших, згори освітлених; четверта з цвітом."""
    r = np.random.default_rng(12); K = 512; out = np.zeros((K * 2, K * 2, 3), np.float32); oa = np.zeros((K * 2, K * 2), np.uint8)
    for c in range(4):
        im = np.zeros((K, K, 3), np.float32) + np.array(LEAF, np.float32) * .3; al = np.zeros((K, K), np.uint8); mid = np.array([K / 2, K / 2]); lob = [(mid, 118.)]
        for i in range(7):
            a = i * 2 * np.pi / 7 + r.normal(0, .2); R = r.uniform(62, 92); lob.append((mid + np.array([np.cos(a), np.sin(a)]) * r.uniform(112, 150), R))
        # прутики
        for p, R in lob[1:]:
            q = mid + (p - mid) * np.linspace(0, 1.25, 7)[:, None] + r.normal(0, 5, (7, 2)); line(im, al, q, 7, 2, (.17, .125, .08), 1, 1)
        L = []
        for p, R in lob:
            for _ in range(int(R * R / 62)):
                a = r.uniform(0, 2 * np.pi); d = np.sqrt(r.random()) * R; at = p + np.array([np.cos(a), np.sin(a)]) * d; up = np.clip(.5 - (at[1] - p[1]) / R * .5, 0, 1); L.append((r.random() * .7 + (1 - d / R) * .5, at, a, up, 1 - (at[1] / K)))
        L.sort(key=lambda q: q[0])
        for i, (_, at, a, up, hi) in enumerate(L):
            z = i / len(L); g = (.34 + .46 * z) * (.72 + .5 * up) * (.84 + .3 * hi) * r.uniform(.86, 1.16); w = r.random(); hue = np.array([1.22, 1.06, .9]) if w < .12 else np.array([.84, .97, 1.05]) if w > .8 else np.ones(3); ln = r.uniform(30, 46)
            leaf(im, al, at, a + r.normal(0, .7), ln, ln * r.uniform(.27, .36), np.clip(np.array(LEAF) * 1.35 * g * hue, .01, 1), r, r.normal(0, .25))
        if c == 3:
            for _ in range(46):
                _, at, *_ = L[r.integers(len(L) // 2, len(L))]; R = r.uniform(10, 15); t0 = r.uniform(0, 6); k = r.uniform(.78, 1.)
                for j in range(5):
                    a = t0 + j * 2 * np.pi / 5; q = at + np.array([np.cos(a), np.sin(a)]) * R * .62; cv2.circle(im, (int(q[0] * 16), int(q[1] * 16)), int(R * .5 * 16), (.93 * k, .80 * k, .80 * k), -1, cv2.LINE_AA, 4); cv2.circle(al, (int(q[0] * 16), int(q[1] * 16)), int(R * .5 * 16), 255, -1, cv2.LINE_AA, 4)
                cv2.circle(im, (int(at[0] * 16), int(at[1] * 16)), int(R * .28 * 16), (.85, .62, .15), -1, cv2.LINE_AA, 4)
        # край картки порожній, щоб сусідні купки не просочувались у мініатюрах
        al[:6] = 0; al[-6:] = 0; al[:, :6] = 0; al[:, -6:] = 0; y, x = c // 2 * K, c % 2 * K; out[y:y + K, x:x + K] = dilate(im, al); oa[y:y + K, x:x + K] = al
    save('Crown', out, oa)


# ---------- трава ----------
CW, CH = 256, 512
GREEN = np.array([.40, .60, .20])
DRY = np.array([.66, .56, .31])


def blade(im, al, r, x0, L, lean, w, col, base=None):
    t = np.linspace(0, 1, 10); y0 = CH - 1; p = np.stack([x0 + lean * L * t ** 1.9, y0 - L * t * (1 - .12 * abs(lean) * t)], 1); p[:, 0] = np.clip(p[:, 0], 5, CW - 6); line(im, al, p, w, 1.2, col)
    if w > 4: line(im, al, p[:8] + (-w * .22, 0), 1, 1, col * 1.28)
    return p


def head(im, al, r, p, n, w, h, col, step=7., fan=.5):
    """Колос або волоть на кінчику стеблини."""
    d = p[-1] - p[-3]; d = d / (np.linalg.norm(d) + 1e-6)
    for q in range(n):
        for s in (-1, 1):
            e = p[-1] - d * q * step + np.array([-d[1], d[0]]) * s * w * .7; a = np.degrees(np.arctan2(d[1], d[0])) + 90 + s * 24 * fan; k = r.uniform(.75, 1.15); c = (int(e[0] * 16), int(e[1] * 16)); cv2.ellipse(im, c, (int(w * 16), int(h * 16)), a, 0, 360, [float(min(1, v * k)) for v in col], -1, cv2.LINE_AA, 4); cv2.ellipse(al, c, (int(w * 16), int(h * 16)), a, 0, 360, 255, -1, cv2.LINE_AA, 4)


def petals(im, al, at, R, n, col, core, r, squash=.62, w=.34):
    for lay in (.78, 1.):
        for j in range(n):
            a = j * 2 * np.pi / n + (0 if lay == 1. else np.pi / n) + r.normal(0, .06); d = np.array([np.cos(a), np.sin(a) * squash]); q = at + d * R * .58; k = lay * r.uniform(.9, 1.05); c = (int(q[0] * 16), int(q[1] * 16)); ax = (int(R * .5 * 16 * max(.55, np.hypot(*d))), int(R * w * 16)); an = np.degrees(np.arctan2(d[1], d[0])); cv2.ellipse(im, c, ax, an, 0, 360, [float(min(1, v * k)) for v in col], -1, cv2.LINE_AA, 4); cv2.ellipse(al, c, ax, an, 0, 360, 255, -1, cv2.LINE_AA, 4)
    c = (int(at[0] * 16), int(at[1] * 16)); cv2.ellipse(im, c, (int(R * .27 * 16), int(R * .22 * 16)), 0, 0, 360, [float(v) for v in core], -1, cv2.LINE_AA, 4)


def turf():
    """Вісім стовпчиків на два ряди. Зелене бере барву землі, решта лишається своєю (так вирішує grass.gdshader)."""
    r = np.random.default_rng(29); out = np.zeros((CH * 2, CW * 8, 3), np.float32); oa = np.zeros((CH * 2, CW * 8), np.uint8)
    def g(z, dry=.07): return (DRY if r.random() < dry else GREEN * np.array([r.uniform(.85, 1.18), r.uniform(.94, 1.06), r.uniform(.7, 1.2)])) * (.48 + .62 * z)
    for c in range(16):
        im = np.zeros((CH, CW, 3), np.float32) + GREEN * .4; al = np.zeros((CH, CW), np.uint8)
        def many(n, lo, hi, w0, w1, lean=.3, dry=.07, spread=1.):
            P = []
            for i in range(n):
                z = i / n; x = CW / 2 + r.uniform(-1, 1) * (CW / 2 - 14) * spread; P.append(blade(im, al, r, x, CH * r.uniform(lo, hi) * (1 - .35 * abs(x / CW * 2 - 1) ** 3), r.normal((x / CW - .5) * .35, lean), r.uniform(w0, w1), g(z, dry)))
            return P
        if c in (0, 1): many(95, .34, .92, 6, 11, .34, .05)                 # густий килим
        elif c in (2, 3): many(44, .5, .98, 6, 10, .24, .08, .8)            # високі стебла
        elif c == 4:                                                        # колоски
            many(26, .3, .6, 6, 10, .3)
            for _ in range(8): head(im, al, r, blade(im, al, r, CW / 2 + r.uniform(-60, 60), CH * r.uniform(.72, .95), r.normal(0, .16), 4, DRY * .95), 7, 4.5, 9, np.array([.74, .60, .34]))
        elif c == 5:                                                        # пухка волоть
            many(24, .3, .62, 6, 9, .3)
            for _ in range(6):
                p = blade(im, al, r, CW / 2 + r.uniform(-55, 55), CH * r.uniform(.72, .93), r.normal(0, .2), 4, DRY * .9)
                for q in range(34): b = p[-1] + np.array([r.normal(0, 4 + q * .32), q * 3.2 - 6]); m = p[-1] + np.array([0, q * 3.2 + 6]); line(im, al, np.array([m, b]), 2, 2, np.array([.72, .55, .50]) * r.uniform(.7, 1.1), 1, 1)
        elif c == 6:                                                        # рогіз
            many(15, .55, .97, 8, 13, .13, .1, .75)
            for _ in range(4):
                p = blade(im, al, r, CW / 2 + r.uniform(-70, 70), CH * r.uniform(.76, .95), r.normal(0, .06), 5, DRY * .75); a, b = p[-1] + (0, 16), p[-1] + (0, 76); line(im, al, np.array([a, b]), 15, 15, (.33, .19, .10), 1, 1); line(im, al, np.array([a - (4, 0), b - (4, 0)]), 4, 4, (.48, .29, .16), 1, 1)
        elif c == 7: many(26, .6, .98, 8, 13, .17, .16, .8)                 # очерет
        elif c in (8, 9, 10, 11, 15):                                       # ромашка, мак, волошка, жовтець, верес
            many(30, .22, .5, 5, 9, .34, .04)
            for i in range((7, 5, 7, 9, 0, 0, 0, 15)[c - 8]):
                p = blade(im, al, r, CW / 2 + r.uniform(-78, 78), CH * r.uniform(.5, .9), r.normal(0, .16), 4, GREEN * .85); t = p[-1].copy(); t[0] = np.clip(t[0], 34, CW - 35); line(im, al, np.array([p[-2], t]), 3, 3, GREEN * .85, 1, 1)
                if c == 8: petals(im, al, t, r.uniform(24, 30), 13, (.95, .94, .90), (.92, .66, .10), r, .6, .17)
                elif c == 9: petals(im, al, t, r.uniform(25, 32), 4, (.80, .12, .06), (.10, .07, .08), r, .7, .5)
                elif c == 10: petals(im, al, t, r.uniform(20, 26), 9, (.27, .30, .84), (.30, .14, .52), r, .65, .2)
                elif c == 11: petals(im, al, t, r.uniform(15, 20), 5, (.95, .75, .08), (.80, .52, .05), r, .65, .42)
                else: head(im, al, r, p, 12, 4.5, 6, np.array([.60, .30, .58]) * r.uniform(.8, 1.15), 9., 1.)
        elif c == 12:                                                       # конюшина й подорожник: широке листя
            for i in range(46):
                z = i / 46; x = CW / 2 + r.uniform(-95, 95); p = blade(im, al, r, x, CH * r.uniform(.12, .55), r.normal(0, .25), 3, GREEN * .6); a0 = r.uniform(0, 6); col = np.clip(g(z, 0), .01, 1)
                for j in range(3): leaf(im, al, p[-1], a0 + j * 2.09, r.uniform(26, 40), r.uniform(10, 15), col, r, 0)
        elif c == 13: many(40, .3, .9, 4, 6, .36, 1., .7)                   # суха щетина
        elif c == 14:                                                       # сухі стебла з насінням, для снігу
            many(16, .3, .6, 4, 6, .35, 1., .7)
            for _ in range(7): head(im, al, r, blade(im, al, r, CW / 2 + r.uniform(-60, 60), CH * r.uniform(.6, .92), r.normal(0, .2), 4, DRY * .7), 5, 5, 8, np.array([.50, .38, .24]))
        al[:4] = 0; al[:, :3] = 0; al[:, -3:] = 0; y, x = c // 8 * CH, c % 8 * CW; out[y:y + CH, x:x + CW] = dilate(im, al); oa[y:y + CH, x:x + CW] = al
    save('Turf', out, oa)


if __name__ == '__main__':
    w = sys.argv[1:] or ['crown', 'turf']
    if 'crown' in w: crown()
    if 'turf' in w: turf()
