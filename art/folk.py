"""Тіла й голови народів. Основа — тіла Universal Base Characters та голови, вже намальовані heads.py (Quaternius, CC0), решта виліплена тут.
python3 art/folk.py bodies <тека Base Characters> ; python3 art/folk.py heads [назва…]"""
import sys
from skinlib import *
import skinlib
from sdf import *

HERE = os.path.dirname(os.path.abspath(__file__)); OUT = os.path.join(HERE, '../game/assets/races/'); os.makedirs(OUT, exist_ok=True)
FACE = dict(Male=dict(eye=(.0345, 1.699), brow=1.7155, nose=1.655, mouth=1.6245, chin=1.578, ear=1.68, hair=1.762, top=1.81),
            Female=dict(eye=(.038, 1.6555), brow=1.6745, nose=1.6145, mouth=1.584, chin=1.540, ear=1.64, hair=1.722, top=1.766))
def g(x, s): return np.exp(-(x / s) ** 2)


def rests(src):
    """Місця й повороти кісток спокою за назвами."""
    G = src.g; ibm = src.acc(G['skins'][0]['inverseBindMatrices']).reshape(-1, 4, 4).transpose(0, 2, 1).astype(np.float64)
    return {G['nodes'][j]['name']: np.linalg.inv(m) for j, m in zip(G['skins'][0]['joints'], ibm)}, [G['nodes'][j]['name'] for j in G['skins'][0]['joints']]


# ---------- тіла ----------
def bodies(folder):
    for sex, name, tex in (('m', 'Superhero_Male', ('T_Superhero_Male_Dark', 'T_Superhero_Male_Normal', 'T_Superhero_Male_Roughness')), ('f', 'Superhero_Female', ('T_Superhero_Female_Dark_BaseColor', 'T_Superhero_Female_Normal', 'T_Superhero_Female_Roughness'))):
        skinlib.CH = folder.rstrip('/') + '/'; s = Src(name + '_FullBody'); R0, J0 = rests(s)
        skinlib.CH = os.path.join(HERE, '../game/assets/chars/'); base = Src(('Male' if sex == 'm' else 'Female') + '_Peasant'); R1, J1 = rests(base)
        m = max((p for q in s.g['meshes'] for p in s.prims(q['name'])), key=lambda p: len(p['pos']))
        # чуже тіло стає на кістки наших людей
        T = np.stack([R1[n] @ np.linalg.inv(R0[n]) for n in J0]); P = np.concatenate([m['pos'], np.ones((len(m['pos']), 1))], 1)
        m['pos'] = np.einsum('vk,vkij,vj->vi', m['w'], T[m['j']], P)[:, :3].astype(np.float32); m['nrm'] = smooth_normals(m['pos'], m['tri'])
        re = np.array([J1.index(n) for n in J0]); m['j'] = re[m['j']]
        top = m['j'][np.arange(len(m['j'])), m['w'].argmax(1)]; nm = np.array(J1)[top]
        def kind(n):
            if n in ('Head',): return 'Head'
            if n == 'neck_01' or n.startswith(('spine', 'clavicle')): return 'Torso'
            if n.startswith(('foot', 'ball')): return 'Feet'
            if n.startswith(('thigh', 'calf', 'pelvis')): return 'Legs'
            return 'Arms'
        k = np.array([kind(n) for n in nm]); ks = ['Torso', 'Arms', 'Legs', 'Feet']
        # трикутник іде туди, куди більшість його вершин; шия лишається до підборіддя, щоб голова сіла без щілини
        F = FACE['Male' if sex == 'm' else 'Female']; out = []
        tk = np.where(k[m['tri'][:, 0]] == k[m['tri'][:, 1]], k[m['tri'][:, 0]], k[m['tri'][:, 2]]); hi = m['pos'][m['tri']][:, :, 1].max(1)
        for q in ks:
            t = m['tri'][(tk == q) & (hi < F['chin'] + .005)]; ids, inv = np.unique(t, return_inverse=True)
            out.append((f'Folk_{q}', [dict(mat='Skin', pos=m['pos'][ids], nrm=m['nrm'][ids], uv=m['uv'][ids], j=m['j'][ids], w=m['w'][ids], tri=inv.reshape(-1, 3))]))
        write_glb(OUT + f'body_{sex}.glb', base, out, [dict(name='Skin', pbrMetallicRoughness=dict(metallicFactor=0))], [])
        c, n, r = [cv2.imread(folder.rstrip('/') + '/' + t + '.png') for t in tex]
        c = cv2.cvtColor(c, cv2.COLOR_BGR2RGB) / 255.; n = cv2.cvtColor(n, cv2.COLOR_BGR2RGB) / 255.; r = r[..., 1] / 255.
        save(OUT + f'body_{sex}_c.jpg', c, 90); save(OUT + f'body_{sex}_n.jpg', n, 92); save(OUT + f'body_{sex}_r.jpg', np.stack([np.ones_like(r), np.clip(r * .8 + .1, 0, 1), np.zeros_like(r)], -1)[::2, ::2], 88)
        print('тіло', sex, [(a, len(b[0]['tri'])) for a, b in out])


