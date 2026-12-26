"""Спільне для art/heroes.py: читає моделі людей, розгортає їх у карти положень і пише готові GLB."""
import json, struct, base64, os
import numpy as np, cv2
from numba import njit

CH = os.path.join(os.path.dirname(__file__), '../game/assets/chars/')
T = {5120: np.int8, 5121: np.uint8, 5122: np.int16, 5123: np.uint16, 5125: np.uint32, 5126: np.float32}
N = {'SCALAR': 1, 'VEC2': 2, 'VEC3': 3, 'VEC4': 4, 'MAT4': 16}


class Src:
    def __init__(s, name):
        s.g = json.load(open(CH + name + '.gltf'))
        s.bin = open(CH + s.g['buffers'][0]['uri'], 'rb').read()

    def acc(s, i):
        a = s.g['accessors'][i]; v = s.g['bufferViews'][a['bufferView']]
        t = T[a['componentType']]; n = N[a['type']]
        off = v.get('byteOffset', 0) + a.get('byteOffset', 0); st = v.get('byteStride', 0)
        sz = np.dtype(t).itemsize * n
        if st and st != sz:
            r = np.frombuffer(s.bin, np.uint8, count=st * (a['count'] - 1) + sz, offset=off)
            r = np.lib.stride_tricks.as_strided(r, (a['count'], sz), (st, 1)).copy().view(t)
        else:
            r = np.frombuffer(s.bin, t, count=a['count'] * n, offset=off)
        r = r.reshape(a['count'], n).astype(np.float32 if t == np.float32 else t)
        if a.get('normalized'):
            r = r.astype(np.float32) / np.iinfo(t).max
        return r

    def prims(s, name, mat=None):
        """Поверхні сітки `name` як (матеріал, положення, нормалі, uv, кістки, ваги, трикутники)."""
        out = []
        for m in s.g['meshes']:
            if m['name'] != name: continue
            for p in m['primitives']:
                mt = s.g['materials'][p['material']]['name']
                if mat and mt != mat: continue
                a = p['attributes']
                out.append(dict(mat=mt, pos=s.acc(a['POSITION']), nrm=s.acc(a['NORMAL']), uv=s.acc(a['TEXCOORD_0']),
                                j=s.acc(a['JOINTS_0']).astype(np.int64), w=s.acc(a['WEIGHTS_0']).astype(np.float32),
                                tri=s.acc(p['indices']).reshape(-1, 3).astype(np.int64)))
        return out


def weld(pos, tol=1e-5):
    """Для кожної вершини — номер першої в тій самій точці."""
    k = np.round(pos / tol).astype(np.int64)
    _, first, inv = np.unique(k, axis=0, return_index=True, return_inverse=True)
    return inv.reshape(-1)


def smooth_normals(pos, tri):
    g = weld(pos); fn = np.cross(pos[tri[:, 1]] - pos[tri[:, 0]], pos[tri[:, 2]] - pos[tri[:, 0]])
    n = np.zeros((g.max() + 1, 3))
    for i in range(3): np.add.at(n, g[tri[:, i]], fn)
    n = n[g]; return (n / np.maximum(np.linalg.norm(n, axis=1, keepdims=True), 1e-12)).astype(np.float32)


