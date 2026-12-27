"""Матеріали вікон і кнопок: темна шкіра в рамі з різьбленого дерева, кований метал на кутах, вишита стрічка, як на нижній рамці.
Усе малюється з нуля, кладеться в game/assets/ui. Плитки повторюються без швів, тож вікно може мати будь-який розмір.
Файл *_rim — біла карта обідка: гра фарбує її в потрібну барву (рідкісність, гілка, вибір).
  python3 windows.py        — намалювати все; огляд у out/windows.png"""
import os, math, numpy as np, cv2
HERE = os.path.dirname(os.path.abspath(__file__)); OUT = os.path.join(HERE, '../game/assets/ui/'); K = 4
ss = lambda a, b, x: (lambda t: t * t * (3 - 2 * t))(np.clip((x - a) / (b - a), 0, 1))
col = lambda *c: np.array(c, np.float32)
COPPER, GOLD, RED, THREAD, CREAM = col(.72, .47, .24), col(.95, .73, .36), col(.30, .055, .045), col(.90, .63, .30), col(.94, .87, .73)
def blur(a, s): return cv2.GaussianBlur(a.astype(np.float32), (0, 0), s, borderType=cv2.BORDER_REPLICATE)
def noise(r, w, h, fx, fy, n=4):
    """Шум без швів: сітка обгортається по обох осях."""
    o = np.zeros((h, w), np.float32); a = 1.
    for k in range(n):
        gx, gy = max(1, round(fx * 2 ** k)), max(1, round(fy * 2 ** k)); g = r.random((gy, gx), dtype=np.float32); g = np.pad(g, 3, mode='wrap')
        x, y = np.meshgrid((np.arange(w) + .5) / w * gx + 3 - .5, (np.arange(h) + .5) / h * gy + 3 - .5); o += a * cv2.remap(g, x.astype(np.float32), y.astype(np.float32), cv2.INTER_CUBIC); a *= .55
    return (o - o.min()) / (o.max() - o.min())
def leather(w, h, seed=3):
    r = np.random.default_rng(seed); a, b = noise(r, w, h, w / K / 11, h / K / 11, 3), noise(r, w, h, w / K / 60, h / K / 60, 3); return .80 + .22 * b + .16 * a
def grain(w, h, seed=5):
    """Волокна дерева вздовж ширини."""
    r = np.random.default_rng(seed); a, b = noise(r, w, h, max(1, w / K / 90), h / K / 4, 4), noise(r, w, h, max(1, w / K / 45), h / K / 18, 3); return .66 + .40 * a + .28 * b - .30 * (ss(.60, .72, a) * ss(.85, .72, a))
class Pic:
    def __init__(s, w, h): s.w, s.h = w, h; s.c = np.zeros((h * K, w * K, 3), np.float32); s.a = np.zeros((h * K, w * K), np.float32); s.x, s.y = np.meshgrid((np.arange(w * K) + .5) / K, (np.arange(h * K) + .5) / K); s.x = s.x.astype(np.float32); s.y = s.y.astype(np.float32)
    def put(s, m, c, solid=True): m = np.clip(m, 0, 1).astype(np.float32); s.c = s.c * (1 - m[..., None]) + np.asarray(c, np.float32) * m[..., None]; s.a = np.maximum(s.a, m) if solid else s.a
    def dark(s, m): s.c *= (1 - np.clip(m, 0, 1))[..., None]
    def edge(s, pad, r):
        """Відстань усередину від заокругленого прямокутника (від'ємна зовні)."""
        qx, qy = np.abs(s.x - s.w / 2) - (s.w / 2 - pad - r), np.abs(s.y - s.h / 2) - (s.h / 2 - pad - r); return r - (np.hypot(np.maximum(qx, 0), np.maximum(qy, 0)) + np.minimum(np.maximum(qx, qy), 0))
    def light(s, h, k=1.): gy, gx = np.gradient(blur(h, 1.)); return np.clip(1 - (gy + .55 * gx) * k * K, .3, 1.9)[..., None]
    def save(s, n, shadow=None):
        if shadow is not None: a = s.a + shadow * (1 - s.a); s.c = s.c * (s.a / np.maximum(a, 1e-4))[..., None]; s.a = a
        # усереднюємо разом із прозорістю, щоб по краях не лишалося темної облямівки
        f = lambda q: q.reshape(s.h, K, s.w, K, -1).mean((1, 3)); a = f(s.a); c = f(np.clip(s.c, 0, 1) * s.a[..., None]) / np.maximum(a, 1e-4); o = (np.dstack([c[..., ::-1], a]) * 255 + .5).clip(0, 255).astype(np.uint8); cv2.imwrite(OUT + n + '.png', o); return o
