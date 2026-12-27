"""Звуки світу: негода, вода, вогонь, птахи, кроки, голоси звірів, стихії. Усе пораховано тут, без чужих записів.
python3 art/sounds.py [назви]  → game/assets/sfx/*.ogg. Довгі звуки (loop_*) замкнені в коло: шум будується в частотах, тож шва немає."""
import os, subprocess, sys, zlib, numpy as np
from scipy.signal import lfilter
R = 44100
A = os.path.join(os.path.dirname(os.path.abspath(__file__)), '../game/assets/sfx/')
r = np.random.default_rng(1)


def noise(n, lo, hi, tilt=0.):
    """Шум у смузі lo..hi з нахилом спектра f^-tilt; початок і кінець сходяться."""
    f = np.fft.rfftfreq(n, 1 / R); f[0] = 1
    s = np.fft.rfft(r.normal(size=n)) * f ** -tilt * np.exp(-(f / hi) ** 4) * (1 - np.exp(-(f / lo) ** 4))
    x = np.fft.irfft(s, n); return x / x.std()


def sway(n, lo, hi, a=0., b=1.):
    """Повільна кругова хвиля від a до b."""
    x = noise(n, lo, hi, .5); x = (x - x.min()) / (x.max() - x.min()); return a + (b - a) * x


def put(out, at, x):
    """Кладе короткий звук у коло."""
    i = (int(at) + np.arange(len(x))) % len(out); np.add.at(out, i, x)


def env(n, up, fall):
    t = np.arange(n) / R; return np.clip(t / max(up, 1e-4), 0, 1) * np.exp(-np.clip(t - up, 0, None) / fall)


def tone(fr, phase=0.):
    return np.sin(2 * np.pi * np.cumsum(fr) / R + phase)


def ring(x, f, bw):
    """Резонанс: одна форманта."""
    p = np.exp(-np.pi * bw / R); w = 2 * np.pi * f / R
    return lfilter([1 - p], [1, -2 * p * np.cos(w), p * p], x)


def L(s): return int(R * s)


# ---------- довгі звуки ----------
def loop_rain():
    n = L(14); o = noise(n, 500, 9500, .55) * sway(n, .1, .6, .75, 1) * .5 + noise(n, 150, 900, .5) * .16
    for _ in range(1500):
        m = L(.03); f = r.uniform(1400, 5200); put(o, r.integers(n), tone(np.linspace(f, f * r.uniform(1.05, 1.5), m)) * env(m, .001, r.uniform(.003, .009)) * r.uniform(.2, 1.3) * r.random())
    return o


def loop_wind():
    n = L(20); o = np.zeros(n)
    for lo, hi, g in ((60, 180, 1.), (160, 380, .8), (340, 700, .45), (650, 1300, .16)): o += noise(n, lo, hi, .3) * sway(n, .05, .35, .05, 1) ** 1.6 * g
    return o


def loop_storm():
    n = L(18); o = loop_wind()[:n] * 0
    for lo, hi, g in ((70, 220, 1.), (200, 520, 1.), (480, 1000, .6), (900, 2400, .3), (2200, 8000, .16)): o += noise(n, lo, hi, .3) * sway(n, .08, .7, .3, 1) * g
    for f, g in ((610, .5), (905, .35)):              # свист у вухах
        c = f * (1 + .16 * (sway(n, .06, .4) - .5)); a = noise(n, 1, 14); b = noise(n, 1, 14); q = 2 * np.pi * np.cumsum(c * 0 + round(f * n / R) * R / n + (c - c.mean())) / R
        o += (a * np.cos(q) + b * np.sin(q)) * sway(n, .07, .5) ** 3 * g
    return o


