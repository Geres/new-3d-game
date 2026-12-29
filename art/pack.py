"""Стискає GLB народів без видимої втрати: нормалі, ваги й розгортка цілими числами, короткі номери точок, без повторів.
python3 art/pack.py [файл…] — типово вся тека game/assets/races. Повторний запуск нічого не міняє."""
import sys, os, glob, json, struct, numpy as np
T = {5120: np.int8, 5121: np.uint8, 5122: np.int16, 5123: np.uint16, 5125: np.uint32, 5126: np.float32}; N = dict(SCALAR=1, VEC2=2, VEC3=3, VEC4=4, MAT4=16)
def pack(path):
    b = open(path, 'rb').read(); n = struct.unpack('<I', b[12:16])[0]; j = json.loads(b[20:20 + n]); o = 20 + n + 8
    if j['asset'].get('extras') == 'pack': return len(b), len(b)
    def get(i):
        a = j['accessors'][i]; v = j['bufferViews'][a['bufferView']]; t = T[a['componentType']]; k = N[a['type']]; return np.frombuffer(b, t, a['count'] * k, o + v.get('byteOffset', 0) + a.get('byteOffset', 0)).reshape(-1, k)
    buf = bytearray(); V, A, seen = [], [], {}
    def put(a, ty, comp, norm=False, target=None, mm=False, pad=0):
        raw = np.pad(a, ((0, 0), (0, pad))) if pad else a; key = (raw.tobytes(), ty, comp)
        if key in seen: return seen[key]
        while len(buf) % 4: buf.append(0)
        v = dict(buffer=0, byteOffset=len(buf), byteLength=raw.nbytes)
        if target: v['target'] = target
        if pad: v['byteStride'] = raw.shape[1] * raw.itemsize
        V.append(v); buf.extend(raw.tobytes()); d = dict(bufferView=len(V) - 1, componentType=comp, count=len(a), type=ty)
        if norm: d['normalized'] = True
        if mm: d['min'], d['max'] = a.min(0).tolist(), a.max(0).tolist()
        A.append(d); seen[key] = len(A) - 1; return len(A) - 1
    def f32(i): a = get(i); c = j['accessors'][i]; return a.astype(np.float32) / (np.iinfo(a.dtype).max if c.get('normalized') else 1)
    for m in j['meshes']:
        for p in m['primitives']:
            at = p['attributes']; idx = get(p['indices']).reshape(-1).astype(np.int64); L = {k: f32(i) if k != 'JOINTS_0' else get(i) for k, i in at.items()}
            skin_uv = 'WEIGHTS_0' not in L or np.abs(L.get('TEXCOORD_0', np.zeros((1, 2)))).max() > 0
            if not skin_uv: L.pop('TEXCOORD_0')
            nrm = L['NORMAL'] / np.maximum(np.linalg.norm(L['NORMAL'], axis=1, keepdims=True), 1e-9); Q = dict(POSITION=(L['POSITION'].astype(np.float32), 'VEC3', 5126, False, 0), NORMAL=(np.round(nrm * 127).astype(np.int8), 'VEC3', 5120, True, 1))
            if 'TEXCOORD_0' in L:
                u = L['TEXCOORD_0']; Q['TEXCOORD_0'] = (np.round(u * 65535).astype(np.uint16), 'VEC2', 5123, True, 0) if u.min() >= 0 and u.max() <= 1 else (u, 'VEC2', 5126, False, 0)
            if 'COLOR_0' in L: Q['COLOR_0'] = (np.round(L['COLOR_0'] * 255).astype(np.uint8), 'VEC4', 5121, True, 0)
            if 'JOINTS_0' in L:
                w = L['WEIGHTS_0']; w = w / np.maximum(w.sum(1, keepdims=True), 1e-9); q = np.floor(w * 255).astype(np.int32); q[np.arange(len(q)), w.argmax(1)] += 255 - q.sum(1); Q['JOINTS_0'] = (get(at['JOINTS_0']).astype(np.uint8), 'VEC4', 5121, False, 0); Q['WEIGHTS_0'] = (q.astype(np.uint8), 'VEC4', 5121, True, 0)
            # однакові точки зливаються, порожні трикутники й нічиї точки зникають
            raw = np.concatenate([np.ascontiguousarray(a).view(np.uint8).reshape(len(a), -1) for a, *_ in Q.values()], 1); _, first, inv = np.unique(np.ascontiguousarray(raw).view(np.dtype((np.void, raw.shape[1]))).reshape(-1), return_index=True, return_inverse=True); t = inv.reshape(-1)[idx].reshape(-1, 3); t = t[(t[:, 0] != t[:, 1]) & (t[:, 1] != t[:, 2]) & (t[:, 0] != t[:, 2])]
            # точки в порядку вживання: краще стискається й швидше малюється
            _, f1, i1 = np.unique(t.reshape(-1), return_index=True, return_inverse=True); order = np.argsort(np.argsort(f1)); use = np.unique(t.reshape(-1))[np.argsort(f1)]; t = order[i1.reshape(-1)]; sel = first[use]
            p['attributes'] = {k: put(a[sel], ty, c, nm, 34962, k == 'POSITION', pd) for k, (a, ty, c, nm, pd) in Q.items()}; p['indices'] = put(t.astype(np.uint16 if len(sel) < 65535 else np.uint32).reshape(-1, 1), 'SCALAR', 5123 if len(sel) < 65535 else 5125, False, 34963)
    for s in j.get('skins', []): s['inverseBindMatrices'] = put(get(s['inverseBindMatrices']), 'MAT4', 5126)
    while len(buf) % 4: buf.append(0)
    j.update(accessors=A, bufferViews=V, buffers=[dict(byteLength=len(buf))], extensionsUsed=['KHR_mesh_quantization']); j['asset']['extras'] = 'pack'; js = json.dumps(j, ensure_ascii=False, separators=(',', ':')).encode(); js += b' ' * (-len(js) % 4)
    with open(path, 'wb') as f: f.write(struct.pack('<4sII', b'glTF', 2, 28 + len(js) + len(buf)) + struct.pack('<I4s', len(js), b'JSON') + js + struct.pack('<I4s', len(buf), b'BIN\0') + bytes(buf))
    return len(b), os.path.getsize(path)
if __name__ == '__main__':
    l = sys.argv[1:] or sorted(glob.glob(os.path.join(os.path.dirname(os.path.abspath(__file__)), '../game/assets/races/*.glb'))); r = [pack(p) for p in l]; print('стиснуто', len(l), 'файлів:', round(sum(a for a, _ in r) / 1e6, 1), '→', round(sum(b for _, b in r) / 1e6, 1), 'МБ')
