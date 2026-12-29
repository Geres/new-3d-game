"""Виліплені речі рас: кістяк, роги, крила, зброя, щити, вбрання, велетні. Усе власна робота, без чужих сіток.
python3 art/gear.py [назва…]  → game/assets/races/<назва>.glb"""
import sys, os, json, struct, time
from sdf import *

HERE = os.path.dirname(os.path.abspath(__file__)); OUT = os.path.join(HERE, '../game/assets/races/')
# барви лінійні; четверте число: метал, лак, світло
STEEL, IRON, GOLD, BRONZE, SILVER = (.34, .36, .40, METAL), (.075, .073, .08, METAL), (.70, .40, .09, METAL), (.40, .19, .07, METAL), (.62, .66, .70, METAL)
BONE, HORN, WOOD, LEATHER, FUR = (.60, .50, .34), (.10, .075, .055, GLOSS), (.17, .085, .038), (.105, .048, .022), (.13, .08, .045)
RED, FIRE, ICE, LILAC, LEAFG = (.36, .025, .02), (1., .26, .03, GLOW), (.25, .7, 1., GLOW), (.62, .18, 1., GLOW), (.30, 1., .42, GLOW)
SUN = (1., .62, .16, GLOW)
V = lambda *a: np.array(a, float)
G = {}
def gear(f): G[f.__name__.rstrip('_')] = f; return f


def glb(path, parts):
    """parts: [(назва, сітка)] без кісток."""
    buf = bytearray(); BV, AC, ME, NO = [], [], [], []
    def view(b, t):
        while len(buf) % 4: buf.append(0)
        BV.append(dict(buffer=0, byteOffset=len(buf), byteLength=len(b), target=t)); buf.extend(b); return len(BV) - 1
    for name, m in parts:
        v = m['v'].astype(np.float32); i = len(AC)
        AC.append(dict(bufferView=view(v.tobytes(), 34962), componentType=5126, count=len(v), type='VEC3', min=v.min(0).tolist(), max=v.max(0).tolist()))
        AC.append(dict(bufferView=view(m['n'].astype(np.float32).tobytes(), 34962), componentType=5126, count=len(v), type='VEC3'))
        AC.append(dict(bufferView=view((np.clip(m['c'], 0, 1) * 255 + .5).astype(np.uint8).tobytes(), 34962), componentType=5121, normalized=True, count=len(v), type='VEC4'))
        AC.append(dict(bufferView=view(m['f'].astype(np.uint32).reshape(-1).tobytes(), 34963), componentType=5125, count=m['f'].size, type='SCALAR'))
        ME.append(dict(name=name, primitives=[dict(attributes=dict(POSITION=i, NORMAL=i + 1, COLOR_0=i + 2), indices=i + 3, material=0)])); NO.append(dict(name=name, mesh=len(ME) - 1))
        if 'uv' in m:   # хода багатоногих: черга ноги й наскільки точка їй належить
            AC.append(dict(bufferView=view(m['uv'].astype(np.float32).tobytes(), 34962), componentType=5126, count=len(v), type='VEC2')); ME[-1]['primitives'][0]['attributes']['TEXCOORD_0'] = len(AC) - 1
    js = json.dumps(dict(asset=dict(version='2.0', generator='art/gear.py'), scene=0, scenes=[dict(nodes=list(range(len(NO))))], nodes=NO, meshes=ME, accessors=AC, bufferViews=BV, buffers=[dict(byteLength=len(buf))], materials=[dict(name='Clay', pbrMetallicRoughness=dict(metallicFactor=0))])).encode(); js += b' ' * (-len(js) % 4)
    while len(buf) % 4: buf.append(0)
    with open(path, 'wb') as f: f.write(struct.pack('<4sII', b'glTF', 2, 28 + len(js) + len(buf)) + struct.pack('<I4s', len(js), b'JSON') + js + struct.pack('<I4s', len(buf), b'BIN\0') + bytes(buf))
def twin(m): return join(m, move(m, s=(-1, 1, 1)))


# =============== КІСТЯК ===============
def skull(c=BONE):
    """Череп навколо суглоба голови; повертає (череп, щелепа)."""
    dark = (.035, .025, .02); S = lambda p: .62 + .38 * noise(p, 30)
    top = [add(ell((0, .112, -.012), (.074, .082, .094)), c, 0, S), add(ell((0, .070, .035), (.058, .045, .058)), c, .03, S), add(mx(ell((.034, .096, .068), (.026, .012, .014))), c, .012, S),
           add(mx(ell((.050, .058, .046), (.016, .011, .024))), c, .014, S), add(ell((0, .034, .058), (.030, .024, .032)), c, .02, S), add(ell((0, .070, .083), (.009, .020, .012)), c, .01, S),
           sub(mx(ell((.030, .076, .084), (.0185, .0165, .028))), .006, dark), sub(ell((0, .048, .098), (.0095, .015, .022)), .004, dark), sub(mx(ell((.070, .060, .020), (.012, .026, .026))), .01, (.25, .19, .12)), sub(ell((0, .015, .0), (.035, .03, .04)), .01, dark)]
    for i in range(5): top.append(add(mx(cap((.0045 + i * .0062, .016, .086 - i * i * .0016), (.0045 + i * .0062, .004, .085 - i * i * .0016), .0037, .0028)), (.66, .60, .46), .001))
    up = mesh(top, (-.1, -.01, -.13), (.1, .21, .13), .0032, 5200, .03)
    jaw = [add(mx(curve([(0, -.030, .082), (.028, -.024, .066), (.046, .002, .018), (.050, .040, .004)], [.013, .012, .010, .008])), c, .0, S)]
    for i in range(4): jaw.append(add(mx(cap((.005 + i * .0066, -.020, .083 - i * i * .002), (.005 + i * .0066, -.006, .084 - i * i * .002), .0036, .0028)), (.66, .60, .46), .001))
    return up, mesh(jaw, (-.07, -.05, -.02), (.07, .06, .11), .0032, 1700, .02)
def longbone(a, b, r, c=BONE, ends=1.9):
    a, b = V(*a), V(*b); u = (b - a) / np.linalg.norm(b - a); s = np.cross(u, (0, 0, 1)); s = s / np.linalg.norm(s) if np.linalg.norm(s) > .1 else V(1, 0, 0); a, b = a + u * r * .9, b - u * r * .9; S = lambda p: .6 + .4 * noise(p, 25)
    return [add(curve([a, a + (b - a) * .2, (a + b) / 2, b - (b - a) * .2, b], [r * 1.25, r * .8, r * .72, r * .8, r * 1.2]), c, 0, S)] + [add(sph(q + s * k * r * .8, r * ends * .52), c, r * .5, S) for q in (a, b) for k in (-1, 1)]


@gear
def bones():
    """Повний кістяк на людських кістках: кожна частина тримається однієї кістки."""
    from folk import Src, rests, write_glb
    s = Src('Male_Peasant'); R, J = rests(s); P = {n: R[n][:3, 3] for n in J}; parts = []; S = lambda p: .6 + .4 * noise(p, 25)
    def put(name, bone, m): parts.append((name, bone, m))
    up, jaw = skull(); put('Skull', 'Head', move(up, P['Head'])); put('Skull_Jaw', 'Head', move(jaw, P['Head']))
    # хребет і ребра
    sp = [('spine_03', 1.50, 1.24), ('spine_02', 1.24, 1.14), ('spine_01', 1.14, 1.02)]
    for b, y0, y1 in sp:
        L = []; y = y0
        while y > y1: L += [add(ell((0, y, -.052 + .02 * np.sin((y - 1.0) * 5)), (.021, .013, .019)), BONE, .002, S), add(cap((0, y, -.066), (0, y - .012, -.098), .008, .005), BONE, .004, S), add(mx(cap((.01, y, -.06), (.036, y + .003, -.066), .006, .004)), BONE, .004, S)]; y -= .030
        if b == 'spine_03':
            for i in range(9):
                t = i / 8; y = 1.485 - t * .235; w = .085 + .062 * np.sin(np.pi * (.22 + .62 * t)); d = .075 + .055 * np.sin(np.pi * (.2 + .6 * t)); f = 1 - .28 * max(0, t - .72) / .28
                pts = [(.012, y, -.058), (w * .75, y + .010, -.062 - d * .25), (w, y - .012, -.005), (w * .82, y - .040, d * .72), (.018 + .035 * t, y - .052 - .02 * t, (d + .012) * f)]
                if i > 6: pts = pts[:4]
                L.append(add(mx(curve(pts, [.0075, .0078, .0078, .007, .006])), BONE, .002, S))
            L += [add(box((0, 1.385, .098), (.017, .085, .007), rot(x=-9), .006), BONE, .006, S), add(mx(curve([(.012, 1.475, .066), (.085, 1.498, .045), (.178, 1.482, -.045)], [.009, .0075, .009])), BONE, .004, S),
                  add(mx(ell((.098, 1.40, -.112), (.048, .068, .009), rot(y=18))), BONE, .004, S), add(mx(cap((.07, 1.44, -.118), (.175, 1.475, -.075), .008, .011)), BONE, .006, S)]
        put('Spine', b, mesh(L, (-.21, y1 - .03, -.16), (.21, y0 + .06, .16), .0052 if b == 'spine_03' else .0046, 9000 if b == 'spine_03' else 1500, .04))
    put('Spine', 'neck_01', mesh([add(ell((0, y, -.045 + (y - 1.5) * .2), (.019, .011, .018)), BONE, .003, S) for y in np.arange(1.505, 1.605, .026)] + [add(cap((0, y, -.05), (0, y - .008, -.078), .006, .004), BONE, .004, S) for y in np.arange(1.505, 1.605, .026)], (-.05, 1.48, -.1), (.05, 1.63, .0), .0042, 1100, .03))
    # таз
    pel = [add(mx(ell((.078, 1.005, -.045), (.055, .062, .020), rot(y=-28, z=-18))), BONE, 0, S), add(mx(curve([(.045, .97, -.055), (.075, .935, -.03), (.055, .895, .0), (.012, .915, .035)], [.017, .018, .014, .012])), BONE, .015, S), add(ell((0, .985, -.085), (.040, .055, .020)), BONE, .015, S), sub(mx(sph((.088, .952, -.03), .021)), .006, (.2, .15, .1)), add(ell((0, .915, .032), (.018, .012, .010)), BONE, .01, S)]
    put('Pelvis', 'pelvis', mesh(pel, (-.17, .86, -.14), (.17, 1.09, .07), .0048, 2600, .04))
    for q, g in (('l', 1), ('r', -1)):
        def b(a, z, r, bone, name, c=2): put(name, bone, mesh(longbone(P[a], P[z], r), np.minimum(P[a], P[z]) - .045, np.maximum(P[a], P[z]) + .045, .0045, 900, .03))
        b(f'upperarm_{q}', f'lowerarm_{q}', .0165, f'upperarm_{q}', 'Arms'); b(f'thigh_{q}', f'calf_{q}', .021, f'thigh_{q}', 'Legs')
        # передпліччя й гомілка мають по дві кістки
        for a, z, r, off, bone, nm in ((f'lowerarm_{q}', f'hand_{q}', .0115, V(0, 0, .014), f'lowerarm_{q}', 'Arms'), (f'calf_{q}', f'foot_{q}', .0165, V(.0, 0, .012), f'calf_{q}', 'Legs')):
            L = longbone(P[a] + off, P[z] + off, r) + longbone(P[a] - off * 1.1, P[z] - off * 1.1, r * .72); put(nm, bone, mesh(L, np.minimum(P[a], P[z]) - .05, np.maximum(P[a], P[z]) + .05, .0042, 1200, .03))
        h = P[f'hand_{q}']; put('Hands', f'hand_{q}', mesh([add(ell(h + V(g * .022, 0, .0), (.022, .012, .026)), BONE, 0, S)] + [add(cap(h + V(g * .030, 0, z * .6), P[f'{f}_01_{q}'], .0068, .0072), BONE, .003, S) for f, z in (('index', .02), ('middle', .006), ('ring', -.008), ('pinky', -.02))], h - .07 - V(.08, 0, 0), h + .07 + V(.08, 0, 0), .0036, 900, .02))
        for f in ('index', 'middle', 'ring', 'pinky', 'thumb'):
            for i in (1, 2, 3):
                a = P[f'{f}_0{i}_{q}']; n = f'{f}_0{i + 1}_{q}' if i < 3 else f'{f}_04_leaf_{q}'; z = R[n][:3, 3]; u = (z - a); put('Hands', f'{f}_0{i}_{q}', mesh([add(cap(a, a + u * .92, .0072 - i * .0006, .0058 - i * .0009), BONE, 0, S), add(sph(a, .0082 - i * .0007), BONE, .003, S)], np.minimum(a, z) - .014, np.maximum(a, z) + .014, .0034, 130, .01))
        f = P[f'foot_{q}']; x = f[0]; put('Feet', f'foot_{q}', mesh([add(ell((x, .045, -.115), (.020, .024, .032)), BONE, 0, S), add(ell((x, .078, -.075), (.022, .020, .030)), BONE, .012, S), add(ell((x, .055, -.03), (.026, .016, .04)), BONE, .012, S)] + [add(cap((x + d * .5, .048, -.02), (x + d, .018, .055), .0085, .0095), BONE, .005, S) for d in (-.026, -.009, .009, .026)], (x - .06, -.005, -.16), (x + .06, .11, .08), .0042, 1500, .03))
        put('Feet', f'ball_{q}', mesh([add(cap((x + d, .016, .066), (x + d * 1.15, .009, .066 + l), .0085, .006), BONE, .002, S) for d, l in ((-.026 * g * -1, .045), (-.009, .06), (.009, .058), (.026 * g * -1 * -1, .05))], (x - .05, -.004, .045), (x + .05, .035, .14), .0036, 420, .015))
    ms = {}
    for name, bone, m in parts:
        n = len(m['v']); ms.setdefault(name, []).append(dict(pos=m['v'], nrm=m['n'], col=m['c'], uv=np.zeros((n, 2)), j=np.tile([J.index(bone), 0, 0, 0], (n, 1)), w=np.tile([1., 0, 0, 0], (n, 1)), tri=m['f']))
    out = []
    for name, l in ms.items():
        o = 0; d = {k: np.concatenate([q[k] for q in l]) for k in ('pos', 'nrm', 'col', 'uv', 'j', 'w')}; t = []
        for q in l: t.append(q['tri'] + o); o += len(q['pos'])
        out.append((name, [dict(d, tri=np.concatenate(t), mat='Clay')]))
    write_glb(OUT + 'bones.glb', s, out, [dict(name='Clay', pbrMetallicRoughness=dict(metallicFactor=0))], []); print('bones', sum(len(l[0]['tri']) for _, l in out))
    return None


# =============== РОГИ, ВІНЦІ, КАПЕЛЮХИ (від суглоба голови) ===============
def horn(pts, r, c=HORN, rings=26, step=.005, tri=1500, pad=.05, tip=None):
    P = np.array(pts, float); f = curve(P, r); q, _ = bez(P, r, 40); L = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(q, axis=0), axis=1))])
    def along(p):
        i = np.argmin(((p[:, None] - q[None]) ** 2).sum(2), axis=1); return L[i] / L[-1]
    g = lambda p: f(p) + .0018 * (1 - along(p)) ** .7 * np.sin(along(p) * rings * 2 * np.pi)
    sh = lambda p: (.55 + .45 * (.5 + .5 * np.sin(along(p) * rings * 2 * np.pi)))[:, None] * (np.array([1, 1, 1.]) + (along(p) ** 2)[:, None] * (np.array(tip or (1.6, 1.5, 1.4)) - 1))
    return mesh([add(g, c, 0, sh)], P.min(0) - pad, P.max(0) + pad, step, tri, .04)