AA = .5
def on(d, a, b): return ss(a - AA / 2, a + AA / 2, d) * ss(b + AA / 2, b - AA / 2, d)
def ribbon(p, u, v, m):
    """Вишивка: ромби й хрестики з кроком 22; u вздовж стрічки (0 — середина ромба), v поперек (0 — середина)."""
    weave = .86 + .14 * np.sin(u * math.pi * 2 / 2.2) * np.sin(v * math.pi * 2 / 2.2); p.put(m, RED * 1.15 * weave[..., None]); t = (u + 11) % 22 - 11; q = np.abs(t) + np.abs(v)
    p.put(m * ss(5.4, 4.9, q), THREAD * weave[..., None]); p.put(m * ss(2.9, 2.4, q), RED); p.put(m * ss(1.3, .9, q), CREAM); t = u % 22 - 11; x = np.minimum(np.abs(t - v), np.abs(t + v)) / 1.414; p.put(m * ss(1.0, .6, x) * ss(3.6, 3.1, np.maximum(np.abs(t), np.abs(v))), CREAM * weave[..., None])
def window():
    """Вікно: тінь 14, рама 16, кут 48, стрічка 8×22."""
    SH, CO, M = 14, 48, 176; n = 2 * (SH + CO) + M; p = Pic(n, n); d = p.edge(SH, 5); body = ss(-AA / 2, AA / 2, d); x, y = p.x - SH, p.y - SH; W = n - 2 * SH; hz = np.minimum(y, W - y) < np.minimum(x, W - x)
    L = np.roll(leather(M * K, M * K), (0, 0), (0, 1)); L = L[np.ix_((np.arange(n * K) - (SH + CO) * K) % (M * K), (np.arange(n * K) - (SH + CO) * K) % (M * K))]
    p.put(body, col(.128, .088, .068) * L[..., None]); p.dark(ss(34, 15, d) * .55 * body); g = grain(M * K, 64 * K); ix = (np.arange(n * K) - (SH + CO) * K) % (M * K); iy = np.arange(n * K) % (64 * K); wood = np.where(hz, g[np.ix_(iy, ix)], g[np.ix_(iy, ix)].T)[..., None] * col(.27, .155, .085)
    fr = ss(16 + AA / 2, 16 - AA / 2, d) * body; prof = np.where(d < 8, ss(0, 5, d), ss(16, 11, d)) * 2.2; p.put(fr, wood * p.light(prof, .35))
    s = np.minimum(x, W - x); vert = fr * (~hz); t = (y - CO) % 22 - 11; nick = np.abs(t) + np.abs(s - 8) * 1.3; p.dark(vert * ss(5.6, 4.9, nick) * .55); p.put(vert * ss(3.6, 3.0, nick), COPPER * .8 * p.light(ss(4, 0, nick) * 2, .5))
    e = np.minimum(y, W - y); ribbon(p, x - CO, e - 8, on(d, 2.2, 13.8) * hz * body)
    for a, b in ((0, 2), (13.8, 15.8)): m = on(d, a, b) * body; p.put(m, COPPER * p.light(np.sin(np.clip((d - a) / (b - a), 0, 1) * math.pi) * 1.4, .55))
    p.dark(on(d, 15.8, 17.4) * .6)
    # ковані кути: плече, скіс, заклепки, ромб
    cx, cy = np.minimum(x, W - x), np.minimum(y, W - y); lo, hi = np.minimum(cx, cy), np.maximum(cx, cy); tip = 40 - np.abs(lo - 8.5) * .8; k = np.minimum(np.minimum(18.5 - lo, tip - hi), lo + 1.2); k = np.maximum(k, np.minimum(lo + 1.2, 33 - (cx + cy))); plate = ss(0, AA, k) * ss(-1.6, -1.2, d); r = np.random.default_rng(9); ham = noise(r, n * K, n * K, n / 7, n / 7, 2)
    h = np.minimum(k, 2.2) * 1.1 + ham * .9; p.dark(blur(plate, 5) * .6 * (1 - plate) * body); p.put(plate, col(.52, .37, .215) * (.74 + .4 * ham)[..., None] * p.light(h, .45)); p.put(plate * ss(1.5, 1.1, k), col(.93, .70, .40) * p.light(h, .3))
    for (a, b, q) in ((8.5, 30, 2.6), (30, 8.5, 2.6)): z = np.hypot(cx - a, cy - b); p.dark(ss(q + 1.6, q, z) * .5 * plate); p.put(ss(q, q - AA, z), col(.96, .76, .46) * p.light(np.sqrt(np.maximum(q * q - z * z, 0)) * .9, .5))
    z = np.abs(cx - 11) + np.abs(cy - 11); p.dark(ss(8.2, 7, z) * .5); p.put(ss(6.8, 6.3, z), GOLD * p.light(np.clip(6.8 - z, 0, 2), .5)); p.put(ss(4.4, 3.9, z), col(.62, .07, .05) * p.light(np.clip(4.4 - z, 0, 4) * .6, .5))
    p.a = np.maximum(body * .975, np.maximum(plate, fr)); sh = blur(ss(-1, 1, p.edge(SH - 1, 7)), 5 * K) * .62; return p.save('window', sh)