def subdivide(m, times=1):
    """Ділить кожен трикутник на чотири й заокруглює (Phong-згладжування за нормалями)."""
    for _ in range(times):
        pos, nrm, uv, w, j, tri = m['pos'], m['nrm'], m['uv'], m['w'], m['j'], m['tri']
        e = np.sort(np.concatenate([tri[:, [0, 1]], tri[:, [1, 2]], tri[:, [2, 0]]]), axis=1)
        u, inv = np.unique(e, axis=0, return_inverse=True); inv = inv.reshape(-1)
        a, b = u[:, 0], u[:, 1]; n0 = len(pos); mid = (pos[a] + pos[b]) / 2
        pa = mid - ((mid - pos[a]) * nrm[a]).sum(1, keepdims=True) * nrm[a]
        pb = mid - ((mid - pos[b]) * nrm[b]).sum(1, keepdims=True) * nrm[b]
        mp = mid * 0.4 + (pa + pb) * 0.3
        mn = nrm[a] + nrm[b]; mn /= np.maximum(np.linalg.norm(mn, axis=1, keepdims=True), 1e-9)
        # ваги: спільний набір із восьми кісток, лишаємо чотири найважчі
        jj = np.concatenate([j[a], j[b]], 1); ww = np.concatenate([w[a], w[b]], 1) / 2
        nj = np.zeros((len(u), 4), np.int64); nw = np.zeros((len(u), 4), np.float32)
        for i in range(len(u)):
            d = {}
            for k, v in zip(jj[i], ww[i]):
                if v > 0: d[k] = d.get(k, 0) + v
            t = sorted(d.items(), key=lambda x: -x[1])[:4]; s = sum(v for _, v in t)
            for q, (k, v) in enumerate(t): nj[i, q] = k; nw[i, q] = v / s
        f = len(tri); ab, bc, ca = inv[:f] + n0, inv[f:2 * f] + n0, inv[2 * f:] + n0
        A, B, C = tri.T
        tri = np.concatenate([np.stack(x, 1) for x in ((A, ab, ca), (ab, B, bc), (ca, bc, C), (ab, bc, ca))])
        m = dict(m, pos=np.concatenate([pos, mp]).astype(np.float32), nrm=np.concatenate([nrm, mn]).astype(np.float32),
                 uv=np.concatenate([uv, (uv[a] + uv[b]) / 2]).astype(np.float32), j=np.concatenate([j, nj]), w=np.concatenate([w, nw]), tri=tri)
    return m


@njit(cache=True)
def _raster(uv, tri, val, S, out, mask):
    for t in range(tri.shape[0]):
        a, b, c = tri[t]
        ax, ay = uv[a, 0] * S - .5, uv[a, 1] * S - .5
        bx, by = uv[b, 0] * S - .5, uv[b, 1] * S - .5
        cx, cy = uv[c, 0] * S - .5, uv[c, 1] * S - .5
        d = (bx - ax) * (cy - ay) - (cx - ax) * (by - ay)
        if abs(d) < 1e-12: continue
        x0, x1 = max(int(min(ax, bx, cx)), 0), min(int(max(ax, bx, cx)) + 2, S)
        y0, y1 = max(int(min(ay, by, cy)), 0), min(int(max(ay, by, cy)) + 2, S)
        for y in range(y0, y1):
            for x in range(x0, x1):
                w1 = ((x - ax) * (cy - ay) - (cx - ax) * (y - ay)) / d
                w2 = ((bx - ax) * (y - ay) - (x - ax) * (by - ay)) / d
                w0 = 1 - w1 - w2
                if w0 >= -1e-3 and w1 >= -1e-3 and w2 >= -1e-3:
                    for k in range(val.shape[1]):
                        out[y, x, k] = w0 * val[a, k] + w1 * val[b, k] + w2 * val[c, k]
                    mask[y, x] = 1


def raster(ms, vals, S):
    """Карта S×S зі значеннями вершин; порожнечі довкола островів заливає найближчим."""
    out = np.zeros((S, S, vals[0].shape[1]), np.float32); mask = np.zeros((S, S), np.uint8)
    for m, v in zip(ms, vals):
        _raster(np.asarray(m['uv'], np.float64) % 1.0 if m['uv'].max() > 1.001 or m['uv'].min() < -.001 else np.asarray(m['uv'], np.float64), m['tri'], np.asarray(v, np.float64), S, out, mask)
    return out, mask


def near(mask):
    """Для кожного тексела — індекс найближчого залитого."""
    from scipy.ndimage import distance_transform_edt
    return distance_transform_edt(mask == 0, return_distances=False, return_indices=True)


def ao(ms, rays=64, dist=0.25, extra=()):
    """Затінення у вершинах променями."""
    import trimesh
    from trimesh.ray.ray_pyembree import RayMeshIntersector
    P = [m['pos'] for m in list(ms) + list(extra)]; F = []; o = 0
    for m in list(ms) + list(extra):
        F.append(m['tri'] + o); o += len(m['pos'])
    r = RayMeshIntersector(trimesh.Trimesh(np.concatenate(P), np.concatenate(F), process=False))
    i = np.arange(rays) + .5; ph = np.arccos(1 - i / rays); th = np.pi * (1 + 5 ** .5) * i
    H = np.stack([np.cos(th) * np.sin(ph), np.sin(th) * np.sin(ph), np.cos(ph)], 1)
    res = []
    for m in ms:
        n = m['nrm']; t = np.cross(n, np.where(np.abs(n[:, :1]) > .9, [[0, 1, 0]], [[1, 0, 0]])); t /= np.linalg.norm(t, axis=1, keepdims=True); b = np.cross(n, t)
        acc = np.zeros(len(n))
        for h in H:
            d = t * h[0] + b * h[1] + n * h[2]
            loc, ri, _ = r.intersects_location(m['pos'] + n * .002, d, multiple_hits=False)
            L = np.full(len(n), 9.); L[ri] = np.linalg.norm(loc - m['pos'][ri], axis=1)
            acc += np.clip(L / dist, 0, 1)
        res.append((acc / rays).astype(np.float32)[:, None])
    return res


