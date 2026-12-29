"""Постаті, виліплені цілком на людському скелеті: паровий голем, Матір Пущі, бик Розлому, вежник-латник.
Кожна частина тримається однієї кістки, тож усі людські рухи й удари їм підходять."""
from sdf import *
import gear
from gear import STEEL, IRON, GOLD, BRONZE, SILVER, BONE, HORN, WOOD, LEATHER, FUR, RED, FIRE, ICE, LILAC, LEAFG, SUN, V, horn, twin
from beasts import cog, rust, tone, hair
G = {}
def frame(f): G[f.__name__.rstrip('_')] = lambda: build(f); return f
DARK = (.02, .015, .015)


def build(f):
    from folk import Src, rests, write_glb
    s = Src('Male_Peasant'); R, J = rests(s); P = {n: R[n][:3, 3] for n in J}; ms = {}; total = 0
    for name, bone, m in f(P):
        n = len(m['v']); ms.setdefault(name, []).append(dict(pos=m['v'], nrm=m['n'], col=m['c'], uv=np.zeros((n, 2)), j=np.tile([J.index(bone), 0, 0, 0], (n, 1)), w=np.tile([1., 0, 0, 0], (n, 1)), tri=m['f'])); total += len(m['f'])
    out = []
    for name, l in ms.items():
        o = 0; d = {k: np.concatenate([q[k] for q in l]) for k in ('pos', 'nrm', 'col', 'uv', 'j', 'w')}; t = []
        for q in l: t.append(q['tri'] + o); o += len(q['pos'])
        out.append((name, [dict(d, tri=np.concatenate(t), mat='Clay')]))
    write_glb(gear.OUT + f.__name__.rstrip('_') + '.glb', s, out, [dict(name='Clay', pbrMetallicRoughness=dict(metallicFactor=0))], []); print(f.__name__, total)
def both_sides(P, part, fn, step, tri, pad, ao=.05):
    """Ліва частина й дзеркальна права: fn(P лівої руки) -> (список, від, до)."""
    L, lo, hi = fn; m = mesh(L, lo, hi, step, tri, ao); return m, move(m, s=(-1, 1, 1))
def limbs(P, spec):
    """spec: [(частина, кістка без боку, список форм лівого боку, від, до, крок, трикутники)]."""
    o = []
    for part, bone, L, lo, hi, step, tri in spec:
        m = mesh(L, lo, hi, step, tri, .05); o += [(part, bone + '_l', m), (part, bone + '_r', move(m, s=(-1, 1, 1)))]
    return o
FING = ('index', 'middle', 'ring', 'pinky', 'thumb')