def card():
    """Заглиблена шкіряна комірка: 12 px на край."""
    n = 24 + 60; p = Pic(n, n); d = p.edge(0, 6); body = ss(-AA / 2, AA / 2, d); L = leather(60 * K, 60 * K, 8); i = (np.arange(n * K) - 12 * K) % (60 * K); p.put(body, col(.074, .055, .049) * L[np.ix_(i, i)][..., None]); top = ss(16, 2, p.y); p.dark((ss(9, 2, d) * .5 + top * .25) * body); p.put(on(d, 0, 1), (.03, .02, .018)); p.put(on(d, 3, 3.8), (.02, .014, .012)); p.a = body * .965; o = p.save('card')
    q = Pic(n, n); h = np.sin(np.clip((d - .9) / 2.3, 0, 1) * math.pi) * 1.2; cx, cy = np.minimum(p.x, n - p.x), np.minimum(p.y, n - p.y); k = 13 - (cx + cy); m = np.maximum(on(d, .9, 3.1), ss(0, AA, k) * ss(.9, 1.3, d)); q.put(m, col(.86, .86, .86) * q.light(h + np.clip(k, 0, 1.5) * .6, .5)); q.save('card_rim'); return o
def button():
    """Дощечка: 14 px на край, волокна повторюються."""
    w, h = 28 + 120, 28 + 48; g = grain(120 * K, 48 * K, 12); ix, iy = (np.arange(w * K) - 14 * K) % (120 * K), (np.arange(h * K) - 14 * K) % (48 * K); g = g[np.ix_(iy, ix)][..., None]
    for n, base, sgn in (('btn', col(.245, .155, .098), 1), ('btn_down', col(.135, .072, .040), -1)):
        p = Pic(w, h); d = p.edge(0, 6); body = ss(-AA / 2, AA / 2, d); p.put(body, base * g); bev = ss(3, 7, d) * 3.2 * sgn; p.c *= 1 + (p.light(bev, .42) - 1) * (body * ss(14, 3, d))[..., None]; p.put(on(d, 0, .9), (.03, .02, .015)); p.put(on(d, 2.7, 3.5), (.045, .03, .022))
        if sgn < 0: p.dark(ss(13, 3, p.y) * .45 * body)
        p.a = body * .98; p.save(n)
    q = Pic(w, h); d = q.edge(0, 6); cx, cy = np.minimum(q.x, w - q.x), np.minimum(q.y, h - q.y); z = np.hypot(cx - 7.6, cy - 7.6); q.put(on(d, .8, 2.9), col(.86, .86, .86) * q.light(np.sin(np.clip((d - .8) / 2.1, 0, 1) * math.pi) * 1.2, .5)); q.put(ss(1.9, 1.4, z), col(.9, .9, .9) * q.light(np.sqrt(np.maximum(3.6 - z * z, 0)), .5)); q.save('btn_rim')
    # виділення для геймпада: сяйво зовні, товстий золотий обідок, тепле світло всередині
    e = 6; p = Pic(w + 2 * e, h + 2 * e); d = p.edge(e, 7); cx, cy = np.minimum(p.x, p.w - p.x) - e, np.minimum(p.y, p.h - p.y) - e; ring = on(d, -1.6, 2.0); k = 11 - (cx + cy); tri = ss(0, AA, k) * ss(-1.6, -1.2, d); m = np.maximum(ring, tri); glow = np.exp(-(np.maximum(-d, 0) / 3.0) ** 2) * .62; inner = ss(-.5, .5, d) * (.10 + .30 * np.exp(-(np.maximum(d, 0) / 7) ** 2)); a = np.maximum(glow * (d < 0), inner); p.c[:] = col(1., .70, .26); p.a = a.astype(np.float32); p.put(m, col(1., .84, .46) * p.light(np.sin(np.clip((d + 1.6) / 3.6, 0, 1) * math.pi) * 1.6, .4)); p.save('focus')
