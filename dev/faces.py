#!/usr/bin/env python3
"""Змінені обличчя восьми земель у фіналі: `python3 dev/faces.py` пише rust/data/faces.json.
Перше обличчя, коли правда відкрита (g().dawn == 1), друге після кінця (2), коли все живе й зелене. Землі ті самі, міняються небо, вода, рослини й окремі речі."""
import json, os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from landkit import R, heading
from lands import sky
DEAD = {f'nature/{a}': f'nature/{b}' for a, b in (('CommonTree_1', 'DeadTree_1'), ('CommonTree_2', 'DeadTree_2'), ('CommonTree_3', 'DeadTree_3'), ('CommonTree_4', 'DeadTree_4'), ('CommonTree_5', 'DeadTree_5'), ('Pine_1', 'DeadTree_1'), ('Pine_3', 'DeadTree_3'), ('Pine_4', 'DeadTree_2'), ('Pine_5', 'DeadTree_5'), ('Bush_Common_Flowers', 'DeadTree_5'))}
LIVE = {f'nature/DeadTree_{i}': f'nature/CommonTree_{i}' for i in range(1, 6)}
def put(kind, x, z, yaw=0, s=1.0, **k): return dict(kind=kind, x=x, z=z, yaw=yaw, s=s, **k)
def strew(kind, n, s, band, **k): return dict(kind=kind, n=n, s=list(s), band=list(band), **k)
def deck(a, b, w=4.6, kind='wood', arc=0.): return dict(a=[float(v) for v in a], b=[float(v) for v in b], w=w, kind=kind, arc=arc)
# літо після кінця: високе небо, ясний обрій
def bright(top=(.12, .36, .70), hor=(.60, .78, .90), haze=(.68, .80, .86), **k): return sky(top, hor, haze, (.24, .26, .16), (1, .95, .82), cover=.34, veil=.5, glow=1.2, murk=13, **k)
FLOWERS = [strew('nature/Bush_Common_Flowers', 150, (.6, 1.1), (-6, 5), far=95, flat=.6), strew('nature/Flower_3_Group', 170, (.7, 1.2), (-8, -.5), far=60), strew('nature/Flower_4_Group', 150, (.7, 1.2), (-8, -.5), far=60)]
PETALS = dict(round=1, size=[.05, .04], go=[.7, -.35, .4], share=.16, col=[1, .92, .95, .8], sway=.7)
F = {}
# ─── Вільшанка: згарище, прозорі люди, попіл у повітрі
F['home'] = [
    dict(sky=sky((.23, .23, .27), (.56, .47, .42), (.47, .42, .40), (.12, .11, .11), (1, .72, .5), (.62, .56, .54), (.25, .24, .27), .82, .8, .5, 5), dusk=sky((.17, .14, .18), (.82, .38, .20), (.54, .34, .27), (.1, .08, .08), (1, .5, .28), (.7, .42, .34), (.2, .17, .2), .8, .8, .7, 6, warm=1),
        fog=.0105, sun=[1, .80, .66, .72], amb=.92, sat=.52, soil=[.13, .12, .12, .8], burnt=True, swap=DEAD, hide=['nature/Fern', '@reed'], fall=dict(round=1, size=[.055, .05], go=[.8, -.55, .4], share=.62, col=[.62, .60, .60, .75], sway=.6),
        decor=[put('@brazier', -26, 14, 0, 1.0), put('@graves', -44, 36, 40, 1.0), put('@graves', 44, 40, 0, 1.1)], scatter=[strew('ash_ruin', 26, (.9, 1.2), (1.5, 9), gap=9, sink=.3, far=220, face=True), strew('@bones', 26, (.7, 1.1), (-7, -1), gap=6, far=60)]),
    dict(sky=bright(), fog=.0040, sun=[1, .96, .86, 1.08], amb=1.05, sat=.98, soil=[.17, .33, .07, .5], leaf=[.72, 1.05, .5], swap=LIVE, fall=PETALS, scatter=FLOWERS)]