@frame
def golem(P):
    """Паровий голем: котел замість грудей, поршні в руках, заслінка з вогнем."""
    B, I = BRONZE, IRON; t = tone(.65, 1.2, 14); o = []
    # груди-котел
    c = V(0, 1.34, .0); L = [add(ell(c, (.30, .25, .235)), B, 0, rust), add(both(shell(ell(c, (.305, .255, .24)), .010), lambda p: np.abs(np.abs(p[:, 0]) - .15) - .016), I, .003, t), add(both(shell(ell(c, (.305, .255, .24)), .012), lambda p: np.abs(p[:, 1] - 1.36) - .016), I, .003, t)]
    L += [add(cyl((0, 1.315, .20), (0, 1.315, .262), .108, None, .008), I, .006, t), add(cyl((0, 1.315, .22), (0, 1.315, .268), .083), FIRE), add(tor((0, 1.315, .265), .096, .014, (0, 0, 1)), GOLD, .003)] + [add(cap((x, 1.23, .272), (x, 1.40, .272), .0075), I) for x in (-.045, 0, .045)] + [add(cap((-.085, 1.315, .274), (.085, 1.315, .274), .0075), I)]
    L += [add(sph(c + V(np.sin(a) * .30 * np.cos(e), np.sin(e) * .25, np.cos(a) * .236 * np.cos(e)), .011), GOLD, .001) for e in (-.12, .28) for a in np.linspace(-2.6, 2.6, 17) if abs(a) > .42]
    L += [add(mx(curve([(.13, 1.50, -.15), (.15, 1.66, -.21), (.15, 1.80, -.24)], [.050, .046, .060])), I, .01, t), add(mx(tor((.15, 1.80, -.24), .054, .012, (0, 1, -.15))), GOLD, .002), add(mx(sph((.15, 1.80, -.24), .040)), FIRE), add(mx(cyl((.17, 1.43, .12), (.19, 1.45, .19), .034, None, .004)), GOLD, .003), add(mx(cyl((.18, 1.44, .16), (.19, 1.45, .194), .026)), (.75, .72, .62), .0), cog((0, 1.30, -.245), .13, .018, 13, 2, GOLD), cog((.13, 1.41, -.225), .075, .016, 10, 2, STEEL), add(mx(curve([(.24, 1.22, .10), (.27, 1.12, .12), (.17, 1.06, .10)], [.018])), (.45, .22, .08, METAL), .003)]
    o.append(('Torso', 'spine_03', mesh(L, (-.36, 1.02, -.34), (.36, 1.90, .32), .0068, 15000, .05)))
    L = [add(cyl((0, 1.03, -.01), (0, 1.17, 0), .165, .14, .015), I, 0, t)] + [add(tor((0, y, 0), .165, .014), B, .003, rust) for y in (1.05, 1.095, 1.14)]; o.append(('Torso', 'spine_01', mesh(L, (-.21, 1.0, -.2), (.21, 1.2, .2), .007, 2200)))
    L = [add(ell((0, .965, -.01), (.215, .105, .165)), B, 0, rust), add(box((0, .985, -.01), (.225, .030, .172), None, .02), I, .01, t), add(ell((0, .985, .165), (.055, .055, .02)), GOLD, .004), add(mx(sph((.098, .92, -.02), .080)), I, .01, t), add(box((0, .85, .11), (.075, .085, .014), None, .01), I, .01, t)]; o.append(('Torso', 'pelvis', mesh(L, (-.27, .74, -.22), (.27, 1.09, .22), .007, 3800)))
    # голова: шолом із заборолом, очі-ліхтарі
    L = [add(ell((0, 1.72, .02), (.112, .12, .118)), B, 0, rust), add(cyl((0, 1.55, -.01), (0, 1.64, .0), .07, .085, .01), I, .01, t), add(box((0, 1.655, .085), (.082, .060, .060), None, .02), I, .01, t), add(box((0, 1.74, .110), (.092, .024, .028), None, .01), DARK, .003), add(mx(cyl((.045, 1.74, .11), (.045, 1.74, .150), .024, .027, .003)), GOLD, .003), add(mx(sph((.045, 1.74, .146), .021)), (1., .60, .12, GLOW)), add(ell((0, 1.78, -.01), (.018, .085, .125)), GOLD, .006), add(mx(cyl((.10, 1.72, .02), (.135, 1.72, .02), .040, None, .005)), STEEL, .004)] + [add(box((x, 1.655, .147), (.007, .042, .008)), DARK) for x in (-.05, -.025, 0, .025, .05)]
    o.append(('Head', 'Head', mesh(L, (-.17, 1.53, -.16), (.17, 1.90, .2), .0055, 5200)))
    a, e, h = P['upperarm_l'], P['lowerarm_l'], P['hand_l']; hip, kn, ft = P['thigh_l'], P['calf_l'], P['foot_l']; ball = P['ball_l']; mid = lambda x, y, k: x + (y - x) * k
    S = []
    L = [add(ell(a + (.02, .02, 0), (.115, .115, .120)), B, 0, rust), add(tor(a + (.035, .0, 0), .112, .013, (1, .25, 0)), GOLD, .003), add(cap(a + (.03, 0, 0), e, .050), I, .01, t), add(cap(a + (.08, .045, .03), e + (-.02, .040, .03), .018), STEEL, .002), add(cap(a + (.08, -.045, .03), e + (-.02, -.040, .03), .018), STEEL, .002)] + [add(cone(a + (.02 + i * .05, .10 - i * .012, 0), a + (.03 + i * .06, .175 - i * .02, 0), .024, .002), STEEL, .006) for i in (0, 1)]
    S.append(('Arms', 'upperarm', L, a - (.12, .17, .16), e + (.06, .22, .16), .0062, 3600))
    L = [add(sph(e, .066), B, 0, rust), add(cyl(mid(e, h, .10), mid(e, h, 1.0), .074, .098, .012), B, .02, rust), add(tor(mid(e, h, .35), .087, .012, (1, 0, 0)), I, .003), add(tor(mid(e, h, .92), .100, .014, (1, 0, 0)), GOLD, .003), add(cap(e + (0, .06, 0), mid(e, h, .55) + (0, .105, 0), .020), STEEL, .003), add(cap(mid(e, h, .45) + (0, .10, 0), mid(e, h, .85) + (0, .115, 0), .030), I, .006, t)]; S.append(('Arms', 'lowerarm', L, e - (.09, .14, .13), h + (.04, .16, .13), .0062, 3600))
    L = [add(box(h + (.055, 0, 0), (.060, .040, .060), None, .015), I, 0, t), add(box(h + (.045, .036, 0), (.050, .012, .050), None, .008), B, .004, rust)]; S.append(('Hands', 'hand', L, h - (.03, .07, .1), h + (.14, .08, .1), .0055, 900))
    for f in FING:
        for i in (1, 2, 3):
            q = P[f'{f}_0{i}_l']; n = P.get(f'{f}_0{i + 1}_l', None); z = n if n is not None else q + (q - P[f'{f}_0{i - 1}_l']) * .8; S.append(('Hands', f'{f}_0{i}', [add(cap(q, q + (z - q) * .86, .0165, .0145), I if i % 2 else B, 0, t)], np.minimum(q, z) - .03, np.maximum(q, z) + .03, .006, 130))
    L = [add(sph(hip, .085), I, 0, t), add(cyl(mid(hip, kn, .10), mid(hip, kn, .92), .092, .076, .014), B, .02, rust), add(tor(mid(hip, kn, .30), .092, .012), I, .003), add(cap(hip + (.075, -.05, 0), kn + (.07, .05, 0), .019), STEEL, .002)]; S.append(('Legs', 'thigh', L, np.minimum(hip, kn) - .13, np.maximum(hip, kn) + .13, .0066, 2600))
    L = [add(ell(kn + (0, 0, .015), (.080, .080, .085)), GOLD, 0, t), add(cyl(mid(kn, ft, .12), mid(kn, ft, .95), .085, .112, .012), B, .02, rust), add(tor(mid(kn, ft, .90), .112, .014), I, .003), add(box(mid(kn, ft, .5) + (0, 0, .088), (.045, .115, .018), None, .01), I, .006, t)] + [add(cap(mid(kn, ft, k) + (.0, 0, -.09), mid(kn, ft, k + .22) + (0, 0, -.10), .022), STEEL, .003) for k in (.25, .5)]; S.append(('Legs', 'calf', L, np.minimum(kn, ft) - .15, np.maximum(kn, ft) + .15, .0066, 3000))
    L = [add(box((ft[0], .055, -.03), (.092, .055, .115), None, .03), I, 0, t), add(box((ft[0], .085, -.02), (.070, .04, .08), None, .02), B, .02, rust)]; S.append(('Feet', 'foot', L, (ft[0] - .13, -.005, -.19), (ft[0] + .13, .16, .12), .007, 1100))
    L = [add(box((ball[0], .04, .10), (.088, .040, .062), None, .025), I, 0, t)] + [add(box((ball[0] + d, .032, .165), (.026, .030, .03), None, .012), STEEL, .004, t) for d in (-.058, 0, .058)]; S.append(('Feet', 'ball', L, (ball[0] - .12, -.005, .02), (ball[0] + .12, .1, .22), .007, 700)); return o + limbs(P, S)


