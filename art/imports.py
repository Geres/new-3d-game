"""Правильний імпорт карт для 3D: стиснення для відеокарти й зменшені копії. Запускати після появи нових файлів."""
import glob, os, re
A = os.path.join(os.path.dirname(os.path.abspath(__file__)), '../game/assets/')
n = 0
for d in ('heroes', 'chars', 'village', 'props', 'nature', 'ground', 'animals'):
    for f in glob.glob(A + d + '/*.import'):
        s = open(f).read()
        if 'importer="texture"' not in s: continue
        nm = os.path.basename(f).lower(); normal = bool(re.search(r'(_n\.jpg|normal)', nm)); t = s
        for k, v in (('compress/mode', '2'), ('mipmaps/generate', 'true'), ('compress/normal_map', '1' if normal else '0' if 'water' in nm else None), ('detect_3d/compress_to', '1')):
            if v is not None: t = re.sub(rf'^{k}=.*$', f'{k}={v}', t, flags=re.M)
        if t != s: open(f, 'w').write(t); n += 1
# картинки вмінь лишаються без втрат, але зі зменшеними копіями
for f in glob.glob(A + 'skills/*.import'):
    s = open(f).read(); t = s.replace('mipmaps/generate=false', 'mipmaps/generate=true')
    if t != s: open(f, 'w').write(t); n += 1
# шум хмар: без втрат, бо стиснення дало б на небі квадрати
for f in glob.glob(A + 'sky/*.import'):
    s = open(f).read(); t = s.replace('mipmaps/generate=false', 'mipmaps/generate=true').replace('detect_3d/compress_to=1', 'detect_3d/compress_to=0')
    if t != s: open(f, 'w').write(t); n += 1
print('виправлено', n)