# ---------- голови ----------
def shape(p, sex, l):
    """Ліпить обличчя: кожен рядок (що, сила)."""
    f = FACE[sex]; p = p.copy(); ex, ey = f['eye']
    for k, v in l:
        x, y, z = p.T.copy(); ax = np.abs(x); sx = np.sign(x); front = ss(-.01, .05, z); d = np.zeros_like(p)
        if k == 'jaw':      # ширша щелепа
            m = g(y - (f['mouth'] - .018), .036) * ss(.012, .05, ax) * ss(-.04, .02, z) * ss(f['chin'] - .035, f['chin'] - .005, y); d[:, 0] += sx * v * m
        elif k == 'under':  # щелепа вперед: іклатий прикус
            m = ss(f['mouth'] + .004, f['mouth'] - .012, y) * ss(f['chin'] - .045, f['chin'] - .005, y) * ss(.02, .07, z) * ss(.075, .02, ax); d[:, 2] += v * m; d[:, 1] += v * .22 * m
        elif k == 'chin':
            m = g(ax, .024) * g(y - f['chin'] - .004, .022) * front; d[:, 2] += v * m; d[:, 1] -= v * .8 * m
        elif k == 'point':  # гостре довге підборіддя
            m = ss(f['mouth'] - .004, f['chin'] - .006, y) * ss(f['chin'] - .045, f['chin'] - .012, y) * front; d[:, 1] -= v * m * ss(.05, .0, ax); d[:, 0] -= x * min(v * 14, .7) * m
        elif k == 'lips':
            m = g(ax, .028) * front; d[:, 2] += v * m * (g(y - f['mouth'] - .005, .007) + 1.2 * g(y - f['mouth'] + .008, .008))
        elif k == 'mouthw': # ширший рот
            m = g(y - f['mouth'], .012) * ss(.05, .008, ax) * front; d[:, 0] += sx * v * m * np.clip(ax / .02, 0, 1)
        elif k == 'nosew':
            m = g(ax - .013, .012) * g(y - f['nose'], .015) * ss(.07, .09, z); d[:, 0] += sx * v * m; d[:, 0] += sx * v * .5 * g(ax - .009, .009) * g(y - f['nose'] - .025, .02) * ss(.08, .09, z)
        elif k == 'nosel':  # довгий ніс
            m = g(ax, .019) * g(y - f['nose'] - .002, .021) * ss(.074, .098, z); d[:, 2] += v * m; d[:, 1] -= v * .42 * m
        elif k == 'hook':   # горбань із кінчиком донизу
            m = g(ax, .013) * g(y - f['nose'] - .026, .014) * ss(.07, .088, z); d[:, 2] += v * m; m = g(ax, .015) * g(y - f['nose'] + .002, .012) * ss(.085, .1, z); d[:, 1] -= v * 1.1 * m
        elif k == 'snub':   # кирпатий, ніздрі вгору
            m = g(ax, .02) * g(y - f['nose'], .017) * ss(.08, .1, z); d[:, 2] -= v * m; d[:, 1] += v * .9 * m
        elif k == 'cheek':
            m = g(ax - .05, .02) * g(y - ey + .022, .016) * ss(.015, .05, z); d[:, 0] += sx * v * m; d[:, 2] += v * .8 * m
        elif k == 'hollow':
            m = g(ax - .05, .018) * g(y - f['mouth'] - .012, .019) * ss(.0, .04, z); d[:, 0] -= sx * v * m; d[:, 2] -= v * .7 * m
        elif k == 'brow':
            m = g(ax - .022, .032) * g(y - f['brow'] - .001, .011) * ss(.035, .07, z); d[:, 2] += v * m; d[:, 1] -= v * .25 * m
        elif k == 'slope':  # лоб похилений назад
            m = ss(f['brow'] + .01, f['top'], y); d[:, 2] -= v * m * ss(-.05, .08, z); d[:, 1] -= v * .35 * m
        elif k == 'skull':  # більший лоб
            m = ss(f['brow'], f['top'], y); d[:, 0] += x * v * m; d[:, 2] += z * v * .6 * m; d[:, 1] += .1 * v * m
        elif k == 'narrow': d[:, 0] -= x * v * ss(f['brow'] + .03, f['mouth'], y) * ss(f['chin'] - .05, f['chin'], y)
        elif k == 'neck':
            m = ss(f['chin'] + .01, f['chin'] - .03, y); d[:, 0] += x * v * m; d[:, 2] += (z + .01) * v * .8 * m
        elif k == 'fat':
            m = g(y - f['mouth'] + .01, .045) * ss(.0, .05, np.hypot(x, z * .8)); d[:, 0] += sx * v * m * ss(0, .04, ax); d[:, 2] += v * .5 * m * front; m = g(y - f['chin'] + .015, .02) * g(ax, .05) * front; d[:, 2] += v * .9 * m; d[:, 1] -= v * .4 * m
        elif k == 'slant':  # розкосі очі
            m = g(np.hypot(ax - ex, y - ey), .024) * front; d[:, 1] += v * m * (ax - ex) / .02
        elif k == 'ears':   # свої вуха ховаємо: на їхнє місце сядуть інші
            m = ss(.066, .074, ax) * g(y - f['ear'], .045) * ss(-.055, -.03, z) * ss(.02, .0, z); d[:, 0] -= sx * (ax - .066) * v * m
        p += d.astype(np.float32)
    return p