@frame
def mother(P):
    """Матір Пущі: жінка з живого дерева, сукня з гілля й листя, грива з пагонів."""
    C, D = (.34, .27, .185), (.15, .095, .055); bk = lambda p: (.55 + .75 * noise(p * [1, .25, 1], 26)) * (.8 + .4 * noise(p, 9)); o = []; r = np.random.default_rng(6)
    br = lambda f, a=.006: (lambda p: f(p) + a * (np.abs(noise(p * [1, .22, 1], 40) - .5) * 4 - 1)); leaf = lambda q, s, k=1.: add(ell(q, (.024 * s, .005 * s, .040 * s), rot(*r.uniform(0, 360, 3))), tuple(np.array([.07 + r.uniform(0, .10), .27 + r.uniform(0, .20), .09 + r.uniform(0, .07)]) * k), .003)
    vein = lambda p: np.abs(noise(p * [1, .3, 1], 14, 5) - .5) * .05 - .0022
    # груди, шия, плечі
    L = [add(br(ell((0, 1.36, -.02), (.150, .150, .098))), C, 0, bk), add(br(mx(ell((.062, 1.375, .060), (.062, .062, .052)))), C, .03, bk), add(br(cap((0, 1.46, -.03), (0, 1.54, -.02), .055, .044)), C, .03, bk), add(br(mx(cap((.03, 1.475, -.03), (.175, 1.462, -.055), .036, .044))), C, .04, bk), paint(both(vein, half((0, 0, -1), 0)), LEAFG, .002)]
    for i in range(26): a = r.uniform(-2.2, 2.2); q = V(np.sin(a) * .165, 1.42 + r.uniform(-.02, .05), np.cos(a) * .11 - .03); L.append(leaf(q, 1.3))
    for s in (-1, 1):
        for z, u in ((-.05, (.10, .22, -.06)), (-.09, (.16, .10, -.10)), (-.02, (.14, .15, .04))): b = V(s * .19, 1.47, z); L.append(add(curve([b, b + V(u[0] * s, u[1], u[2]) * .6, b + V(u[0] * s * 1.3, u[1] * 1.3, u[2])], [.026, .016, .003]), D, .015, bk)); L += [leaf(b + V(u[0] * s, u[1], u[2]) * k, 1.2) for k in (.6, .8, 1., 1.2)]
    o.append(('Torso', 'spine_03', mesh(L, (-.42, 1.18, -.26), (.42, 1.80, .2), .0060, 13000, .04)))
    L = [add(br(cap((0, 1.02, -.01), (0, 1.25, -.02), .100, .112)), C, 0, bk), paint(both(vein, half((0, 0, -1), 0)), LEAFG, .002)]; o.append(('Torso', 'spine_01', mesh(L, (-.17, .98, -.16), (.17, 1.32, .15), .006, 2200, .04)))
    # голова: спокійне лице, роги з гілля, волосся-пагони
    h = P['Head']; F = (.42, .34, .235); f2 = lambda p: .8 + .3 * noise(p * [1, .3, 1], 40); H = lambda *a: h + V(*a)
    L = [add(ell(H(0, .100, .005), (.074, .098, .092)), F, 0, f2), add(ell(H(0, .040, .045), (.046, .048, .046)), F, .03, f2), add(mx(ell(H(.036, .062, .062), (.024, .020, .020))), F, .02, f2), add(curve([H(0, .108, .094), H(0, .080, .104), H(0, .064, .112)], [.008, .010, .012]), F, .010, f2), sub(mx(ell(H(.031, .096, .096), (.020, .0095, .014), rot(z=8))), .006, (.10, .06, .03)), add(mx(ell(H(.031, .0955, .088), (.0155, .0075, .008), rot(z=8))), LEAFG), add(mx(curve([H(.012, .116, .097), H(.032, .124, .092), H(.054, .116, .076)], [.005, .006, .003])), D, .004), add(mx(ell(H(.010, .0315, .094), (.013, .0055, .008))), (.33, .13, .08), .003), add(ell(H(0, .024, .092), (.016, .006, .008)), (.33, .13, .08), .003), sub(ell(H(0, .0280, .104), (.017, .0014, .010)), .001, DARK), paint(both(vein, half((0, -1, 0), -(h[1] + .15))), LEAFG, .002)]
    for i in range(40):   # волосся: лоза назад і вниз
        a = -2.55 + 5.1 * i / 39; b = H(np.sin(a) * .070, .165 - .03 * abs(a) / 2.5, -np.cos(a) * -.0 - .02 - .05 * np.cos(a) * 0 + (-.055 * np.cos(a / 1.7) + .03)); d = V(np.sin(a), 0, -.55 - .4 * np.cos(a)); d /= np.linalg.norm(d); l = r.uniform(.30, .52); L.append(add(curve([b, b + d * .055 + (0, .0, 0), b + d * .085 - (0, l * .5, 0), b + d * .12 - (0, l, 0) + V(r.normal(0, .02), 0, r.normal(0, .02))], [.013, .015, .012, .002]), (.13, .20, .07) if i % 3 else D, .006, bk)); L += [leaf(b + d * (.07 + .04 * k) - (0, l * k, 0) + r.normal(0, .012, 3), .95) for k in r.uniform(.1, 1, 3)]
    for s in (-1, 1):
        for Q, w in (([(.05, .17, -.0), (.12, .27, -.03), (.13, .40, -.06), (.20, .52, -.05)], .021), ([(.12, .27, -.03), (.20, .33, .02), (.24, .43, .04)], .012), ([(.13, .39, -.06), (.07, .47, -.05), (.06, .57, -.02)], .010), ([(.04, .175, .03), (.05, .26, .05), (.03, .34, .05)], .011)):
            q = [H(x * s, y, z) for x, y, z in Q]; L.append(add(curve(q, [w, w * .8, w * .5, .002][:len(q)] if len(q) == 4 else [w, w * .7, .002]), D, .006, bk)); L += [leaf(q[-1] * k + q[-2] * (1 - k) + r.normal(0, .016, 3), 1.05) for k in np.linspace(-.3, 1.05, 8)]
    for i in range(9): a = (i - 4) * .33; L.append(add(ell(H(np.sin(a) * .078, .165 + .01 * np.cos(a * 3), .035 + np.cos(a) * .055), (.017, .017, .010)), (.85, .80, .55) if i % 2 else (.72, .30, .42), .003))
    o.append(('Head', 'Head', mesh(L, (-.34, 1.02, -.34), (.34, 2.24, .17), .0050, 22000, .03)))
    # поділ-коріння й листя: тримається таза
    def dress(p):
        a = np.arctan2(p[:, 0], p[:, 2]); t = np.clip((1.06 - p[:, 1]) / 1.04, 0, 1); R_ = .118 + .34 * t ** 1.05 + .022 * t * np.sin(a * 13 + 3 * t) + .012 * np.sin(a * 29 + 5 * t); return (np.maximum(np.hypot(p[:, 0], p[:, 2] / .92) - R_, np.maximum(p[:, 1] - 1.06, .03 + .05 * np.sin(a * 13) - p[:, 1]))) * .8
    L = [add(dress, (.13, .16, .06), 0, lambda p: bk(p) * (1 - .3 * ss(.9, .1, p[:, 1])))]
    for i in range(26): a = i / 26 * 6.283; g = r.uniform(-.25, .25); L.append(add(curve([(np.sin(a) * .13, 1.03, np.cos(a) * .12), (np.sin(a + g * .5) * .26, .62, np.cos(a + g * .5) * .24), (np.sin(a + g) * .41, .20, np.cos(a + g) * .38), (np.sin(a + g) * .55, .015, np.cos(a + g) * .52)], [.012, .018, .024, .006]), D, .015, bk))
    for i in range(210):
        y = r.uniform(.12, 1.04); t = (1.06 - y) / 1.04; a = r.uniform(0, 6.283); q = .125 + .345 * t + .01; L.append(leaf(V(np.sin(a) * q, y, np.cos(a) * q * .92), 1.5 + t, .75 + .5 * r.random()))
    for i in range(16): y = r.uniform(.2, .95); t = (1.06 - y) / 1.04; a = r.uniform(-1.6, 1.6); q = .135 + .345 * t; L.append(add(sph((np.sin(a) * q, y, np.cos(a) * q * .92), .013), LEAFG, .0))
    o.append(('Legs', 'pelvis', mesh(L, (-.64, -.02, -.62), (.64, 1.1, .62), .0092, 26000, .06)))
    a, e, h = P['upperarm_l'], P['lowerarm_l'], P['hand_l']; S = []; mid = lambda x, y, k: x + (y - x) * k
    L = [add(br(cap(a - (.01, 0, 0), e, .042, .034)), C, 0, bk), paint(vein, LEAFG, .002)] + [leaf(mid(a, e, k) + r.normal(0, .03, 3), 1.) for k in r.uniform(0, 1, 7)]; S.append(('Arms', 'upperarm', L, a - .1, e + .1, .0052, 1500))
    L = [add(br(curve([e, mid(e, h, .4), h], [.036, .040, .026])), C, 0, bk), paint(vein, LEAFG, .002)] + [add(curve([mid(e, h, k), mid(e, h, k) + (.05, .06 * j, .01), mid(e, h, k) + (.13, .10 * j, .0)], [.012, .010, .002]), D, .01, bk) for k, j in ((.2, 1), (.45, -.6), (.6, 1.))] + [leaf(mid(e, h, k) + V(.05, .06, 0) + r.normal(0, .03, 3), 1.) for k in r.uniform(.1, .9, 8)]; S.append(('Arms', 'lowerarm', L, e - .12, h + .14, .0052, 2200))
    L = [add(br(ell(h + (.045, 0, 0), (.050, .020, .036)), .003), C, 0, bk)]; S.append(('Hands', 'hand', L, h - .07, h + .13, .005, 500))
    for f in FING:
        for i in (1, 2, 3):
            q = P[f'{f}_0{i}_l']; n = P.get(f'{f}_0{i + 1}_l', None); z = n if n is not None else q + (q - P[f'{f}_0{i - 1}_l']) * 1.5; w = (.0098, .0082, .0068)[i - 1]; S.append(('Hands', f'{f}_0{i}', [add(cap(q, z, w, (.0082, .0068, .0012)[i - 1]), C if i < 3 else D, 0, bk)], np.minimum(q, z) - .02, np.maximum(q, z) + .02, .0036, 110))
    return o + limbs(P, S)