# ---- шум ----
@njit(cache=True)
def _h(x, y, z):
    n = (x * 374761393 + y * 668265263 + z * 2147483647 + 1274126177) & 0xffffffff
    n = ((n ^ (n >> 13)) * 1274126177) & 0xffffffff
    n = ((n ^ (n >> 16)) * 668265263) & 0xffffffff
    return ((n ^ (n >> 15)) & 0xffffff) / 16777215.0


@njit(cache=True)
def _noise(p, out):
    for i in range(p.shape[0]):
        x, y, z = p[i]
        fx, fy, fz = np.floor(x), np.floor(y), np.floor(z)
        ix, iy, iz = int(fx), int(fy), int(fz)
        x -= fx; y -= fy; z -= fz
        x = x * x * (3 - 2 * x); y = y * y * (3 - 2 * y); z = z * z * (3 - 2 * z)
        s = 0.0
        for a in range(2):
            for b in range(2):
                for c in range(2):
                    s += _h(ix + a, iy + b, iz + c) * (x if a else 1 - x) * (y if b else 1 - y) * (z if c else 1 - z)
        out[i] = s


def noise(p, f, seed=0, oct=1):
    """Просторовий шум 0..1; `f` — разів на метр (число чи трійка)."""
    q = p.reshape(-1, 3).astype(np.float64); r = np.zeros(len(q)); a = 1.; tot = 0.
    f = np.asarray(f, np.float64) * np.ones(3)
    for o in range(oct):
        t = np.zeros(len(q)); _noise(q * f * 2 ** o + 17.3 * (seed + o * 3) + 500, t); r += t * a; tot += a; a *= .5
    return (r / tot).reshape(p.shape[:-1]).astype(np.float32)


@njit(cache=True)
def _cells(p, out):
    for i in range(p.shape[0]):
        x, y, z = p[i]; ix, iy, iz = int(np.floor(x)), int(np.floor(y)), int(np.floor(z))
        a = 9.0; b = 9.0
        for u in range(-1, 2):
            for v in range(-1, 2):
                for w in range(-1, 2):
                    X, Y, Z = ix + u, iy + v, iz + w
                    d = (X + _h(X, Y, Z) - x) ** 2 + (Y + _h(X + 91, Y, Z) - y) ** 2 + (Z + _h(X, Y + 57, Z) - z) ** 2
                    if d < a: b = a; a = d
                    elif d < b: b = d
        out[i, 0] = np.sqrt(a); out[i, 1] = np.sqrt(b) - np.sqrt(a)


def cells(p, f, seed=0):
    """Комірки: відстань до найближчої точки й до межі."""
    q = p.reshape(-1, 3).astype(np.float64) * (np.asarray(f, np.float64) * np.ones(3)) + 7.7 * seed + 300
    r = np.zeros((len(q), 2)); _cells(q, r); return r.reshape(p.shape[:-1] + (2,)).astype(np.float32)


def ss(a, b, x):
    t = np.clip((x - a) / (b - a), 0, 1); return t * t * (3 - 2 * t)


def mix(a, b, t):
    t = np.asarray(t)[..., None] if np.ndim(t) == np.ndim(a) - 1 else t
    return a + (np.asarray(b, np.float32) - a) * t


def normal_map(h, S, strength):
    """Карта нормалей із карти висот (у текселах)."""
    gx = cv2.Sobel(h, cv2.CV_32F, 1, 0, ksize=3) / 8 * strength; gy = cv2.Sobel(h, cv2.CV_32F, 0, 1, ksize=3) / 8 * strength
    n = np.stack([-gx, gy, np.ones_like(h)], -1); n /= np.linalg.norm(n, axis=-1, keepdims=True)
    return n * .5 + .5


def srgb(c): return np.clip(c, 0, 1)


