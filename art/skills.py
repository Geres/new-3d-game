"""Мальовані картинки вмінь: постать або річ із гри, власне тло, світло й золота рамка.
  python3 skills.py list   — що зняти (читає перевірка `snaps`)
  python3 skills.py paint [id…] — намалювати з готових знімків"""
import sys, os, json, math, numpy as np, cv2
S, R = 384, 160
OUT = os.path.join(os.path.dirname(os.path.abspath(__file__)), '../game/assets/skills/'); SNAP = '/tmp/snaps/'
# id: (джерело, рух, мить, поворот, висота погляду, розмір кадру, нахил, тло, прикраси)
H = 1.38
D = {
 's_run': ('u:swords', 'Sprint', .25, 62, 1.0, 2.0, -8, 'field', 'speed dust'),
 's_cross': ('u:archers', 'OverhandThrow', .45, -35, H, 1.35, 0, 'dusk', 'arrows'),
 's_close': ('u:housecarls', 'Idle_Shield', .3, -20, 1.3, 1.45, 0, 'steel', 'twins sparks'),
 's_merc': ('u:berserks', 'Sword_Regular_B', .38, -20, H, 1.5, 0, 'blood', 'slash'),
 's_storm': ('u:cavalry', 'Canter', .3, 50, 1.55, 3.3, 0, 'storm', 'speed bolt'),
 's_back': ('u:dancers', 'Sword_Regular_A', .15, -30, 1.38, 1.4, 0, 'fire', 'slash slash2'),
 'd_lead': ('u:y_banner', 'Idle_Torch', .3, -20, 1.55, 1.9, 0, 'gold', 'rays'),
 'd_line': ('u:lancers', 'Idle_Shield', .2, -25, 1.25, 1.6, 0, 'steel', 'twins glow'),
 'd_luck': ('p:Chest_Wood', '', 0, -28, 0, 0, 0, 'gold', 'coins rays'),
 'd_aid': ('u:healers', 'Spell_Simple_Shoot', .45, -25, H, 1.35, 0, 'leaf', 'glow motes'),
 'd_school': ('u:sellswords', 'Sword_Idle', .2, -20, 1.5, .95, 0, 'gold', 'stars'),
 'm_mana': ('p:Potion_1', '', 0, 0, 0, 0, 12, 'water', 'bubbles glow tint'),
 'm_pow': ('u:warlocks', 'Spell_Simple_Shoot', .5, -30, H, 1.4, 0, 'fire', 'orbfire'),
 'm_time': ('p:Scroll_1', '', 0, 20, 0, 0, 35, 'rune', 'clock'),
 'm_flow': ('u:king_bog', 'Idle', .3, -20, 0, 0, 0, 'water', 'bubbles motes'),
 'm_two': ('u:z_stars', 'Spell_Simple_Shoot', .5, -30, H, 1.4, 0, 'night', 'twins orbs'),
 'm_echo': ('u:monks', 'Spell_Simple_Shoot', .4, 0, 1.5, 1.2, 0, 'rune', 'rings'),
 'm_arch': ('h:zlata', 'Spell_Simple_Shoot', .5, -20, 1.5, 1.15, 0, 'night', 'crown stars'),
 'yh_heart': ('h:yaryna', 'Idle', .3, -18, 1.62, .72, 0, 'fire', 'motes'),
 'h_banner': ('u:y_banner', 'Idle', .2, -15, 1.75, 2.0, 0, 'dawn', 'rays'),
 'yh_lead': ('h:yaryna', 'Idle_FoldArms', .3, -28, 1.35, 1.35, 0, 'gold', 'crown rays'),
 'h_duel': ('h:yaryna', 'Sword_Regular_A', .15, -35, 1.4, 1.35, 0, 'blood', 'slash'),
 'yh_last': ('h:yaryna', 'Sword_Regular_C', .3, -25, 1.3, 1.6, 0, 'fire', 'phoenix embers'),
 'yh_call': ('u:y_signal', 'OverhandThrow', .3, -30, H, 1.4, 0, 'dawn', 'rays rings'),
 'h_knife': ('w:!Dagger', '', 0, 0, 0, 0, -52, 'dusk', 'speed glint'),
 'uh_step': ('h:ustyna', 'Crouch_Fwd', .3, 45, .85, 1.7, 0, 'leaf', 'motes'),
 'h_crit': ('h:ustyna', 'Sword_Idle', .2, -30, 1.42, 1.1, 0, 'dusk', 'target'),
 'uh_venom': ('u:bog_snakes', 'Snake_Attack', .3, -40, 0, 0, 0, 'poison', 'drops'),
 'h_charge': ('h:ustyna', 'Sprint', .25, 60, 1.0, 1.95, -8, 'leaf', 'speed'),
 'uh_eyes': ('u:beast_fang', 'Idle', .3, -25, 0, 0, 0, 'leaf', 'eyes'),
 'zh_skin': ('h:zlata', 'Idle_FoldArms', .3, -20, 1.4, 1.25, 0, 'steel', 'runes'),
 'zh_spark': ('h:zlata', 'Punch_Cross', .4, -40, H, 1.3, 0, 'storm', 'bolt'),
 'zh_word': ('p:Scroll_1', '', 0, -25, 0, 0, -20, 'night', 'runes glow'),
 'h_breath': ('p:Potion_1', '', 0, 0, 0, 0, -14, 'leaf', 'bubbles motes tint'),
 'zh_chain': ('u:z_guard', 'Idle', .2, -20, H, 1.4, 0, 'rune', 'chain'),
 'zh_frost': ('u:ice_elementals', 'Melee_Hook', .35, -25, 0, 0, 0, 'ice', 'snow'),
 'rh_bull': ('u:aurochs', 'Idle', .3, -50, 0, 0, 0, 'field', 'dust'),
 'h_whirl': ('w:!Hammer_Double', '', 0, 0, 0, 0, -35, 'storm', 'spin sparks'),
 'rh_fist': ('h:rohneda', 'Punch_Cross', .42, -30, 1.45, 1.1, 0, 'fire', 'impact'),
 'rh_drain': ('h:rohneda', 'Sword_Regular_C', .3, -20, 1.5, 1.3, 0, 'blood', 'drops'),
 'rh_rage': ('u:r_bears', 'Punch_Cross', .4, -30, 1.7, 1.2, 0, 'blood', 'claws'),
 'rh_wall': ('u:stone_trolls', 'Idle', .3, -20, 2.1, 2.8, 0, 'steel', 'impact'),
 'y1': ('u:y_bells', 'Spell_Simple_Shoot', .4, -20, H, 1.4, 0, 'gold', 'rings'),
 'y2': ('h:yaryna', 'Sword_Regular_B', .15, -25, 1.25, 1.3, 0, 'fire', 'slash embers'),
 'y3': ('u:oathguard', 'Idle_Shield', .3, -10, 1.3, 1.5, 0, 'dawn', 'twins glow'),
 'y4': ('u:y_tower', 'Idle_Talking', .4, -20, 1.4, 1.3, 0, 'fire', 'clock'),
 'u1': ('w:@bow', '', 0, 0, 0, 0, -40, 'leaf', 'arrow1 glint'),
 'u2': ('u:great_eagles', 'Idle', .3, -35, 0, 0, 0, 'dawn', 'target'),
 'u3': ('u:u_silent', 'OverhandThrow', .45, -40, H, 1.3, 0, 'night', 'arrows'),
 'u4': ('u:u_lynx', 'Punch_Cross', .3, -30, H, 1.3, 0, 'leaf', 'clock'),
 'u5': ('u:pet_jay', 'Idle', .3, -40, 0, 0, 0, 'dawn', 'rays'),
 'z1': ('u:z_wards', 'Idle', .3, -20, H, 1.4, 0, 'rune', 'glow rings'),
 'z2': ('u:light_acolytes', 'Spell_Simple_Shoot', .45, -20, H, 1.4, 0, 'gold', 'runes motes'),
 'z3': ('u:z_pupils', 'Spell_Simple_Shoot', .45, -25, H, 1.35, 0, 'water', 'runes orbs'),
 'z4': ('u:z_scribes', 'Punch_Cross', .4, -30, H, 1.35, 0, 'rune', 'clock bolt'),
 'r1': ('u:bulls', 'Attack_Headbutt', .3, -45, 0, 0, 0, 'ice', 'rings'),
 'r2': ('u:yetis', 'Attack', .35, -25, 2.35, 3.0, 0, 'ice', 'snow'),
 'r3': ('u:r_thunder', 'Spell_Simple_Shoot', .45, -25, H, 1.4, 0, 'storm', 'bolt'),
 'r4': ('u:r_drums', 'Idle_Talking', .4, -15, H, 1.35, 0, 'dusk', 'rings'),
 'kwh2': ('u:axemen', 'Sword_Regular_B', .15, -20, 1.45, 1.3, 0, 'fire', 'rays embers'),
 'kwa2': ('w:!Sword_Golden', '', 0, 0, 0, 0, -42, 'blood', 'slash glint'),
 'kwb4': ('p:Shield_Wooden', '', 0, 18, 0, 0, 0, 'steel', 'impact'),
 'kwa3': ('u:blades', 'Sprint', .25, 60, 1.0, 1.95, -8, 'dusk', 'speed'),
 'kwa4': ('w:!Axe_Double', '', 0, 0, 0, 0, -38, 'blood', 'drops'),
 'kwb3': ('u:halberds', 'Sword_Regular_B', .42, -30, H, 1.6, 0, 'steel', 'slash slash2'),
 'ksh2': ('u:crossbows', 'OverhandThrow', .45, -30, H, 1.35, 0, 'storm', 'rain'),
 'ksa2': ('u:scouts', 'Punch_Cross', .4, -30, 1.45, 1.15, 0, 'dusk', 'target glint'),
 'ksb1': ('u:free_archers', 'Idle', .3, 150, 1.4, 1.2, 0, 'leaf', 'fan'),
 'ksb2': ('u:slingers', 'Idle_Talking', .4, -35, 1.42, 1.25, 0, 'dawn', 'speed arrow1'),
 'ksa3': ('u:eagles', 'Attack', .3, -35, 0, 0, 0, 'field', 'rays'),
 'ksb3': ('u:u_falcons', 'Crouch_Idle', .3, -30, 1.0, 1.3, 0, 'leaf', 'motes'),
 'kgh2': ('u:dawnguard', 'Idle_Shield', .3, -15, 1.35, 1.35, 0, 'gold', 'dome'),
 'kga1': ('u:bronze_guards', 'Idle', .3, -20, 0, 0, 0, 'fire', 'glow'),
 'kgb1': ('u:u_herbs', 'Spell_Simple_Shoot', .45, -20, H, 1.35, 0, 'leaf', 'glow motes'),
 'kgb4': ('u:treants', 'Idle', .3, -20, 0, 0, 0, 'leaf', 'motes rays'),
 'kga2': ('u:knights', 'Idle_Shield', .3, -20, 1.35, 1.3, 0, 'steel', 'impact'),
 'kgb3': ('u:y_sisters', 'Punch_Cross', .4, -25, H, 1.35, 0, 'gold', 'rays'),
 'kmh2': ('u:molfars', 'Spell_Simple_Shoot', .5, -25, H, 1.35, 0, 'water', 'rings orbs'),
 'kma2': ('u:stormers', 'Spell_Simple_Shoot', .5, -25, H, 1.4, 0, 'storm', 'bolt'),
 'kmb2': ('u:runists', 'Idle', .3, -20, 1.45, 1.2, 0, 'rune', 'dome'),
 'kma4': ('u:whisperers', 'Spell_Simple_Shoot', .5, -25, H, 1.4, 0, 'night', 'orbs'),
 'kma3': ('u:light_spirits', 'Spell_Simple_Shoot', .5, -30, H, 1.5, 0, 'night', 'beam'),
 'kmb4': ('u:weavers', 'Spell_Simple_Shoot', .3, -20, 1.45, 1.2, 0, 'rune', 'clock'),
 'kvh2': ('u:raiders', 'Canter', .3, 45, 1.55, 3.2, 0, 'field', 'speed dust'),
 'kva3': ('u:elder_wolves', 'Attack', .35, -35, 0, 0, 0, 'blood', 'claws'),
 'kvb3': ('u:lancers', 'Sword_Idle', .3, -20, 1.4, 1.5, 0, 'dawn', 'twins rays'),
 'kvh3': ('horse', 'Canter', .3, 55, 0, 0, 0, 'field', 'speed'),
 'kva4': ('u:werewolves', 'Attack', .3, -30, 1.8, 2.3, 0, 'night', 'moon'),
 # закляття
 'sp_fire': ('u:fire_elementals', 'Melee_Hook', .35, -25, 0, 0, 0, 'fire', 'orbfire embers'),
 'sp_heal': ('u:y_sisters', 'Spell_Simple_Shoot', .45, -20, H, 1.35, 0, 'gold', 'glow motes'),
 'sp_stone': ('u:bronze_guards', 'Idle', .3, 20, 0, 0, 0, 'steel', 'dome'),
 'sp_bolt': ('u:stormers', 'Spell_Simple_Shoot', .5, 30, 1.5, 1.1, 0, 'storm', 'bolt sparks'),
 'sp_frost': ('u:frost_walkers', 'Zombie_Idle', .3, -20, 1.3, 1.5, 0, 'ice', 'snow chain'),
 'sp_curse': ('u:night_hags', 'Spell_Simple_Shoot', .45, -25, H, 1.35, 0, 'poison', 'runes'),
 'sp_fury': ('u:berserks', 'Sword_Regular_B', .15, -20, 1.45, 1.2, 0, 'blood', 'claws embers'),
 'sp_wind': ('u:eagles', 'Idle', .3, 35, 0, 0, 0, 'dawn', 'speed'),
 'sp_wolfcall': ('u:beast_fang', 'Attack', .3, -40, 0, 0, 0, 'night', 'moon'),
 'sp_hop': ('u:phantoms', 'Idle', .3, -20, 1.3, 1.6, 0, 'rune', 'twins rings'),
 'sp_icewall': ('u:frost_guards', 'Idle_Shield', .3, -15, 1.3, 1.5, 0, 'ice', 'twins snow'),
 'kvb4': ('u:pet_pup', 'Idle', .3, -30, 0, 0, 0, 'dawn', 'rings rays'),
}
C = dict(field=((.16, .22, .30), (.95, .72, .38)), dusk=((.12, .07, .16), (.92, .45, .25)), steel=((.06, .09, .15), (.55, .70, .88)), blood=((.13, .01, .02), (.85, .16, .10)), storm=((.05, .07, .16), (.45, .60, 1.)),
 fire=((.16, .03, .01), (1., .52, .12)), gold=((.20, .10, .02), (1., .80, .35)), leaf=((.03, .10, .05), (.55, .85, .30)), water=((.02, .07, .17), (.25, .75, 1.)), rune=((.07, .04, .17), (.55, .50, 1.)), night=((.03, .03, .13), (.45, .42, .95)),
 dawn=((.14, .10, .24), (1., .70, .48)), poison=((.03, .09, .02), (.60, .95, .15)), ice=((.05, .12, .20), (.70, .93, 1.)))
