"""Одяг і обладунки: нові карти 2048 для спільних моделей (нитка, шкіра, метал, шви) та власне вбрання чотирьох героїв."""
import sys
from skinlib import *
from scipy.ndimage import gaussian_filter1d

S = 2048
OUT = os.path.join(os.path.dirname(__file__), '../game/assets/heroes/')
AT = dict(Peasant=['Male_Peasant', 'Female_Peasant'], Ranger=['Female_Ranger'], Knight=['Male_Knight_Cloth'], Noble=['Male_Noble'], Wizard=['Male_Wizard'])
# початкові карти лежать у art/base, щоб повторний прохід не малював поверх себе
BASE = os.path.join(os.path.dirname(__file__), 'base/')
_c = {}


def up(name):
    i = cv2.cvtColor(cv2.imread(BASE + name), cv2.COLOR_BGR2RGB)
    return cv2.resize(i, (S, S), interpolation=cv2.INTER_CUBIC).astype(np.float32) / 255


def geo(at):
    """Положення, нормаль, затінення, опуклість і номер частини в кожному текселі."""
    if at in _c: return _c[at]
    ms = []; part = []
    for f in AT[at]:
        s = Src(f)
        for m in s.g['meshes']:
            if at not in m['name'] and not (at == 'Knight'): continue
            for p in s.prims(m['name'], 'MI_' + at): p = dict(p, nrm=smooth_normals(p['pos'], p['tri'])); ms.append(p); part.append(m['name'])
    A = ao(ms, 48, .10); V = []
    for m, a in zip(ms, A):
        e = np.concatenate([m['tri'][:, [0, 1]], m['tri'][:, [1, 2]], m['tri'][:, [2, 0]]]); e = np.concatenate([e, e[:, ::-1]]); g = weld(m['pos'])
        d = m['pos'][e[:, 1]] - m['pos'][e[:, 0]]; L = np.linalg.norm(d, axis=1) + 1e-9; c = -(d * m['nrm'][e[:, 0]]).sum(1) / L
        s = np.zeros(g.max() + 1); n = np.zeros(g.max() + 1); np.add.at(s, g[e[:, 0]], c); np.add.at(n, g[e[:, 0]], 1); cv = (s / np.maximum(n, 1))[g]
        V.append(np.concatenate([m['pos'], m['nrm'], a, cv[:, None]], 1).astype(np.float32))
    pid = np.zeros((S, S), np.uint8); mp = np.zeros((S, S, 8), np.float32); mask = np.zeros((S, S), np.uint8)
    for k, (m, v) in enumerate(zip(ms, V)):
        o, q = raster([m], [v], S); new = (q > 0) & (mask == 0); mp[new] = o[new]; pid[new] = k; mask |= q
    ix = near(mask); _c[at] = (mp[ix[0], ix[1]], pid[ix[0], ix[1]], mask, part); return _c[at]


def stitches(regs, inset=11, on=11, off=7, w=3):
    """Шви вздовж країв кожного клаптя."""
    im = np.zeros((S, S), np.uint8); hole = np.zeros((S, S), np.uint8)
    for r in regs:
        n, lab, st, _ = cv2.connectedComponentsWithStats(r.astype(np.uint8))
        for i in range(1, n):
            if st[i, 4] < 9000 or min(st[i, 2], st[i, 3]) < 46: continue
            x, y, ww, hh = st[i, :4]; q = np.pad((lab[y:y + hh, x:x + ww] == i).astype(np.uint8), 2); d = cv2.distanceTransform(q, cv2.DIST_L2, 5)
            for c in cv2.findContours((d > inset).astype(np.uint8), cv2.RETR_EXTERNAL, cv2.CHAIN_APPROX_NONE)[0]:
                c = c[:, 0].astype(np.float32)
                if len(c) < 60: continue
                c = np.stack([gaussian_filter1d(c[:, k], 5, mode='wrap') for k in (0, 1)], 1); s = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(c, axis=0), axis=1))]); T = np.arange(0, s[-1] - on, on + off)
                for t in T:
                    p = [((np.interp(t + z, s, c[:, 0]) + x - 2) * 16, (np.interp(t + z, s, c[:, 1]) + y - 2) * 16) for z in (0, on)]; a, b = [tuple(int(v) for v in z) for z in p]
                    cv2.line(im, a, b, 255, w, cv2.LINE_AA, 4); cv2.circle(hole, (a[0], a[1]), 24, 255, -1, cv2.LINE_AA, 4)
    return im.astype(np.float32) / 255, hole.astype(np.float32) / 255