def toast():
    """Стрічка повідомлення: вишиті краї ліворуч і праворуч."""
    w, h = 64 + 60, 24 + 44; p = Pic(w, h); d = p.edge(0, 4); body = ss(-AA / 2, AA / 2, d); L = leather(60 * K, 44 * K, 21); p.put(body, col(.105, .072, .056) * L[np.ix_((np.arange(h * K) - 12 * K) % (44 * K), (np.arange(w * K) - 32 * K) % (60 * K))][..., None]); s = np.minimum(p.x, w - p.x); p.dark(ss(26, 14, s) * .45); ribbon(p, p.y - 12, s - 8, body * ss(14.2, 13.8, s))
    p.put(ss(13.6, 14, s) * ss(15.6, 15.2, s), COPPER * p.light(np.sin(np.clip((s - 13.6) / 2, 0, 1) * math.pi) * 1.4, .5)); p.put(on(d, 0, 1.8), COPPER * p.light(np.sin(np.clip(d / 1.8, 0, 1) * math.pi) * 1.3, .5)); p.a = body * .95; return p.save('toast')
def tip():
    """Пергамент спливної підказки: світлий, щоб темне чорнило читалося одразу."""
    n = 28 + 72; p = Pic(n, n); r = np.random.default_rng(31); f = noise(r, n * K, n * K, 9, 9, 4); d = p.edge(2, 4) - (f - .5) * 2.6; body = ss(-AA / 2, AA / 2, d); g = np.random.default_rng(32); a = noise(g, 72 * K, 72 * K, 3, 3, 5); i = (np.arange(n * K) - 14 * K) % (72 * K); p.put(body, col(.90, .82, .66) * (.93 + .11 * a[np.ix_(i, i)])[..., None]); p.c *= (1 - (ss(9, 0, d) * .42)[..., None] * col(.6, .85, 1.1)); p.put(on(d, 3.4, 4.2) * .55, (.50, .20, .10)); p.a = body; return p.save('tip', blur(body, 1.4 * K) * .55)
def wood():
    w, h = 256, 96; p = Pic(w, h); g = grain(w * K, h * K, 40)[..., None]; p.put(np.ones_like(p.a), col(.235, .150, .098) * g); y = p.y % 32; p.dark(ss(1.3, .6, y) * .7); p.put(ss(1.2, 1.5, y) * ss(2.6, 2.0, y) * .14, (.9, .65, .4)); p.save('wood')
def knob():
    p = Pic(16, 16); z = np.abs(p.x - 8) + np.abs(p.y - 8); p.put(ss(8, 7.5, z), GOLD * p.light(np.clip(8 - z, 0, 2), .5)); p.put(ss(4.4, 3.9, z), col(.62, .07, .05) * p.light(np.clip(4.4 - z, 0, 4) * .6, .5)); p.save('knob')
def nine(n, W, H, m, c=None):
    """Огляд: так само складає гра."""
    q = cv2.imread(OUT + n + '.png', -1).astype(np.float32) / 255; h, w = q.shape[:2]
    if c is not None: r = cv2.imread(OUT + c[0] + '.png', -1).astype(np.float32) / 255; a = r[..., 3:]; q[..., :3] = q[..., :3] * (1 - a) + r[..., :3] * np.array(c[1][::-1], np.float32) * a
    f = lambda T, t, a, b: [i if i < a else t - (T - i) if i >= T - b else a + (i - a) % (t - a - b) for i in range(T)]; mx, my = m if isinstance(m, tuple) else (m, m); return q[np.ix_(f(H, h, my, my), f(W, w, mx, mx))]
def show():
    o = np.zeros((620, 1000, 3), np.float32) + np.array([.24, .30, .26], np.float32)
    def at(q, x, y): h, w = q.shape[:2]; o[y:y + h, x:x + w] = o[y:y + h, x:x + w] * (1 - q[..., 3:]) + q[..., :3] * q[..., 3:]
    at(nine('window', 720, 560, 62), 10, 20); C, G = ('card_rim', (.42, .31, .18)), ('btn_rim', (.93, .76, .45)); at(nine('card', 300, 300, 12, C), 50, 70); at(nine('card', 300, 180, 12, ('card_rim', (.5, .75, 1))), 370, 70)
    B = ('btn_rim', (.55, .38, .22)); at(nine('btn', 200, 46, 14, B), 370, 280); at(nine('btn', 200, 46, 14, G), 370, 340); at(nine('btn_down', 200, 46, 14, G), 370, 400); at(nine('focus', 212, 58, 20), 364, 334); at(nine('btn', 232, 118, 14, B), 60, 400); at(nine('toast', 460, 46, (32, 12)), 740 - 200, 560); at(nine('tip', 220, 90, 14), 750, 60)
    cv2.imwrite(os.path.join(HERE, '../out/windows.png'), (o * 255).clip(0, 255).astype(np.uint8))
if __name__ == '__main__':
    os.makedirs(OUT, exist_ok=True)
    for f in (window, card, button, toast, tip, wood, knob, show): f()