@gear
def horns_ram(): return twin(horn([(.05, .15, .01), (.115, .20, -.045), (.150, .135, -.11), (.150, .045, -.07), (.165, .035, .01), (.195, .075, .045)], [.030, .029, .025, .019, .012, .003], (.24, .18, .11, GLOSS), 34))
@gear
def horns_up(): return twin(horn([(.045, .165, .035), (.085, .235, .01), (.105, .315, -.015), (.090, .40, .0)], [.021, .018, .012, .002], rings=22))
@gear
def horns_big(): return twin(horn([(.045, .150, .03), (.125, .215, .0), (.185, .325, -.055), (.165, .455, -.035), (.12, .53, .02)], [.032, .030, .023, .013, .002], rings=30))
@gear
def horns_bull(): return twin(horn([(.05, .145, .0), (.135, .150, .0), (.205, .195, .035), (.225, .275, .075)], [.030, .028, .020, .003], (.42, .34, .23, GLOSS), 18, tip=(.25, .22, .2)))
@gear
def horns_imp(): return twin(horn([(.036, .172, .045), (.055, .215, .05), (.060, .255, .035)], [.0145, .011, .002], rings=12, step=.0032, tri=500, pad=.03))
def antler(sc=1., c=(.32, .24, .15)):
    L = [add(curve([(.035, .165, .01), (.095, .235, -.03), (.135, .345, -.05), (.115, .47, -.03), (.14, .58, .01)], [.0135, .012, .010, .008, .002]), c, 0, lambda p: .65 + .5 * noise(p, 40))]
    for a, z, t in (((.095, .235, -.03), (.115, .285, .06), (.10, .335, .10)), ((.133, .335, -.05), (.20, .39, -.02), (.225, .46, .01)), ((.118, .45, -.03), (.06, .52, .01), (.05, .575, .04)), ((.122, .49, -.02), (.185, .545, -.03), (.20, .62, -.02))): L.append(add(curve([a, z, t], [.0085, .0065, .0018]), c, .008, lambda p: .65 + .5 * noise(p, 40)))
    return L
@gear
def antlers(): return twin(mesh(antler(), (0, .13, -.12), (.27, .66, .16), .0046, 2600, .03))
@gear
def antlers_leaf():
    r = np.random.default_rng(3); L = antler(c=(.42, .38, .30)); P = [(.12, .30, .09), (.10, .335, .10), (.225, .46, .01), (.21, .43, -.0), (.05, .575, .04), (.06, .53, .015), (.20, .62, -.02), (.19, .57, -.03), (.14, .58, .01), (.13, .53, -.01), (.17, .37, -.03), (.115, .285, .05)]
    for q in P:
        for _ in range(4): L.append(add(ell(V(*q) + r.normal(0, .017, 3), (.017, .0045, .010), rot(*r.uniform(0, 360, 3))), (.10 + r.uniform(0, .08), .34 + r.uniform(0, .16), .16), .002))
    return twin(mesh(L, (0, .13, -.13), (.29, .70, .17), .0042, 5200, .03))
def crownbase(r=.092, y=.150, h=.030, c=GOLD): return both(shell(lambda p: np.hypot(p[:, 0], (p[:, 2] - .008) / 1.24) - r, .0042), box((0, y, 0), (.2, h / 2, .2)))
@gear
def crown_king():
    L = [add(crownbase(.100, .150, .036), GOLD)]
    for i in range(9):
        a = i / 9 * 2 * np.pi; x, z = np.sin(a) * .101, np.cos(a) * .125 + .008; h = .052 if i % 2 else .075
        L += [add(cap((x, .16, z), (x * 1.10, .165 + h, z * 1.08), .0125, .0035), GOLD, .008), add(sph((x * 1.10, .168 + h, z * 1.08), .0085), GOLD, .003), add(sph((x * 1.045, .152, z * 1.04), .0085), RED + (GLOSS,) if i % 2 else (.05, .2, .5, GLOSS), .0015)]
    return mesh(L, (-.14, .12, -.15), (.14, .27, .17), .0034, 6000, .02)
@gear
def crown_dwarf():
    L = [add(crownbase(.106, .150, .050), GOLD), add(crownbase(.108, .134, .012), BRONZE, .002), add(crownbase(.108, .168, .010), BRONZE, .002)]
    for i in range(7):
        a = i / 7 * 2 * np.pi; x, z = np.sin(a), np.cos(a); R = rot(y=np.degrees(a)); c = (x * .108, .205, z * .134 + .008); L += [add(box(c, (.021, .044, .008), R, .003), GOLD, .003), add(box((x * .108, .252, z * .134 + .008), (.013, .013, .009), R @ rot(z=45), .002), GOLD, .002), add(box((x * .117, .205, z * .143 + .008), (.007, .018, .006), R, .002), (.9, .30, .05, .1), .001)]
    return mesh(L, (-.15, .11, -.17), (.15, .29, .19), .0036, 6500, .02)
@gear
def crown_dark():
    L = [add(crownbase(.096, .150, .030), IRON)]
    for i in range(11):
        a = i / 11 * 2 * np.pi; x, z = np.sin(a) * .097, np.cos(a) * .12 + .008; h = .13 if i in (0,) else .06 + .045 * (i % 2); L.append(add(curve([(x, .15, z), (x * 1.18, .16 + h * .5, z * 1.16), (x * 1.08, .16 + h, z * 1.05)], [.012, .008, .0012]), IRON, .008))
    L.append(add(ell((0, .165, .128), (.013, .019, .008)), LILAC, .0))
    return mesh(L, (-.15, .12, -.16), (.15, .34, .18), .0036, 6000, .02)
@gear
def crown_ice():
    L = [add(crownbase(.094, .148, .028), SILVER)]
    for i in range(11):
        a = i / 11 * 2 * np.pi; x, z = np.sin(a) * .095, np.cos(a) * .118 + .008; h = .17 if i == 0 else .07 + .06 * (i % 2); u = V(x * 1.35 - x, h, z * 1.3 - z); L.append(add(cap((x, .15, z), V(x, .15, z) + u, .0125, .001), (.35, .75, 1., .18), .003))
    return mesh(L, (-.16, .12, -.18), (.16, .36, .2), .0036, 5500, .02)
@gear
def crown_spider():
    L = [add(crownbase(.094, .150, .020), SILVER), add(ell((0, .172, .128), (.020, .026, .015)), (.10, .02, .16, GLOSS), .004), add(sph((0, .196, .134), .011), (.10, .02, .16, GLOSS), .003), add(mx(sph((.005, .199, .143), .0028)), LILAC)]
    for i in range(4):
        y = [.215, .235, .20, .16][i]; x = [.05, .095, .13, .12][i]; z = [.12, .07, .02, -.06][i]; L.append(add(mx(curve([(.014, .178, .125), (x * .62, y + .045 - i * .004, z + .022), (x, y - .05, z)], [.0055, .0045, .002])), SILVER, .003))
    return mesh(L, (-.16, .11, -.14), (.16, .31, .17), .0032, 6000, .02)
@gear
def crown_moon():
    L = [add(crownbase(.093, .152, .012), SILVER), add(both(shell(lambda p: np.hypot(p[:, 0], (p[:, 1] - .205)) - .052, .012), lambda p: np.abs(p[:, 2] - .125) - .005), SILVER), sub(sph((0, .245, .125), .042), .002), add(sph((0, .172, .132), .008), ICE)]
    return mesh(L, (-.12, .12, -.13), (.12, .29, .15), .0032, 3800, .02)
@gear
def crown_junk():
    r = np.random.default_rng(5); L = [add(crownbase(.10, .150, .026), (.35, .30, .22, METAL))]
    for i in range(12):
        a = i / 12 * 2 * np.pi; x, z = np.sin(a) * .102, np.cos(a) * .125 + .008; h = r.uniform(.07, .14); t = V(x * 1.25, .15 + h, z * 1.2); c = [STEEL, GOLD, BRONZE][i % 3]; L.append(add(cap((x, .145, z), t, .0045, .0042), c, .002))
        if i % 3 == 0: L.append(add(ell(t + V(x * .06, .018, z * .06), (.017, .024, .007), rot(y=np.degrees(a))), c, .004))
        elif i % 3 == 1: L += [add(cap(t + V(d * np.cos(a) * .012, 0, -d * np.sin(a) * .012), t + V(d * np.cos(a) * .012, .034, -d * np.sin(a) * .012), .0026, .0018), c, .002) for d in (-1, 0, 1)]
        else: L.append(add(tor(t + V(0, .013, 0), .012, .0042, (x, 0, z)), c, .002))
    return mesh(L, (-.17, .12, -.19), (.17, .35, .2), .0034, 7000, .02)
@gear
def halo(): return mesh([add(tor((0, .305, -.045), .108, .0065, (0, 1, .22)), SUN)], (-.14, .24, -.19), (.14, .37, .1), .0046, 1300, .02)
@gear
def halo_big():
    L = [add(tor((0, .13, -.115), .19, .009, (0, 0, 1)), SUN), add(tor((0, .13, -.115), .155, .004, (0, 0, 1)), GOLD)]
    for i in range(16):
        a = i / 16 * 2 * np.pi; u = V(np.sin(a), np.cos(a), 0); l = .36 if i % 2 == 0 else .275; L.append(add(cap(V(0, .13, -.115) + u * .195, V(0, .13, -.115) + u * l, .010, .0015), GOLD if i % 2 else SUN, .003))
    return mesh(L, (-.39, -.26, -.14), (.39, .52, -.09), .0065, 6000, .02)
def hat(brim, top, c, band=GOLD, tip=(0, 0, 0), wave=.0):
    w = lambda p: .5 + .5 * noise(p, 22)
    b = lambda p: np.maximum(np.hypot(p[:, 0], p[:, 2] / 1.08) - brim, np.abs(p[:, 1] - .150 - wave * np.sin(3 * np.arctan2(p[:, 0], p[:, 2])) * (np.hypot(p[:, 0], p[:, 2]) / brim) ** 2 + .10 * (np.hypot(p[:, 0], p[:, 2]) - .1) ** 2 / max(brim, .1)) - .0055)
    return [add(b, c, 0, w)] + top(c, w) + ([add(both(shell(lambda p: np.hypot(p[:, 0], p[:, 2] / 1.15) - .103, .005), box((0, .172, 0), (.2, .013, .2))), band, .002)] if band else [])
@gear
def hat_death():
    top = lambda c, w: [add(lathe([(0, .14), (.105, .14), (.098, .20), (.086, .27), (.070, .285), (0, .270)]), c, .012, w), sub(ell((0, .305, .0), (.030, .035, .075)), .02)]
    return mesh(hat(.285, top, (.022, .020, .026), (.12, .02, .02), wave=.022), (-.31, .08, -.33), (.31, .31, .33), .0062, 6500, .05)
@gear
def hat_top():
    top = lambda c, w: [add(lathe([(0, .14), (.100, .14), (.096, .22), (.112, .345), (0, .345)]), c, .008, w)]
    L = hat(.165, top, (.10, .03, .16), (.55, .32, .06, METAL), wave=.010) + [add(box((.066, .235, .085), (.022, .03, .002), rot(y=38, z=12)), (.65, .60, .42)), add(cap((.05, .19, .10), (.15, .36, .06), .003, .012), (.75, .12, .08), .002)]
    return mesh(L, (-.19, .10, -.2), (.19, .39, .2), .0050, 5000, .04)
@gear
def helm_miner():
    L = [add(cut(ell((0, .125, .0), (.108, .105, .125)), box((0, .02, 0), (.3, .108, .3))), BRONZE, 0, lambda p: .6 + .4 * noise(p, 30)), add(both(shell(lambda p: np.hypot(p[:, 0], p[:, 2] / 1.14) - .118, .016), box((0, .133, 0), (.2, .006, .2))), IRON, .004), add(both(ell((0, .125, .0), (.113, .110, .130)), box((0, .2, 0), (.010, .1, .2))), IRON, .002),
         add(cyl((0, .165, .110), (0, .165, .150), .026), IRON, .002), add(cyl((0, .165, .142), (0, .165, .156), .021), (1., .72, .25, GLOW))]
    return mesh(L, (-.15, .11, -.16), (.15, .25, .17), .0042, 4200, .03)
@gear
def cap_gun():
    L = [add(cut(ell((0, .122, -.004), (.100, .098, .118)), box((0, .02, 0), (.3, .105, .3))), LEATHER, 0, lambda p: .7 + .5 * noise(p, 40)), add(both(shell(lambda p: np.hypot(p[:, 0], p[:, 2] / 1.16) - .100, .009), box((0, .134, 0), (.2, .012, .2))), (.20, .10, .05), .004)]
    L += [add(mx(cyl((.038, .158, .098), (.044, .164, .134), .027)), BRONZE, .002), add(mx(cyl((.043, .163, .128), (.045, .165, .137), .021)), (.12, .45, .42, GLOSS), 0), add(cap((-.02, .158, .108), (.02, .158, .108), .006), BRONZE, .003)]
    return mesh(L, (-.13, .11, -.15), (.13, .24, .16), .0040, 4200, .03)
@gear
def goggles():
    L = [add(mx(cyl((.034, .070, .070), (.037, .072, .112), .025)), BRONZE), add(mx(cyl((.0365, .072, .106), (.037, .072, .114), .019)), (.75, .55, .10, .22), 0), add(cap((-.014, .072, .092), (.014, .072, .092), .005), BRONZE, .003), add(both(shell(lambda p: np.hypot(p[:, 0], (p[:, 2] + .01) / 1.18) - .086, .003), box((0, .072, 0), (.2, .010, .2))), LEATHER, .002)]
    return mesh(L, (-.11, .03, -.13), (.11, .12, .13), .0036, 2600, .02)
@gear
def helm_tusk():
    """Глухий чорний шолом із бивнями."""
    c = IRON; w = lambda p: .7 + .5 * noise(p, 30)
    L = [add(cut(ell((0, .095, .004), (.106, .130, .126)), ell((0, .08, -.01), (.092, .115, .108)), box((0, -.09, 0), (.2, .075, .2))), c, 0, w), sub(mx(box((.036, .088, .125), (.026, .0075, .05), rot(z=-14))), .003, (.02, .01, .01)), sub(box((0, .03, .13), (.006, .05, .05)), .002), add(box((0, .15, .10), (.010, .075, .012), rot(x=-26), .004), c, .008, w), add(both(ell((0, .098, .004), (.109, .133, .129)), box((0, .19, -.02), (.012, .1, .2))), c, .004)]
    for i in range(5): L.append(add(cone((0, .222 - i * i * .004, .045 - i * .042), (0, .275 - i * i * .005, .03 - i * .052), .011, .001), c, .006))
    a = mesh(L, (-.13, -.03, -.16), (.13, .30, .16), .0042, 5600, .03); t = twin(horn([(.058, .022, .078), (.086, .004, .128), (.098, .045, .165), (.092, .09, .178)], [.014, .013, .009, .001], (.60, .50, .34), 10, .0036, 600, .03)); return join(a, t)
@gear
def helm_angel():
    c = GOLD; w = lambda p: .8 + .25 * noise(p, 30)
    L = [add(cut(ell((0, .100, .0), (.098, .118, .116)), ell((0, .08, -.004), (.088, .108, .104)), box((0, -.06, 0), (.2, .07, .2)), ell((0, .055, .13), (.052, .062, .07))), c, 0, w), add(box((0, .088, .114), (.0055, .034, .008), rot(x=6), .002), c, .003), add(both(ell((0, .102, .0), (.102, .122, .12)), box((0, .19, -.02), (.007, .12, .2))), c, .003)]
    for i in range(4): L.append(add(mx(curve([(.094, .105 + i * .010, .02 - i * .012), (.125, .150 + i * .026, -.02 - i * .018), (.13, .195 + i * .042, -.075 - i * .022)], [.0085, .0075, .0015])), SILVER, .003))
    return mesh(L, (-.16, .0, -.18), (.16, .39, .15), .0040, 6200, .03)