def grow_eyes(p, sex, k, out=0.):
    """Більші або менші очі разом із повіками."""
    f = FACE[sex]; ex, ey = f['eye']; x, y, z = p.T; ax = np.abs(x); m = g(np.hypot(ax - ex, y - ey), .024) * ss(.03, .06, z); q = p.copy()
    c = np.stack([np.sign(x) * ex, np.full_like(x, ey), np.full_like(x, .066)], 1); q += (p - c) * (k - 1) * m[:, None]; q[:, 2] += out * m
    return q.astype(np.float32)


H = dict(
    elf_m=dict(sex='Male', like='m1', eyes=(1.12, .001), l=[('ears', 1), ('jaw', -.007), ('narrow', .10), ('point', .007), ('nosew', -.003), ('cheek', .004), ('hollow', .004), ('brow', -.001), ('slant', .0035)], ear='elf'),
    elf_f=dict(sex='Female', like='f1', eyes=(1.14, .001), l=[('ears', 1), ('jaw', -.004), ('narrow', .08), ('point', .005), ('nosew', -.002), ('cheek', .003), ('hollow', .003), ('slant', .0035)], ear='elf'),
    dwarf=dict(sex='Male', like='m3', eyes=(.95, 0), l=[('jaw', .012), ('nosew', .010), ('nosel', .020), ('brow', .009), ('cheek', .007), ('fat', .006), ('neck', .16), ('skull', .05)], ear=None),
    orc=dict(sex='Male', like='m2', eyes=(.86, -.002), l=[('ears', 1), ('neck', .28), ('jaw', .022), ('under', .024), ('chin', .008), ('lips', .006), ('mouthw', .008), ('snub', .010), ('nosew', .012), ('brow', .016), ('slope', .030), ('cheek', .010)], ear='orc', tusk=(.017, .034, .0072)),
    khan=dict(sex='Male', like='m3', eyes=(.86, -.002), l=[('ears', 1), ('neck', .34), ('jaw', .026), ('under', .026), ('chin', .014), ('lips', .006), ('mouthw', .010), ('snub', .007), ('nosew', .013), ('brow', .019), ('slope', .022), ('cheek', .013), ('hollow', .008)], ear='orc', tusk=(.020, .052, .009)),
    goblin=dict(sex='Male', like='m3', eyes=(1.42, .006), l=[('ears', 1), ('narrow', .12), ('point', .020), ('chin', .012), ('nosel', .052), ('nosew', .004), ('hook', .012), ('mouthw', .018), ('hollow', .010), ('cheek', .008), ('brow', .006), ('slope', .018), ('skull', .10)], ear='goblin', fang=True),
    gobking=dict(sex='Male', like='m2', eyes=(1.2, .004), l=[('ears', 1), ('fat', .034), ('neck', .5), ('jaw', .022), ('nosel', .048), ('nosew', .014), ('hook', .008), ('mouthw', .022), ('cheek', .012), ('brow', .008), ('slope', .024)], ear='goblin', tusk=(.020, .016, .0055)),
    ogre=dict(sex='Male', like='m2', eyes=(.78, -.003), l=[('ears', 1), ('fat', .036), ('neck', .5), ('jaw', .028), ('under', .020), ('lips', .010), ('mouthw', .014), ('nosew', .018), ('nosel', .014), ('brow', .016), ('slope', .040), ('cheek', .008)], ear='orc', tusk=(.022, .028, .0085)),
    troll=dict(sex='Male', like='m3', eyes=(.84, -.002), l=[('ears', 1), ('neck', .4), ('jaw', .018), ('under', .032), ('chin', .018), ('lips', .008), ('mouthw', .014), ('nosel', .070), ('nosew', .015), ('hook', .012), ('brow', .020), ('slope', .034), ('cheek', .010), ('hollow', .012)], ear='orc', tusk=(.024, .046, .0085)),
    imp=dict(sex='Male', like='m1', eyes=(1.22, .003), l=[('ears', 1), ('narrow', .16), ('point', .018), ('nosel', .016), ('hook', .008), ('cheek', .012), ('hollow', .012), ('brow', .010), ('mouthw', .012), ('slant', .007)], ear='bat', fang=True),
    fiend=dict(sex='Male', like='m2', eyes=(1.05, 0), l=[('ears', 1), ('neck', .22), ('jaw', .010), ('point', .012), ('chin', .008), ('cheek', .013), ('hollow', .012), ('brow', .015), ('nosew', .004), ('slant', .006)], ear='elf', fang=True),
    fiend_f=dict(sex='Female', like='f2', eyes=(1.12, 0), l=[('ears', 1), ('point', .008), ('cheek', .008), ('hollow', .007), ('slant', .006), ('brow', .004), ('lips', .002)], ear='elf', fang=True),
    pale_m=dict(sex='Male', like='m1', eyes=(1.06, 0), l=[('ears', .6), ('jaw', -.004), ('point', .008), ('cheek', .008), ('hollow', .013), ('nosel', .008), ('nosew', -.002), ('brow', .006), ('slant', .004)], ear='elf_small', fang=True),
    pale_f=dict(sex='Female', like='f3', eyes=(1.12, 0), l=[('cheek', .006), ('hollow', .010), ('point', .004), ('brow', .002)], ear=None),
    angel_m=dict(sex='Male', like='m1', eyes=(1.06, 0), l=[('jaw', .002), ('nosew', -.002), ('cheek', .004), ('chin', .003), ('hollow', .003)], ear=None),
    angel_f=dict(sex='Female', like='f1', eyes=(1.1, 0), l=[('cheek', .002), ('nosew', -.002), ('lips', .001)], ear=None),
)


