"""Небо: безшовний шум для хмар і власний далекий грім. Усе пораховано тут, без чужих карт і записів."""
import os, subprocess, sys, numpy as np, cv2
S = 512
A = os.path.join(os.path.dirname(os.path.abspath(__file__)), '../game/assets/')


def fnoise(seed, a, lo, hi=1e9, stretch=(1., 1.)):
    """Безшовний шум зі спектром 1/f^a у смузі частот lo..hi, вирівняний за рангом до рівномірного 0..1."""
    r = np.random.default_rng(seed); f = np.fft.fft2(r.normal(size=(S, S)))
    y, x = np.meshgrid(np.fft.fftfreq(S) * S * stretch[1], np.fft.fftfreq(S) * S * stretch[0], indexing='ij')
    k = np.hypot(x, y); k[0, 0] = 1
    n = np.real(np.fft.ifft2(f * k ** -a * ((k >= lo) & (k <= hi))))
    return (np.argsort(np.argsort(n.ravel())).reshape(S, S) / (S * S - 1.)).astype(np.float32)


def puffs(seed, n, r0, r1):
    """Купчасті горбики: найвища з куль, що перекриваються через край."""
    r = np.random.default_rng(seed); h = np.zeros((S, S), np.float32); y, x = np.mgrid[0:S, 0:S].astype(np.float32)
    for cx, cy, q in zip(r.random(n) * S, r.random(n) * S, r0 + (r1 - r0) * r.random(n) ** 2):
        dx = (x - cx + S / 2) % S - S / 2; dy = (y - cy + S / 2) % S - S / 2
        h = np.maximum(h, np.sqrt(np.clip(1 - (dx * dx + dy * dy) / (q * q), 0, 1)) * q / r1)
    return h / h.max()


def noise():
    body = fnoise(5, 1.9, 2, 60)                       # R: де стоять купи хмар
    curl = .55 * puffs(11, 900, 9, 34) + .45 * fnoise(7, 1.7, 7)   # G: клуби по краях
    wisp = fnoise(23, 1.8, 4, 1e9, (.45, 1.6))       # B: перисті пасма
    wx = (fnoise(31, 2.2, 1, 12) - .5) * 60; wy = (fnoise(32, 2.2, 1, 12) - .5) * 60
    yy, xx = np.mgrid[0:S, 0:S].astype(np.float32)
    wisp = cv2.remap(np.tile(wisp, (3, 3)), xx + S + wx, yy + S + wy, cv2.INTER_LINEAR)
    im = np.stack([wisp, curl, body], -1)              # cv2 пише BGR
    im = im * 255 + np.random.default_rng(1).random(im.shape) - .5
    os.makedirs(A + 'sky', exist_ok=True); cv2.imwrite(A + 'sky/clouds.png', np.clip(im + .5, 0, 255).astype(np.uint8))


def thunder():
    """Далекий грім: кілька розкотів низького шуму, що глухнуть з відстанню."""
    R = 44100; n = int(R * 6.5); r = np.random.default_rng(3); t = np.arange(n) / R
    F = np.fft.rfftfreq(n, 1 / R)
    def band(lo, hi): return np.fft.irfft(np.fft.rfft(r.normal(size=n)) * np.exp(-(F / hi) ** 2) * (1 - np.exp(-(F / lo) ** 2)), n)
    out = np.zeros(n)
    for at, amp, fall, hi in ((.05, .7, .5, 420), (.35, 1., .9, 230), (1.1, .75, 1.1, 170), (1.9, .55, 1.3, 130), (3.0, .32, 1.5, 100)):
        b = band(28, hi); b /= b.std(); e = np.where(t > at, (1 - np.exp(-(t - at).clip(0) / .07)) * np.exp(-(t - at).clip(0) / fall), 0)
        out += b * e * amp
    wob = band(.5, 5); out *= .75 + .25 * wob / np.abs(wob).max(); out *= np.clip((6.5 - t) / 1.5, 0, 1)
    out = np.tanh(out / np.abs(out).max() * 1.8) * .8
    p = subprocess.run(['ffmpeg', '-y', '-loglevel', 'error', '-f', 's16le', '-ar', str(R), '-ac', '1', '-i', '-', '-c:a', 'libvorbis', '-q:a', '3', A + 'sfx/thunder.ogg'], input=(out * 32767).astype('<i2').tobytes())
    p.check_returncode()


if __name__ == '__main__':
    noise(); thunder()