@frame
def bull(P):
    """Бик Розлому: голова з рогами, гривастий карк, вовняні ноги й копита. Торс лишається голий людський."""
    C = (.085, .045, .030); sh = lambda p: .5 + .8 * noise(p * [3, .7, 3], 24); fz = lambda f, a=.008, s=0: hair(f, a, (60, 14, 60), s); o = []; h = P['Head']; H = lambda x, y, z: h + V(x, y, z); r = np.random.default_rng(1)
    L = [add(fz(ell(H(0, .11, .02), (.105, .105, .12)), .005), C, 0, sh), add(cap(H(0, .10, .08), H(0, .015, .215), .080, .056), C, .05, sh), add(ell(H(0, .008, .235), (.062, .046, .042)), (.05, .028, .024, GLOSS), .02), sub(mx(ell(H(.028, .012, .270), (.013, .011, .02))), .006, DARK), add(curve([H(-.020, -.002, .272), H(-.024, -.045, .285), H(0, -.062, .288), H(.024, -.045, .285), H(.020, -.002, .272)], [.0062]), GOLD, .001), add(cap(H(0, -.022, .06), H(0, -.045, .19), .050, .040), C, .02, sh), sub(mx(curve([H(0, -.028, .25), H(.040, -.026, .20), H(.058, -.010, .13)], [.005])), .003, DARK)]
    L += [add(mx(ell(H(.066, .128, .105), (.036, .014, .036), rot(z=-20))), C, .015, sh), sub(mx(ell(H(.070, .108, .112), (.022, .013, .020), rot(z=-15))), .006, DARK), add(mx(sph(H(.066, .107, .106), .0135)), FIRE), add(mx(ell(H(.150, .105, -.02), (.070, .016, .034), rot(z=-22, y=20))), C, .015, sh), add(ell(H(0, .195, .05), (.075, .035, .07)), (.05, .025, .018), .03, sh)]
    for i in range(70): a = r.uniform(-2.7, 2.7); b = H(np.sin(a) * .10, r.uniform(-.10, .17), -np.cos(a / 2) * .085); d = V(np.sin(a), -.6, -.75); L.append(add(curve([b, b + d * .06, b + d * .12 + (0, -.07, 0)], [.018, .016, .002]), (.05, .025, .018), .008, sh))
    for i in range(12): L.append(add(cone(H(r.normal(0, .028), -.06, .15 + r.normal(0, .02)), H(r.normal(0, .03), -.16, .15), .014, .001), (.05, .025, .018), .01, sh))
    m = mesh(L, (-.27, 1.36, -.27), (.27, 1.86, .32), .0052, 14000, .03); hn = twin(horn([(.07, .175, .02), (.19, .195, .0), (.285, .255, .055), (.315, .375, .12)], [.044, .042, .030, .003], (.40, .31, .20, gear.GLOSS), 16, tip=(.2, .16, .14))); o.append(('Head', 'Head', join(m, move(hn, h))))
    L = [add(fz(ell((0, 1.47, -.10), (.17, .10, .085)), .014), (.05, .025, .018), 0, sh)]
    for i in range(60): a = r.uniform(-1.9, 1.9); b = V(np.sin(a) * .20, 1.49 - .05 * abs(a) / 1.9 + r.uniform(-.04, .03), -.06 - .07 * np.cos(a)); d = V(np.sin(a) * .7, -.9, -.45 * np.cos(a)); L.append(add(curve([b, b + d * .07, b + d * .15], [.020, .017, .002]), (.05, .025, .018), .012, sh))
    o.append(('Torso', 'spine_03', mesh(L, (-.38, 1.24, -.32), (.38, 1.62, .08), .0062, 7000, .03)))
    hip, kn, ft, ball = P['thigh_l'], P['calf_l'], P['foot_l'], P['ball_l']; mid = lambda x, y, k: x + (y - x) * k; S = []
    L = [add(fz(ell((0, .975, -.02), (.185, .10, .135)), .010), C, 0, sh), add(box((0, 1.035, -.015), (.192, .036, .145), None, .03), LEATHER, .005, tone(.6, 1.2, 14)), add(ell((0, 1.035, .135), (.065, .055, .02)), GOLD, .004, tone(.7, 1.1, 20)), add(lambda p: np.maximum(np.maximum(np.abs(p[:, 0]) - .11 + .03 * (1.0 - p[:, 1]), np.abs(p[:, 1] - .84) - .19), np.abs(p[:, 2] - .15 - .02 * np.sin(p[:, 0] * 50)) - .010), (.26, .035, .02), .004, tone(.5, 1.1, 14))]; o.append(('Legs', 'pelvis', mesh(L, (-.25, .62, -.2), (.25, 1.1, .2), .0066, 4000)))
    for i in range(1): S.append(('Legs', 'thigh', [add(fz(curve([hip + (.01, .02, 0), mid(hip, kn, .4) + (.015, 0, .012), kn], [.108, .108, .074]), .012), C, 0, sh)], np.minimum(hip, kn) - .15, np.maximum(hip, kn) + .15, .0064, 2600))
    L = [add(fz(curve([kn, mid(kn, ft, .35) + (0, 0, -.025), mid(kn, ft, .75) + (0, 0, -.01), ft + (0, .02, 0)], [.074, .084, .054, .062]), .011), C, 0, sh)] + [add(cone(mid(kn, ft, .80) + V(np.sin(a) * .045, 0, np.cos(a) * .05), mid(kn, ft, 1.02) + V(np.sin(a) * .105, -.0, np.cos(a) * .11), .026, .002), C, .01, sh) for a in np.linspace(0, 6.283, 13)[:-1]]; S.append(('Legs', 'calf', L, np.minimum(kn, ft) - .15, np.maximum(kn, ft) + .15, .0062, 3400))
    x = ft[0]; L = [add(cyl((x, .10, -.03), (x, .0, .02), .064, .092, .012), HORN, 0, tone(.7, 1.5, 20)), sub(box((x, .04, .10), (.008, .08, .07)), .004), add(tor((x, .075, -.02), .074, .009, (0, 1, .35)), GOLD, .002)]; S.append(('Feet', 'foot', L, (x - .13, -.005, -.16), (x + .13, .15, .16), .006, 1200)); return o + limbs(P, S)