def threads(seed, a=4, b=4):
    """Полотняне переплетення: висота і барва окремих ниток."""
    r = np.random.default_rng(seed); yy, xx = np.mgrid[0:S, 0:S]; X, Y = xx // a, yy // b; over = (X + Y) % 2
    tx = cv2.GaussianBlur(r.random((S, S // a + 1), np.float32), (1, 41), 0)[yy, X]; ty = cv2.GaussianBlur(r.random((S // b + 1, S), np.float32), (41, 1), 0)[Y, xx]; fx = np.sin((xx % a + .5) / a * np.pi); fy = np.sin((yy % b + .5) / b * np.pi)
    h = np.where(over == 1, fx * .7 + .3, fy * .7 + .3); t = np.where(over == 1, tx, ty); return h.astype(np.float32), ((t - .5) * 5).clip(-1, 1).astype(np.float32)


def make(at, name=None, plan=None):
    """`plan(ctx)` міняє барви й додає візерунки; без нього лишаються барви основи."""
    mp, pid, mask, part = geo(at); P, N, A, C = mp[..., :3], mp[..., 3:6], cv2.GaussianBlur(mp[..., 6], (0, 0), 2.5), cv2.GaussianBlur(mp[..., 7], (0, 0), 2)
    b = up(f'T_{at}_BaseColor.png'); orm = up(f'T_{at}_ORM.png'); n0 = up(f'T_{at}_Normal.png') * 2 - 1
    lum = b @ np.array([.3, .59, .11], np.float32); hsv = cv2.cvtColor(b, cv2.COLOR_RGB2HSV); hue, sat = hsv[..., 0], hsv[..., 1]
    metal = ss(.35, .55, cv2.GaussianBlur(orm[..., 2], (0, 0), 2)); brown = ((hue > 8) & (hue < 44) & (sat > .32)).astype(np.float32); leather = ss(.4, .6, cv2.GaussianBlur(brown, (0, 0), 5)) * (1 - metal) * ss(.62, .5, cv2.GaussianBlur(lum, (0, 0), 6)); cloth = np.clip(1 - metal - leather, 0, 1)
    c = dict(at=at, P=P, N=N, A=A, C=C, pid=pid, part=part, mask=mask, b=b, lum=lum, hue=hue, sat=sat, metal=metal, leather=leather, cloth=cloth, glow=np.zeros((S, S), np.float32), h=np.zeros((S, S), np.float32), gold=np.zeros((S, S), np.float32), col=None)
    # барва: розмите тло основи без її мазків, світлотінь складок лишається
    blur = cv2.bilateralFilter(b, 9, .12, 7); L0 = cv2.GaussianBlur(lum, (0, 0), 26); fold = np.clip((cv2.GaussianBlur(lum, (0, 0), 3) + .03) / (L0 + .03), .72, 1.3); c['fold'] = fold; c['col'] = blur
    if plan: plan(c)
    col = c['col'].copy(); metal, leather, cloth = c['metal'], c['leather'], c['cloth']; gold = c['gold']; seed = sum(map(ord, name or at)); r = np.random.default_rng(seed)
    uvp = np.stack([*np.mgrid[0:S, 0:S][::-1], np.zeros((S, S))], -1).astype(np.float32)
    H_ = c['h'].copy(); R = np.full((S, S), .84, np.float32); big = noise(P, 14, seed, 4) - .5; dirt = noise(P, 40, seed + 1, 4)
    # тканина
    th, tt = threads(seed); fz = noise(uvp, .5, seed) - .5; H_ += cloth * (th * .85 + fz * .25); col *= (1 + cloth * (tt * .075 + (th - .7) * .22 + fz * .10))[..., None]; pill = ss(.80, .92, noise(uvp, .09, seed + 4, 2)); H_ += cloth * pill * .5
    # шкіра: зерно, злами, подряпини
    g1 = cells(uvp, 1 / 8.5, seed); g2 = cells(uvp, 1 / 34, seed + 1); crack = ss(.10, .0, g2[..., 1]) * ss(.45, .7, noise(uvp, 1 / 90, seed + 2, 2)); gr = ss(0, .35, g1[..., 1]); H_ += leather * (gr * 1.0 - crack * 1.3 + (noise(uvp, 1 / 26, seed + 3, 2) - .5) * 1.6); wear = leather * ss(.50, .74, noise(uvp, 1 / 60, seed + 6, 4))
    col *= (1 - leather * ((1 - gr) * .22 + crack * .30))[..., None]; col = mix(col, col * 1.45 + .03, wear * .33); R -= leather * (.24 + .10 * wear)
    # метал: подряпини, вм'ятини, патина
    scr = np.zeros((S, S), np.uint8)
    for _ in range(5200):
        x, y = r.random(2) * S; a = r.normal(.6, .5); l = r.exponential(26) + 6; cv2.line(scr, (int(x), int(y)), (int(x + np.cos(a) * l), int(y + np.sin(a) * l)), int(r.integers(60, 255)), 1, cv2.LINE_AA)
    scr = scr.astype(np.float32) / 255; dent = noise(uvp, 1 / 42, seed + 8, 2) - .5; H_ += metal * (dent * 2.2 - scr * .55); grime = metal * ss(.92, .5, A) * .7 + metal * ss(.55, .8, dirt) * .35
    m_l = np.clip(lum / (cv2.GaussianBlur(lum, (0, 0), 40) + .05), .7, 1.35); steel = mix(np.ones((S, S, 3), np.float32) * V(.68, .69, .70), col, .45) * (m_l * (.96 + dent * .3))[..., None]; steel = mix(steel, V(.92, .93, .95), scr * .35); steel = mix(steel, V(.17, .13, .10), np.clip(grime, 0, 1) * .75); col = mix(col, steel, metal * (0 if c.get('own_metal') else 1)); R = R * (1 - metal) + metal * np.clip(.34 + .30 * grime + .10 * dent - .08 * scr, .2, .8)
    # золоте шиття
    col = mix(col, c.get('goldcol', V(.83, .62, .26)) * (.72 + .5 * th)[..., None], gold); H_ += gold * 1.5; R = R * (1 - gold) + .42 * gold; metal = np.maximum(metal, gold * .25)
    # шви
    isl = mask > 0
    st, ho = stitches([isl & (leather > .5), isl & (cloth > .5)]); sm = np.clip(leather + cloth, 0, 1) * (1 - gold); st *= sm; ho *= sm; col = mix(col, np.clip(col * 1.9 + .10, 0, .85) if not c.get('thread') is not None else c['thread'], st * .8); H_ += st * 1.8 - ho * .9; col *= (1 - .35 * ho * (1 - st))[..., None]
    # витерті ребра й бруд у западинах
    edge = ss(.10, .30, C + (dirt - .5) * .16); col = mix(col, np.clip(col * 1.55 + .05, 0, 1), edge * (leather * .55 + cloth * .28)); col = mix(col, V(.93, .93, .95) if not c.get('own_metal') else np.clip(col * 1.5 + .1, 0, 1), edge * c['metal'] * .55); R -= edge * c['metal'] * .10
    low = ss(.45, .05, P[..., 1]) * ss(.35, .75, dirt); col = mix(col, V(.17, .13, .09) * (.8 + dirt * .5)[..., None], low * .40 * (1 - gold)); R += low * .1
    col *= (1 + big * .16)[..., None] * (.62 + .38 * np.clip(A * 1.15, 0, 1))[..., None]
    nh = normal_map(H_, S, 1.15) * 2 - 1; k = 1.25; n = np.stack([n0[..., 0] * k + nh[..., 0], n0[..., 1] * k + nh[..., 1], np.maximum(n0[..., 2], .3) * nh[..., 2]], -1); n /= np.linalg.norm(n, axis=-1, keepdims=True)
    O = np.stack([np.clip(A * 1.12, 0, 1) * (1 - .4 * ho), np.clip(R, .22, 1), metal * .58], -1)
    pre = OUT + name if name else CH + f'T_{at}'; suf = ('_c', '_n', '_o') if name else ('_BaseColor', '_Normal', '_ORM')
    save(pre + suf[0] + '.jpg', col, 91); save(pre + suf[1] + '.jpg', n * .5 + .5, 93); save(pre + suf[2] + '.jpg', cv2.resize(O, (1024, 1024), interpolation=cv2.INTER_AREA), 90)
    if c['glow'].any(): save(pre + '_g.jpg', cv2.resize(c['glow'][..., None] * np.ones(3, np.float32), (1024, 1024), interpolation=cv2.INTER_AREA), 90)
    print(name or at, 'готово')


def V(*a): return np.array(a, np.float32)


# ---- візерунки ----
def rhomb(px, py, k):
    """Вишивка хрестиком: ромби зі сходинками."""
    q = 5; X = np.floor(px / q); Y = np.floor(py / q); u = np.abs((X % k) - k / 2 + .5); v = np.abs((Y % k) - k / 2 + .5); d = np.floor(u + v); st = ((px % q - q / 2 + .5) ** 2 + (py % q - q / 2 + .5) ** 2 < (q * .56) ** 2)
    return d, st


def lace(px, py, k):
    """Мереживо: переплетені дуги."""
    u, v = px / k * np.pi, py / k * np.pi; a = np.abs(np.sin(u) * np.cos(v * .5) + np.sin(v * .5 + u * .5) * .6); b = np.abs(np.cos(u * .5 + v) - np.cos(u - v * .5)); return np.maximum(ss(.13, .05, a), ss(.16, .06, b)) * .9


def leaf(px, py, k):
    X = np.floor(px / k); Y = np.floor(py / k); s = np.where((X + Y) % 2 == 0, 1., -1.); u = (px % k) / k - .5; v = (py % k) / k - .5; a = (u + v * s) * .707; b = (v * s - u) * .707; w = .13 * np.sqrt(np.clip(1 - (a / .36) ** 2, 0, 1)); e = ss(.028, .012, np.abs(np.abs(b) - w)) * (np.abs(a) < .37) + ss(.022, .008, np.abs(b)) * (np.abs(a) < .44); ribs = ss(.02, .008, np.abs(((a - np.abs(b)) % .12) - .06)) * (np.abs(b) < w); return np.clip(e + ribs * .6, 0, 1)


def stamp(c, draw, cx, cy, w, h, sign=1, zmin=.55):
    """Кладе малюнок (cairo, біле на чорному) на груди чи спину: осі x та y в метрах."""
    import cairocffi as cairo
    n = 1024; s = cairo.ImageSurface(cairo.FORMAT_A8, n, n); q = cairo.Context(s); q.scale(n, n); draw(q); s.flush(); im = np.frombuffer(s.get_data(), np.uint8).reshape(n, s.get_stride())[:, :n].copy()
    u = ((c['P'][..., 0] * sign - cx) / w + .5) * n; v = (.5 - (c['P'][..., 1] - cy) / h) * n; r = cv2.remap(im, u.astype(np.float32), v.astype(np.float32), cv2.INTER_LINEAR, borderValue=0).astype(np.float32) / 255; return r * ss(zmin - .1, zmin + .1, c['N'][..., 2] * sign)


def tur(q):  # голова тура
    q.set_line_width(.05); q.set_line_cap(1); q.set_line_join(1)
    for s in (1, -1):
        X = lambda x: .5 + s * x
        q.move_to(X(.10), .40); q.curve_to(X(.30), .42, X(.44), .30, X(.36), .06); q.curve_to(X(.36), .20, X(.24), .30, X(.08), .30); q.close_path(); q.fill()
        q.move_to(X(.15), .46); q.curve_to(X(.26), .44, X(.30), .50, X(.28), .56); q.curve_to(X(.22), .56, X(.17), .53, X(.15), .50); q.close_path(); q.fill()
        q.move_to(X(0), .28); q.line_to(X(.10), .32); q.line_to(X(.13), .50); q.line_to(X(.085), .72); q.line_to(X(.10), .84); q.line_to(X(.05), .93); q.line_to(X(0), .93); q.close_path(); q.fill()
    q.set_operator(cairo_clear())
    for s in (1, -1):
        q.move_to(.5 + s * .045, .52); q.line_to(.5 + s * .10, .49); q.line_to(.5 + s * .09, .55); q.close_path(); q.fill(); q.arc(.5 + s * .045, .85, .018, 0, 7); q.fill()
    q.set_line_width(.018); q.move_to(.5, .36); q.line_to(.5, .74); q.stroke(); q.set_operator(2)


def cairo_clear():
    import cairocffi as cairo
    return cairo.OPERATOR_CLEAR


def sunwheel(q):  # восьмипроменева зоря застави
    import math
    q.set_line_width(.028)
    for i in range(8):
        a = i * math.pi / 4; q.save(); q.translate(.5, .5); q.rotate(a); l = .46 if i % 2 == 0 else .32; q.move_to(0, -l); q.line_to(.075, -.15); q.line_to(0, -.08); q.line_to(-.075, -.15); q.close_path(); q.fill(); q.restore()
    q.arc(.5, .5, .20, 0, 7); q.stroke(); q.arc(.5, .5, .055, 0, 7); q.fill()


def runes(q):
    import random
    R = random.Random(5); q.set_line_width(.022); q.set_line_cap(1); q.arc(.5, .5, .44, 0, 7); q.stroke(); q.arc(.5, .5, .30, 0, 7); q.stroke()
    import math
    for i in range(12):
        q.save(); q.translate(.5, .5); q.rotate(i * math.pi / 6); q.translate(0, -.37); h = .045; q.move_to(0, -h); q.line_to(0, h)
        for _ in range(2): y = R.uniform(-h, h * .4); q.move_to(0, y); q.line_to(R.choice((-1, 1)) * .03, y + R.choice((-1, 1)) * .025)
        q.stroke(); q.restore()
    for k in (0, 1):
        q.save(); q.translate(.5, .5); q.rotate(k * math.pi); q.move_to(0, -.27)
        for i in range(1, 4): q.line_to(.27 * math.sin(i * 2 * math.pi / 3), -.27 * math.cos(i * 2 * math.pi / 3))
        q.stroke(); q.restore()
    q.arc(.5, .5, .06, 0, 7); q.fill()


def region(c, *t):
    """Маска частин, у назві яких є хоч один із `t`."""
    k = [i for i, n in enumerate(c['part']) if any(x in n for x in t)]; return np.isin(c['pid'], k).astype(np.float32)


def soft(m, s=2.): return cv2.GaussianBlur(m.astype(np.float32), (0, 0), s)


def recol(c, m, rgb, keep=1.): c['col'] = mix(c['col'], np.array(rgb, np.float32) * (c['fold'] ** keep)[..., None], m)


yy, xx = np.mgrid[0:S, 0:S].astype(np.float32)


def yaryna(c):
    green = soft((c['hue'] > 70) & (c['hue'] < 170) & (c['sat'] > .3), 2.5) > .5; dark = green & (soft(c['lum'], 8) < .17); green = green & ~dark; g, d = soft(green, 1.2), soft(dark, 1.2); w = np.clip(1 - g - d - c['metal'], 0, 1)
    recol(c, w, (.30, .155, .085)); recol(c, g, (.52, .055, .05)); recol(c, d, (.135, .095, .085)); c['cloth'] = np.clip(g + d, 0, 1); c['leather'] = w
    k, st = rhomb(xx, yy, 14); hem = cv2.distanceTransform((c['mask'] > 0).astype(np.uint8), cv2.DIST_L2, 5); body = region(c, 'Body')
    band = g * ((hem > 10) & (hem < 58)) * (np.minimum(np.abs(hem - 10), 1)); pat = np.isin(k, (1, 3, 6)) & st; c['gold'] = np.clip(band * pat * .95 + g * ss(2.2, 1., np.abs(hem - 8)) + g * ss(2.2, 1., np.abs(hem - 60)), 0, 1)
    c['gold'] = np.maximum(c['gold'], stamp(c, sunwheel, 0, 1.27, .20, .20, -1) * .95 * body)
    c['h'] += w * ss(3.5, 1.5, np.abs(hem - 22)) * -1.6 * body


def ustyna(c):
    green = soft((c['hue'] > 70) & (c['hue'] < 170) & (c['sat'] > .3), 2.5) > .5; dark = green & (soft(c['lum'], 8) < .17); green = green & ~dark; g, d = soft(green, 1.2), soft(dark, 1.2); w = np.clip(1 - g - d - c['metal'], 0, 1)
    recol(c, w, (.27, .19, .125)); recol(c, g, (.17, .245, .125)); recol(c, d, (.12, .115, .085)); c['cloth'] = np.clip(g + d, 0, 1); c['leather'] = w; l = leaf(xx, yy, 92.); c['col'] = mix(c['col'], c['col'] * np.array([1.9, 1.75, 1.35], np.float32), l * g * .6); c['h'] += l * g * .9
    hem = cv2.distanceTransform((c['mask'] > 0).astype(np.uint8), cv2.DIST_L2, 5); f = leaf(xx + 20, yy + 30, 58.) * w * region(c, 'Body', 'Bracer', 'Feet') * (hem > 24); c['h'] -= f * 2.4; c['col'] *= (1 - .30 * f)[..., None]; c['gold'] = g * ss(2.0, 1., np.abs(hem - 9)) * .8; c['goldcol'] = V(.62, .56, .36)


def zlata(c):  # Захар: індиговий оксамит зі срібним мереживом і рунами, що світяться
    o = soft((c['hue'] > 18) & (c['hue'] < 44) & (c['sat'] > .62) & (c['lum'] > .32), 2.5) > .5; blue = (soft((c['hue'] > 180) & (c['hue'] < 260), 4) > .5) & ~o; grey = (soft((c['hue'] > 150) & (c['hue'] < 235) & (c['sat'] <= .45), 9) > .5) & ~o; blue = blue & ~grey; o, bl, gr = soft(o, 1.2), soft(blue, 1.2), soft(grey, 1.2); w = np.clip(1 - o - bl - gr - c['metal'], 0, 1); belt = region(c, 'Belt'); legs = region(c, 'Legs')
    recol(c, w, (.33, .30, .27)); recol(c, w * legs, (.115, .115, .15)); recol(c, w * belt, (.17, .115, .085)); recol(c, bl, (.055, .07, .20)); recol(c, gr, (.24, .27, .36)); recol(c, o, (.12, .14, .26)); c['cloth'] = np.clip(1 - c['metal'] - w * belt, 0, 1); c['leather'] = w * belt
    hem = cv2.distanceTransform((o > .5).astype(np.uint8), cv2.DIST_L2, 5); c['goldcol'] = V(.76, .78, .84); body = region(c, 'Body') * (1 - belt)
    c['gold'] = np.clip(o * ((np.isin(rhomb(xx, yy, 10)[0], (0, 2, 5))) & rhomb(xx, yy, 10)[1]) * (hem > 7) + o * ss(2.4, 1.2, np.abs(hem - 4)) + bl * leaf(xx, yy, 74.) * .7 * body, 0, 1); rn = stamp(c, runes, 0, 1.28, .27, .27, -1) * body; c['glow'] = np.clip(rn, 0, 1); c['col'] = mix(c['col'], V(.45, .75, 1.), rn * .8); c['gold'] *= 1 - rn


def rohneda(c):  # Ростислав: турова шкіра, червоно-біла гірська тасьма, картате сукно
    body, legs, arms, feet = [region(c, 'Male_Peasant_' + n) for n in ('Body', 'Legs', 'Arms', 'Feet')]; cream = soft((c['lum'] > .30) & (c['sat'] < .42), 2.5) > .5; cr = soft(cream, 1.2) * body; band = np.clip(1 - cr - c['metal'], 0, 1) * body
    recol(c, cr, (.235, .125, .068)); recol(c, band, (.42, .06, .045)); recol(c, legs, (.115, .125, .105)); recol(c, feet, (.20, .125, .078)); recol(c, arms, (.36, .30, .23)); c['leather'] = np.clip(cr + feet, 0, 1) * (1 - c['metal']); c['cloth'] = np.clip(band + legs + arms, 0, 1) * (1 - c['metal'])
    k, st = rhomb(xx, yy, 12); c['col'] = mix(c['col'], V(.86, .80, .68), band * (np.isin(k, (1, 4)) & st) * .92); c['col'] = mix(c['col'], V(.05, .045, .05), band * (np.isin(k, (3,)) & st) * .85); c['h'] += band * st * 1.0
    t = ss(5, 3.5, np.abs((xx % 74) - 37)) * .5 + ss(5, 3.5, np.abs((yy % 74) - 37)) * .5; c['col'] = mix(c['col'], V(.30, .11, .075), legs * t * .55); t2 = ss(17, 14, np.abs((xx % 74) - 5)) * .5 + ss(17, 14, np.abs((yy % 74) - 5)) * .5; c['col'] = mix(c['col'], V(.05, .06, .055), legs * t2 * .4)
    q = np.minimum(np.abs(((xx + yy) % 88) - 44), np.abs(((xx - yy) % 88) - 44)); sides = cr * ss(.075, .095, np.abs(c['P'][..., 0])); c['h'] -= sides * ss(3.4, 1.4, 44 - np.maximum(np.abs(((xx + yy) % 88) - 44), np.abs(((xx - yy) % 88) - 44))) * 2.6
    tb = stamp(c, tur, 0, 1.30, .27, .27, -1) * cr; c['col'] = mix(c['col'], V(.62, .42, .22), tb * .75); c['h'] += tb * 2.4; tf = stamp(c, tur, 0, 1.305, .13, .13, 1) * cr; c['col'] = mix(c['col'], V(.60, .40, .21), tf * .7); c['h'] += tf * 1.8


HERO = dict(yaryna=('Ranger', yaryna), ustyna=('Ranger', ustyna), zlata=('Wizard', zlata), rohneda=('Peasant', rohneda))
if __name__ == '__main__':
    who = sys.argv[1:] or list(AT) + list(HERO)
    for k in who:
        if k in HERO: make(HERO[k][0], k, HERO[k][1])
        else: make(k)