@gear
def helm_dread():
    """Шолом лицаря могил: вузька щілина, гребінь і ланцюги."""
    c = (.055, .062, .075, METAL); w = lambda p: .55 + .7 * noise(p, 26)
    L = [add(cut(ell((0, .090, .004), (.100, .130, .118)), ell((0, .075, -.008), (.088, .115, .102)), box((0, -.09, 0), (.2, .07, .2))), c, 0, w), sub(mx(box((.030, .083, .12), (.024, .0065, .05), rot(z=8))), .002, (.0, .0, .0)), add(both(ell((0, .094, .0), (.105, .137, .124)), box((0, .18, -.02), (.006, .12, .2))), c, .003)]
    for i in range(6): L.append(sub(mx(box((.012 + i * .011, .018, .11), (.0022, .020, .05))), .001))
    a = mesh(L, (-.12, -.03, -.15), (.12, .26, .15), .0038, 5000, .03); return a
@gear
def blind():
    return mesh([add(both(shell(lambda p: np.hypot(p[:, 0], (p[:, 2] + .008) / 1.2) - .0855, .0035), lambda p: np.abs(p[:, 1] - .078 - p[:, 2] * .05) - .017), (.72, .66, .52), 0, lambda p: .75 + .35 * noise(p * [.3, 4, .3], 20)), add(curve([(.0, .078, -.112), (.02, .03, -.125), (.03, -.05, -.12)], [.010, .009, .006]), (.72, .66, .52), .004)], (-.1, -.07, -.14), (.1, .11, .11), .0036, 1600, .02)
@gear
def mask_skull():
    u, j = skull((.62, .52, .36)); return join(move(u, (0, .008, .022), s=1.16), twin(horn([(.05, .15, .03), (.12, .17, .02), (.16, .24, .0), (.15, .31, .02)], [.014, .013, .009, .0015], (.42, .34, .24), 10, .0042, 500, .03)))
@gear
def feathers_head():
    r = np.random.default_rng(2); L = []
    for i in range(13):
        a = (i - 6) / 6 * 1.25; h = .30 - abs(i - 6) * .017; b = V(np.sin(a) * .085, .135 + np.cos(a) * .035, -.045); t = b + V(np.sin(a) * h * .8, np.cos(a) * h, -.06 - .02 * r.random()); u = (t - b) / np.linalg.norm(t - b); s = np.cross(u, (0, 0, 1)); s /= np.linalg.norm(s); n = np.cross(s, u); R = np.stack([s, u, n], 1); c = [(.50, .10, .04), (.62, .50, .32), (.05, .22, .24)][i % 3]
        L += [add(ell(b + (t - b) * .58, (.018, h * .42, .003), R), c, .001, (lambda b, u, h: lambda p: np.where(((p - b) @ u) > h * .82, .15, 1.))(b, u, h)), add(cap(b, t, .003, .0015), (.5, .42, .3), .001)]
    L.append(add(both(shell(lambda p: np.hypot(p[:, 0], (p[:, 2] - .004) / 1.2) - .092, .005), box((0, .145, 0), (.2, .014, .2))), (.30, .06, .03), .002)); return mesh(L, (-.36, .11, -.17), (.36, .47, .13), .0046, 6500, .02)
@gear
def mohawk():
    r = np.random.default_rng(4); L = [add(curve([(0, .185, .075), (0, .215, .0), (0, .190, -.08), (0, .10, -.115)], [.014, .017, .016, .010]), (.03, .02, .018))]
    for i in range(26):
        t = i / 25; b = V(0, .20 - (t - .35) ** 2 * .22, .075 - t * .185); u = V(r.normal(0, .12), 1 - t * .75, .25 - t * 1.05); u /= np.linalg.norm(u); l = .085 - .03 * abs(t - .4); L.append(add(cap(b, b + u * l, .011, .0015), (.42, .05, .03) if i % 4 else (.55, .16, .04), .005))
    return mesh(L, (-.05, .05, -.2), (.05, .33, .13), .0036, 3000, .03)
@gear
def topknot():
    L = [add(ell((0, .185, -.045), (.040, .026, .045)), (.018, .014, .012)), add(tor((0, .212, -.055), .016, .007, (0, 1, -.4)), GOLD, .002)]
    for i in range(12): a = i / 12 * 6.28; L.append(add(curve([(np.cos(a) * .008, .215, -.057 + np.sin(a) * .008), (np.cos(a) * .024, .262, -.085 + np.sin(a) * .02), (np.cos(a) * .035, .20, -.155 + np.sin(a) * .022), (np.cos(a) * .028, .08, -.17)], [.010, .011, .009, .002]), (.022, .016, .013), .005))
    return mesh(L, (-.08, .05, -.22), (.08, .29, .02), .0040, 3200, .03)
@gear
def beard_dwarf():
    """Борода трьома косами з золотими кільцями."""
    r = np.random.default_rng(1); c = (.30, .10, .03); w = lambda p: .45 + .75 * noise(p * [3, .25, 3], 45); L = [add(mx(curve([(.074, .065, .012), (.064, .018, .045), (.036, -.008, .085), (.0, -.012, .098)], [.012, .020, .024, .024])), c, .0, w), add(ell((0, -.045, .075), (.052, .055, .032)), c, .03, w), add(mx(curve([(.004, .030, .118), (.030, .026, .108), (.062, .004, .088), (.075, -.035, .092)], [.010, .0115, .009, .002])), c, .004, w), sub(ell((0, .012, .118), (.022, .0045, .02)), .003, (.05, .015, .01))]
    for x, l, z in ((0, .26, .0), (.040, .20, -.008), (-.040, .20, -.008)):
        n = int(l / .021)
        for i in range(n):
            t = i / n; y = -.075 - t * l; L.append(add(ell((x * (1 + t * .6) + (.007 if i % 2 else -.007), y, .078 + .018 * np.sin(t * 2.4) + z), (.0175 - t * .006, .016, .015 - t * .004), rot(z=28 if i % 2 else -28)), c, .004, w))
        y = -.075 - l; L += [add(tor((x * 1.55, y + .02, .092 + z), .011, .006), GOLD, .001), add(cap((x * 1.55, y + .01, .092 + z), (x * 1.6, y - .035, .092 + z), .011, .002), c, .003, w)]
    return mesh(L, (-.12, -.40, -.01), (.12, .09, .14), .0042, 8500, .03)
@gear
def beard_long():
    c = (.36, .33, .30); w = lambda p: .45 + .75 * noise(p * [3, .2, 3], 45); r = np.random.default_rng(7)
    L = [add(mx(curve([(.074, .065, .012), (.064, .018, .045), (.036, -.008, .085), (.0, -.012, .098)], [.012, .020, .024, .024])), c, .0, w), add(mx(curve([(.004, .030, .118), (.034, .028, .110), (.072, .000, .09), (.085, -.055, .10)], [.010, .0125, .010, .002])), c, .004, w), sub(ell((0, .012, .118), (.022, .0045, .02)), .003, (.05, .03, .02))]
    for i in range(17): x = (i - 8) / 8; l = .34 * (1 - x * x * .55) * r.uniform(.9, 1.05); L.append(add(curve([(x * .062, -.01, .080 - x * x * .035), (x * .075, -.01 - l * .4, .098 - x * x * .03), (x * .05 + r.normal(0, .006), -.01 - l, .105)], [.018, .0165, .002]), c, .006, w))
    L += [add(tor((0, -.235, .104), .030, .008, sq=.8), GOLD, .001)]
    return mesh(L, (-.12, -.39, -.01), (.12, .09, .15), .0044, 7500, .03)


# =============== КРИЛА (від spine_03, за спиною) ===============
def sweep(m, a):
    """Відводить ліве крило назад: збоку теж видно площину, а не ребро."""
    o = V(.05, .0, -.12); return move(move(m, -o), o, rot(y=a))
def wing_feather(span=1.05, c1=(.72, .68, .60), c2=(.62, .42, .16), n=15, up=.32, tipc=None):
    """Ліве пір'яне крило: кістка, три ряди пер."""
    r = np.random.default_rng(8); A0 = V(.05, .06, -.13); E = V(span * .36, up + .10, -.20); W = V(span * .74, up * .72, -.24); T = V(span, up * .15, -.25); L = [add(curve([A0, E, W, T], [.030, .034, .026, .006]), c1, 0, lambda p: .85 + .2 * noise(p, 30))]
    P, _ = bez(np.array([A0, E, W, T]), np.ones(4), 60)
    for row, (k0, l0, wd, cc, z) in enumerate(((0, .62, .030, c1, 0.), (1, .38, .028, c1, .012), (2, .20, .026, c2, .022))):
        m = n + row * 3
        for i in range(m):
            t = (i + .5) / m; b = P[int(t * 59)]; a = -1.52 + t * 1.42; l = l0 * (.62 + .50 * np.sin(np.pi * min(t * 1.05, 1) * .72)) * span / 1.05; u = V(np.cos(a), np.sin(a), -.05); u /= np.linalg.norm(u); s = V(-u[1], u[0], 0); nn = np.cross(u, s); q = b + u * l * .5 + V(0, 0, z); R = np.stack([s, u, nn], 1)
            cc2 = c2 if row < 2 and tipc is None else tipc or cc; L.append(add(ell(q, (wd * span * (1.12 + .25 * t), l * .56, .0092 * span ** .5), R), cc, .001, (lambda b, u, l, cc, c2: lambda p: 1 + (ss(l * .55, l * .95, (p - b) @ u))[:, None] * (np.array(c2[:3]) / np.array(cc[:3]) - 1))(b, u, l, cc, cc2)))
    return mesh(L, (-.01, -span * .72, -.33), (span * 1.72, up + span * .34, -.08), .0072 * span, 11000, .03)
@gear
def wings_white(): return twin(sweep(wing_feather(.98, up=.56), 32))
@gear
def wings_gold(): return twin(sweep(wing_feather(1.12, (.66, .47, .20), (.72, .36, .06, METAL), 17, .74), 34))
@gear
def wings_fire():
    a = twin(sweep(wing_feather(.92, (.95, .20, .03, .05), (1., .50, .10, .0), 13, .82), 42)); b = move(twin(sweep(wing_feather(.82, (.85, .13, .02, .05), (1., .40, .06, .0), 12, .22), 30)), (0, -.06, -.03), rot(x=0)); c = move(twin(sweep(wing_feather(.62, (.75, .09, .015, .05), (1., .32, .04, .0), 10, -.25), 18)), (0, -.16, .0)); return join(a, b, c)
def wing_bat(span=1.1, c=(.18, .02, .02), bone=(.05, .02, .02, GLOSS), up=.45, tear=0., fingers=4):
    """Ліве перетинчасте крило."""
    A0 = V(.05, .05, -.12); E = V(span * .30, up * .55, -.22); W = V(span * .52, up, -.22); F = [V(span * x, y * span, -.25) for x, y in ((1.02, .22), (.92, -.16), (.68, -.42), (.38, -.55))][:fingers]
    L = [add(curve([A0, E, W], [.032, .030, .024]), bone, 0, lambda p: .7 + .5 * noise(p, 30)), add(cone(W, W + V(.0, .12 * span, .03), .014, .001), (.55, .46, .32), .004)]; ribs = []
    for f in F: m = (W + f) / 2 + V(.05, .10, .02) * span * .6; ribs.append((W, m, f)); L.append(add(curve([W, m, f], [.015, .011, .0025]), bone, .004))
    root = V(.045, -.30 * span, -.13); outline = [A0, E, W]
    pts = [W]
    for i, f in enumerate(F):
        pts.append(f)
        nx = F[i + 1] if i + 1 < len(F) else root; pts.append((f + nx) / 2 + (W - (f + nx) / 2) * .20)
    pts += [root, A0, E]; P = np.array(pts)[:, :2]; po = poly(P); hole = np.random.default_rng(6).uniform([.2 * span, -.35 * span], [.85 * span, .2 * span], (int(tear * 14), 2))
    def web(p):
        d = po(p[:, 0], p[:, 1]); q = np.full(len(p), 9.)
        for a, m, f in ribs:
            for u, v in ((a, m), (m, f)): e = (v - u)[:2]; t = np.clip(((p[:, :2] - u[:2]) @ e) / (e @ e), 0, 1); q = np.minimum(q, np.hypot(*(p[:, :2] - u[:2] - t[:, None] * e).T))
        z = -.225 - .035 * np.clip(q / (.16 * span), 0, 1) - .10 * np.clip(.35 * span - p[:, 0], 0, 1) * -1.
        for i, h in enumerate(hole): d = np.maximum(d, (.022 + .014 * (i % 3)) * span - np.hypot((p[:, 0] - h[0]) * 1.5 + (p[:, 1] - h[1]) * .5, (p[:, 1] - h[1]) * .55) - .05 * span * (noise(p, 9 / span ** .5) - .5))
        return np.maximum(d, np.abs(p[:, 2] - z) - .0085 * span ** .4)
    L.append(add(web, c, .004, lambda p: (.45 + .75 * noise(p * [1, 1, .1], 9)) * (.75 + .35 * noise(p, 45)))); return mesh(L, (-.01, -span * .66, -.36), (span * 1.08, up + span * .2, -.05), .0085 * span ** .6, 8500, .04)
@gear
def wings_bat(): return twin(sweep(wing_bat(1.0, up=.70), 36))
@gear
def wings_imp(): return twin(sweep(wing_bat(.62, (.24, .035, .02), up=.26, fingers=3), 30))
@gear
def wings_arch(): return twin(sweep(wing_bat(1.42, (.13, .010, .012), up=1.22, tear=.3), 38))
@gear
def wings_moth():
    """Крильця дивоцвіту для Матері Пущі: листя замість пір'я."""
    r = np.random.default_rng(2); L = []
    for i in range(34):
        a = r.uniform(-1.1, 1.35); l = r.uniform(.25, .95); b = V(.05, .05, -.12); t = b + V(np.cos(a) * l, np.sin(a) * l, -.12 - .12 * l + r.normal(0, .03)); L.append(add(curve([b, (b + t) / 2 + V(0, .05, 0), t], [.010, .007, .002]), (.30, .24, .16), .004))
        for k in (.55, .75, 1.): q = b + (t - b) * k; L.append(add(ell(q, (.075, .035, .006), rot(z=np.degrees(a) + r.normal(0, 22), x=r.normal(0, 25))), (.08 + r.uniform(0, .10), .34 + r.uniform(0, .22), .16 + r.uniform(0, .1)), .003))
    return twin(mesh(L, (-.0, -.95, -.45), (1.1, 1.05, -.05), .0095, 9000, .05))


# =============== ВБРАННЯ Й ОБЛАДУНОК ===============
def folds(r0, r1, y0, y1, n, amp, th, c, flat=.86, seed=0, slit=None, torn=0., open_=0.):
    """Спідниця чи поділ: конус зі складками від y0 (верх) до y1."""
    def f(p):
        a = np.arctan2(p[:, 0], p[:, 2]); t = np.clip((y0 - p[:, 1]) / (y0 - y1), 0, 1); R = r0 + (r1 - r0) * t ** .85 + amp * t * (np.sin(a * n + seed) * .7 + np.sin(a * (n * 2 + 1) + 2 * seed) * .3); d = np.hypot(p[:, 0], p[:, 2] / flat) - R; e = np.abs(d) - th; low = y1 + torn * (noise(np.stack([np.sin(a), np.cos(a), a * 0], 1), 6, seed) - .3); e = np.maximum(e, np.maximum(p[:, 1] - y0, low - p[:, 1]))
        if slit is not None: e = np.maximum(e, slit * (t > .1) - np.abs(np.abs(a) - .45) * R if False else -9 + 0 * e)
        if open_ > 0: e = np.maximum(e, (open_ * t + .02) - np.abs(p[:, 0]) - 9 * (p[:, 2] < 0))
        return e
    return f