@frame
def husk(P):
    """Вежник: порожні лати, з-під заборола світить холод. Тримають вартових сходів і мертвих латників."""
    C = (.36, .38, .42, METAL); T = GOLD; t = tone(.75, 1.15, 16); o = []; mid = lambda x, y, k: x + (y - x) * k
    c = V(0, 1.33, -.02); ch = ell(c, (.205, .215, .155)); L = [add(ch, C, 0, t), add(mx(ell((.085, 1.385, .075), (.095, .085, .062))), C, .03, t), add(cap((0, 1.20, .135), (0, 1.46, .115), .014, .008), T, .008), add(tor((0, 1.50, -.03), .098, .022, (0, 1, .15), 1.), T, .006), add(both(shell(ell(c, (.21, .22, .16)), .012), lambda p: np.abs(p[:, 1] - 1.185 - .10 * np.abs(p[:, 0])) - .012), T, .003), sub(cyl((0, 1.49, -.03), (0, 1.7, -.03), .080), .004, DARK), add(ell((0, 1.31, .150), (.045, .055, .02)), (.35, .75, 1., GLOW), .002), add(tor((0, 1.31, .155), .056, .010, (0, 0, 1), .8), T, .003)]
    o.append(('Torso', 'spine_03', mesh(L, (-.26, 1.10, -.22), (.26, 1.62, .2), .0060, 9000, .04)))
    L = [add(cyl((0, 1.0, -.01), (0, 1.20, -.01), .140, .155, .01), (.05, .045, .05, METAL), 0, tone(.6, 1.2, 40))] + [add(tor((0, y, -.01), .150, .013), C, .003, t) for y in (1.06, 1.10, 1.14)]; o.append(('Torso', 'spine_01', mesh(L, (-.2, .97, -.2), (.2, 1.24, .2), .0064, 2000)))
    sk = lambda p: np.maximum(np.maximum(np.abs(np.hypot(p[:, 0], p[:, 2] / .8 + .012) - .165 - .30 * (1.02 - p[:, 1]) * .55) - .010, np.abs(p[:, 1] - .915) - .115), -.010 + 0 * p[:, 0]); L = [add(cyl((0, .97, -.01), (0, 1.05, -.01), .168, .155, .01), LEATHER, 0, t), add(sk, C, .003, lambda p: t(p) * (1 - .5 * (np.abs(np.sin(np.arctan2(p[:, 0], p[:, 2]) * 6)) < .12) - .3 * (np.abs((p[:, 1] % .06) - .03) > .026))), add(ell((0, 1.01, .155), (.048, .042, .016)), T, .003)]; o.append(('Legs', 'pelvis', mesh(L, (-.30, .78, -.25), (.30, 1.07, .25), .0066, 5000)))
    a, e, h = P['upperarm_l'], P['lowerarm_l'], P['hand_l']; hip, kn, ft, ball = P['thigh_l'], P['calf_l'], P['foot_l'], P['ball_l']; S = []
    L = [add(cap(a + (.03, 0, 0), e, .050, .046), C, 0, t)] + [add(cut(ell(a + (.0 + i * .035, .018 - i * .014, 0), (.105 - i * .008, .100 - i * .008, .108 - i * .008)), half((0, 1, 0), a[1] - .035 - i * .012)), C, .0, t) for i in range(3)] + [add(both(shell(ell(a + (i * .035, .018 - i * .014, 0), (.107 - i * .008, .102 - i * .008, .110 - i * .008)), .006), lambda p, i=i: np.abs(p[:, 1] - a[1] + .030 + i * .012) - .009), T, .002) for i in range(3)]; S.append(('Arms', 'upperarm', L, a - .14, e + .13, .0058, 3600))
    L = [add(ell(e, (.060, .062, .062)), T, 0, t), add(cyl(mid(e, h, .14), mid(e, h, .98), .050, .046, .01), C, .01, t), add(cyl(mid(e, h, .76), mid(e, h, .98), .052, .070, .006), C, .004, t), add(tor(mid(e, h, .97), .069, .007, (1, 0, 0)), T, .002)]; S.append(('Arms', 'lowerarm', L, e - .09, h + .09, .0056, 2200))
    L = [add(box(h + (.045, 0, 0), (.050, .024, .044), None, .014), C, 0, t)]; S.append(('Hands', 'hand', L, h - .07, h + .13, .0055, 500))
    for f in FING:
        for i in (1, 2, 3):
            q = P[f'{f}_0{i}_l']; n = P.get(f'{f}_0{i + 1}_l', None); z = n if n is not None else q + (q - P[f'{f}_0{i - 1}_l']) * .8; S.append(('Hands', f'{f}_0{i}', [add(cap(q, q + (z - q) * .9, .0118, .0105), C, 0, t)], np.minimum(q, z) - .02, np.maximum(q, z) + .02, .0046, 90))
    S.append(('Legs', 'thigh', [add(cap(hip, kn, .084, .062), C, 0, t), add(tor(mid(hip, kn, .62), .076, .008), T, .002)], np.minimum(hip, kn) - .11, np.maximum(hip, kn) + .11, .0064, 1700))
    S.append(('Legs', 'calf', [add(ell(kn + (0, 0, .018), (.062, .070, .066)), T, 0, t), add(cone(kn + (0, .02, .07), kn + (0, .05, .13), .022, .003), T, .01), add(curve([kn, mid(kn, ft, .4) + (0, 0, -.012), ft + (0, .02, 0)], [.058, .070, .052]), C, .01, t), add(ell(mid(kn, ft, .45) + (0, 0, .045), (.022, .15, .026)), C, .02, t)], np.minimum(kn, ft) - .12, np.maximum(kn, ft) + .16, .0062, 2200))
    x = ft[0]; S.append(('Feet', 'foot', [add(ell((x, .055, -.03), (.052, .055, .10)), C, 0, t), add(ell((x, .030, .0), (.050, .030, .08)), C, .01, t)], (x - .08, -.005, -.16), (x + .08, .13, .11), .006, 900)); S.append(('Feet', 'ball', [add(cut(ell((ball[0], .018, .075), (.050, .040, .090)), half((0, 1, 0), .001)), C, 0, t)], (ball[0] - .07, -.01, -.03), (ball[0] + .07, .08, .19), .006, 600)); return o + limbs(P, S)