def save(path, rgb, q=None):
    cv2.imwrite(path, cv2.cvtColor((np.clip(rgb, 0, 1) * 255 + .5).astype(np.uint8), cv2.COLOR_RGB2BGR), [cv2.IMWRITE_JPEG_QUALITY, q] if q else [])


def write_glb(path, src, meshes, mats, images):
    """Пише GLB зі скелетом `src`. meshes: [(назва, [поверхня…])], поверхня має pos/nrm/uv/j/w/tri/mat і, може, col."""
    g = src.g; buf = bytearray(); V = []; A = []

    def view(b, target=None):
        while len(buf) % 4: buf.append(0)
        V.append(dict(buffer=0, byteOffset=len(buf), byteLength=len(b), **({'target': target} if target else {}))); buf.extend(b); return len(V) - 1

    def acc(a, ty, comp, target=None, mm=False, norm=False):
        d = dict(bufferView=view(a.tobytes(), target), componentType=comp, count=len(a), type=ty)
        if norm: d['normalized'] = True
        if mm: d['min'] = a.min(0).tolist(); d['max'] = a.max(0).tolist()
        A.append(d); return len(A) - 1
    sk = g['skins'][0]; ibm = src.acc(sk['inverseBindMatrices']).astype(np.float32)
    keep = set(sk['joints'])
    par = {c: i for i, n in enumerate(g['nodes']) for c in n.get('children', [])}
    root = sk['joints'][0]
    while root in par: root = par[root]
    ids = []

    def walk(i):
        if 'mesh' in g['nodes'][i]: return
        ids.append(i)
        for c in g['nodes'][i].get('children', []): walk(c)
    walk(root); new = {o: i for i, o in enumerate(ids)}
    nodes = []
    for o in ids:
        n = {k: v for k, v in g['nodes'][o].items() if k in ('name', 'translation', 'rotation', 'scale', 'matrix')}
        c = [new[x] for x in g['nodes'][o].get('children', []) if x in new]
        if c: n['children'] = c
        nodes.append(n)
    assert keep <= set(ids)
    skin = dict(inverseBindMatrices=acc(ibm, 'MAT4', 5126), joints=[new[j] for j in sk['joints']], name='Armature')
    mi = {m['name']: i for i, m in enumerate(mats)}; M = []
    for name, ps in meshes:
        pr = []
        for p in ps:
            at = dict(POSITION=acc(p['pos'].astype(np.float32), 'VEC3', 5126, 34962, True), NORMAL=acc(p['nrm'].astype(np.float32), 'VEC3', 5126, 34962),
                      TEXCOORD_0=acc(p['uv'].astype(np.float32), 'VEC2', 5126, 34962), JOINTS_0=acc(p['j'].astype(np.uint8), 'VEC4', 5121, 34962), WEIGHTS_0=acc(p['w'].astype(np.float32), 'VEC4', 5126, 34962))
            if 'col' in p: at['COLOR_0'] = acc((np.clip(p['col'], 0, 1) * 255 + .5).astype(np.uint8), 'VEC4', 5121, 34962, norm=True)
            pr.append(dict(attributes=at, indices=acc(p['tri'].reshape(-1).astype(np.uint32), 'SCALAR', 5125, 34963), material=mi[p['mat']]))
        M.append(dict(name=name, primitives=pr)); nodes.append(dict(name=name, mesh=len(M) - 1, skin=0))
        nodes[new[root]].setdefault('children', []).append(len(nodes) - 1)
    out = dict(asset=dict(version='2.0', generator='art/heroes.py'), scene=0, scenes=[dict(nodes=[new[root]])], nodes=nodes, meshes=M, skins=[skin], accessors=A, bufferViews=V, buffers=[dict(byteLength=0)], materials=mats)
    if images:
        out['images'] = [dict(uri=i) for i in images]; out['textures'] = [dict(source=i, sampler=0) for i in range(len(images))]; out['samplers'] = [dict(magFilter=9729, minFilter=9987)]
    while len(buf) % 4: buf.append(0)
    out['buffers'][0]['byteLength'] = len(buf); js = json.dumps(out, ensure_ascii=False).encode(); js += b' ' * (-len(js) % 4)
    with open(path, 'wb') as f:
        f.write(struct.pack('<4sII', b'glTF', 2, 28 + len(js) + len(buf))); f.write(struct.pack('<I4s', len(js), b'JSON') + js); f.write(struct.pack('<I4s', len(buf), b'BIN\0') + bytes(buf))