yy, xx = np.mgrid[0:S, 0:S].astype(np.float32); U, V = (xx - S / 2) / (S / 2), (yy - S / 2) / (S / 2); rad, ang = np.hypot(U, V), np.arctan2(V, U)
ss = lambda a, b, x: (lambda t: t * t * (3 - 2 * t))(np.clip((x - a) / (b - a), 0, 1))
bl = lambda a, s: cv2.GaussianBlur(a.astype(np.float32), (0, 0), s)
def fbm(r, n=5, f=3, sx=1., sy=1.):
    o = np.zeros((S, S), np.float32); a = 1.
    for k in range(n): q = f * 2 ** k; o += a * cv2.resize(r.random((max(2, int(q * sy)) + 1, max(2, int(q * sx)) + 1), dtype=np.float32), (S, S), interpolation=cv2.INTER_CUBIC); a *= .55
    return (o - o.min()) / (o.max() - o.min())
def line(pts, w, blur=0.):
    m = np.zeros((S, S), np.uint8); cv2.polylines(m, [np.round(np.array(pts) * 16).astype(np.int32)], False, 255, max(1, int(w)), cv2.LINE_AA, 4); m = m.astype(np.float32) / 255; return bl(m, blur) if blur else m
def add(im, m, c, k=1.): im += m[..., None] * np.array(c, np.float32) * k
def ground(bg, r):
    lo, hi = (np.array(q, np.float32) for q in C[bg]); g = np.clip(1.15 - np.hypot(U * .95, V + .12), 0, 1)[..., None] ** 1.5; f = fbm(r)[..., None]; im = lo * (.7 + .9 * f) + hi * g * (.45 + .75 * f)
    if bg in ('field', 'dawn', 'dusk'):
        h = .38 + .10 * np.sin(U * 3 + 1) + .05 * np.sin(U * 9); m = ss(-.02, .02, V - h)[..., None]; im = im * (1 - m) + (lo * 1.2 + np.array([.10, .13, .04], np.float32)) * (.5 + f) * m; h2 = .22 + .12 * np.sin(U * 2.2 - 1.2) + .04 * np.sin(U * 13); m2 = ss(-.02, .02, V - h2)[..., None] * (1 - m); im = im * (1 - m2 * .5) + lo * 1.4 * m2 * .5
    if bg in ('fire', 'blood'): fl = fbm(r, 5, 4, 2.2, .7) * ss(-1.1, 1.0, V); add(im, ss(.38, .75, fl), hi * np.array([1, .7, .5]), .75)
    if bg == 'storm' or bg == 'night': cl = ss(.45, .8, fbm(r, 5, 3, .7, 2.)); im = im * (1 - .45 * cl[..., None]) + hi * .22 * cl[..., None]
    if bg == 'rune':
        for q in (.62, .78): add(im, np.exp(-((rad - q) / .012) ** 2), hi, .7)
    if bg == 'leaf': lv = ss(.55, .7, fbm(r, 4, 9)) * ss(.35, 1., rad); im = im * (1 - .6 * lv[..., None]) + np.array([.10, .24, .06], np.float32) * lv[..., None]
    if bg == 'steel': add(im, ss(.6, .9, fbm(r, 3, 5, .3, 5)), hi, .25)
    if bg == 'ice':
        for a in r.uniform(0, 6.28, 9): p = np.abs(U * math.sin(a) - V * math.cos(a) + r.uniform(-.7, .7)); add(im, np.exp(-(p / .008) ** 2) * ss(.2, .9, rad), hi, .5)
    return im