def loop_fire():
    n = L(12); o = noise(n, 60, 260, .4) * sway(n, .3, 4, .4, 1) * .35 + noise(n, 400, 2500, .6) * sway(n, .5, 7, .2, 1) * .10
    for _ in range(190):
        m = L(.05); g = r.random() ** 3; put(o, r.integers(n), noise(m, 700, r.uniform(2500, 9000)) * env(m, .0006, r.uniform(.0015, .009)) * (.4 + 4 * g))
        if g > .75:
            for k in range(r.integers(2, 6)): put(o, r.integers(n), noise(m, 900, 7000) * env(m, .0005, .003) * g * 1.5)
    return o


def loop_river():
    n = L(13); o = noise(n, 250, 1500, .7) * sway(n, .2, 2, .6, 1) * .5 + noise(n, 1500, 7000, .8) * .14
    for _ in range(700):                               # булькання
        m = L(r.uniform(.03, .11)); f = r.uniform(280, 1100); put(o, r.integers(n), tone(np.linspace(f, f * r.uniform(1.1, 1.9), m)) * np.hanning(m) * r.random() ** 2 * 1.1)
    return o


def bird(kind):
    if kind == 0:                                      # синиця: дві чисті ноти
        l = []
        for _ in range(r.integers(2, 5)):
            for f, d in ((4700, .11), (3650, .15)): m = L(d); l += [tone(np.full(m, f * r.uniform(.99, 1.01))) * np.hanning(m) ** .6, np.zeros(L(.045))]
        return np.concatenate(l)
    if kind == 1:                                      # зяблик: спадний дріб
        f = 5200; l = []
        for i in range(r.integers(9, 15)): m = L(.045); l += [tone(np.linspace(f * 1.18, f * .85, m)) * np.hanning(m), np.zeros(L(.028))]; f *= .955
        m = L(.16); return np.concatenate(l + [tone(np.linspace(2600, 4300, m)) * np.hanning(m)])
    if kind == 2:                                      # дрізд: плавні свисти
        l = []
        for _ in range(r.integers(3, 6)):
            m = L(r.uniform(.12, .3)); a, b = r.uniform(1900, 3300, 2); t = np.linspace(0, 1, m)
            l += [tone(a + (b - a) * t + 90 * np.sin(2 * np.pi * r.uniform(8, 25) * t * m / R)) * np.hanning(m) ** .7, np.zeros(L(r.uniform(.05, .16)))]
        return np.concatenate(l)
    if kind == 3:                                      # горобець
        l = []
        for _ in range(r.integers(2, 7)): m = L(.07); f = r.uniform(3400, 4600); l += [(tone(np.linspace(f, f * 1.25, m // 2).tolist() + np.linspace(f * 1.25, f * .8, m - m // 2).tolist())) * np.hanning(m), np.zeros(L(r.uniform(.08, .2)))]
        return np.concatenate(l)
    m1, m2, z = L(.2), L(.34), L(.12)                  # зозуля здалеку
    a = tone(np.full(m1, 660.)) * np.hanning(m1) ** .5; b = tone(np.full(m2, 525.)) * np.hanning(m2) ** .5
    return np.concatenate([a, np.zeros(z), b, np.zeros(L(.75))] * int(r.integers(2, 5)))


def far(x, k):
    """Відлуння поміж дерев: чим далі, тим глухіше."""
    o = np.concatenate([x, np.zeros(L(.7))]); t = o.copy()
    for d, g in ((.061, .3), (.113, .22), (.187, .15), (.31, .1)): o[L(d):] += t[:-L(d)] * g * (.5 + k)
    return lfilter([1 - .55 * k], [1, -.55 * k], o)


def loop_birds():
    n = L(32); o = np.zeros(n)
    for _ in range(26):
        k = r.random(); s = int(r.choice(5, p=[.24, .2, .24, .24, .08])); put(o, r.integers(n), far(bird(s), k) * (1.15 - k) * (.5 if s == 4 else 1))
    return o + noise(n, 800, 5000, .6) * sway(n, .05, .4) * .018      # листя


def loop_crickets():
    n = L(16); o = np.zeros(n)
    for _ in range(7):
        f = r.uniform(3900, 4900); g = r.uniform(.15, 1) ** 1.5; k = int(r.integers(18, 34)); gap = n / k; at = r.integers(n)
        for i in range(k):
            for j in range(3): m = L(.017); put(o, at + i * gap + j * L(.027), tone(np.full(m, f)) * np.hanning(m) * g)
    m = L(.9); hoot = tone(np.full(m, 372.) - np.linspace(0, 14, m)) * np.hanning(m) ** .7       # пугач
    for a in (3.1, 4.5, 12.2): put(o, L(a), far(hoot, .9) * .35)
    return o + noise(n, 3000, 7000) * .012


def croak(f=95, d=.34, pitch=1.):
    n = L(d); t = np.arange(n) / R; p = (np.maximum(0, np.sin(2 * np.pi * f * t * (1 - .15 * t / d))) ** 7)
    s = p * r.normal(size=n) * .5 + p; return (ring(s, 520 * pitch, 90) + .7 * ring(s, 1250 * pitch, 140)) * np.hanning(n) ** .35


def loop_frogs():
    n = L(18); o = np.zeros(n)
    for _ in range(34):
        c = croak(r.uniform(28, 60), r.uniform(.22, .5), r.uniform(.8, 1.5)); c /= np.abs(c).max(); k = r.random(); at = r.integers(n)
        for j in range(int(r.integers(1, 5))): put(o, at + j * L(.62), far(c, k) * (1.1 - k) * .8)
    for _ in range(70): m = L(.06); f = r.uniform(300, 700); put(o, r.integers(n), tone(np.linspace(f, f * 1.8, m)) * np.hanning(m) * r.random() * .3)
    return o + noise(n, 4200, 6200) * sway(n, .1, .6) * .03


def loop_ghost():
    """Проклята Сутінь: гул каміння й ледь чутні голоси."""
    n = L(24); o = noise(n, 40, 120, .4) * sway(n, .05, .3, .4, 1) * .8 + noise(n, 180, 420) * sway(n, .05, .4) ** 2 * .3
    for f in (311, 415, 466, 622): o += np.sin(2 * np.pi * round(f * n / R) * np.arange(n) / n + 2 * sway(n, .3, 3)) * sway(n, .06, .35) ** 4 * .5
    return o


# ---------- кроки ----------
def crunch(d, lo, hi, grains, g=1.):
    n = L(d); o = noise(n, lo, hi, .2) * env(n, .02, d / 4) * .25
    for _ in range(grains): m = L(.012); at = abs(r.normal(0, d / 3.2)); put(o, min(at * R, n - m - 1), noise(m, lo, hi) * env(m, .0007, r.uniform(.001, .004)) * r.uniform(.2, 1) * np.exp(-at / d * 2) * g)
    return o * np.clip((n - np.arange(n)) / L(.03), 0, 1)


def thud(d, f, k=.35):
    n = L(d); t = np.arange(n) / R; return np.sin(2 * np.pi * f * (t + k * .03 * (1 - np.exp(-t / .03)))) * env(n, .002, d / 5)


def mix(*l):
    o = np.zeros(max(len(x) for x in l))
    for x in l: o[:len(x)] += x
    return o


def step_snow(): return mix(crunch(.26, 900, 5200, 120), thud(.12, 85) * .5)
def step_stone(): return mix(noise(L(.05), 900, 6500) * env(L(.05), .0006, .006) * .6, thud(.09, r.uniform(150, 200)) * .8, crunch(.1, 2000, 7000, 10) * .2)
def step_sand(): return mix(crunch(.22, 1500, 8000, 70, .5) * .7, noise(L(.2), 700, 5000, .4) * env(L(.2), .03, .05) * .4, thud(.1, 70) * .5)
def step_wood(): return mix(ring(noise(L(.16), 80, 3000) * env(L(.16), .001, .01), r.uniform(190, 260), 28) * 14, thud(.14, 105) * .9, noise(L(.03), 1000, 4500) * env(L(.03), .0005, .004) * .25)
def hoof_stone(): return mix(*[np.concatenate([np.zeros(L(a)), ring(noise(L(.1), 300, 6000) * env(L(.1), .0005, .005), r.uniform(900, 1250), 130) * 9 * g + thud(.1, 190) * .5 * g]) for a, g in ((0, 1), (.09, .7))])


def step_water():
    n = L(.42); o = noise(n, 400, 4500, .5) * env(n, .03, .09) * .6
    for _ in range(26): m = L(r.uniform(.015, .06)); f = r.uniform(450, 1900); put(o, r.uniform(0, .28) * R, tone(np.linspace(f, f * r.uniform(1.2, 2), m)) * np.hanning(m) * r.random() * .7)
    return o * np.clip((n - np.arange(n)) / L(.05), 0, 1)


# ---------- голоси ----------
def voice(d, f0, forms, breath=.25, rough=.0, sub=0.):
    """Горло: пилка з тремтінням, хрип і порожнини рота. f0 і форманти задано точками вздовж часу."""
    n = L(d); x = np.linspace(0, 1, n); f = np.interp(x, np.linspace(0, 1, len(f0)), f0) * (1 + .035 * noise(n, 2, 28) + rough * .25 * noise(n, 20, 90))
    ph = np.cumsum(f) / R; s = 2 * (ph % 1) - 1
    if sub: s = s * (1 - sub) + sub * (2 * ((ph / 2) % 1) - 1)
    s = s * (1 + rough * noise(n, 15, 70) * .8) + noise(n, 200, 6000, .3) * breath
    o = np.zeros(n); B = 512
    for path, bw, g in forms:
        c = np.interp(x, np.linspace(0, 1, len(path)), path); y = np.zeros(n); z = np.zeros(2)
        for i in range(0, n, B):
            p = np.exp(-np.pi * bw / R); w = 2 * np.pi * c[i] / R
            y[i:i + B], z = lfilter([1 - p], [1, -2 * p * np.cos(w), p * p], s[i:i + B], zi=z)
        o += y * g * (bw / 60)
    return o


def shape(x, up=.05, down=.35):
    n = len(x); t = np.arange(n) / n; return x * np.clip(t / up, 0, 1) ** .7 * np.clip((1 - t) / down, 0, 1) ** 1.2


def v_growl(): return shape(voice(r.uniform(.7, .95), [70, 95, 88, 60], [([420, 620, 380], 110, 1), ([1100, 1300, 900], 170, .6), ([2400], 300, .25)], .35, .75, .5), .12)
def v_roar(): return shape(voice(r.uniform(1.4, 1.7), [58, 105, 92, 44], [([300, 640, 520, 260], 120, 1), ([850, 1250, 800], 200, .7), ([2300, 2700], 400, .3)], .6, .9, .6), .1, .5)
def v_beast(): return shape(voice(r.uniform(.8, 1.), [92, 128, 112, 84], [([380, 560, 420], 90, 1), ([900, 820], 140, .45)], .2, .3, .3), .12)
def v_screech(): return shape(voice(r.uniform(.6, .8), [1150, 1750, 1500, 900], [([2300, 3100, 2400], 380, 1), ([4300], 700, .6)], .5, .5, .2), .04, .5)
def v_hiss(): n = L(.75); return shape(noise(n, 3200, 9500) * (1 + .5 * noise(n, 18, 45)) + .4 * noise(n, 1400, 3000), .15)
def v_moan(): return shape(voice(r.uniform(1., 1.3), [105, 128, 110, 78], [([420, 560, 330], 80, 1), ([1000, 850], 120, .5), ([2500], 220, .15)], .5, .35, .35), .2, .5)
def v_croak(): return mix(croak(48, .3, .8), np.concatenate([np.zeros(L(.33)), croak(42, .3, .75)]))


def v_crow():
    """Кар-кар: хрипке горло, 1-3 рази."""
    l = []
    for _ in range(int(r.integers(1, 4))):
        l += [shape(voice(r.uniform(.24, .34), [430, 560, 520, 400], [([1250, 1650, 1350], 170, 1), ([2500, 2900], 300, .7), ([800, 1000], 150, .5)], .35, .9, .45), .08, .35), np.zeros(L(r.uniform(.1, .2)))]
    return far(np.concatenate(l), .25)


def v_sparrow(): return far(np.concatenate([bird(3), np.zeros(L(.05)), bird(3)]), .1)


def v_stone():
    n = L(.95); o = noise(n, 60, 420, .3) * (1 + 1.2 * noise(n, 8, 40)) * .5
    for _ in range(45): m = L(.05); put(o, r.uniform(0, .75) * R, ring(noise(m, 200, 4000) * env(m, .0006, .006), r.uniform(350, 1700), 160) * 7 * r.random())
    return shape(o, .06, .5)


def v_buzz(): n = L(.7); f = np.interp(np.arange(n), [0, n // 2, n], [190, 235, 205]) * (1 + .03 * noise(n, 5, 30)); p = np.cumsum(f) / R; return shape(lfilter([.4], [1, -.6], np.sign(np.sin(2 * np.pi * p)) + .6 * np.sin(6 * np.pi * p)), .15)
def v_ghost():
    n = L(1.3); o = sum(tone(np.interp(np.arange(n), [0, n // 2, n], [f, f * 1.09, f * .92]) * (1 + .012 * np.sin(2 * np.pi * 5.5 * np.arange(n) / R)), k) * g for k, (f, g) in enumerate(((330, 1), (392, .6), (663, .4), (998, .18))))
    return shape(o * .5 + noise(n, 700, 3200, .3) * .22, .35, .6)


# ---------- удари й стихії ----------
def heavy(): return mix(thud(.5, 52, .9) * 1.4, noise(L(.3), 80, 900, .4) * env(L(.3), .002, .05), crunch(.35, 400, 4000, 26) * .35)
def whoosh(): n = L(.36); x = np.arange(n) / n; return sum(noise(n, lo, hi) * np.exp(-((x - c) / .16) ** 2) * g for lo, hi, c, g in ((250, 700, .3, .8), (600, 1800, .42, 1), (1600, 5000, .5, .35)))
def xbow(): return mix(ring(noise(L(.25), 100, 5000) * env(L(.25), .0005, .006), 210, 30) * 11, noise(L(.05), 900, 7000) * env(L(.05), .0005, .006) * .7, np.concatenate([np.zeros(L(.02)), whoosh() * .25]))
def bowshot(): n = L(.35); return mix(tone(np.linspace(168, 150, n)) * env(n, .001, .05) * (1 + .6 * np.sin(2 * np.pi * 336 * np.arange(n) / R)), noise(L(.03), 700, 5000) * env(L(.03), .0005, .005) * .7, np.concatenate([np.zeros(L(.02)), whoosh() * .35]))
def clank(): n = L(.5); t = np.arange(n) / R; return mix(sum(np.sin(2 * np.pi * f * r.uniform(.97, 1.03) * t + r.random() * 6) * np.exp(-t / d) * g for f, d, g in ((620, .10, 1), (1430, .08, .8), (2310, .06, .7), (3760, .045, .5), (5200, .03, .35))) * .5, noise(L(.05), 1200, 9000) * env(L(.05), .0004, .008) * .8, thud(.12, 140) * .6)


def chime(l, d=1.3, gap=.07):
    n = L(d); o = np.zeros(n)
    for i, f in enumerate(l):
        m = n - L(i * gap); t = np.arange(m) / R; o[-m:] += sum(np.sin(2 * np.pi * f * k * t) * np.exp(-t / (.42 / k)) * g for k, g in ((1, 1), (2.01, .4), (3.03, .18))) * np.clip(t / .004, 0, 1)
    return o * np.clip((n - np.arange(n)) / L(.25), 0, 1)


def s_heal(): return mix(chime([523, 659, 784, 1047]), noise(L(1.), 2500, 7000) * np.hanning(L(1.)) * .06)
def s_holy(): return mix(chime([392, 587, 784, 1175, 1568], 1.7, .035), thud(.5, 98) * .6)
def s_ice(): return mix(chime(list(r.uniform(1900, 5200, 14)), .9, .022) * .5, crunch(.4, 1800, 9000, 60) * .8)
def s_dark(): n = L(1.2); return shape(mix(noise(n, 45, 220, .3) * .8, sum(tone(np.linspace(f, f * .7, n)) for f in (110, 116.5, 155)) * .4, noise(n, 500, 1600) * np.linspace(1, 0, n) ** 2 * .4), .25, .6)
def s_burn(): n = L(1.); x = np.arange(n) / R; return mix(noise(n, 70, 700, .4) * env(n, .06, .28) * 1.2, noise(n, 600, 5000, .5) * env(n, .04, .2) * .6, loop_fire()[:n] * np.exp(-x / .4) * .6)


def s_zap():
    n = L(.8); o = noise(n, 600, 10000, .1) * env(n, .001, .05) * 1.2 + noise(n, 50, 260, .4) * env(n, .004, .22)
    for _ in range(38): m = L(.012); put(o, abs(r.normal(0, .16)) * R % (n - m), noise(m, 1500, 11000) * env(m, .0004, .002) * r.random() * 2)
    return o


def s_leaves(): n = L(.9); return shape(noise(n, 1200, 7000, .3) * (.4 + sway(n, 6, 30)) + mix(np.zeros(n), v_stone()[:n]) * .35, .15, .5)


MANY = {k: 3 for k in ('v_crow', 'v_sparrow')} | {k: 4 for k in ('step_snow', 'step_stone', 'step_sand', 'step_wood', 'step_water', 'hoof_stone')} | {k: 2 for k in ('v_growl', 'v_roar', 'v_beast', 'v_screech', 'v_moan', 'v_stone', 'heavy', 'whoosh', 'xbow', 'bowshot', 'clank')}
ONE = ['v_hiss', 'v_croak', 'v_buzz', 'v_ghost', 's_heal', 's_holy', 's_ice', 's_dark', 's_burn', 's_zap', 's_leaves']
LOOP = ['loop_rain', 'loop_wind', 'loop_storm', 'loop_fire', 'loop_river', 'loop_birds', 'loop_crickets', 'loop_frogs', 'loop_ghost']


def save(name, x, rms=None):
    x = x - x.mean(); top = np.percentile(np.abs(x), 99.95); x = x / top * .85
    if rms: x *= min(rms / x.std(), 1.6)
    x = np.tanh(x * 1.05) * .93
    if not name.startswith('loop'): x[-L(.006):] *= np.linspace(1, 0, L(.006))
    subprocess.run(['ffmpeg', '-y', '-loglevel', 'error', '-f', 's16le', '-ar', str(R), '-ac', '1', '-i', '-', '-c:a', 'libvorbis', '-q:a', '3', A + name + '.ogg'], input=(x * 32767).astype('<i2').tobytes(), check=True)
    print(f'{name:14} {len(x) / R:5.2f} с  сила {x.std():.3f}')


if __name__ == '__main__':
    want = sys.argv[1:]
    for k in LOOP + list(MANY) + ONE:
        if want and k not in want: continue
        for i in range(MANY.get(k, 1)):
            r = np.random.default_rng(zlib.crc32(f'{k}{i}'.encode()))
            save(k + (str(i) if k in MANY else ''), globals()[k](), .14 if k in LOOP else None)