def ear(kind, sex):
    """Вухо лівого боку (x > 0) як виліплена поверхня."""
    f = FACE[sex]; o = np.array([.070, f['ear'] + .002, -.014])
    K = dict(elf=[(0, -.024, .006, .009), (.007, -.006, -.006, .014), (.016, .024, -.030, .012), (.026, .060, -.062, .0035)],
             elf_small=[(0, -.024, .006, .009), (.006, -.004, -.004, .014), (.012, .020, -.016, .010), (.018, .044, -.030, .003)],
             orc=[(0, -.020, .006, .010), (.016, -.004, -.006, .017), (.040, .014, -.022, .013), (.066, .026, -.040, .004)],
             goblin=[(0, -.024, .008, .011), (.028, -.006, -.002, .025), (.080, .016, -.022, .027), (.138, .030, -.050, .015), (.178, .036, -.074, .004)],
             bat=[(0, -.020, .006, .010), (.014, .004, -.006, .020), (.032, .044, -.020, .018), (.044, .090, -.036, .004)])[kind]
    P = np.array([o + np.array(q[:3]) for q in K]); r = np.array([q[3] for q in K])
    P, r = bez(P, r, 14)
    side = np.array([.45, .1, .9]) if kind in ('elf', 'elf_small') else np.array([.12, .2, .97]); side /= np.linalg.norm(side)
    def body(p, grow=0., push=0.):
        d = np.full(len(p), 9.); 
        for i in range(len(P) - 1):
            a, b = P[i] + side * push, P[i + 1] + side * push; ab = b - a; t = np.clip(((p - a) @ ab) / (ab @ ab), 0, 1); v = p - (a + t[:, None] * ab)
            n = v @ side; e = np.linalg.norm(v - n[:, None] * side, axis=1); R = r[i] + (r[i + 1] - r[i]) * t + grow
            d = np.minimum(d, np.hypot(np.maximum(e - R, -R * .0) * 1., n * 3.2) - .0055 if False else np.maximum(e - R, np.abs(n) - .0052 - .25 * np.maximum(R - e, 0) * 0))
        return d
    out = body; hole = lambda p: body(p, -.0062, .0060)
    m = mesh([add(out, (1, 1, 1), .004), sub(hole, .003, (.6, .6, .6))], P.min(0) - .035, P.max(0) + .035, .0022, tri=700)
    return m