def fx(im, e, hi, r, back):
    W = np.array([1, .97, .9], np.float32); c = lambda x, y: (S / 2 + x * S / 2, S / 2 + y * S / 2)
    if back:
        if e == 'rays': add(im, (np.abs(np.sin(ang * 9 + 1.3)) ** 3) * np.clip(1.1 - rad, 0, 1) * ss(.1, .5, rad), hi, .75)
        if e in ('glow', 'dome'): add(im, np.exp(-(rad / .55) ** 2), hi, .8)
        if e == 'phoenix':
            for s in (-1, 1): p = np.hypot((U * s - .42) / .62, (V + .15 + .5 * (U * s) ** 2) / .5); add(im, ss(1.05, .5, p) * (.5 + .5 * np.abs(np.sin(U * 24 + V * 9))), (1., .5, .12), .9)
        if e == 'moon': m = ss(.44, .41, np.hypot(U - .3, V + .42)); im[:] = im * (1 - m[..., None]) + np.array([.92, .90, .78], np.float32) * (.75 + .3 * fbm(r, 4, 5))[..., None] * m[..., None]; add(im, np.exp(-(np.hypot(U - .3, V + .42) / .6) ** 2), (.5, .5, .8), .5)
        if e == 'clock':
            add(im, np.exp(-((rad - .74) / .022) ** 2), hi, 1.)
            for k in range(12): a = k * math.pi / 6; add(im, line([c(.62 * math.cos(a), .62 * math.sin(a)), c(.72 * math.cos(a), .72 * math.sin(a))], 5, 1), hi, 1.1)
            add(im, line([c(0, 0), c(.05, -.6)], 6, 1) + line([c(0, 0), c(.42, .1)], 6, 1), W, .7)
        if e == 'fan':
            for a in np.linspace(-1.9, -1.2, 7): p, q = c(.1 * math.cos(a), .4 + .1 * math.sin(a)), c(1.25 * math.cos(a), .4 + 1.25 * math.sin(a)); add(im, line([p, q], 4), (.75, .55, .35), 1.); add(im, line([c(1.0 * math.cos(a), .4 + 1.0 * math.sin(a)), q], 13), hi * .9, .8)
        if e == 'spin':
            for k, q in enumerate((.46, .62, .78)): add(im, np.exp(-((rad - q) / .035) ** 2) * (.5 + .5 * np.cos(ang + k * 2.)) ** 2, W * hi, 1.3)
        if e == 'eyes': pass
        return
    if e == 'speed':
        for _ in range(16): y = r.uniform(-.85, .85); x = r.uniform(-1, .1); add(im, line([c(x, y), c(x + r.uniform(.4, .9), y - .05)], r.integers(1, 4), 1), W, r.uniform(.15, .5))
    if e == 'dust': d = fbm(r, 5, 4) * ss(.35, .95, V); im[:] = im * (1 - .7 * d[..., None]) + np.array([.72, .58, .40], np.float32) * .7 * d[..., None]
    if e in ('slash', 'slash2'):
        s = 1 if e == 'slash' else -1; q = np.hypot(U * s + .55, V - .75); w = np.exp(-((q - 1.16) / .035) ** 2) * ss(-1.0, .1, -V + U * s * .3) * ss(1.1, .5, rad); add(im, w, W, 1.2); add(im, bl(w, 9), hi, 1.3)
    if e in ('arrows', 'arrow1', 'rain'):
        n = dict(arrows=3, arrow1=1, rain=9)[e]
        for k in range(n):
            if e == 'rain': x, y, a = r.uniform(-.9, .7), r.uniform(-.9, .5), 1.15
            else: x, y, a = -.75, (-.25 + .3 * (k - 1)) if n > 1 else .72, -.18 if n > 1 else -.78
            L = .5 if e == 'rain' else 1.25; p, q = (x, y), (x + L * math.cos(a), y + L * math.sin(a)); add(im, line([c(*p), c(*q)], 14, 6), hi, .7); m = line([c(*p), c(*q)], 9, 1); im[:] = im * (1 - .8 * m[..., None]); m = line([c(*p), c(*q)], 5); im[:] = im * (1 - m[..., None]) + np.array([1., .86, .58], np.float32) * m[..., None]
            for t in (-1, 1): m = line([c(q[0] - .13 * math.cos(a + t * .5), q[1] - .13 * math.sin(a + t * .5)), c(*q)], 6); im[:] = im * (1 - m[..., None]) + np.array([.95, .97, 1.], np.float32) * m[..., None]
            for t in (-1, 1): add(im, line([c(p[0] - .06 * math.cos(a + t * .7), p[1] - .06 * math.sin(a + t * .7)), c(p[0] + .06 * math.cos(a), p[1] + .06 * math.sin(a))], 5), hi, .9)
    if e in ('bolt',):
        for k in range(2):
            x, y = r.uniform(-.2, .7), -1.; P = [c(x, y)]
            while y < .75: y += r.uniform(.12, .22); x += r.uniform(-.2, .16); P.append(c(x, y))
            add(im, line(P, 16, 9), (.35, .55, 1.), 1.2); add(im, line(P, 5 - 2 * k, .8), (1, 1, 1), 1.2)
    if e in ('embers', 'motes', 'sparks', 'stars', 'snow', 'bubbles', 'dustm'):
        n = dict(embers=40, motes=26, sparks=34, stars=16, snow=60, bubbles=22)[e]; col = dict(snow=(.95, 1, 1), bubbles=(.6, .9, 1.)).get(e, hi)
        for _ in range(n):
            x, y, q = r.uniform(-.95, .95), r.uniform(-.95, .95), r.uniform(.008, .03); d = np.hypot(U - x, V - y)
            if e == 'bubbles': add(im, np.exp(-((d - q * 1.8) / .007) ** 2), col, .9)
            elif e == 'stars': add(im, np.exp(-(np.abs((U - x) * (V - y)) / .00025)) * np.exp(-(d / (q * 4)) ** 2), W, 1.2)
            else: add(im, np.exp(-(d / q) ** 2), col, r.uniform(.6, 1.6)); 
    if e == 'glint': d = np.abs((U - .42) * (V + .45)); add(im, np.exp(-d / .0012) * np.exp(-(np.hypot(U - .42, V + .45) / .28) ** 2), W, 1.6)
    if e == 'target':
        for q in (.30, .52): add(im, np.exp(-((np.hypot(U - .1, V + .05) - q) / .016) ** 2), (1., .35, .2), 1.1)
        for a in range(4): q = a * math.pi / 2; add(im, line([c(.1 + .42 * math.cos(q), -.05 + .42 * math.sin(q)), c(.1 + .66 * math.cos(q), -.05 + .66 * math.sin(q))], 5, .8), (1., .4, .25), 1.1)
    if e == 'rings':
        for k, q in enumerate((.45, .64, .84)): add(im, np.exp(-((np.hypot(U, V + .05) - q) / .014) ** 2), hi, 1.0 - .22 * k)
    if e in ('orbs', 'orbfire'):
        for x, y, q in ((.55, -.5, .13), (-.62, -.35, .1), (.68, .2, .08)) if e == 'orbs' else ((.42, -.12, .24),): d = np.hypot(U - x, V - y); add(im, np.exp(-(d / (q * 1.9)) ** 2), hi, .9); add(im, ss(q, q * .4, d), W, 1.)
    if e == 'runes':
        for k in range(9):
            a = k * math.tau / 9 - 1.57; x, y = .74 * math.cos(a), .74 * math.sin(a); P = [c(x + r.uniform(-.07, .07), y + (j - 1.5) * .055) for j in range(4)]; add(im, line(P, 9, 4), hi, 1.); add(im, line(P, 4, .6), W, .9); add(im, line([P[0], P[2]], 3, .6), W, .7)
    if e == 'chain':
        for k in range(14): a = k * math.tau / 14; d = np.hypot((U - .76 * math.cos(a)) * 1., (V - .76 * math.sin(a))); add(im, np.exp(-((d - .085) / .018) ** 2), hi * 1.1, 1.)
    if e == 'drops':
        col = np.array((.75, .02, .03) if hi[1] < .5 else (.45, .95, .1), np.float32)
        for x, y, q in ((-.6, .3, .12), (.62, .1, .09), (.45, .62, .13), (-.35, .72, .08)): d = np.hypot(U - x, (V - y) + .0) + np.clip(y - V, 0, 1) * .55 * (1 - np.clip(np.abs(U - x) / q, 0, 1)) * -1; m = ss(q, q * .8, d)[..., None]; im[:] = im * (1 - m) + col * (.55 + .9 * np.clip(.5 - (V - y) / q * .5, 0, 1))[..., None] * m; add(im, np.exp(-(np.hypot(U - x + q * .3, V - y + q * .3) / (q * .22)) ** 2), (1, 1, 1), .8)
    if e == 'claws':
        for k in range(3): P = [c(-.55 + .34 * k + .12 * t - .1 * math.sin(t * 3), -.85 + 1.6 * t) for t in np.linspace(0, 1, 14)]; w = line(P, 9, 1); add(im, bl(w, 8), hi, 1.2); im[:] = im * (1 - w[..., None]) + np.array([1., .86, .7], np.float32) * w[..., None]
    if e == 'impact':
        x, y = .45, -.3; a = np.arctan2(V - y, U - x); d = np.hypot(U - x, V - y); st = np.exp(-d / (.10 + .16 * np.abs(np.sin(a * 5 + 1)) ** 3)); add(im, st, W, 1.6); add(im, bl(st, 10), hi, 1.)
    if e == 'crown':
        P = np.array([c(-.3, -.52), c(-.36, -.86), c(-.16, -.68), c(0, -.93), c(.16, -.68), c(.36, -.86), c(.3, -.52)]); m = np.zeros((S, S), np.uint8); cv2.fillPoly(m, [np.round(P * 16).astype(np.int32)], 255, cv2.LINE_AA, 4); m = m.astype(np.float32) / 255; add(im, bl(m, 12), (1., .7, .25), .8); im[:] = im * (1 - m[..., None]) + np.array([1., .78, .28], np.float32) * (1.25 - .7 * ss(-.95, -.5, V))[..., None] * m[..., None]
    if e == 'dome': q = np.hypot(U, V - .1); add(im, ss(.62, .82, q) * ss(.86, .82, q), hi, .9); add(im, np.exp(-((q - .84) / .012) ** 2), W, .8)
    if e == 'beam': d = np.abs(V + .28 + U * .22) * ss(-.3, .1, U); m = np.exp(-(d / .05) ** 2) * ss(-.05, .15, U); add(im, bl(m, 8), hi, 1.5); add(im, m, W, 1.)
    if e == 'coins':
        for x, y in ((-.62, .55), (-.4, .74), (.55, .66), (.7, .45), (.12, .8), (-.75, .8)): m = ss(1.02, .95, np.hypot((U - x) / .15, (V - y) / .11))[..., None]; g = np.hypot((U - x) / .15, (V - y) / .11); im[:] = im * (1 - m) + (np.array([1., .74, .22], np.float32) * (.7 + .5 * ss(.6, .8, g) - .3 * ((V - y) / .11))[..., None]) * m