@gear
def gown():      # від таза; поділ до землі
    w = lambda p: (.55 + .55 * noise(p * [1, .15, 1], 28)); L = [add(folds(.150, .37, .06, -.90, 9, .040, .0125, None), (1, 1, 1), 0, w), add(both(shell(lambda p: np.hypot(p[:, 0], p[:, 2] / .86) - .152, .012), box((0, .045, 0), (.3, .022, .3))), GOLD, .004)]
    return mesh(L, (-.46, -.93, -.42), (.46, .09, .42), .0105, 7000, .10)
@gear
def gown_torn():
    w = lambda p: (.45 + .7 * noise(p * [1, .12, 1], 26)); return mesh([add(folds(.150, .40, .06, -.90, 11, .05, .0125, None, torn=.45, seed=2), (1, 1, 1), 0, w)], (-.5, -1.1, -.46), (.5, .09, .46), .0105, 7000, .10)
@gear
def tabard():    # полотнище спереду й ззаду від таза
    w = lambda p: (.65 + .45 * noise(p * [1, .2, 1], 30)); f = lambda z: lambda p: np.maximum(np.maximum(np.abs(p[:, 0]) - .092 - .03 * np.clip(-p[:, 1], 0, 1), np.abs(p[:, 2] - z * (.125 + .10 * np.clip(-p[:, 1], 0, 1) + .008 * np.sin(p[:, 0] * 60))) - .005), np.maximum(p[:, 1] - .07, -.50 - np.abs(p[:, 0]) * .5 - p[:, 1]))
    L = [add(f(1), (1, 1, 1), 0, w), add(f(-1), (1, 1, 1), 0, w)]; return mesh(L, (-.16, -.60, -.22), (.16, .09, .22), .0068, 3200, .05)
@gear
def loin():      # хутряна пов'язка з поясом
    r = np.random.default_rng(3); L = [add(both(shell(lambda p: np.hypot(p[:, 0], (p[:, 2] + .012) / .78) - .172, .013), lambda p: np.abs(p[:, 1] - .055) - .030), LEATHER, 0, lambda p: .7 + .5 * noise(p, 40)), add(ell((0, .055, .140), (.044, .040, .018)), IRON, .004), add(mx(box((.10, .055, .118), (.014, .034, .008), rot(y=38), .003)), IRON, .002)]
    for i in range(60):
        a = r.uniform(0, 6.28); k = abs(np.sin(a)); l = r.uniform(.20, .34) * (1 - .32 * k); x, z = np.sin(a) * .172, np.cos(a) * .140 - .012; L.append(add(ell((x * 1.10, .02 - l * .42, z * 1.18), (.042, l * .5, .016), rot(y=np.degrees(a), x=-9)), (.15, .085, .045), .008, lambda p: .45 + .8 * noise(p * [2, .35, 2], 40)))
    return mesh(L, (-.27, -.36, -.25), (.27, .11, .25), .0080, 7000, .05)
@gear
def skulls_belt():
    u, _ = skull(); u = move(u, (0, -.08, 0), s=.62); return join(move(u, (.115, .0, .105), rot(y=35)), move(u, (-.115, -.01, .105), rot(y=-35)), move(u, (0, .015, .150)))
def spikes(c, n, s, r, l, m=IRON): return [add(cone(V(*c) + V(*u) * s, V(*c) + V(*u) * (s + l), r, .001), m, .006) for u in n]
@gear
def pad_spike():  # лівий наплічник; суглоб плеча
    N = [V(.55, .8, .1), V(.9, .35, .0), V(.6, .55, .6), V(.6, .55, -.6)]; N = [n / np.linalg.norm(n) for n in N]; c = (.03, .0, 0); w = lambda p: .6 + .6 * noise(p, 26)
    L = [add(cut(ell(c, (.125, .115, .125), rot(z=-18)), ell(c, (.108, .098, .108), rot(z=-18)), box((0, -.15, 0), (.3, .13, .3), rot(z=-18))), IRON, 0, w), add(cut(ell((.045, -.045, 0), (.120, .085, .118), rot(z=-22)), ell((.045, -.045, 0), (.106, .070, .104), rot(z=-22)), box((.03, -.17, 0), (.3, .12, .3), rot(z=-22))), IRON, .003, w)] + spikes(c, N, .105, .017, .10)
    return mesh(L, (-.15, -.12, -.2), (.28, .24, .2), .0055, 3600, .04)
@gear
def pads_spike(): m = pad_spike(); return join(move(m, (.192, .0, -.07)), move(m, (-.192, .0, -.07), s=(-1, 1, 1)))
@gear
def pads_skull():
    u, j = skull(); u = move(join(u, j), (0, -.09, 0), s=1.25); a = move(u, (.245, .02, -.055), rot(y=55, z=-14)); return join(a, move(a, s=(-1, 1, 1)))
@gear
def pads_fur():
    r = np.random.default_rng(9); L = [add(ell((.21, .02, -.065), (.105, .070, .115), rot(z=-20)), FUR, 0, lambda p: .5 + .7 * noise(p * [3, 1, 3], 50))]
    for i in range(110):
        u = r.normal(0, 1, 3); u /= np.linalg.norm(u); u[1] = abs(u[1]) * .8 - .25; b = V(.21, .02, -.065) + u * V(.095, .065, .105); L.append(add(cap(b, b + u * .035 + V(.02, -.045, 0), .013, .002), FUR, .006, lambda p: .5 + .8 * noise(p, 60)))
    return twin(mesh(L, (.06, -.12, -.24), (.39, .16, .11), .0062, 4500, .03))
@gear
def pads_gold():
    """Наплічники лусками: чотири сталеві пластини з золотим краєм і гребенем."""
    C = (.62, .60, .56, METAL); w = lambda p: .8 + .3 * noise(p, 30); a = V(.200, .010, -.065); L = []
    for i in range(4):
        c = a + V(i * .036, .022 - i * .020, 0); r = lambda k, i=i: (.112 - i * .008 + k, .098 - i * .007 + k, .118 - i * .008 + k); y = -.020 - i * .022; R = rot(z=-20)
        L += [add(cut(both(shell(ell(c, r(0), R), .006), half((0, -1, 0), -y)), box((c[0] - .16, 0, -.065), (.09, .3, .3))), C, 0, w), add(both(both(shell(ell(c, r(.002), R), .010), lambda p, y=y: np.abs(p[:, 1] - y - .006) - .008), lambda p, c=c: c[0] - .07 - p[:, 0]), GOLD, .002)]
    L += [add(curve([a + V(-.05, .10, 0), a + V(.02, .150, 0), a + V(.10, .120, 0)], [.006, .012, .004]), GOLD, .006), add(ell(a + V(.03, .06, .098), (.030, .030, .014)), (.35, .03, .03, GLOSS), .002), add(tor(a + V(.03, .06, .100), .031, .006, (0, 0, 1)), GOLD, .002)]
    return twin(mesh(L, (.04, -.18, -.22), (.42, .20, .09), .0056, 5200, .03))
@gear
def pads_leaf():
    L = []
    for i in range(3):
        for j in range(5): a = (j - 2) * .52; c = (.215 + i * .028, .040 - i * .030, -.065 + np.sin(a) * .10); L.append(add(ell(c, (.072, .010, .036), rot(z=-42 - i * 10, y=-np.degrees(a) * .8)), (.10 + .03 * i, .30 + .05 * j % 3, .16), .003, lambda p: .7 + .5 * noise(p, 40)))
    L.append(add(ell((.195, .03, -.065), (.06, .035, .09), rot(z=-25)), (.38, .36, .28), .01)); return twin(mesh(L, (.08, -.11, -.22), (.36, .12, .09), .0052, 3400, .03))
@gear
def plate_gold():
    """Нагрудник із ребром, комірцем і невеликим сонцем; від spine_03 (y 1.311)."""
    C = (.62, .60, .56, METAL); w = lambda p: .8 + .3 * noise(p, 30); c = V(0, .030, -.020); b = lambda k: lambda p: np.minimum(ell(c, (.172 + k, .195 + k, .136 + k))(p), mx(ell((.070, .085, .045), (.082 + k, .078 + k, .066 + k)))(p))
    keep = lambda p: np.maximum(np.maximum(p[:, 1] - .165 + .35 * np.clip(.10 - np.abs(p[:, 0]), 0, 1), -.125 - .22 * np.abs(p[:, 0]) - p[:, 1]), np.hypot((np.abs(p[:, 0]) - .235) * 1., (p[:, 1] - .11) * .9) * -1 + .088)
    L = [add(both(shell(b(.010), .006), keep), C, 0, w), add(both(shell(b(.013), .008), lambda p: np.abs(keep(p) + .008) - .007), GOLD, .002), add(cap((0, -.12, .128), (0, .11, .128), .009, .005), GOLD, .010)]
    L += [add(both(shell(b(.013), .006), lambda p, y=y: np.abs(p[:, 1] - y + .28 * np.abs(p[:, 0])) - .004), GOLD, .001) for y in (-.03, -.075)]
    q = V(0, .075, .128); L += [add(ell(q, (.026, .026, .012)), SUN, .001), add(tor(q, .030, .006, (0, 0, 1)), GOLD, .002)] + [add(cone(q + V(np.cos(a) * .034, np.sin(a) * .034, 0), q + V(np.cos(a) * (.066 if i % 2 else .052), np.sin(a) * (.066 if i % 2 else .052), -.010), .0075, .001), GOLD, .001) for i, a in enumerate(np.arange(12) / 12 * 6.283)]
    return mesh(L, (-.21, -.20, -.18), (.21, .20, .17), .0052, 8000, .04)
@gear
def plate_rib():
    """Чорні лати з ребрами для нежиті й орків."""
    c = (1, 1, 1, METAL); w = lambda p: .5 + .7 * noise(p, 26); b = lambda k: lambda p: np.minimum(ell((0, .050, -.012), (.165 + k, .175 + k, .130 + k))(p), mx(ell((.060, .085, .030), (.085 + k, .080 + k, .092 + k)))(p))
    L = [add(cut(b(.010), b(.0), box((0, .30, 0), (.075, .10, .3)), mx(box((.24, .12, 0), (.07, .12, .3))), box((0, -.23, 0), (.3, .11, .3))), c, 0, w)]
    for i in range(5): y = .10 - i * .045; L.append(add(both(shell(b(.013), .006), mx(lambda p, y=y: np.abs(p[:, 1] - y + p[:, 0] * .35) - .009)), c, .004, w))
    L.append(add(both(shell(b(.014), .008), box((0, .03, .1), (.012, .14, .12))), c, .004)); return mesh(L, (-.21, -.14, -.18), (.21, .24, .17), .0058, 5500, .04)
@gear
def chest_strap():
    L = [add(curve([(.13, .175, .055), (.05, .08, .140), (-.06, -.06, .125), (-.13, -.13, .06)], [.019] * 4), LEATHER, 0, lambda p: .7 + .5 * noise(p, 40)), add(curve([(.13, .175, .02), (.10, .10, -.125), (0, .0, -.150), (-.10, -.11, -.11), (-.14, -.13, .02)], [.019] * 5), LEATHER, .003), add(cyl((0, .012, .128), (-.004, .012, .152), .030), IRON, .002)]
    return mesh(L, (-.2, -.18, -.2), (.2, .22, .18), .0056, 2200, .03)
@gear
def collar_iron():
    L = [add(both(shell(lambda p: np.hypot(p[:, 0], p[:, 2] / 1.06) - .115, .013), lambda p: np.abs(p[:, 1] - .01) - .026), IRON, 0, lambda p: .6 + .6 * noise(p, 30))] + [add(cyl((np.sin(a) * .11, .01, np.cos(a) * .118), (np.sin(a) * .142, .01, np.cos(a) * .15), .011), IRON, .002) for a in np.linspace(0, 6.283, 9)[:-1]]
    for i in range(11): L.append(add(tor((.0 + .012 * np.sin(i), -.03 - i * .042, .165 + .012 * i), .020, .0062, (1, 0, 0) if i % 2 else (0, 0, 1), 1.), IRON))
    return mesh(L, (-.17, -.52, -.17), (.17, .06, .33), .0054, 5000, .03)
@gear
def shackles():
    L = [add(both(shell(lambda p: np.hypot(p[:, 1], p[:, 2]) - .058, .012), lambda p: np.abs(p[:, 0]) - .030), IRON, 0, lambda p: .6 + .6 * noise(p, 30))] + [add(tor((.0, -.085 - i * .038, .0), .018, .0058, (1, 0, 0) if i % 2 else (0, 0, 1)), IRON) for i in range(5)]
    return mesh(L, (-.05, -.29, -.09), (.05, .09, .09), .0046, 2200, .02)
@gear
def ruff():       # високий комір кровопивці
    f = lambda p: np.maximum(np.maximum(np.abs(np.hypot(p[:, 0], p[:, 2] + .02) - .105 - .42 * np.clip(p[:, 1] - .02, 0, 1)) - .0045, np.abs(p[:, 1] - .13) - .13), p[:, 2] * 1.2 - .02 - .0 * p[:, 1] + .35 * np.clip(p[:, 1], 0, 1))
    return mesh([add(f, (1, 1, 1), 0, lambda p: np.where(np.hypot(p[:, 0], p[:, 2] + .02) < .105 + .42 * np.clip(p[:, 1] - .02, 0, 1), 1., .12)[:, None] * np.array([1., 1., 1.]))], (-.25, -.02, -.28), (.25, .28, .08), .0060, 2600, .05)
@gear
def owl_cowl():
    """Каптур-сова для друїдів: дзьоб, великі очі, пір'яні вушка."""
    w = lambda p: .55 + .6 * noise(p * [1, .5, 1], 55); c = (.26, .19, .12)
    L = [add(cut(ell((0, .098, -.012), (.112, .128, .128)), ell((0, .06, .03), (.078, .090, .13)), box((0, -.07, .10), (.2, .10, .10))), c, 0, w), add(mx(ell((.043, .165, .088), (.040, .038, .020), rot(x=-30))), (.52, .44, .32), .006, w), add(mx(sph((.043, .165, .104), .0175)), (1., .55, .05, .12), 0), add(mx(sph((.043, .166, .1165), .0095)), (.0, .0, .0, GLOSS), 0), add(cone((0, .160, .108), (0, .118, .142), .0165, .002), (.10, .07, .04, GLOSS), .004)]
    for i in range(3): L.append(add(mx(cone((.060 + i * .012, .205 - i * .012, .035 - i * .022), (.098 + i * .012, .285 - i * .03, .0 - i * .03), .018, .002)), c, .01, w))
    r = np.random.default_rng(3)
    for i in range(70): a = r.uniform(-2.5, 2.5); y = r.uniform(-.03, .14); L.append(add(ell((np.sin(a + np.pi) * .110, y, np.cos(a + np.pi) * .120 - .012), (.021, .038, .006), rot(y=np.degrees(a) + 180, x=-12)), (.20, .14, .085) if i % 3 else (.42, .34, .24), .003, w))
    return mesh(L, (-.15, -.09, -.16), (.15, .30, .17), .0044, 7500, .03)
@gear
def mantle_feather():
    r = np.random.default_rng(5); L = []
    for row in range(6):
        for i in range(19):
            a = (i / 18 - .5) * 4.6 + np.pi; R = .16 + row * .017; y = .17 - row * .075; q = (np.sin(a) * R * 1.25, y, np.cos(a) * R * .95 - .02); L.append(add(ell(q, (.036, .070, .0055), rot(y=np.degrees(a), x=-16)), [(.26, .19, .12), (.36, .28, .19), (.15, .10, .06)][(i + row) % 3], .002, lambda p: .7 + .5 * noise(p * [1, .4, 1], 50)))
    return mesh(L, (-.36, -.33, -.33), (.36, .26, .18), .0066, 8500, .04)