# ─── Соляний Берег: море відступило, по дну можна йти до кораблів
F['salt'] = [
    dict(sky=sky((.40, .44, .48), (.80, .77, .72), (.74, .72, .69), (.34, .32, .3), (1, .93, .82), (.9, .88, .85), (.55, .55, .58), .5, .8, .6, 6), fog=.0052, sun=[1, .95, .88, .95], amb=.95, sat=.66, drain=[.3, .10], hide=['@reed'], paint=dict(shore=[.42, .38, .32], tip=[.6, .55, .38, .5]),
        decor=[put('@hull:whole', -300, 90, 70, 1.4, lean=16), put('@hull:whole', -250, 140, 200, 1.3, lean=-14), put('@hull', 20, 330, 120, 1.4, lean=10), put('@hull:whole', 180, -230, 20, 1.3, lean=-18), put('@mast', -230, -40, 30, 1.2, lean=20), put('@mast', 70, -290, 0, 1.2, lean=-16), put('salt_big', 60, -310, 0, .9), put('@arch:pale', -200, -90, 60, 1.6), put('@ribs', -330, -60, 40, 2.0), put('@ribs', 250, -300, 100, 1.8)],
        scatter=[strew('salt_boat', 34, (.9, 1.2), (6, 90), gap=11, zones=['lake'], lean=22, far=260), strew('@hull', 9, (1.0, 1.4), (20, 100), gap=34, zones=['lake'], lean=14, sink=.4), strew('@shard:salt', 46, (.7, 1.8), (3, 70), gap=7, zones=['lake'], far=240), strew('@bones', 40, (.9, 1.8), (3, 60), gap=7, zones=['lake'], far=90), strew('nature/Rock_Medium_1', 130, (.5, 2.0), (2, 90), gap=3, zones=['lake'], sink=.3, tint=[1.0, .98, .9])]),
    dict(sky=bright((.08, .34, .70), (.52, .78, .90), (.62, .80, .88)), fog=.0030, sun=[1, .96, .86, 1.2], amb=1.05, sat=1.02, leaf=[.8, 1.05, .55], paint=dict(low=[.13, .24, .06], high=[.30, .40, .13], cap=[.15, .28, .07, .85], tip=[.35, .5, .16, .4]), scatter=FLOWERS)]
# ─── Сутінь: туман зник, видно все місто
F['city'] = [
    dict(sky=sky((.22, .36, .58), (.93, .80, .66), (.80, .74, .68), (.28, .26, .26), (1, .84, .62), (1, .92, .82), (.48, .5, .6), .34, .5, 1.1, 11, warm=.4), fog=.0030, sun=[1, .88, .70, 1.0], amb=1.0, sat=.88, decor=[put('un_big', 0, -120, 0, .6)] if False else [], scatter=[strew('nature/Bush_Common', 90, (.6, 1.0), (-5, 5), far=90, tint=[.7, .85, .5])]),
    dict(sky=bright(), fog=.0030, sun=[1, .95, .85, 1.1], amb=1.05, sat=1.0, soil=[.16, .30, .08, .45], leaf=[.8, 1.05, .55], swap=LIVE, scatter=FLOWERS + [strew('nature/CommonTree_5', 60, (.6, .9), (-6, -2), gap=6, tint=[1.15, .95, 1.0], far=200)])]
# ─── Блідий Край: брама поховань відчинена, нежить уже не ворог
F['pale'] = [
    dict(sky=sky((.30, .30, .42), (.96, .78, .58), (.78, .69, .62), (.3, .28, .28), (1, .82, .58), (1, .86, .74), (.46, .43, .52), .6, .8, .9, 7, warm=.6), fog=.0062, sun=[1, .86, .68, .98], amb=1.0, sat=.82, paint=dict(low=[.29, .28, .24], high=[.56, .53, .44], tip=[1.0, .9, .72, .8]),
        decor=[put('un_arch', -30, 12, 90, 1.5), put('@brazier', -26, 22, 0, 1.1), put('@brazier', -26, 2, 0, 1.1)], scatter=[strew('@lantern', 60, (1.0, 1.5), (-7, -2), gap=9, far=180), strew('un_statue', 26, (.9, 1.1), (-3.2, -1.6), gap=9, far=160, face=True), strew('nature/Flower_3_Group', 120, (.7, 1.1), (-7, -1), far=60)]),
    dict(sky=bright(), fog=.0036, sun=[1, .95, .84, 1.1], amb=1.05, sat=.98, leaf=[.75, 1.05, .5], swap=LIVE, still=True, paint=dict(low=[.12, .22, .06], high=[.29, .38, .13], cap=[.16, .28, .08, .85], tip=[.5, .62, .3, .35]), scatter=FLOWERS)]
# ─── Білий Кряж: час відтанув
F['snow'] = [
    dict(sky=sky((.24, .42, .62), (.80, .82, .80), (.74, .78, .78), (.34, .36, .3), (1, .92, .76), (1, .97, .92), (.55, .62, .7), .48, .6, 1.0, 9), fog=.0052, sun=[1, .94, .82, 1.15], amb=1.05, sat=.92, still=True, hide=['@shard:ice', '@shard:blue'],
        melt=[[-60, -4, 60], [-28, 62, 52], [0, 28, 40], [-130, 40, 62], [-160, 96, 55], [-110, 140, 45], [58, -4, 34], [150, 112, 55], [180, 30, 45], [62, 178, 50], [186, 272, 45], [-204, -104, 48], [-240, 24, 55], [-300, 160, 55], [-318, 290, 45], [-134, 254, 50], [8, 292, 45], [112, -156, 45], [206, -240, 45], [322, -188, 45], [-140, -262, 45], [-262, -300, 45], [6, -244, 40]],
        decor=[put('gn_house', -80, -14, 60, 1.0), put('gn_house2', -78, 6, 110, 1.0), put('gn_house', -46, -20, -30, .95)], scatter=[strew('nature/Bush_Common', 160, (.5, 1.0), (-6, 4), far=95, tint=[.7, .95, .5]), strew('nature/Flower_3_Group', 170, (.7, 1.2), (-8, -1), far=60), strew('@crag:pale', 60, (.7, 1.6), (-1, 5), gap=5, sink=.4)]),
    dict(sky=bright(), fog=.0036, sun=[1, .96, .86, 1.12], amb=1.05, sat=1.0, still=True, hide=['@shard:ice', '@shard:blue'], melt=[[0, 0, 640]], leaf=[.78, 1.05, .55], swap={k: v for k, v in LIVE.items()}, scatter=FLOWERS)]