@frame
def oakman(P):
    """Дубовий старійшина: стовбур із лицем, мохова борода, гілля замість плечей, крона листям, коріння замість стіп."""
    r = np.random.default_rng(12); C, D, MOSS = (.20, .125, .070), (.085, .050, .030), np.array([.085, .155, .035]); o = []
    ridge = lambda p: 1 - np.abs(noise(p * [1, .16, 1], 30, 2) - .5) * 2; br = lambda f, a=.020: (lambda p: f(p) - a * ridge(p) ** 2 - a * .5 * (noise(p, 12, 4) - .5))
    def bk(p):
        k = ridge(p); v = np.outer(.35 + .95 * k ** 1.5, [1, 1, 1.]) * (.8 + .4 * noise(p, 7))[:, None]; m = ss(.56, .70, noise(p * [1, .6, 1], 5.5, 8))[:, None] * ss(.7, 1.5, p[:, 1])[:, None] * .85; return v * (1 - m) + m * (MOSS / np.array(C)) * (.6 + .8 * noise(p, 45))[:, None]
    GR = [(.09, .22, .035), (.14, .30, .05), (.20, .34, .06), (.34, .30, .05), (.06, .16, .035)]
    twig = lambda pts, w: add(curve(pts, w), D, .02, lambda p: .7 + .8 * noise(p * [1, .5, 1], 30))
    # груди: лице в стовбурі
    L = [add(br(curve([(0, 1.08, -.02), (0, 1.30, -.02), (0, 1.52, -.03), (0, 1.70, -.05)], [.205, .215, .200, .165])), C, 0, bk), add(br(mx(cap((.10, 1.50, -.04), (.215, 1.47, -.06), .105, .085))), C, .08, bk)]
    L += [add(mx(curve([(.018, 1.535, .190), (.080, 1.575, .190), (.150, 1.560, .130)], [.034, .040, .022])), C, .02, bk), sub(mx(ell((.078, 1.510, .185), (.050, .032, .050), rot(z=10))), .014, (.03, .016, .01)), add(mx(ell((.078, 1.507, .158), (.030, .019, .020), rot(z=10))), (1., .66, .12, GLOW)),
          add(curve([(0, 1.555, .185), (.004, 1.49, .228), (-.004, 1.435, .240)], [.024, .030, .036]), C, .025, bk), add(mx(ell((.110, 1.435, .165), (.046, .034, .036))), C, .025, bk), sub(curve([(-.105, 1.380, .175), (-.045, 1.362, .215), (.03, 1.372, .220), (.105, 1.390, .175)], [.012, .024, .022, .010]), .010, (.025, .012, .008)), add(curve([(-.085, 1.338, .185), (0, 1.322, .215), (.085, 1.345, .185)], [.018, .026, .018]), C, .02, bk)]
    for s in (-1, 1):   # плечове гілля
        for Q, w in (([(.17, 1.52, -.07), (.27, 1.66, -.12), (.31, 1.82, -.13)], [.048, .030, .006]), ([(.24, 1.62, -.11), (.37, 1.70, -.09), (.44, 1.80, -.05)], [.026, .017, .004]), ([(.13, 1.50, -.16), (.17, 1.66, -.27), (.15, 1.84, -.33)], [.044, .026, .005])): L.append(twig([(x * s, y, z) for x, y, z in Q], w))
    body = mesh(L, (-.50, 1.00, -.42), (.50, 1.90, .30), .0082, 17000, .06); Q = []
    for i in range(46): a = r.uniform(-1, 1); Q.append((a * .125, 1.325 - .05 * r.random() - .02 * a * a, .195 - .05 * a * a))
    moss = []
    for q in Q: l = r.uniform(.12, .34) * (1 - .55 * (q[0] / .13) ** 2); moss += [(q[0] * (1 - k * .5) + r.normal(0, .008), q[1] - l * k, q[2] + .02 + .02 * k) for k in np.linspace(0, 1, 7)]
    beard = leaves(moss, .042, [(.12, .19, .05), (.19, .26, .08), (.08, .13, .035)], r, V(0, 1.15, -.1), 2.4)
    tuft = [V(s * x, y, z) + r.normal(0, .055, 3) for s in (-1, 1) for x, y, z, n in ((.31, 1.82, -.13, 34), (.44, 1.80, -.05, 26), (.15, 1.84, -.33, 26), (.25, 1.60, -.10, 14)) for _ in range(n)]
    o.append(('Torso', 'spine_03', join(body, beard, leaves(tuft, .085, GR, r, V(0, 1.55, -.1)))))
    L = [add(br(cap((0, .92, -.02), (0, 1.18, -.02), .215, .205)), C, 0, bk)]; o.append(('Torso', 'spine_01', mesh(L, (-.28, .80, -.28), (.28, 1.30, .26), .009, 3500)))
    L = [add(br(ell((0, .93, -.02), (.225, .15, .20))), C, 0, bk)]; o.append(('Torso', 'pelvis', mesh(L, (-.28, .74, -.26), (.28, 1.10, .24), .009, 3000)))
    # крона
    h = P['Head']; L = [add(br(cap((0, 1.60, -.04), (0, 1.82, -.05), .150, .085)), C, 0, bk)]; tips = []
    for i in range(9):
        a = i / 9 * 6.283 + r.uniform(-.2, .2); l = r.uniform(.22, .36); t = V(np.sin(a) * l, 2.00 + r.uniform(-.05, .16), np.cos(a) * l * .8 - .06); m = V(np.sin(a) * l * .45, 1.90, np.cos(a) * l * .35 - .05); L.append(twig([(0, 1.76, -.05), m, t], [.055, .030, .008])); tips.append(t)
    tips.append(V(0, 2.20, -.06)); L.append(twig([(0, 1.78, -.05), (.02, 2.0, -.05), (0, 2.20, -.06)], [.05, .03, .008])); body = mesh(L, (-.42, 1.44, -.46), (.42, 2.26, .34), .0085, 7000, .06); cr = []
    for t in tips:
        for _ in range(85): d = r.normal(0, 1, 3); d /= np.linalg.norm(d); cr.append(t + d * V(.155, .125, .145) * r.uniform(.65, 1.05))
    o.append(('Head', 'Head', join(body, leaves(cr, .105, GR, r, V(0, 1.95, -.05)))))
    a, e, hd = P['upperarm_l'], P['lowerarm_l'], P['hand_l']; hip, kn, ft, ball = P['thigh_l'], P['calf_l'], P['foot_l'], P['ball_l']; mid = lambda x, y, k: x + (y - x) * k; S = []
    L = [add(br(curve([a - (.03, 0, 0), mid(a, e, .5) + (0, .012, 0), e], [.088, .070, .062]), .016), C, 0, bk)]; S.append(('Arms', 'upperarm', L, a - .15, e + .13, .0078, 2600))
    L = [add(br(curve([e, mid(e, hd, .35) + (0, .01, 0), mid(e, hd, .8), hd], [.066, .086, .078, .060]), .016), C, 0, bk)] + [twig([mid(e, hd, k), mid(e, hd, k) + (.03, .09 * j, -.03), mid(e, hd, k) + (.02, .17 * j, -.06)], [.026, .017, .004]) for k, j in ((.25, 1), (.62, 1), (.45, -.7))]; q = [mid(e, hd, .25) + V(.02, .17, -.06) + r.normal(0, .035, 3) for _ in range(22)] + [mid(e, hd, .62) + V(.02, .17, -.06) + r.normal(0, .03, 3) for _ in range(16)]
    for sd, m in (('_l', 1), ('_r', -1)): lf = leaves(q, .065, GR, r, mid(e, hd, .5) - (0, .1, 0)); o.append(('Arms', 'lowerarm' + sd, move(lf, s=(m, 1, 1))))
    S.append(('Arms', 'lowerarm', L, e - .20, hd + .21, .0078, 4200))
    S.append(('Hands', 'hand', [add(br(ell(hd + (.045, 0, 0), (.070, .038, .060)), .010), C, 0, bk)], hd - .09, hd + .15, .0068, 900))
    for f in FING:
        for i in (1, 2, 3):
            q = P[f'{f}_0{i}_l']; n = P.get(f'{f}_0{i + 1}_l', None); z = n if n is not None else q + (q - P[f'{f}_0{i - 1}_l']) * 1.6; w = (.0205, .0170, .0135)[i - 1]; S.append(('Hands', f'{f}_0{i}', [add(cap(q, z, w, (.0170, .0135, .002)[i - 1]), C if i < 3 else D, 0, bk)], np.minimum(q, z) - .035, np.maximum(q, z) + .035, .006, 150))
    S.append(('Legs', 'thigh', [add(br(curve([hip + (.01, .04, 0), mid(hip, kn, .5), kn], [.125, .112, .096]), .018), C, 0, bk)], np.minimum(hip, kn) - .16, np.maximum(hip, kn) + .19, .0085, 2600))
    S.append(('Legs', 'calf', [add(br(curve([kn, mid(kn, ft, .5), ft + (0, .0, 0)], [.098, .100, .125]), .018), C, 0, bk)], np.minimum(kn, ft) - .16, np.maximum(kn, ft) + .16, .0085, 3000))
    L = [add(br(ell((ft[0], .07, -.05), (.115, .085, .115)), .012), C, 0, bk)]
    for a_ in (-160, -95, -50, -15, 18, 55, 110): u = V(np.sin(np.radians(a_)), 0, np.cos(np.radians(a_))); b = V(ft[0], .07, -.05); L.append(add(br(curve([b + u * .06, b + u * .15 + (0, -.030, 0), b + u * .235 + (0, -.062, 0)], [.050, .034, .008]), .006), C, .03, bk))
    S.append(('Feet', 'foot', L, (ft[0] - .26, -.01, -.31), (ft[0] + .26, .20, .21), .0085, 3200)); return o + limbs(P, S)