@gear
def ribbons():
    L = []
    for s in (-1, 1):
        for k in range(2): L.append(add(lambda p, s=s, k=k: np.maximum(np.maximum(np.abs(p[:, 0] - s * (.10 + .10 * np.clip(-p[:, 1], 0, 1) + .03 * np.sin(p[:, 1] * 9 + k * 2))) - .026, np.abs(p[:, 2] + .11 + .16 * np.clip(-p[:, 1], 0, 2) * (1 + .3 * k) - .025 * np.sin(p[:, 1] * 12 + k)) - .0045), np.abs(p[:, 1] + .36) - .40), (1, 1, 1), .0, lambda p: .7 + .5 * noise(p, 14)))
    return mesh(L, (-.3, -.78, -.42), (.3, .06, .02), .0072, 3200, .04)
@gear
def back_barrel():
    c = (.24, .115, .045); L = [add(lathe([(0, -.19), (.105, -.19), (.135, -.06), (.135, .06), (.105, .19), (0, .19)], (0, .02, -.27), 1), c, 0, lambda p: (.55 + .5 * noise(p * [1, .15, 1], 40)) * (1 - .6 * (np.abs(np.sin(np.arctan2(p[:, 0], p[:, 2] + .27) * 7)) < .10)))] + [add(both(shell(lathe([(0, -.2), (.110, -.19), (.140, -.06), (.140, .06), (.110, .19), (0, .2)], (0, .02, -.27), 1), .005), box((0, .02 + y, -.27), (.3, .013, .3))), IRON, .001) for y in (-.14, -.055, .055, .14)]
    L += [add(cyl((.0, -.10, -.40), (0, -.10, -.46), .015), BRONZE, .002), add(cap((.0, -.085, -.445), (0, -.045, -.445), .006), BRONZE, .002), add(mx(curve([(.09, .16, -.17), (.115, .21, -.02), (.10, .10, .11), (.085, -.10, .05), (.08, -.12, -.17)], [.013] * 5)), LEATHER, .002)]
    return mesh(L, (-.19, -.21, -.48), (.19, .25, .16), .0064, 5500, .04)
@gear
def back_rockets():
    r = np.random.default_rng(6); L = [add(box((0, .0, -.215), (.14, .16, .075), None, .008), (.20, .11, .05), 0, lambda p: .6 + .5 * noise(p * [1, .2, 1], 40)), add(both(shell(box((0, .0, -.215), (.143, .163, .078), None, .008), .005), uni(box((0, .11, -.2), (.3, .013, .3)), box((0, -.11, -.2), (.3, .013, .3)))), IRON, .001)]
    for i, (x, z) in enumerate(((-.09, -.24), (-.03, -.18), (.03, -.24), (.09, -.18), (.0, -.25), (.085, -.255))):
        h = .22 + r.uniform(0, .10); c = [(.55, .06, .03), (.10, .22, .40), (.60, .40, .05)][i % 3]; L += [add(cyl((x, .05, z), (x + r.normal(0, .01), h, z), .026), c, .001), add(cone((x, h, z), (x, h + .07, z), .028, .002), (.55, .50, .42), .002), add(both(shell(lambda p, x=x, z=z: np.hypot(p[:, 0] - x, p[:, 2] - z) - .027, .004), box((x, h - .03, z), (.05, .008, .05))), (.6, .55, .4), .001)]
    L.append(add(mx(curve([(.09, .15, -.15), (.115, .20, -.02), (.10, .10, .11), (.085, -.08, .05), (.08, -.10, -.15)], [.012] * 5)), LEATHER, .002)); return mesh(L, (-.18, -.18, -.31), (.18, .42, .15), .0060, 6500, .04)
@gear
def back_sack():
    L = [add(ell((0, -.03, -.23), (.15, .17, .13)), (.24, .17, .09), 0, lambda p: .6 + .6 * noise(p, 14)), add(ell((0, .15, -.17), (.05, .05, .045)), (.24, .17, .09), .05), add(tor((0, .125, -.18), .045, .010, (0, 1, .3)), (.12, .07, .03), .002), add(box((.09, .08, -.27), (.05, .07, .012), rot(z=24, y=20)), (.45, .30, .06, METAL), .002), add(cyl((-.09, .06, -.26), (-.13, .19, -.27), .014), STEEL, .002), add(ell((-.135, .215, -.27), (.026, .036, .010)), STEEL, .006), add(sph((.02, .13, -.27), .032), (.50, .33, .06, METAL), .002)]
    return mesh(L, (-.2, -.23, -.38), (.2, .27, -.08), .0060, 4000, .05)
@gear
def back_scrolls():
    L = [add(box((0, .02, -.17), (.115, .15, .022), None, .006), (.05, .015, .012), 0, lambda p: .6 + .5 * noise(p, 30)), add(box((0, .02, -.17), (.106, .143, .026)), (.62, .52, .36), .0)]
    for i in range(3): y = .20 + i * .055; L += [add(cyl((-.17 + i * .02, y, -.17), (.17 - i * .01, y + .01, -.17), .026), (.60, .48, .30), 0, lambda p: .7 + .5 * noise(p, 30)), add(both(shell(lambda p, y=y: np.hypot(p[:, 1] - y, p[:, 2] + .17) - .027, .004), box((0, y, -.17), (.014, .05, .05))), RED, .001)]
    L += [add(cap((-.05, .14, -.198), (.06, .10, -.198), .003), (.02, .01, .02)), add(cap((-.06, .07, -.198), (.06, .06, -.198), .003), (.02, .01, .02)), add(cap((-.06, .02, -.198), (.04, .02, -.198), .003), (.02, .01, .02)), add(cyl((0, -.06, -.19), (0, -.06, -.204), .022), (.45, .02, .02, GLOSS), .002)]
    return mesh(L, (-.21, -.16, -.23), (.21, .36, -.11), .0056, 4200, .04)
@gear
def drum():       # великий бубон спереду; від spine_02
    L = [add(cyl((0, -.02, .175), (0, -.055, .46), .215, .215, .012), (.32, .07, .03), 0, lambda p: .6 + .5 * noise(p, 18)), add(cyl((0, -.018, .160), (0, -.02, .178), .205), (.55, .44, .28), .004), add(cyl((0, -.055, .455), (0, -.058, .475), .205), (.60, .48, .31), .004, lambda p: 1 - .45 * ss(.09, .0, np.hypot(p[:, 0], p[:, 1] + .057)))]
    u = V(0, -.035, .285) / np.linalg.norm(V(0, -.035, .285))
    for i in range(12): a = i / 12 * 6.283; q = V(np.cos(a) * .218, np.sin(a) * .218, 0); b = (i + .5) / 12 * 6.283; q2 = V(np.cos(b) * .218, np.sin(b) * .218, 0); L += [add(cap(q + V(0, -.02, .18), q2 + V(0, -.054, .455), .0055), (.55, .45, .30)), add(cap(q2 + V(0, -.02, .18), q + V(0, -.054, .455), .0055), (.55, .45, .30))]
    L += [add(tor((0, -.024, .195), .216, .012, u), IRON, .002), add(tor((0, -.052, .442), .216, .012, u), IRON, .002), add(mx(curve([(.17, .05, .23), (.15, .30, .10), (.10, .345, -.05)], [.014] * 3)), LEATHER, .002)]
    return mesh(L, (-.25, -.30, -.10), (.25, .38, .5), .0072, 7000, .05)
@gear
def tail_imp(): # від таза
    L = [add(curve([(0, .02, -.09), (.03, -.06, -.27), (.16, -.24, -.42), (.36, -.27, -.48), (.50, -.08, -.46), (.49, .10, -.40)], [.034, .028, .021, .016, .012, .008]), (1, 1, 1), 0, lambda p: .7 + .4 * noise(p, 30)), add(cone((.49, .06, -.40), (.44, .24, -.36), .046, .002), (.10, .07, .07, GLOSS), .010), add(cone((.49, .09, -.40), (.57, .03, -.41), .018, .002), (.10, .07, .07, GLOSS), .008), add(cone((.49, .09, -.40), (.42, .03, -.40), .018, .002), (.10, .07, .07, GLOSS), .008)]
    return mesh(L, (-.06, -.34, -.58), (.64, .28, -.04), .0066, 2200, .04)
@gear
def claws():      # лівий кулак: пазурі
    return mesh([add(curve([(.105, -.010, z), (.150, -.018, z * 1.2), (.180, -.045, z * 1.25)], [.010, .008, .001]), HORN) for z in (-.040, -.013, .013, .038)], (.08, -.07, -.07), (.21, .02, .07), .0036, 800, .02)
@gear
def hoof():       # ліва ратиця замість стопи (від foot_l)
    w = lambda p: .5 + .7 * noise(p * [2, .5, 2], 40); L = [add(cut(ell((0, -.045, .035), (.062, .062, .082)), box((0, -.13, 0), (.2, .043, .3)), box((0, -.08, .10), (.0065, .05, .07))), HORN, 0), add(ell((0, .015, -.005), (.060, .060, .062)), (1, 1, 1), .03, w)]
    r = np.random.default_rng(3)
    for i in range(26): a = r.uniform(0, 6.283); L.append(add(cap((np.sin(a) * .048, .03, np.cos(a) * .05), (np.sin(a) * .072, -.035, np.cos(a) * .080 + .01), .015, .003), (1, 1, 1), .008, w))
    return mesh(L, (-.11, -.10, -.12), (.11, .10, .15), .0050, 2400, .04)

@gear
def barrel():       # бочка замість лат; від spine_01 (y 1.072): дірки для рук і шиї, шпичаки по боках
    r0 = lambda y: .235 + .045 * np.cos(np.clip(y / .33, -1, 1) * 1.45); w = lambda p: (.5 + .7 * noise(p * [5, .5, 5], 12)) * (1 - .5 * (np.abs((np.arctan2(p[:, 0], p[:, 2]) * 3.02 + 9) % .5 - .25) > .225))
    q = lambda p: np.hypot(p[:, 0], p[:, 2] + .02); L = [add(lambda p: np.maximum(np.abs(q(p) - r0(p[:, 1] - .03)) - .014, np.abs(p[:, 1] - .03) - .33), (.26, .13, .055), 0, w), sub(mx(ell((.27, .27, -.06), (.10, .12, .11))), .01)]
    for y in (-.24, -.06, .30): L.append(add(lambda p, y=y: np.maximum(np.abs(q(p) - r0(y - .03) - .012) - .010, np.abs(p[:, 1] - y) - .022), IRON, .002, lambda p: .6 + .8 * noise(p, 18)))
    for y, n in ((-.15, 8), (.10, 8)):
        for i in range(n): a = (i + (.5 if y > 0 else 0)) / n * 6.283; u = V(np.sin(a), 0, np.cos(a)); c = V(0, y, -.02) + u * .27; L += [add(cone(c, c + u * .115, .024, .002), STEEL, .006)] if not (y > 0 and abs(u[0]) > .8) else []
    L += [add(mx(cap((.12, .34, .14), (.13, .47, -.02), .016)), LEATHER, .004), add(mx(cap((.12, .34, -.19), (.13, .47, -.06), .016)), LEATHER, .004), add(box((.07, -.02, .262), (.045, .035, .02), rot(y=14)), (.45, .36, .10), .003)]
    return mesh(L, (-.42, -.33, -.44), (.42, .50, .40), .0075, 9000, .05)
@gear
def maw():          # паща в череві пожирача (від spine_01, широке тіло); всередині горить вкрадена магія
    c = V(0, .04, .20); lip = (.20, .035, .05); L = [add(ell(c + (0, 0, -.05), (.175, .135, .085)), (.17, .05, .13), 0, lambda p: .7 + .5 * noise(p, 24))]
    ring_ = [c + V(np.cos(a) * .142, np.sin(a) * .100, .012 - .05 * np.cos(a) ** 2) for a in np.linspace(0, 6.283, 25)]; L += [add(curve(ring_, [.026]), lip, .02, lambda p: .7 + .5 * noise(p, 40)), sub(ell(c + (0, 0, .035), (.128, .086, .085)), .012, (.05, .004, .02)), add(ell(c + (0, 0, -.045), (.10, .066, .02)), (.22, .55, 1., GLOW))]
    for i in range(22): a = i / 22 * 6.283 + .1; b = c + V(np.cos(a) * .128, np.sin(a) * .088, .022 - .05 * np.cos(a) ** 2); k = .55 if i % 2 else .82; L.append(add(cone(b, c + V(np.cos(a) * .128 * (1 - k * .62), np.sin(a) * .088 * (1 - k * .80), .055 - .04 * np.cos(a) ** 2), .0135, .001), (.64, .55, .36, GLOSS), .003))
    L += [add(curve([c + (0, -.05, .0), c + (.02, -.085, .075), c + (.05, -.17, .095), (.02, -.20, .33)], [.034, .032, .024, .006]), (.50, .06, .14, GLOSS), .01, lambda p: .7 + .5 * noise(p, 40))]
    return mesh(L, (-.21, -.26, .02), (.21, .22, .38), .0050, 9000, .03)
@gear
def eyes():         # вогники в очницях черепа (від Head)
    return mesh([add(mx(ell((.030, .076, .072), (.0125, .0115, .010))), (1, 1, 1, GLOW))], (-.06, .05, .05), (.06, .10, .10), .0022, 500, .01)
@gear
def flame_neck():   # холодне полум'я замість голови (від neck_01)
    r = np.random.default_rng(4); L = [add(ell((0, .04, 0), (.055, .05, .055)), (1, 1, 1, .05))]
    for i in range(13): a = r.uniform(0, 6.28); h = r.uniform(.16, .40); d = V(np.sin(a), 0, np.cos(a)); L.append(add(curve([d * .035 + V(0, .02, 0), d * .060 + V(0, h * .45, 0), d * .02 + V(r.normal(0, .02), h, -.04)], [.034, .026, .002]), (1, 1, 1, .05), .02, lambda p: 1.1 - 1.6 * np.clip(p[:, 1], 0, .5)))
    return mesh(L, (-.14, -.03, -.16), (.14, .46, .14), .0060, 2600, .03)

@gear
def moon_back():    # великий місяць за плечима (від spine_03)
    c = V(0, .22, -.235); f = lambda p: np.maximum(np.maximum(np.hypot(p[:, 0], p[:, 1] - c[1]) - .335, .285 - np.hypot(p[:, 0], p[:, 1] - c[1] - .062)), np.abs(p[:, 2] - c[2]) - .013); L = [add(f, (.62, .70, .86, METAL), 0, lambda p: .8 + .3 * noise(p, 30))]
    for i in range(9): a = np.radians(-90 + (i - 4) * 24); q = c + V(np.cos(a) * .312, np.sin(a) * .312, .013); L += [add(sph(q, .0135 if i % 2 else .019), ICE, .001)]
    L += [add(sph(c + V(s * .326, .11, 0), .022), SILVER, .004) for s in (-1, 1)] + [add(cap((0, .02, -.13), (0, -.075, -.225), .016), SILVER, .006)]; return mesh(L, (-.37, -.15, -.27), (.37, .60, -.10), .0056, 5200, .03)
@gear
def needle_fan():   # віяло довгих голок за спиною (від spine_03)
    L = [add(box((0, .00, -.175), (.085, .125, .030), None, .02), (.10, .05, .13), 0, lambda p: .6 + .6 * noise(p, 30)), add(box((0, .06, -.180), (.092, .016, .036), None, .01), SILVER, .002)]
    for i in range(9): a = np.radians((i - 4) * 19); u = V(np.sin(a), np.cos(a), -.10); u /= np.linalg.norm(u); b = V(np.sin(a) * .05, .03, -.180); l = .47 - .012 * abs(i - 4) ** 1.6; L += [add(cap(b, b + u * l * .72, .0075, .0065), (.09, .05, .12, METAL), .001), add(cone(b + u * l * .70, b + u * l, .0110, .0012), (.72, .74, .80, METAL), .002), add(sph(b + u * l * .70, .0135), LILAC, .001)]
    return mesh(L, (-.50, -.16, -.27), (.50, .55, -.12), .0052, 7000, .02)