def heads(who):
    for name in who or H:
        h = H[name]; sex = h['sex']; skinlib.CH = os.path.join(HERE, '../game/assets/heroes/')
        s = GlbSrc(skinlib.CH + h['like'] + '.glb'); parts = {}
        for q in s.g['meshes']:
            for p in s.prims(q['name']): parts[q['name']] = p
        sk = subdivide(parts['Hero_Head'], 1); eye = parts['Hero_Eyes']; lash = parts.get('Hero_Lashes')
        k, o = h['eyes']
        def go(p): return grow_eyes(shape(p, sex, h['l']), sex, k, o)
        sk['pos'] = go(sk['pos']); sk['nrm'] = smooth_normals(sk['pos'], sk['tri'])
        # око росте разом із повіками й лишається круглим
        f = FACE[sex]; e = eye['pos'].copy()
        for sg in (1, -1):
            m = np.sign(e[:, 0]) == sg; c = e[m].mean(0); t = go(np.array([[sg * f['eye'][0], f['eye'][1], .078]], np.float32))[0] - np.array([sg * f['eye'][0], f['eye'][1], .078]); e[m] = c + (e[m] - c) * k + t * np.array([1, 1, .8])
        eye['pos'] = e; eye['nrm'] = smooth_normals(e, eye['tri']); J = rests(s)[1]; hb, nb = J.index('Head'), J.index('neck_01'); ms = [('Folk_Head', [sk]), ('Folk_Eyes', [eye])]
        if lash is not None: lash['pos'] = go(lash['pos']); ms.append(('Folk_Lashes', [lash]))
        def rigid(m, mat, uv=None, col=True):
            n = len(m['v']); d = dict(mat=mat, pos=m['v'].astype(np.float32), nrm=m['n'].astype(np.float32), uv=np.tile(np.array(uv or (.5, .5), np.float32), (n, 1)), j=np.tile([hb, 0, 0, 0], (n, 1)), w=np.tile([1, 0, 0, 0], (n, 1)).astype(np.float32), tri=m['f'])
            if col: d['col'] = m['c']
            return d
        def both(m):
            v = m['v'] * [-1, 1, 1]; n = m['n'] * [-1, 1, 1]; return dict(v=np.concatenate([m['v'], v]), n=np.concatenate([m['n'], n]), c=np.concatenate([m['c'], m['c']]), f=np.concatenate([m['f'], m['f'][:, ::-1] + len(v)]))
        if h.get('ear'):
            m = both(ear(h['ear'], sex)); cheek = np.argmin(np.linalg.norm(sk['pos'] - np.array([.055, f['mouth'] + .02, .05]), axis=1)); d = rigid(m, 'Skin', tuple(sk['uv'][cheek]), False)
            # барва з одного місця щоки, тіні дає сама форма
            d['uv'] += (m['v'][:, [2, 1]] - m['v'][:, [2, 1]].mean(0)).astype(np.float32) * .25; ms.append(('Folk_Ears', [d]))
        bone = (.80, .72, .54, 1.)
        mz = float(sk['pos'][np.argmin(np.linalg.norm(sk['pos'][:, :2] - np.array([.02, f['mouth'] - .006]), axis=1) + 9 * (sk['pos'][:, 2] < .04)), 2])
        if h.get('tusk'):
            x, l, r = h['tusk']; a = np.array([x, f['mouth'] - .012, mz - .004]); pts = np.array([a, a + [.003, l * .45, .010], a + [.008, l, .006]])
            m = mesh([add(curve(pts, [r, r * .8, r * .12]), bone, .002, shade=lambda p: 1 - .5 * ss(a[1] + .006, a[1] - .004, p[:, 1]))], a - .02, a + np.array([.03, l + .015, .03]), .0014, tri=260); ms.append(('Folk_Tusks', [rigid(both(m), 'Tooth')]))
        if h.get('fang'):
            L = []; w = .020 + dict(h['l']).get('mouthw', 0) * .7
            for i, x in enumerate(np.linspace(.004, w, 5)):
                y0 = f['mouth'] + .003 + (x / w) ** 2 * .004; ln = .009 if i in (2,) else .006; L.append(add(cone((x, y0, mz - .004 - (x / w) ** 2 * .012), (x, y0 - ln, mz - .001 - (x / w) ** 2 * .012), .0030, .0004), (.86, .82, .7, 1), .0005))
            m = mesh(L, (-.002, f['mouth'] - .02, mz - .035), (w + .01, f['mouth'] + .02, mz + .02), .0009, tri=420); ms.append(('Folk_Fangs', [rigid(both(m), 'Tooth')]))
        mats = [dict(name=n, pbrMetallicRoughness=dict(metallicFactor=0)) for n in ('Skin', 'Eye', 'Lash', 'Tooth')]
        write_glb(OUT + f'h_{name}.glb', s, ms, mats, []); print(name, [(a, len(b[0]['tri'])) for a, b in ms])


class GlbSrc(Src):
    def __init__(s, path):
        b = open(path, 'rb').read(); n = struct.unpack('<I', b[12:16])[0]; s.g = json.loads(b[20:20 + n]); s.bin = b[28 + n:]


if __name__ == '__main__':
    if sys.argv[1] == 'bodies': bodies(sys.argv[2])
    else: heads(sys.argv[2:])