def frame(im):
    q = np.maximum(np.abs(U), np.abs(V)); k = .16; dx, dy = np.maximum(np.abs(U) - (1 - k), 0), np.maximum(np.abs(V) - (1 - k), 0); d = np.where((dx > 0) & (dy > 0), 1 - k + np.hypot(dx, dy), q); im *= (1 - .75 * ss(.62, .95, rad * .8 + d * .25))[..., None]; w = .085; t = (d - (1 - w)) / w; band = (t > 0)
    h = np.sin(np.clip(t, 0, 1) * math.pi); gy, gx = np.gradient(bl(h * band, 1.)); lit = np.clip(.55 - (gx * .6 + gy) * 9, .1, 1.7); gold = np.array([.93, .68, .28], np.float32) * lit[..., None] * (.85 + .15 * np.sin(ang * 40))[..., None]; m = ss(-.12, 0, t)[..., None]; im = im * (1 - m * (t > 0)[..., None]) + gold * m * (t > 0)[..., None]; im *= (1 - .7 * np.exp(-((t + .08) / .16) ** 2) * (t < 0))[..., None]; a = ss(1.0, .985, d); return im, a
def paint(i):
    src, _, _, _, _, _, _, bg, fxs = D[i]; r = np.random.default_rng(sum(map(ord, i)) * 7); hi = np.array(C[bg][1], np.float32); f = fxs.split(); im = ground(bg, r)
    for e in f: fx(im, e, hi, r, True)
    q = cv2.imread(SNAP + i + '.png', -1).astype(np.float32) / 255; q = cv2.resize(q, (S, S), interpolation=cv2.INTER_AREA); al = q[..., 3]; c = q[..., 2::-1] / np.maximum(al, .02)[..., None]
    # мазки: гладкі площини, чіткі межі, яскравіші кольори
    c = np.clip(c, 0, 1); c = cv2.edgePreservingFilter((c * 255).astype(np.uint8), flags=1, sigma_s=9, sigma_r=.22).astype(np.float32) / 255; l = c.mean(-1, keepdims=True); c = np.clip(l + (c - l) * 1.35, 0, 1); p = np.percentile(l[al > .5], 95) if (al > .5).any() else 1; c = np.clip(c / max(p, .42) * .92, 0, 1.15); c = c + (c - bl(c, 6)) * .45; c = np.clip(c, 0, 1.2)
    if 'tint' in f: g = c.mean(-1, keepdims=True); c = g * (hi * 1.1 + .12) + g ** 4 * .5
    n = bl(al, 7); gy, gx = np.gradient(n); rim = np.clip((gy * .8 - gx * .6) * 26, 0, 1) * al; c = c * (1 - .28 * ss(.0, 1., V * .6 + .3))[..., None] + hi * rim[..., None] * .9
    def put(im, al, c, k=1.): im *= (1 - .65 * np.clip(bl(np.roll(al, (10, 8), (0, 1)), 9), 0, 1) * k)[..., None]; add(im, np.clip(bl(al, 14) - al, 0, 1), hi, .55 * k); a = al[..., None] * 1.; im[:] = im * (1 - a) + c * a
    if 'twins' in f:
        for s, k in ((-1, .55), (1, .55)):
            M = np.float32([[.86, 0, S * (.07 + s * .27)], [0, .86, S * .09]]); a2, c2 = cv2.warpAffine(al, M, (S, S)), cv2.warpAffine(c, M, (S, S)); put(im, a2, c2 * k + np.array(C[bg][0], np.float32) * .35 + hi * .06, .5)
    put(im, al, c)
    for e in f: fx(im, e, hi, r, False)
    im = np.clip(im, 0, None); im = im / (1 + np.maximum(im - .8, 0) * .6); im = np.clip((im - .5) * 1.10 + .5, 0, 1); im, a = frame(im); o = np.dstack([np.clip(im[..., ::-1], 0, 1), a]); o = cv2.resize(o, (R, R), interpolation=cv2.INTER_AREA); cv2.imwrite(OUT + i + '.png', (np.clip(o, 0, 1) * 255).astype(np.uint8))
if __name__ == '__main__':
    os.makedirs(OUT, exist_ok=True)
    if sys.argv[1] == 'list': json.dump([[k, *v[:7]] for k, v in D.items()], open('/tmp/snaps.json', 'w')); print(len(D))
    else:
        w = sys.argv[2:] or list(D)
        for i in w: paint(i)
        n = 12; o = np.full(((len(w) + n - 1) // n * 166, n * 166, 3), 28, np.uint8)
        for k, i in enumerate(w): q = cv2.imread(OUT + i + '.png', -1); a = q[..., 3:] / 255.; y, x = k // n * 166, k % n * 166; o[y:y + R, x:x + R] = (q[..., :3] * a + 28 * (1 - a)).astype(np.uint8)
        cv2.imwrite('/tmp/skills.jpg', o)