@gear
def vest():         # безрукавка з латок (від spine_03): кожен клапоть свій, шви суворою ниткою
    c = V(0, .010, -.020); f = lambda p: np.minimum(ell(c, (.178, .235, .142))(p), mx(ell((.065, .075, .035), (.090, .090, .078)))(p)); r = np.random.default_rng(3); a = r.uniform(-3.1, 3.1, 26); S = np.stack([np.sin(a) * .18, r.uniform(-.20, .17, 26), np.cos(a) * .14], 1); K = np.array([(.23, .12, .05), (.13, .17, .07), (.30, .19, .08), (.10, .075, .06), (.27, .07, .04), (.17, .15, .13)])[r.integers(0, 6, 26)]
    def clr(p):
        d = np.linalg.norm(p[:, None] - S[None], axis=2); i = d.argsort(1); g = d[np.arange(len(p)), i[:, 1]] - d[np.arange(len(p)), i[:, 0]]; st = (g < .016) & (np.sin((p[:, 0] + p[:, 1] * 1.3 + p[:, 2]) * 330) > .1); return np.where(st[:, None], np.array([[.62, .55, .40]]), K[i[:, 0]] * (.65 + .6 * noise(p, 34))[:, None] * np.where(g < .006, .35, 1.)[:, None])
    keep = lambda p: np.maximum.reduce([p[:, 1] - .150, -.205 - .012 * np.sin(p[:, 0] * 70) - p[:, 1], .098 - np.hypot((np.abs(p[:, 0]) - .235), (p[:, 1] - .10) * .85), np.where(p[:, 2] > 0, .030 + .10 * np.clip(p[:, 1] + .02, 0, 1) - np.abs(p[:, 0]), -1.)])
    L = [add(both(shell(lambda p: f(p) - .013, .009), keep), (1, 1, 1), 0, clr)] + [add(cap((-.052, y, .150), (.052, y - .012, .150), .0052), (.10, .06, .03), .001) for y in (.02, -.05, -.12)]; return mesh(L, (-.23, -.24, -.20), (.23, .18, .19), .0052, 12000, .03)
@gear
def warts():        # бородавки й мох на спині, плечах і грудях троля (від spine_03)
    r = np.random.default_rng(8); f = lambda q: ell((0, .02, -.022), (.172, .22, .135))(q[None])[0]; L = []
    for i in range(46):
        a = r.uniform(-3.1, 3.1); a = a if abs(a) > 1.2 or r.random() < .4 else np.pi - a; y = r.uniform(-.14, .17); q = V(np.sin(a) * .16 * np.sqrt(1 - (y / .24) ** 2), y, np.cos(a) * .128 * np.sqrt(1 - (y / .24) ** 2) - .022); k = r.uniform(.010, .023); L.append(add(ell(q, (k, k * .9, k)), (.30, .36, .13) if i % 3 else (.42, .30, .16), .006, lambda p: .7 + .6 * noise(p, 60)))
    return mesh(L, (-.21, -.20, -.19), (.21, .21, .16), .0050, 6500, .02)
@gear
def nose_warts():   # на голові (від Head)
    return mesh([add(sph(q, k), (.40, .42, .17), .003) for q, k in (((.018, .072, .150), .0085), ((-.044, .150, .098), .0095), ((.060, .130, .085), .0075), ((.072, .055, .070), .0095), ((-.066, .075, .080), .0070), ((-.03, .012, .108), .008), ((.030, .178, .072), .0085))], (-.10, -.01, .04), (.10, .20, .18), .0030, 1200, .01)
@gear
def leaf_cloak():   # плащ із листя: ряди листків від плечей до колін (від spine_03)
    r = np.random.default_rng(6); Q = []
    m = mesh([add(lambda p: np.maximum(np.maximum(np.abs(np.hypot(p[:, 0] / 1.35, p[:, 2] + .02) - .150 - .13 * np.clip(.12 - p[:, 1], 0, 1)) - .007, np.abs(p[:, 1] + .31) - .47), p[:, 2] + .035 + .05 * np.clip(-p[:, 1], 0, 1)), (.045, .085, .03), 0, lambda p: .6 + .6 * noise(p, 20))], (-.42, -.82, -.36), (.42, .20, .06), .0085, 3200, .04); P = []
    for y in np.arange(-.76, .17, .050):
        R = .160 + .13 * np.clip(.12 - y, 0, 1); n = int(18 + R * 60)
        for i in range(n): a = np.pi + (i + .5 * (int(y * 100) % 2)) / n * 3.5 - 1.75 + r.normal(0, .04); P.append((np.sin(a) * R * 1.37, y + r.normal(0, .010), np.cos(a) * R * 1.02 - .02))
    return join(m, leaves(P, .125, [(.10, .24, .05), (.15, .32, .07), (.07, .17, .045), (.24, .34, .09)], r, V(0, -.1, .05), 2.6))


# =============== ЗБРОЯ (руків'я в нулі, вздовж y) ===============
def grip_wrap(y0, y1, r=.017, c=LEATHER): return add(cyl((0, y0, 0), (0, y1, 0), r), c, .001, lambda p: .55 + .5 * (.5 + .5 * np.sin(p[:, 1] * 260 + np.arctan2(p[:, 0], p[:, 2]))))
def bladepl(P, th=.006, c=STEEL, edge=.018, x=0.):
    """Лезо в площині yz: обрис (z, y), до країв тоншає."""
    o = poly(P)
    def f(p): d = o(p[:, 2], p[:, 1]); return np.maximum(d, (np.abs(p[:, 0] - x) - th * np.clip(-d / edge + .12, .12, 1)) * .8)
    return add(f, c, .0, lambda p: .75 + .35 * noise(p * [1, 1, 1], 30) + .5 * ss(-.012, -.002, o(p[:, 2], p[:, 1])))
@gear
def o_Dagger_night():
    return mesh([bladepl([(.018, .06), (.024, .20), (.012, .34), (-.012, .43), (-.010, .30), (-.018, .18), (-.018, .06)], .005, (.10, .09, .13, METAL), .014), add(curve([(0, .045, -.05), (0, .055, 0), (0, .04, .055)], [.006, .009, .005]), SILVER, .003), grip_wrap(-.06, .05, .013), add(sph((0, -.07, 0), .015), LILAC, .001)], (-.03, -.1, -.07), (.03, .45, .07), .0036, 2000, .02)
@gear
def o_Sword_elf():
    """Вигнута ельфійська шабля."""
    return mesh([bladepl([(.016, .08), (.030, .25), (.034, .45), (.020, .66), (-.030, .84), (-.004, .62), (.002, .45), (-.004, .25), (-.016, .08)], .005, SILVER, .012), add(curve([(0, .085, -.055), (0, .07, 0), (0, .055, .055), (0, .02, .07)], [.005, .009, .008, .004]), GOLD, .003), grip_wrap(-.09, .065, .013, (.10, .25, .16)), add(curve([(0, -.09, 0), (0, -.115, .012), (0, -.11, .03)], [.013, .011, .004]), GOLD, .003)], (-.03, -.14, -.08), (.03, .87, .09), .0046, 2400, .02)
@gear
def o_Sword_duel():
    L = [add(both(poly_blade := cap((0, .10, 0), (0, .98, 0), .012, .0025), box((0, .5, 0), (.0055, .6, .05))), SILVER, 0), grip_wrap(-.09, .06, .012, (.05, .02, .07)), add(cap((0, .085, -.08), (0, .085, .08), .006), SILVER, .003), add(sph((0, -.105, 0), .018), SILVER, .004)] + [add(curve([(x * .3, .075, .01), (x, .02, .055), (x * .4, -.085, .03)], [.0048] * 3), SILVER, .002) for x in (-.03, 0, .03)] + [add(tor((0, .10, 0), .036, .006), SILVER, .002)]
    return mesh(L, (-.06, -.14, -.1), (.06, 1.0, .1), .0044, 2600, .02)
@gear
def o_Sword_rust():
    c = (.17, .10, .065, METAL); return mesh([bladepl([(.026, .08), (.030, .35), (.021, .41), (.027, .47), (.022, .68), (0, .80), (-.022, .68), (-.018, .55), (-.028, .50), (-.026, .30), (-.026, .08)], .0055, c, .013), add(box((0, .072, 0), (.012, .014, .085), None, .004), (.10, .07, .05, METAL), .002), grip_wrap(-.09, .06, .014), add(sph((0, -.105, 0), .020), c, .003)], (-.03, -.14, -.1), (.03, .82, .1), .0044, 2200, .02)
@gear
def o_Sword_light():
    return mesh([bladepl([(.034, .10), (.036, .60), (0, .92), (-.036, .60), (-.034, .10)], .008, (1., .72, .30, .16), .016), add(mx(curve([(0, .085, 0), (.0, .10, 0), (0, .10, 0)], [.02, .016, .01])), GOLD, .003), add(curve([(0, .135, -.12), (0, .095, -.05), (0, .085, 0), (0, .095, .05), (0, .135, .12)], [.004, .011, .015, .011, .004]), GOLD, .004), grip_wrap(-.11, .08, .015, (.45, .40, .30)), add(sph((0, -.13, 0), .023), GOLD, .003)], (-.03, -.17, -.14), (.03, .95, .14), .0052, 2600, .02)
@gear
def h_Sword_judge():
    return mesh([bladepl([(.052, .22), (.050, 1.12), (.030, 1.24), (-.030, 1.24), (-.050, 1.12), (-.052, .22)], .010, SILVER, .02), add(box((0, .62, 0), (.0095, .36, .007)), GOLD, .001), add(curve([(0, .235, -.17), (0, .20, -.07), (0, .19, 0), (0, .20, .07), (0, .235, .17)], [.009, .014, .019, .014, .009]), GOLD, .004), add(sph((0, .20, 0), .030), SUN, .001), grip_wrap(-.24, .18, .016, (.40, .34, .22)), add(sph((0, -.265, 0), .028), GOLD, .003)], (-.04, -.31, -.19), (.04, 1.27, .19), .0066, 3000, .03)
@gear
def h_Sword_fire():
    r = np.random.default_rng(3); L = [bladepl([(.062, .24), (.085, .5), (.060, .72), (.088, .95), (.050, 1.18), (0, 1.50), (-.050, 1.18), (-.088, .95), (-.060, .72), (-.085, .5), (-.062, .24)], .012, (1., .34, .04, .05), .03), add(box((0, .70, 0), (.014, .46, .016), None, .004), (.04, .02, .02, GLOSS), .004), add(curve([(0, .31, -.22), (0, .22, -.10), (0, .20, 0), (0, .22, .10), (0, .31, .22)], [.004, .022, .030, .022, .004]), IRON, .004), grip_wrap(-.24, .18, .020, (.10, .02, .02)), add(cone((0, -.24, 0), (0, -.34, 0), .026, .004), IRON, .004)]
    for i in range(16): y = .35 + i * .065; s = 1 if i % 2 else -1; L.append(add(curve([(0, y, s * .07), (0, y + .06, s * .115), (0, y + .13, s * .10)], [.020, .013, .001]), (1., .42, .06, .02), .012))
    return mesh(L, (-.05, -.36, -.25), (.05, 1.53, .25), .0075, 5000, .03)
@gear
def o_Axe_orc():
    w = lambda p: .55 + .6 * noise(p * [1, .2, 1], 40); L = [add(curve([(0, -.16, 0), (0, .15, .006), (0, .62, -.004)], [.019, .018, .021]), WOOD, 0, w), bladepl([(.02, .46), (.12, .36), (.20, .30), (.235, .45), (.215, .62), (.15, .70), (.10, .62), (.02, .60)], .013, (.20, .19, .19, METAL), .05), add(cone((0, .54, -.02), (0, .56, -.14), .022, .002), (.20, .19, .19, METAL), .006), add(box((0, .53, 0), (.024, .075, .030), None, .006), IRON, .004), grip_wrap(-.12, .02, .021), add(tor((0, .42, 0), .023, .008), LEATHER, .002)]
    return mesh(L, (-.04, -.19, -.16), (.04, .73, .25), .0054, 3200, .03)
@gear
def h_Axe_khan():
    w = lambda p: .55 + .6 * noise(p * [1, .2, 1], 40); B = [(.03, .82), (.14, .70), (.27, .60), (.34, .80), (.34, 1.02), (.27, 1.20), (.14, 1.10), (.03, 1.02)]
    L = [add(cyl((0, -.55, 0), (0, 1.22, 0), .023), (.10, .045, .02), 0, w), bladepl(B, .017, (.42, .30, .16, METAL), .06), bladepl([(-z, y) for z, y in B][::-1], .017, (.42, .30, .16, METAL), .06), add(box((0, .92, 0), (.034, .13, .040), None, .008), GOLD, .005), add(cone((0, 1.20, 0), (0, 1.46, 0), .028, .002), STEEL, .004), add(cone((0, -.55, 0), (0, -.66, 0), .026, .006), GOLD, .003)] + [add(tor((0, y, 0), .025, .009), GOLD, .001) for y in (.72, .30, -.30)] + [grip_wrap(-.24, .20, .026)]
    L += [add(cyl((-.020, .92, z), (.020, .92, z), .018), (.9, .16, .03, .1), .002) for z in (.12, -.12)]; return mesh(L, (-.06, -.68, -.36), (.06, 1.48, .36), .0085, 5000, .04)
@gear
def h_Hammer_king():
    w = lambda p: .55 + .6 * noise(p * [1, .2, 1], 40); c = (.30, .31, .34, METAL); L = [add(cyl((0, -.42, 0), (0, .92, 0), .024), (.12, .055, .025), 0, w), add(box((0, .92, 0), (.105, .115, .20), None, .02), c, .004, lambda p: .7 + .4 * noise(p, 20)), add(box((0, .92, .19), (.120, .130, .035), None, .012), GOLD, .003), add(box((0, .92, -.19), (.120, .130, .035), None, .012), GOLD, .003), grip_wrap(-.2, .18, .027), add(cone((0, 1.03, 0), (0, 1.14, 0), .035, .004), GOLD, .004), add(sph((0, -.44, 0), .038), GOLD, .003)]
    for s in (-1, 1):
        for a, b in (((.0, -.06), (.0, .06)), ((.0, .06), (.05, .01)), ((.05, .01), (.0, -.015)), ((-.055, -.05), (-.055, .05)), ((-.055, .05), (-.09, .0))): L.append(add(cap((s * .105, .92 + a[1], a[0]), (s * .105, .92 + b[1], b[0]), .008), (.35, .75, 1., .04), .0))
    return mesh(L, (-.14, -.49, -.25), (.14, 1.16, .25), .0072, 5200, .04)
@gear
def o_Hammer_rune():
    L = [add(cyl((0, -.14, 0), (0, .46, 0), .017), WOOD, 0, lambda p: .55 + .6 * noise(p * [1, .2, 1], 40)), add(box((0, .47, .0), (.044, .050, .095), None, .010), (.22, .23, .26, METAL), .003), add(box((0, .47, .098), (.049, .055, .014), None, .005), (1., .30, .04, .10), .001), grip_wrap(-.12, .06, .020), add(tor((0, .40, 0), .020, .007), GOLD, .001)]
    for s in (-1, 1): L += [add(cap((s * .044, .445, -.02), (s * .044, .50, -.02), .0045), (1., .45, .08, .02)), add(cap((s * .044, .50, -.02), (s * .044, .475, .02), .0045), (1., .45, .08, .02)), add(cap((s * .044, .475, .02), (s * .044, .445, -.01), .0045), (1., .45, .08, .02))]
    return mesh(L, (-.06, -.17, -.12), (.06, .54, .13), .0045, 2600, .03)