# ─── Горно Глибин: на Стіні вже всі, вона світиться
F['deep'] = [
    dict(paint=dict(vein=[1.0, .78, .36, .9], liq=[1, .62, .18], rock2=[.30, .27, .235]), sat=1.0, amb=.95, scatter=[strew('@brazier', 40, (.9, 1.2), (-4, -1.6), gap=12, far=170), strew('gn_banner', 30, (.95, 1.1), (-2.4, -1.2), gap=11, far=160, face=True), strew('gn_statue', 16, (.95, 1.2), (-3.4, -1.8), gap=16, far=180, face=True)]),
    dict(sky=bright(), paint=dict(vein=[.45, .85, 1.0, .55], liq=[1, .55, .15], low=[.13, .24, .07], high=[.30, .39, .14], cap=[.17, .29, .08, .7]), fog=.005, sun=[1, .95, .85, 1.1], sat=1.05, amb=1.0, leaf=[.78, 1.02, .6], scatter=[strew('@brazier', 40, (.9, 1.2), (-4, -1.6), gap=12, far=170), strew('gn_banner', 40, (.95, 1.1), (-2.4, -1.2), gap=10, far=160, face=True)])]
# ─── Затоплена Столиця: вода пішла, відкрито нижнє місто
F['drown'] = [
    dict(sky=sky((.27, .42, .56), (.85, .82, .74), (.74, .75, .72), (.24, .24, .2), (1, .90, .72), (1, .95, .88), (.5, .54, .6), .45, .6, 1.0, 9), fog=.0050, sun=[1, .92, .78, 1.1], amb=1.0, sat=.86, still=True, drain=[.35, .11], hide=['@reed'], paint=dict(shore=[.20, .22, .13]),
        decks=[deck((8, 1.66, 324), (26, -999, 336)), deck((152, 2.26, 212), (138, -999, 226)), deck((36, 2.66, 42), (52, -999, 56)), deck((-66, 3.06, -200), (-78, -999, -214))],
        scatter=[strew('drown_statue', 22, (.9, 1.3), (4, 50), gap=14, far=220), strew('drown_prop1', 50, (.9, 1.1), (3, 40), gap=6, far=110), strew('drown_ruin', 34, (.9, 1.3), (4, 60), gap=11, far=220), strew('@lantern', 40, (1, 1.3), (3, 34), gap=11, far=170), strew('nature/Plant_7', 160, (.7, 1.6), (2, 40), far=80, tint=[.45, .7, .4])]),
    dict(sky=bright(), fog=.0032, sun=[1, .95, .85, 1.12], amb=1.05, sat=1.0, still=True, paint=dict(cap=[.15, .28, .08, .8]), scatter=FLOWERS + [strew('drown_lamp', 30, (1, 1.1), (-3, -1.4), gap=12, far=150)])]
# ─── Драговина: болото було селом
F['bog'] = [
    dict(sky=sky((.20, .27, .38), (.93, .74, .50), (.72, .64, .52), (.16, .16, .12), (1, .80, .52), (1, .84, .66), (.42, .42, .46), .5, .7, 1.0, 8, warm=.6), fog=.0066, sun=[1, .86, .64, 1.0], amb=1.0, sat=.86, drain=[.55, .12], hide=['@reed', '@shroom', 'nature/DeadTree_2'],
        scatter=[strew('@house', 46, (.9, 1.1), (6, 26), gap=10, zones=['lake', 'reeds'], sink=.2, far=210, face=True), strew('drown_house', 40, (.9, 1.1), (6, 30), gap=9, zones=['lake', 'reeds'], sink=.2, far=210, face=True), strew('@lantern', 60, (.9, 1.2), (1.5, 20), gap=8, zones=['lake', 'reeds'], far=170), strew('salt_boat', 16, (.9, 1.1), (4, 40), gap=12, zones=['lake', 'reeds'], lean=16, far=170), strew('nature/Bush_Common', 120, (.6, 1.1), (1, 30), zones=['lake', 'reeds'], far=95, tint=[.6, .8, .45])]),
    dict(sky=bright((.14, .38, .62), (.62, .80, .82), (.68, .80, .78)), fog=.0045, sun=[1, .95, .82, 1.2], amb=1.1, sat=1.02, soil=[.15, .31, .07, .55], leaf=[.72, 1.05, .5], swap=LIVE, still=True, fall=PETALS, scatter=FLOWERS)]
if __name__ == '__main__':
    t = json.dumps(F, ensure_ascii=False, separators=(',', ':'), default=list)
    for l in F: t = t.replace(f'"{l}":[', f'\n"{l}":[')
    open(R + '/rust/data/faces.json', 'w').write(t + '\n'); print(len(t) // 1024, 'КБ')
