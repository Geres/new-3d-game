"""Світлі копії одягових карт: барвисте сукно стає білим, шкіра й залізо лишаються. Далі тканину фарбує tint."""
import os, colorsys, numpy as np
from PIL import Image, ImageFilter
A = os.path.join(os.path.dirname(os.path.abspath(__file__)), '../game/assets/chars/')
HUE = dict(Ranger=(75, 170), Noble=(-45, 13), Wizard=(150, 270), Knight=(-20, 11))
for n, h in HUE.items():
    i = Image.open(A + f'T_{n}_BaseColor.jpg').convert('RGB').resize((1024, 1024), Image.LANCZOS); a = np.asarray(i, float) / 255; mx, mn = a.max(2), a.min(2); d = mx - mn + 1e-6; r, g, b = a[..., 0], a[..., 1], a[..., 2]
    H = np.where(mx == r, ((g - b) / d) % 6, np.where(mx == g, (b - r) / d + 2, (r - g) / d + 4)) * 60; H = np.where(H > 300, H - 360, H); sat = d / (mx + 1e-6)
    w = np.clip(np.minimum(H - h[0], h[1] - H) / 6, 0, 1) * np.clip((sat - (.24 if n in ('Noble', 'Knight') else .14)) / .12, 0, 1)
    w = np.asarray(Image.fromarray((w * 255).astype(np.uint8)).filter(ImageFilter.MedianFilter(5)).filter(ImageFilter.GaussianBlur(1)), float) / 255
    lum = a @ np.array([.30, .59, .11]); low = np.asarray(Image.fromarray((lum * 255).astype(np.uint8)).filter(ImageFilter.GaussianBlur(40)), float) / 255
    # темне й світле сукно лишаються різними, а складки й шви виразними
    tone = .50 + .38 * np.clip(low / max(np.percentile(low[w > .5], 85) if (w > .5).any() else .5, 1e-3), 0, 1); v = np.clip(tone * (lum / (low + .02)) ** .8, 0, 1)
    o = a * (1 - w[..., None]) + (v[..., None] * np.array([1., .985, .955])) * w[..., None]; Image.fromarray((np.clip(o, 0, 1) * 255).astype(np.uint8)).save(A + f'T_{n}_Pale.jpg', quality=88); print(n, round(w.mean(), 2))