@gear
def o_Axe_pick():
    L = [add(cyl((0, -.18, 0), (0, .60, 0), .018), WOOD, 0, lambda p: .55 + .6 * noise(p * [1, .2, 1], 40)), add(curve([(0, .50, -.27), (0, .585, -.13), (0, .605, 0), (0, .585, .13), (0, .49, .30)], [.004, .020, .027, .020, .003]), STEEL, .003, lambda p: .7 + .5 * noise(p, 30)), add(box((0, .60, 0), (.024, .040, .034), None, .006), IRON, .004), grip_wrap(-.15, .06, .021)]
    return mesh(L, (-.04, -.21, -.29), (.04, .66, .32), .0050, 2400, .03)
@gear
def o_Hammer_club():
    r = np.random.default_rng(2); w = lambda p: .5 + .65 * noise(p * [1, .3, 1], 22); L = [add(curve([(0, -.20, 0), (0, .10, .01), (.01, .45, -.01), (.0, .86, .02)], [.024, .030, .062, .092]), WOOD, 0, w), add(tor((.005, .52, 0), .075, .014), IRON, .003), add(tor((.0, .76, .012), .092, .014), IRON, .003), grip_wrap(-.17, .06, .030)]
    for i in range(16): a = r.uniform(0, 6.283); y = r.uniform(.50, .90); R = .06 + (y - .45) * .08; u = V(np.cos(a), .1, np.sin(a)); L.append(add(cone(V(0, y, 0) + u * R, V(0, y, 0) + u * (R + .075), .012, .001), STEEL, .003))
    return mesh(L, (-.19, -.24, -.19), (.19, 1.0, .2), .0072, 4200, .04)
@gear
def o_Hammer_mace():
    L = [add(cyl((0, -.14, 0), (0, .48, 0), .016), IRON), add(sph((0, .54, 0), .062), IRON, .01, lambda p: .7 + .5 * noise(p, 30)), grip_wrap(-.12, .06, .020), add(sph((0, -.15, 0), .024), IRON, .003)] + [add(cone(V(0, .54, 0) + V(*u) * .05, V(0, .54, 0) + V(*u) * .115, .014, .001), IRON, .004) for u in [(1, 0, 0), (-1, 0, 0), (0, 0, 1), (0, 0, -1), (0, 1, 0), (.58, .58, .58), (-.58, .58, .58), (.58, .58, -.58), (-.58, .58, -.58), (.58, -.58, .58), (-.58, -.58, .58), (.58, -.58, -.58), (-.58, -.58, -.58)]]
    return mesh(L, (-.13, -.19, -.13), (.13, .67, .13), .0050, 3000, .03)
@gear
def o_Hammer_sun():
    L = [add(cyl((0, -.14, 0), (0, .52, 0), .014), (.42, .34, .20)), add(sph((0, .58, 0), .040), SUN, .002), add(tor((0, .58, 0), .075, .009, (1, 0, 0)), GOLD, .002), grip_wrap(-.10, .06, .018, (.45, .38, .28))] + [add(cone((0, .58 + np.sin(a) * .078, np.cos(a) * .078), (0, .58 + np.sin(a) * .125, np.cos(a) * .125), .010, .001), GOLD, .003) for a in np.linspace(0, 6.283, 9)[:-1]]
    return mesh(L, (-.06, -.17, -.14), (.06, .72, .14), .0046, 2400, .02)
@gear
def o_Hammer_stick(): return mesh([add(cap((0, -.12, 0), (0, .36, 0), .013, .015), WOOD), add(ell((0, .39, 0), (.040, .046, .040)), (.45, .36, .24), .006, lambda p: .7 + .4 * noise(p, 30)), add(tor((0, .345, 0), .018, .006), LEATHER, .002)], (-.05, -.15, -.05), (.05, .45, .05), .0042, 900, .02)
@gear
def o_mug():
    L = [add(cut(cyl((0, -.075, .06), (0, .085, .06), .058, .062), cyl((0, -.05, .06), (0, .12, .06), .049, .052)), (.24, .115, .045), 0, lambda p: (.6 + .5 * noise(p * [1, .2, 1], 40)) * (1 - .5 * (np.abs(np.sin(np.arctan2(p[:, 0], p[:, 2] - .06) * 6)) < .12))), add(both(shell(lambda p: np.hypot(p[:, 0], p[:, 2] - .06) - .062, .005), uni(box((0, .06, .06), (.1, .009, .1)), box((0, -.05, .06), (.1, .009, .1)))), IRON, .001), add(curve([(0, .055, .0), (0, .045, -.040), (0, -.03, -.040), (0, -.045, .0)], [.0095] * 4), IRON, .003)]
    r = np.random.default_rng(1); L += [add(sph((r.uniform(-.04, .04), .088 + r.uniform(0, .018), .06 + r.uniform(-.04, .04)), r.uniform(.015, .024)), (.80, .74, .60), .010) for _ in range(12)]; return mesh(L, (-.08, -.09, -.06), (.08, .14, .14), .0040, 2600, .02)
@gear
def c_gun():
    """Гном'яча рушниця: ложе, ствол із розтрубом, кремінь."""
    w = lambda p: .55 + .6 * noise(p * [1, .15, 1], 40); L = [add(curve([(0, -.36, -.035), (0, -.20, -.010), (0, -.04, .018), (0, .20, .028), (0, .46, .030)], [.045, .032, .022, .024, .019]), WOOD, 0, w), add(cut(lathe([(0, -.02), (.027, -.02), (.024, .3), (.022, .70), (.036, .84), (0, .84)], (0, 0, .058), 1), cyl((0, .74, .058), (0, .9, .058), .016, .030)), (.30, .30, .33, METAL), .002), add(box((0, .02, .050), (.030, .055, .022), None, .006), BRONZE, .003), add(curve([(.028, .0, .055), (.034, -.035, .085), (.030, -.01, .108)], [.009, .009, .006]), IRON, .003), add(curve([(0, -.05, .0), (0, -.075, -.04), (0, -.02, -.045), (0, .02, .0)], [.0055] * 4), BRONZE, .002), add(box((0, -.375, -.038), (.026, .012, .050), None, .005), BRONZE, .003)] + [add(tor((0, y, .045), .030, .0075), BRONZE, .002) for y in (.18, .42)]
    return mesh(L, (-.06, -.41, -.1), (.06, .87, .13), .0052, 4200, .03)
@gear
def c_rocket():
    """Труба ракетника."""
    L = [add(cut(cyl((0, -.42, .03), (0, .62, .03), .062, .070), cyl((0, .30, .03), (0, .70, .03), .052, .060), cyl((0, -.5, .03), (0, -.36, .03), .05)), (.22, .13, .06), 0, lambda p: .5 + .6 * noise(p, 14)), add(cone((0, .56, .03), (0, .74, .03), .048, .004), (.55, .06, .03), .001)] + [add(both(shell(lambda p: np.hypot(p[:, 0], p[:, 2] - .03) - .068, .010), box((0, y, .03), (.1, .017, .1))), [IRON, BRONZE][i % 2], .002) for i, y in enumerate((-.36, -.12, .14, .38, .58))] + [add(box((0, .06, .115), (.010, .035, .022)), IRON, .003), add(cap((0, .0, -.02), (0, -.035, -.10), .015), WOOD, .004), add(cap((0, .30, -.02), (0, .28, -.09), .014), WOOD, .004), add(curve([(.04, -.38, .07), (.07, -.46, .09), (.05, -.54, .07)], [.006, .005, .004]), (.6, .5, .3), .002), add(sph((.05, -.55, .07), .013), FIRE)]
    return mesh(L, (-.1, -.58, -.13), (.1, .76, .16), .0066, 5000, .04)
def shaft(y0, y1, c=WOOD, r=.0185): return add(curve([(0, y0, 0), (.006, (y0 * 2 + y1) / 3, .003), (-.005, (y0 + 2 * y1) / 3, -.003), (0, y1, 0)], [r * 1.1, r, r, r * 1.05]), c, 0, lambda p: .5 + .65 * noise(p * [1, .2, 1], 40))
@gear
def s_leaf():
    L = [shaft(-1.05, .72, (.36, .30, .22))] + [add(curve([(0, .66, 0), (np.cos(a) * .075, .80, np.sin(a) * .075), (np.cos(a) * .05, .95, np.sin(a) * .05), (0, 1.0, 0)], [.012, .009, .006, .002]), (.36, .30, .22), .004) for a in (0, 2.1, 4.2)] + [add(sph((0, .83, 0), .036), LEAFG)]
    r = np.random.default_rng(4); L += [add(ell(V(0, .74, 0) + V(np.cos(a), .4 * r.uniform(-1, 1), np.sin(a)) * .075, (.040, .007, .019), rot(y=-np.degrees(a), z=r.uniform(-20, 50))), (.10, .38, .16), .002) for a in r.uniform(0, 6.283, 13)]
    return mesh(L, (-.14, -1.08, -.14), (.14, 1.02, .14), .0066, 3200, .03)
@gear
def s_owl():
    L = [shaft(-1.05, .78, (.20, .13, .08)), add(curve([(0, .74, 0), (0, .86, .06), (0, 1.0, .02), (0, 1.02, -.09), (0, .92, -.11)], [.017, .015, .013, .010, .003]), (.20, .13, .08), .004), add(ell((0, .92, -.015), (.030, .040, .030)), (1., .55, .08, .04))] + [add(ell((s * .035, .60 - i * .05, -.02), (.017, .060, .005), rot(z=s * 14, y=i * 40)), [(.42, .34, .24), (.18, .12, .08)][i % 2], .002) for i in range(3) for s in (-1, 1)]
    return mesh(L, (-.08, -1.08, -.14), (.08, 1.05, .1), .0060, 2800, .03)
@gear
def s_spider():
    d = (.05, .035, .07, GLOSS); L = [shaft(-1.05, .74, d), add(ell((0, .86, 0), (.050, .064, .050)), LILAC), add(sph((0, .77, 0), .030), d, .006)] + [add(curve([(0, .77, 0), (np.cos(a) * .105, .84 + .02 * (i % 2), np.sin(a) * .105), (np.cos(a) * .06, .98, np.sin(a) * .06)], [.009, .0075, .0015]), SILVER, .003) for i, a in enumerate(np.linspace(0, 6.283, 9)[:-1])]
    return mesh(L, (-.13, -1.08, -.13), (.13, 1.0, .13), .0062, 3400, .03)
@gear
def s_totem():
    u, j = skull(); L = [shaft(-1.05, .80, (.22, .12, .06), .021), add(cap((0, .70, -.12), (0, .70, .12), .012), WOOD, .003)]
    r = np.random.default_rng(1)
    for i, z in enumerate((-.11, .11, -.07, .08)): L += [add(cap((0, .70, z), (.0, .56, z + r.normal(0, .01)), .004), LEATHER), add(ell((0, .50, z), (.016, .055, .005), rot(y=30 * i)), [(.50, .10, .04), (.62, .50, .32)][i % 2], .002)]
    L += [add(tor((0, y, 0), .024, .009), [(.5, .08, .04), (.08, .25, .28)][i % 2], .001) for i, y in enumerate((.62, .58, .54, .2, .16))]; m = mesh(L, (-.06, -1.08, -.16), (.06, .84, .16), .0062, 2600, .03); return join(m, move(u, (0, .80, -.01), s=1.05), move(twin(horn([(.05, .13, .0), (.12, .16, -.01), (.15, .24, .01)], [.014, .011, .0015], step=.0044, tri=360, pad=.03)), (0, .82, 0)))
@gear
def s_ice():
    d = (.06, .07, .10, METAL); L = [shaft(-1.05, .70, d), add(curve([(0, .66, 0), (0, .80, .11), (0, .98, .10), (0, 1.08, .0)], [.017, .015, .011, .002]), d, .004), add(curve([(0, .66, 0), (0, .80, -.11), (0, .98, -.10), (0, 1.08, .0)], [.017, .015, .011, .002]), d, .004)] + [add(cap((x, .86, z), (x * 3.2, .86 + h, z * 3.2), .028, .001), (.35, .78, 1., .06), .004) for x, z, h in ((0, 0, .15), (.012, .008, .10), (-.012, .010, .09), (.0, -.014, .11))] + [add(sph((0, .85, 0), .040), (.35, .78, 1., .06), .004)]
    return mesh(L, (-.09, -1.08, -.15), (.09, 1.11, .15), .0064, 3000, .03)
@gear
def s_dream():
    r = np.random.default_rng(2); L = [shaft(-1.0, .70, (.16, .08, .05)), add(curve([(0, .66, 0), (0, .82, .02), (0, .92, .12), (0, .86, .22), (0, .78, .22)], [.017, .015, .012, .009, .005]), (.16, .08, .05), .004)]
    for i, (z, y, c) in enumerate(((.22, .66, (.45, .15, .9, .1)), (.14, .76, (.1, .75, .8, .1)), (.02, .60, (.95, .45, .1, .1)))): L += [add(cap((0, y + .14, z), (0, y + .05, z), .003), LEATHER), add(ell((0, y, z), (.033, .040, .033)), c), add(cyl((0, y + .035, z), (0, y + .065, z), .011), (.35, .22, .12), .003)]
    return mesh(L, (-.06, -1.03, -.06), (.06, .96, .29), .0056, 3000, .03)
@gear
def l_trident():
    L = [shaft(-1.05, .95), add(box((0, .97, 0), (.013, .018, .105), None, .005), IRON, .004)] + [add(curve([(0, .97, z), (0, 1.12, z * 1.15), (0, 1.30, z)], [.012, .010, .001]), IRON, .004) for z in (-.095, 0, .095)] + [add(cone((0, 1.24, z), (0, 1.18, z + .035), .008, .001), IRON, .003) for z in (-.095, 0, .095)] + [add(tor((0, .90, 0), .021, .008), LEATHER, .001)]
    return mesh(L, (-.04, -1.08, -.13), (.04, 1.33, .15), .0066, 2600, .03)
@gear
def l_spear_gold():
    return mesh([shaft(-1.05, 1.0, (.55, .46, .32), .017), bladepl([(0, 1.02), (.055, 1.14), (.040, 1.30), (0, 1.50), (-.040, 1.30), (-.055, 1.14)], .011, GOLD, .025), add(tor((0, 1.02, 0), .024, .011), GOLD, .002), add(curve([(0, 1.05, -.10), (0, 1.02, -.04), (0, 1.02, .04), (0, 1.05, .10)], [.003, .010, .010, .003]), GOLD, .003), add(sph((0, 1.06, 0), .018), SUN, .001)], (-.04, -1.08, -.12), (.04, 1.52, .12), .0070, 2600, .03)
@gear
def l_spear_dark():
    d = (.09, .09, .11, METAL); return mesh([shaft(-1.05, 1.0, (.04, .03, .04), .018), bladepl([(0, 1.0), (.060, 1.06), (.035, 1.20), (.050, 1.28), (0, 1.52), (-.050, 1.28), (-.035, 1.20), (-.060, 1.06)], .010, d, .022), add(cone((0, 1.05, .02), (0, .96, .13), .012, .001), d, .004), add(cone((0, 1.05, -.02), (0, .96, -.13), .012, .001), d, .004)], (-.04, -1.08, -.15), (.04, 1.54, .15), .0070, 2400, .03)
@gear
def l_quill():
    """Перо завдовжки зі спис: ним писарі й б'ються."""
    n = lambda p: .55 + .55 * noise(p * [1, 3.5, 1], 24); o = poly([(0, -.10), (.055, .12), (.10, .55), (.075, .95), (.0, 1.32), (-.045, 1.05), (-.075, .60), (-.050, .15)]); L = [add(curve([(0, -.95, 0), (0, -.2, .012), (0, .55, .0), (0, 1.25, -.035)], [.004, .015, .011, .003]), (.60, .50, .34)), add(lambda p: np.maximum(o(p[:, 2] - .02 * np.sin(p[:, 1] * 2.), p[:, 1]) + .010 * np.sin(p[:, 1] * 95 + np.abs(p[:, 2]) * 60) * (np.abs(p[:, 2]) > .02), np.abs(p[:, 0]) - .0052), (.055, .035, .07), .002, n), add(cone((0, -.93, 0), (0, -1.08, 0), .010, .001), IRON, .002)]
    return mesh(L, (-.03, -1.1, -.12), (.03, 1.35, .14), .0068, 3800, .03)
@gear
def p_scythe():
    """Коса Смерті: древко з хребців, лезо на пів постаті."""
    L = [add(curve([(0, -1.05, .02), (0, -.35, -.03), (0, .35, .02), (0, .98, -.02)], [.024, .022, .022, .026]), (.05, .04, .045), 0, lambda p: .6 + .6 * noise(p, 30))] + [add(ell((0, -.95 + i * .115, .0 + .02 * np.sin(i * 1.3)), (.030, .018, .030)), (.42, .35, .24), .006) for i in range(16)]
    q, _ = bez(np.array([(0, .96, .02), (0, 1.12, .35), (0, 1.02, .75), (0, .70, 1.05)]), np.ones(4), 30); up = q[:, [2, 1]]; lo = up[::-1] + np.stack([np.linspace(0, .0, 30), -np.sin(np.linspace(0, 1, 30) * np.pi * .52) * .24], 1); L += [bladepl(np.concatenate([up, lo]), .010, (.30, .34, .40, METAL), .05), add(box((0, .97, .03), (.030, .060, .055), None, .010), IRON, .006), add(cone((0, 1.0, -.02), (0, 1.12, -.16), .022, .001), IRON, .005)]
    return mesh(L, (-.05, -1.09, -.19), (.05, 1.18, 1.1), .0078, 5500, .04)
@gear
def whip():
    L = [grip_wrap(-.10, .12, .016, (.05, .02, .02)), add(sph((0, -.11, 0), .020), IRON, .002), add(curve([(0, .12, 0), (0, .24, .06), (.05, .22, .22), (.07, .02, .32), (.02, -.24, .30), (-.05, -.42, .14), (-.02, -.50, -.06), (.05, -.52, -.22)], [.014, .013, .012, .011, .010, .009, .007, .003]), (.10, .03, .02), .003, lambda p: .6 + .6 * (.5 + .5 * np.sin((p[:, 0] + p[:, 1] + p[:, 2]) * 160)))] + [add(cone(q, V(*q) + V(*u) * .03, .005, .0008), STEEL, .001) for q, u in (((.07, .02, .32), (1, 0, .3)), ((.02, -.24, .30), (0, 0, 1)), ((-.05, -.42, .14), (-1, -.3, 0)), ((-.02, -.50, -.06), (0, -1, 0)), ((.05, -.52, -.22), (0, -.3, -1)))]
    return mesh(L, (-.09, -.57, -.27), (.12, .28, .37), .0052, 2800, .03)
@gear
def o_trumpet():
    return mesh([add(cut(lathe([(0, -.16), (.012, -.16), (.011, .30), (.018, .44), (.040, .54), (.082, .60), (0, .60)], (0, 0, 0), 1), lathe([(0, .46), (.012, .46), (.034, .55), (.076, .605), (0, .62)], (0, 0, 0), 1)), GOLD, 0, lambda p: .8 + .3 * noise(p, 20)), add(tor((0, .30, 0), .014, .006), GOLD, .002), add(tor((0, .10, 0), .014, .006), GOLD, .002), add(lambda p: np.maximum(np.maximum(np.abs(p[:, 1] - .20) - .10, np.abs(p[:, 0] - .006 * np.sin(p[:, 2] * 40)) - .004), np.maximum(-p[:, 2] + .012, p[:, 2] - .24 + np.abs(p[:, 1] - .2) * .4)), (.62, .54, .38), .001, lambda p: .8 + .3 * noise(p, 20))], (-.09, -.18, -.09), (.09, .63, .26), .0048, 2800, .02)
@gear
def slingshot():
    return mesh([add(curve([(0, -.13, 0), (0, .02, 0), (0, .08, 0)], [.018, .016, .018]), WOOD, 0, lambda p: .6 + .5 * noise(p, 30)), add(mx(curve([(0, .07, 0), (.05, .13, .0), (.065, .22, .0)], [.017, .014, .012])), WOOD, .008), add(mx(curve([(.065, .21, 0), (.04, .16, -.10), (.012, .13, -.17)], [.006] * 3)), (.35, .08, .05), .002), add(ell((0, .13, -.175), (.026, .020, .012)), LEATHER, .003), add(sph((0, .135, -.155), .020), (.30, .28, .26), .002)], (-.09, -.16, -.21), (.09, .25, .04), .0042, 1700, .02)
@gear
def net():        # згорнута сітка в лівій руці
    r = np.random.default_rng(4); L = []
    for i in range(9): a = i / 9 * 6.283; L.append(add(curve([(0, .06, 0), (np.cos(a) * .10, -.05, np.sin(a) * .10), (np.cos(a + .4) * .16, -.28, np.sin(a + .4) * .16), (np.cos(a + .2) * .13, -.52, np.sin(a + .2) * .13)], [.008, .007, .007, .006]), (.40, .30, .17), .002))
    for y, R in ((-.05, .10), (-.13, .125), (-.21, .15), (-.29, .162), (-.38, .155), (-.47, .140)): L.append(add(tor((0, y, 0), R, .0062), (.40, .30, .17), .002))
    L += [add(sph((np.cos(a) * .135, -.53, np.sin(a) * .135), .017), IRON, .002) for a in np.linspace(0, 6.283, 10)[:-1]]; return mesh(L, (-.2, -.56, -.2), (.2, .09, .2), .0058, 6500, .03)
@gear
def lantern():    # ліхтар у руці: звисає
    L = [add(tor((0, .0, 0), .030, .006, (1, 0, 0)), IRON), add(cone((0, -.05, 0), (0, -.115, 0), .012, .060), IRON, .003), add(cyl((0, -.24, 0), (0, -.262, 0), .058), IRON, .002), add(cyl((0, -.225, 0), (0, -.125, 0), .036), (1., .48, .08, GLOW))] + [add(cap((np.cos(a) * .050, -.115, np.sin(a) * .050), (np.cos(a) * .050, -.25, np.sin(a) * .050), .006), IRON, .002) for a in np.linspace(0, 6.283, 7)[:-1]]
    return mesh(L, (-.08, -.28, -.08), (.08, .05, .08), .0046, 2400, .02)
@gear
def watch():
    L = [add(curve([(0, .0, 0), (.02, -.10, .01), (0, -.20, 0)], [.0055] * 3), GOLD), add(cyl((0, -.275, -.014), (0, -.275, .014), .072), GOLD, .003), add(cyl((0, -.275, .012), (0, -.275, .017), .060), (.75, .70, .58)), add(cap((0, -.275, .019), (0, -.232, .019), .0045), (.02, .02, .02)), add(cap((0, -.275, .019), (.028, -.262, .019), .0045), (.02, .02, .02))] + [add(sph((np.sin(a) * .049, -.275 + np.cos(a) * .049, .017), .0050), (.02, .02, .02)) for a in np.linspace(0, 6.283, 13)[:-1]]
    return mesh(L, (-.09, -.36, -.03), (.09, .02, .04), .0038, 2600, .02)
@gear
def scales():
    L = [add(cap((0, .02, 0), (0, -.10, 0), .007), GOLD), add(curve([(-.17, -.13, 0), (0, -.09, 0), (.17, -.13, 0)], [.006, .010, .006]), GOLD, .003)]
    for s in (-1, 1): L += [add(cap((s * .17, -.13, 0), (s * .17 + d, -.33, e), .0028), GOLD) for d, e in ((.05, 0), (-.05, 0), (0, .05), (0, -.05))] + [add(cut(ell((s * .17, -.33, 0), (.065, .030, .065)), ell((s * .17, -.32, 0), (.058, .026, .058)), box((s * .17, -.28, 0), (.1, .045, .1))), GOLD, .001)]
    L += [add(sph((.17, -.335, 0), .022), SUN)]; return mesh(L, (-.25, -.38, -.09), (.25, .05, .09), .0050, 2800, .02)


# =============== ЩИТИ (ліва кисть, лицем уперед z+) ===============
def shield_plane(o, th, bulge=.05): return lambda p: np.maximum(o(p[:, 0], p[:, 1]), np.abs(p[:, 2] + bulge * ((p[:, 0] / .3) ** 2 + (p[:, 1] / .5) ** 2) - .0) - th)
@gear
def sh_tower():
    o = poly([(-.25, -.46), (.25, -.46), (.27, .30), (.17, .46), (-.17, .46), (-.27, .30)]); rim = lambda p: np.abs(o(p[:, 0], p[:, 1]) + .022) - .024; w = lambda p: .6 + .5 * noise(p * [1, .25, 1], 26)
    L = [add(shield_plane(o, .014), (.14, .065, .03), 0, w), add(both(shield_plane(o, .024), rim), IRON, .002, lambda p: .7 + .5 * noise(p, 26)), add(both(shield_plane(o, .023), uni(lambda p: np.abs(p[:, 1] - .02) - .035, lambda p: np.abs(p[:, 0]) - .030)), IRON, .002), add(ell((0, .02, .02), (.085, .085, .055)), GOLD, .006), add(cone((0, .02, .05), (0, .02, .12), .030, .006), GOLD, .008)] + [add(sph((x, y, .015), .012), GOLD, .002) for x in (-.21, .21) for y in (-.40, -.2, .0, .2)]
    L += [add(both(shield_plane(o, .026), lambda p, a=a, b=b: cap((a[0], a[1], 0), (b[0], b[1], 0), .012)(p * [1, 1, .0])), GOLD, .001) for a, b in (((.09, .16), (.15, .30)), ((.15, .30), (.21, .16)), ((-.09, .16), (-.15, .30)), ((-.15, .30), (-.21, .16)))]
    return mesh(L, (-.3, -.5, -.18), (.3, .5, .15), .0082, 7000, .04)
@gear
def sh_sun():
    o = lambda x, y: np.hypot(x, y) - .33; L = [add(shield_plane(o, .012, .06), (.62, .58, .50, METAL), 0, lambda p: .8 + .3 * noise(p, 20)), add(both(shield_plane(o, .022, .06), lambda p: np.abs(np.hypot(p[:, 0], p[:, 1]) - .31) - .022), GOLD, .002), add(ell((0, 0, .015), (.085, .085, .045)), SUN, .003)]
    for i in range(16): a = i / 16 * 6.283; u = V(np.cos(a), np.sin(a), 0); L.append(add(both(shield_plane(lambda x, y: np.hypot(x, y) - .29, .020, .06), lambda p, u=u, i=i: cap(u * .09, u * (.27 if i % 2 == 0 else .19), .020, .001)(p * [1, 1, 0])), GOLD, .002))
    return mesh(L, (-.36, -.36, -.12), (.36, .36, .08), .0072, 6500, .03)
@gear
def sh_demon():
    o = poly([(0, -.52), (.14, -.32), (.25, -.05), (.30, .28), (.18, .24), (.10, .36), (0, .26), (-.10, .36), (-.18, .24), (-.30, .28), (-.25, -.05), (-.14, -.32)]); w = lambda p: .55 + .7 * noise(p, 20); L = [add(shield_plane(o, .016, .06), IRON, 0, w), add(both(shield_plane(o, .026, .06), lambda p: np.abs(o(p[:, 0], p[:, 1]) + .016) - .018), (.16, .05, .03, METAL), .002, w)]
    # обличчя: очі й паща з жаром
    L += [sub(mx(box((.085, .09, .03), (.045, .016, .05), rot(z=22))), .004), add(both(mx(box((.085, .09, .0), (.047, .018, .012), rot(z=22))), shield_plane(o, .012, .06)), FIRE), add(ell((0, .0, .02), (.030, .07, .035)), IRON, .02, w)]
    for i in range(6): x = -.10 + i * .04; L.append(add(cone((x, -.09 - .3 * abs(x), .02), (x, -.17 - .2 * abs(x), .03), .014, .001), (.45, .36, .24), .002))
    L += [add(cap((-.12, -.12, .008), (.12, -.12, .008), .012), FIRE, .0)]; L += [add(cone((s * .27, .24, .0), (s * .37, .42, .03), .022, .001), HORN, .006) for s in (-1, 1)]
    return mesh(L, (-.4, -.55, -.12), (.4, .45, .09), .0080, 7000, .04)
@gear
def sh_bone():
    o = lambda x, y: np.hypot(x, y * .95) - .29; r = np.random.default_rng(4); hole = [(.12, .13), (-.16, -.05)]; L = [add(cut(shield_plane(o, .013), *[lambda p, h=h: np.hypot(p[:, 0] - h[0], p[:, 1] - h[1]) - .035 - .012 * noise(p, 30) for h in hole], box((.30, -.2, 0), (.08, .1, .2), rot(z=30))), (.15, .10, .065), 0, lambda p: (.45 + .7 * noise(p * [4, .3, 1], 16))), add(both(shield_plane(o, .020), lambda p: np.abs(np.hypot(p[:, 0], p[:, 1] * .95) - .272) - .020), (.16, .10, .07, METAL), .002, lambda p: .5 + .8 * noise(p, 26)), add(ell((0, 0, .012), (.075, .075, .045)), (.17, .11, .08, METAL), .004, lambda p: .5 + .8 * noise(p, 26))]
    return mesh(L, (-.32, -.33, -.1), (.32, .33, .08), .0074, 4500, .03)
@gear
def sh_orc():
    r = np.random.default_rng(2); o = poly([(-.22, -.30), (-.08, -.36), (.10, -.33), (.24, -.27), (.28, .05), (.21, .30), (.05, .36), (-.12, .33), (-.26, .26), (-.28, -.02)]); L = [add(shield_plane(o, .016), (.20, .11, .055), 0, lambda p: (.5 + .6 * noise(p * [5, .3, 1], 14)) * (1 - .5 * (np.abs(((p[:, 0] + .28) % .112) - .056) > .050))), add(both(shield_plane(o, .026), lambda p: np.abs(p[:, 1] - .18 - .1 * p[:, 0]) - .028), IRON, .002), add(both(shield_plane(o, .026), lambda p: np.abs(p[:, 1] + .19 - .06 * p[:, 0]) - .028), IRON, .002)]
    u, _ = skull(); L += [add(cone((s * .2, y, .02), (s * .26, y, .11), .017, .001), IRON, .004) for s in (-1, 1) for y in (.18, -.19)]; return join(mesh(L, (-.31, -.39, -.1), (.31, .39, .13), .0080, 4500, .04), move(u, (0, -.08, .035), s=1.15))


if __name__ == '__main__':
    who = sys.argv[1:] or list(G); t0 = time.time()
    import importlib
    for mod in ('beasts', 'frames'):
        try: m = importlib.import_module(mod); G.update({k: v for k, v in m.G.items()})
        except ModuleNotFoundError: pass
    for k in (sys.argv[1:] or list(G)):
        t = time.time()
        try: m = G[k]()
        except Exception as e:
            import traceback; print('ПОМИЛКА', k, repr(e)[:160], traceback.extract_tb(e.__traceback__)[-1].line[:120] if 0 else [f.lineno for f in traceback.extract_tb(e.__traceback__) if 'gear' in f.filename or 'beasts' in f.filename]); continue
        if m is None: continue
        ps = m if isinstance(m, list) else [('Mesh', m)]
        glb(OUT + k + '.glb', ps); print(f"{k:16s} {sum(len(q['f']) for _, q in ps):6d} трикутників  {time.time() - t:.1f} с", flush=True)
    print('разом', round(time.time() - t0), 'с')
