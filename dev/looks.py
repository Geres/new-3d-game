"""Вигляд загонів восьми рас: з чого складається кожна постать.
Місця оздоб рахуються від суглобів і підганяються під будову народу (числа ті самі, що у folk.rs)."""

# будова: (ширина, глибина, висота тулуба, розліт плечей, руки, довжина ніг, стопа, голова, шия)
F = dict(man=(1, 1, 1, 1, 1, 1, 1, 1, 1), elf=(.9, .9, 1.03, .95, .88, 1.09, .95, .94, .88), dwarf=(1.3, 1.34, .88, 1.22, 1.36, .6, 1.24, 1.2, 1.3), orc=(1.26, 1.2, 1.02, 1.3, 1.38, .9, 1.16, 1.06, 1.55), khan=(1.4, 1.3, 1.04, 1.45, 1.52, .88, 1.22, 1., 1.7),
         goblin=(.96, .98, .86, .94, .86, .72, 1.42, 1.5, .8), gobking=(1.6, 1.7, .92, 1.35, 1.35, .6, 1.4, 1.55, 1.4), ogre=(1.55, 1.6, 1.02, 1.5, 1.75, .72, 1.4, .98, 1.9), troll=(1.34, 1.3, 1.02, 1.42, 1.5, .74, 1.5, 1.15, 1.6), imp=(.86, .9, .88, .95, .8, .82, 1.2, 1.3, .8),
         fiend=(1.2, 1.12, 1.03, 1.24, 1.24, 1., 1.1, 1.03, 1.35), titan=(1.36, 1.24, 1.05, 1.4, 1.44, 1., 1.2, .94, 1.6), angel=(1.02, 1., 1.04, 1.04, 1.02, 1.08, 1., .95, .98), gaunt=(.94, .9, 1.05, 1., .88, 1.1, 1., .98, .85))
SKIN = dict(elf=[1., .93, .86, .12], dk=[.34, .27, .46, .8], orc=[.30, .40, .15, .85], goblin=[.46, .50, .12, .85], ogre=[.44, .40, .27, .75], troll=[.30, .40, .19, .92], fiend=[.52, .07, .045, .85], imp=[.62, .16, .06, .85], pale=[.62, .66, .72, .75], bull=[.32, .17, .10, .7])
EYES = dict(dk=[.75, .3, 1., 2.2], orc=[1., .35, .05, 1.2], goblin=[1., .85, .1, 1.4], fire=[1., .5, .08, 3.], cold=[.35, .8, 1., 2.6], blood=[1., .08, .05, 2.4], holy=[1., .85, .45, 2.2])
HEAD = set('horns_ram horns_up horns_big horns_bull horns_imp antlers antlers_leaf crown_king crown_dwarf crown_dark crown_ice crown_spider crown_moon crown_junk halo halo_big hat_death hat_top helm_miner cap_gun goggles helm_tusk helm_angel helm_dread blind mask_skull feathers_head mohawk topknot beard_dwarf beard_long owl_cowl eyes nose_warts'.split())
CHEST = set('plate_gold plate_rib chest_strap vest warts leaf_cloak moon_back needle_fan'.split()); PADS = set('pads_spike pads_skull pads_fur pads_gold pads_leaf'.split()); NECK = set('ruff collar_iron flame_neck'.split())
BACK = set('back_barrel back_rockets back_sack back_scrolls wings_white wings_gold wings_fire wings_bat wings_imp wings_arch wings_moth'.split()); HIPS = set('gown gown_torn tabard loin skulls_belt tail_imp ribbons watch'.split())
r3 = lambda v: ','.join(f'{x:.3f}'.rstrip('0').rstrip('.') for x in v)


def T(folk, name, k=1., at=(0, 0, 0), rot=(0, 0, 0), dye=None, glow=1., flap=0, ghost=0, bone=None):
    """Рядок оздоби для trim.rs: кістка, місце й розмір за будовою народу."""
    w, d, h, sp, arm, leg, foot, hd, nk = F[folk]; s = (1, 1, 1); b = bone; o = list(at)
    if b: pass
    elif name in HEAD: b = 'Head'; s = (hd,) * 3; o = [x * hd for x in o]
    elif name in CHEST: b = 'spine_03'; s = (w * 1.03, h * 1.02, d * 1.05)
    elif name in PADS: b = 'spine_03'; s = (sp * .55 + w * .5, (h + arm) / 2, (d + arm) / 2); o[1] += .145 * h
    elif name == 'mantle_feather': b = 'spine_03'; s = (sp * .6 + w * .45, h, d * 1.05)
    elif name in NECK: b = 'neck_01'; s = (max(nk, w * .8),) * 3
    elif name in BACK: b = 'spine_03'; q = (w + h) / 2; s = (q,) * 3; o[2] -= (d - 1) * .10
    elif name in HIPS: b = 'pelvis'; s = ((w * 1.0 + .02), leg if 'gown' in name else (leg + 1) / 2, d)
    elif name == 'barrel': b = 'spine_01'; s = (w * 1.12, h * 1.05, d * 1.12)
    elif name == 'maw': b = 'spine_01'; s = (w * .82, h * .95, d * .92); o[2] += (d - 1) * .10 + .02
    elif name == 'drum': b = 'spine_02'; s = (w * .98,) * 3; o[2] += (d - 1) * .12
    else: raise SystemExit(f'куди чіпляти {name}?')
    k = k if isinstance(k, (tuple, list)) else (k,) * 3; p = [f'+{name}', b, r3(o), r3(rot), r3([x * y for x, y in zip(s, k)])]
    if dye or flap or ghost or glow != 1: p.append(r3(list(dye or (1, 1, 1))[:3] + [glow]))
    if flap or ghost: p.append(str(flap))
    if ghost: p.append(str(ghost))
    return '|'.join(p)
def W(m, s=1.): return dict(model=m, pos=[0, .09, .02], rot=[90, 0, 0], scale=s)
def SH(m, s=1.): return dict(model=m, pos=[0, .05, 0], rot=[-90, 180, 0], scale=s)
BOW = dict(model='@bow', pos=[0, .08, .02], rot=[-90, 180, 0], scale=1.)
def man(body, folk='man', head=None, trim=(), **k):
    """trim: рядки trim.rs або (назва, {параметри T})."""
    d = dict(body=body, trim=[t if isinstance(t, str) else T(folk, t[0], **t[1]) for t in trim], **k)
    if folk != 'man': d['folk'] = folk
    if head: d['head'] = head
    return d
def t(name, **k): return (name, k)
def beast(n, h, **k): return dict(beast=n, scale=h, **k)
def ride(look, file, h, seat, **k): look['mount'] = dict(file=file, scale=h, seat=[round(seat[0] * h, 3), round(seat[1] * h, 3)], **k); return look
def hair(c, *l): return dict(hair=['Hair_' + x for x in l], hair_col=[*c, 1.])
A = lambda idle='Idle', walk='Jog_Fwd', hit='Sword_Regular_A', shoot=None, react=None: {k: v for k, v in dict(idle=idle, walk=walk, hit=hit, shoot=shoot, react=react).items() if v}
MELEE, SHIELD, STAFF, BOWS = A(), A('Idle_Shield'), A('Idle', 'Walk', 'Staff_Swing', 'Spell_Simple_Shoot'), A('Idle', 'Jog_Fwd', 'Punch_Cross', 'Bow_Shot')
BEAST = A('Idle', 'Walk', 'Attack', None, 'HitReact'); BREATH = A('Idle', 'Walk', 'Attack', 'Attack', 'HitReact'); RIDER = A('Idle', 'Walk', 'Attack'); BIG = A('Idle', 'Walk', 'Melee_Hook')
L = {}
def unit(i, anim, *looks, tall=None): L[i] = dict(looks=list(looks), anim=anim, **({'tall': tall} if tall else {}))
SILV, WHITE, BLACK, GINGER, GREY, GOLDH = (.72, .74, .72), (.86, .85, .88), (.03, .025, .03), (.45, .16, .05), (.42, .40, .38), (.62, .42, .17)


# =============== ЕЛЬФИ: срібло й молода зелень ===============
E = dict(folk='elf', skin=SKIN['elf'])
unit('el_wardens', BOWS, man('Male_Ranger', 'elf', 'h_elf_m', [t('leaf_cloak'), t('tabard', dye=(.20, .30, .09)), 'quiver|0.16,0.24,0.12|0.85,0.9,0.8'], hide=['Pauldron'], skin=SKIN['elf'], tint=[.30, .42, .22, 0], left=BOW, hair=[]),
     man('Female_Ranger', 'elf', 'h_elf_f', [t('leaf_cloak'), t('tabard', dye=(.20, .30, .09)), 'quiver|0.16,0.24,0.12|0.85,0.9,0.8'], hide=['Pauldron'], skin=SKIN['elf'], tint=[.30, .42, .22, 0], left=BOW, hair=[]))
unit('el_leafmaids', STAFF, man('Female_Peasant', 'elf', 'h_elf_f', [t('gown', dye=(.42, .62, .36)), t('ribbons', dye=(.75, .95, .6)), 'wreath', '~leaf|spine_02|0,0,0|0.8'], hide=['Legs', 'Feet'], skin=SKIN['elf'], tint=[.78, 1.05, .72, 1], right=W('+s_leaf'), **hair((.50, .22, .08), 'Long')))
unit('el_dancers', A(hit='Twin_Slash'), man('Female_Ranger', 'elf', 'h_elf_f', [t('ribbons', dye=(.55, .95, 1.)), t('ribbons', k=(1.2, .85, 1.2), dye=(.9, 1., .95)), 'circlet|0.8,0.85,0.9|0.3,0.9,0.8'], hide=['Hood', 'Pauldron'], skin=SKIN['elf'], tint=[.42, .72, .72, 0], right=W('+o_Sword_elf'), left=W('+o_Sword_elf'), **hair(SILV, 'Long')))
unit('el_stagriders', RIDER, ride(man('Male_Ranger', 'elf', 'h_elf_m', [t('pads_leaf'), t('crown_moon')], hide=['Hood', 'Pauldron'], skin=SKIN['elf'], tint=[.45, .62, .42, 0], right=W('+l_spear_gold'), **hair(GOLDH, 'SlickBack')), 'spirit_stag', 2.75, (.545, -.02), paint=[[1.0, .92, .80, .55]]), tall=3.0)
unit('el_moonbows', BOWS, man('Female_Peasant', 'elf', 'h_elf_f', [t('moon_back', k=1.12), t('crown_moon', k=1.15), t('gown', k=(.92, 1, .92), dye=(.52, .60, .86)), t('ribbons', dye=(.80, .88, 1.1)), 'circlet|0.8,0.85,0.95|0.4,0.7,1.0'], hide=['Legs', 'Feet'], skin=SKIN['elf'], tint=[.62, .72, 1.25, 1], left=dict(BOW, scale=1.25), scale=1.08, **hair(WHITE, 'Long')))
unit('el_owls', STAFF, man('Male_Wizard', 'elf', 'h_elf_m', [t('owl_cowl'), t('mantle_feather', k=(1.12, 1.12, 1.12)), t('gown', dye=(.30, .22, .14))], parts=['Wizard'], hide=['Legs', 'Feet'], skin=SKIN['elf'], tint=[.62, .52, .40, 0], right=W('+s_owl'), scale=1.08, hair=[]), beast('b_owl', 1.75, lift=.35), tall=2.25)
unit('el_unicorns', BEAST, beast('unicorn', 2.95, trim=['~holy|0,.5,0|.45']), tall=2.9)
unit('el_oaks', BIG, man('Male_Peasant', 'titan', None, ['~leaf|spine_03|0,.4,0|1.2'], frame='oakman', naked=True, scale=1.62), tall=3.8)
unit('el_dragon', BREATH, beast('crystal_dragon', 4.6, tint=[1.55, 1.85, 1.62, .10], trim=['~leaf|0,.45,0|.5']), tall=4.5)
unit('el_mother', BIG, man('Female_Peasant', 'elf', None, [t('wings_moth', k=1.05, flap=.12), '~leaf|spine_02|0,0,0|1.6'], frame='mother', naked=True, scale=2.15), tall=4.6)

# =============== ТЕМНІ ЕЛЬФИ: лілове, чорне, біле волосся ===============
D = dict(skin=SKIN['dk'], eyes=EYES['dk'])
unit('dk_knives', A(hit='Twin_Slash'), man('Male_Ranger', 'elf', 'h_elf_m', ['rags|0.05,0.035,0.08|0.3,0.12,0.45', '~shade|spine_01|0,-.2,0|.6'], hide=['Pauldron'], tint=[.20, .13, .30, 0], right=W('+o_Dagger_night'), left=W('+o_Dagger_night'), hair=[], **D))
unit('dk_needles', A(hit='Stock_Bash', shoot='Crossbow_Shot'), man('Female_Ranger', 'elf', 'h_elf_f', [t('needle_fan'), t('gown_torn', k=(.95, .50, .95), dye=(.20, .07, .28)), t('ruff', k=.72, dye=(.30, .08, .42)), '~venom|hand_l|0,0,0|.35'], hide=['Hood', 'Pauldron', 'Arms'], bare=['Arms'], tint=[.30, .13, .40, 0], right=W('@crossbow'), **D, **hair(WHITE, 'SlickBack')))
unit('dk_spiders', RIDER, ride(man('Male_Ranger', 'elf', 'h_elf_m', [t('pads_spike', k=.86, dye=(.8, .6, 1.2))], hide=['Hood', 'Pauldron'], tint=[.26, .15, .38, 0], right=W('+l_spear_dark'), **D, **hair(WHITE, 'SlickBack')), 'b_spider', 1.45, (.66, .10)), tall=2.7)
unit('dk_whisper', STAFF, man('Female_Peasant', 'elf', 'h_elf_f', [t('gown', dye=(.13, .06, .20)), t('blind', dye=(.12, .05, .2)), 'shroud|0.10,0.04,0.18|0.5,0.2,0.8', '~shade|spine_02|0,0,0|.7'], hide=['Legs', 'Feet'], tint=[.36, .22, .50, 1], right=W('+s_spider'), **D, **hair(WHITE, 'Long')))
unit('dk_duel', A(hit='Sword_Regular_A'), man('Male_Noble', 'elf', 'h_elf_m', ['cape|0.06,0.02,0.10|0.65,0.55,0.75', t('ruff', k=.8, dye=(.10, .04, .16))], hide=['Crown', 'Peasant', 'Pauldron', 'Gorget'], tint=[.30, .18, .44, 0], right=W('+o_Sword_duel'), scale=1.08, **D, **hair(WHITE, 'SlickBack')))
unit('dk_hunters', BOWS, man('Male_Ranger', 'elf', 'h_elf_m', ['shroud|0.05,0.02,0.10|0.45,0.2,0.75', 'quiver|0.08,0.05,0.12|0.6,0.3,0.9', t('mask_skull', k=.9, dye=(.5, .4, .7)), '~shade|spine_02|0,0,0|.9'], tint=[.13, .09, .20, 0], left=dict(BOW, scale=1.12), scale=1.08, hair=[], **D))
unit('dk_arachne', A('Idle', 'Walk', 'Attack', None, 'HitReact'), ride(man('Female_Ranger', 'elf', 'h_elf_f', [t('pads_spike', k=.8, dye=(.7, .5, 1.1)), t('crown_spider', k=1.1)], hide=['Hood', 'Pauldron', 'Belt', 'Legs', 'Feet', 'Arms'], bare=['Arms'], tint=[.22, .10, .32, 0], right=W('+l_spear_dark', 1.1), scale=1.5, **D, **hair(WHITE, 'Long')), 'b_drider', 2.05, (.60, .20)), tall=3.7)
unit('dk_priestess', STAFF, man('Female_Peasant', 'elf', 'h_elf_f', [t('gown', dye=(.22, .02, .13)), t('crown_spider', k=1.2), t('ruff', dye=(.18, .03, .12)), t('ribbons', dye=(.75, .1, .5)), t('pads_spike', k=.8, dye=(1., .75, .5)), '~venom|spine_02|0,.2,0|1.1'], hide=['Legs', 'Feet'], tint=[.55, .12, .36, 1], right=W('+s_spider', 1.12), scale=1.55, **D, **hair(WHITE, 'Long')), tall=3.3)
unit('dk_queen', A('Idle', 'Walk', 'Attack', None, 'HitReact'), ride(man('Female_Ranger', 'elf', 'h_elf_f', [t('crown_dark', k=1.35, dye=(1., .8, .5)), t('ruff', k=1.15, dye=(.24, .02, .12)), t('pads_spike', k=.95, dye=(1.1, .8, .45)), 'circlet|0.7,0.5,0.2|1.0,0.1,0.5', '~venom|spine_02|0,0,0|1.6'], hide=['Hood', 'Legs', 'Feet', 'Pauldron'], tint=[.50, .08, .30, 0], right=W('+s_spider', 1.2), scale=2.05, **D, **hair(WHITE, 'Long')), 'b_spider_queen', 3.0, (.395, .165)), tall=5.0)
unit('dk_dragon', BREATH, beast('wyvern', 4.7, dark=True, trim=['~shade|0,.2,0|.35']), tall=4.6)

# =============== ГНОМИ: мідь, залізо, руді бороди ===============
unit('gn_miners', A(hit='Axe_Chop'), man('Male_Peasant', 'dwarf', 'h_dwarf', [t('helm_miner'), t('beard_dwarf')], tint=[.62, .42, .30, 1], right=W('+o_Axe_pick'), hair=[], hair_col=[*GINGER, 1]))
unit('gn_brewers', A('Idle', 'Walk', 'Axe_Chop', 'OverhandThrow'), man('Male_Peasant', 'dwarf', 'h_dwarf', [t('back_barrel'), t('beard_dwarf', dye=(1.6, 2.2, 3.))], tint=[.95, .62, .28, 1], right=W('+o_mug', 1.35), **hair((.55, .36, .16), 'Balding')))
unit('gn_shields', SHIELD, man('Male_Knight_Cloth', 'dwarf', 'h_dwarf', [t('beard_dwarf'), t('helm_dread', k=(1.04, .9, 1.0), at=(0, .035, -.004), dye=(1.5, 1.1, .8))], hide=['Horns', 'Pauldron'], tint=[.70, .42, .30, 1], right=W('!Axe'), left=SH('+sh_tower', 1.12), hair=[], hair_col=[*GINGER, 1]))
unit('gn_guns', A(hit='Stock_Bash', shoot='Crossbow_Shot'), man('Male_Ranger', 'dwarf', 'h_dwarf', [t('cap_gun'), t('beard_dwarf', k=(1, .72, 1), dye=(.35, .5, .7)), t('chest_strap')], hide=['Hood', 'Pauldron'], tint=[.70, .36, .16, 0], right=W('+c_gun'), hair=[], hair_col=[*BLACK, 1]))
unit('gn_smiths', A('Idle', 'Walk', 'Hammer_Smash', 'Spell_Simple_Shoot'), man('Male_Peasant', 'dwarf', 'h_dwarf', [t('beard_long', dye=(1.5, 1.6, 1.8)), t('tabard', dye=(.30, .13, .05)), t('goggles'), 'runes|0.35,0.8,1.0'], hide=['Arms'], bare=['Arms'], tint=[.42, .50, .62, 1], right=W('+o_Hammer_rune', 1.25), scale=1.08, **hair(GREY, 'Balding')))
unit('gn_rams', RIDER, ride(man('Male_Knight_Cloth', 'dwarf', 'h_dwarf', [t('beard_dwarf'), t('helm_miner', dye=(.8, .8, .9))], hide=['Horns', 'Pauldron'], tint=[.75, .30, .20, 1], right=W('!Hammer_Small', 1.2), left=SH('Shield_Wooden', 1.0), hair=[], hair_col=[*GINGER, 1]), 'b_ram', 2.15, (.795, .0)), tall=2.7)
unit('gn_golem', BIG, man('Male_Peasant', 'titan', None, ['~steam|spine_03|.17,.55,-.26|1.0', '~steam|spine_03|-.17,.55,-.26|1.0'], frame='golem', naked=True, scale=1.72), tall=3.5)
unit('gn_mole', BEAST, beast('b_mole', 2.85, trim=['~smoke|.2,.98,-.46|.28', '~smoke|-.2,.98,-.46|.28']), tall=2.9)
unit('gn_fort', BREATH, beast('b_fort', 5.3, trim=['~smoke|.155,.66,-.06|.22', '~smoke|-.155,.66,-.06|.22']), tall=5.0)
unit('gn_king', A('Idle', 'Walk', 'Hammer_Smash'), man('Male_Knight_Cloth', 'dwarf', 'h_dwarf', ['furcape|0.32,0.03,0.03|0.8,0.6,0.2', t('beard_dwarf', k=(1.15, 1.2, 1.1), dye=(1.5, 3.4, 9.)), t('crown_king', k=1.12), t('plate_gold', dye=(.55, .42, .26)), t('pads_gold', dye=(.55, .42, .26)), 'circlet|0.8,0.6,0.2|0.3,0.7,1.0'], hide=['Horns', 'Pauldron'], tint=[.62, .22, .16, 1], right=W('+h_Hammer_king', 1.12), scale=2.3, hair=[], hair_col=[.8, .78, .74, 1]), tall=3.6)

# =============== ОРКИ: зелена шкіра, хутро, червоне залізо ===============
O = dict(skin=SKIN['orc'], eyes=EYES['orc']); NUDE = dict(hide=['Body', 'Arms'], bare=['Torso', 'Arms'])
unit('or_choppers', A(hit='Axe_Chop'), man('Male_Peasant', 'orc', 'h_orc', [t('mohawk'), t('pads_fur'), t('loin'), t('chest_strap')], tint=[.48, .30, .20, 1], right=W('+o_Axe_orc'), hair=[], **NUDE, **O))
unit('or_drums', A('Idle', 'Walk', 'Twin_Slash'), man('Male_Peasant', 'orc', 'h_orc', [t('drum'), t('feathers_head'), t('loin')], tint=[.62, .22, .14, 1], right=W('+o_Hammer_stick'), left=W('+o_Hammer_stick'), hair=[], **NUDE, **O))
unit('or_wolves', RIDER, ride(man('Male_Peasant', 'orc', 'h_orc', [t('topknot'), t('pads_fur'), t('loin')], tint=[.42, .28, .20, 1], right=W('+l_spear_dark'), hair=[], **NUDE, **O), 'b_wolf', 2.1, (.79, -.04)), tall=2.9)
unit('or_nets', A(hit='Spear_Thrust', shoot='Spear_Throw'), man('Male_Peasant', 'orc', 'h_orc', [t('net', bone='hand_l', at=(.08, -.02, .02)), t('pad_spike', bone='upperarm_r', rot=(0, 180, 0), k=1.25), t('skulls_belt'), t('loin')], tint=[.46, .36, .24, 1], right=W('+l_trident'), **NUDE, **O, **hair(BLACK, 'Balding')))
unit('or_fangs', SHIELD, man('Male_Knight_Cloth', 'orc', 'h_orc', [t('helm_tusk'), t('pads_spike'), t('plate_rib'), 'furcape|0.05,0.04,0.04|0.2,0.1,0.06'], hide=['Horns', 'Pauldron'], tint=[.20, .16, .16, 1], right=W('+o_Axe_orc', 1.12), left=SH('+sh_orc', 1.12), scale=1.14, hair=[], **O), tall=2.3)
unit('or_shamans', STAFF, man('Male_Peasant', 'orc', 'h_orc', [t('mask_skull', k=1.06), t('gown_torn', k=(1, .8, 1), dye=(.30, .10, .05)), t('skulls_belt'), t('mantle_feather', k=(.92, .8, .92), dye=(1., .55, .4)), 'runes|0.5,1.0,0.6', '~ghostly|spine_02|0,0,0|1.1'], right=W('+s_totem'), scale=1.1, **NUDE, **O, **hair(GREY, 'Long')), tall=2.3)
unit('or_ogre', A('Idle', 'Walk', 'Axe_Chop'), man('Male_Peasant', 'ogre', 'h_ogre', [t('loin', k=(1.1, 1.2, 1.1)), t('skulls_belt', k=1.1), t('pad_spike', bone='upperarm_l', k=1.7), t('chest_strap'), t('collar_iron')], tint=[.40, .28, .18, 1], right=W('+o_Hammer_club', 1.35), skin=SKIN['ogre'], scale=1.72, hair=[], **NUDE), tall=3.4)
_orcbow = lambda c, tr: man('Male_Peasant', 'orc', 'h_orc', [t(x) for x in tr], tint=[.45, .28, .18, 1], hair=[], left=BOW, scale=.92, **NUDE, **O)
unit('or_elephant', RIDER, ride(man('Male_Peasant', 'orc', 'h_orc', [t('feathers_head'), t('pads_fur')], tint=[.55, .20, .12, 1], right=W('+l_spear_dark'), hair=[], **NUDE, **O), 'b_elephant', 5.0, (.565, .165), trim=['~smoke|0,.05,-.2|.0'], crew=[dict(look=_orcbow(0, ['mohawk', 'pads_fur']), at=[.32, 3.62, -.10], yaw=22), dict(look=_orcbow(1, ['topknot', 'pads_spike']), at=[-.32, 3.62, -.62], yaw=-30)]), tall=5.0)
unit('or_serpent', BREATH, beast('chinese_dragon', 4.0, storm=True, lift=.9, trim=['~smoke|0,-.05,-.4|.5', '~smoke|0,-.05,.3|.5', '~frost|0,.5,0|.9']), tall=5.0)
unit('or_khan', A('Idle', 'Walk', 'Axe_Cleave'), man('Male_Knight_Cloth', 'khan', 'h_khan', ['furcape|0.30,0.05,0.03|0.7,0.4,0.1', t('topknot'), t('pads_skull', k=.88, dye=(.75, .7, .62)), t('plate_rib', dye=(.55, .5, .45)), t('skulls_belt'), t('collar_iron', k=(1, .6, 1), dye=(1.8, 1.2, .5))], hide=['Horns', 'Pauldron', 'Arms'], bare=['Arms'], tint=[.36, .16, .12, 1], right=W('+h_Axe_khan', 1.1), scale=2.12, hair=[], **O), tall=4.3)

# =============== ГОБЛІНИ: жовта шкіра, латки, мотлох ===============
Q = dict(skin=SKIN['goblin'], eyes=EYES['goblin'])
unit('gb_thieves', A(hit='Dagger_Stab'), man('Male_Peasant', 'goblin', 'h_goblin', [t('back_sack', k=1.15), 'rags|0.16,0.13,0.06|0.3,0.25,0.1'], tint=[.55, .50, .28, 1], right=W('!Dagger', 1.1), hair=[], **Q))
unit('gb_slings', A(hit='Punch_Cross', shoot='Sling_Shot'), man('Male_Peasant', 'goblin', 'h_goblin', [t('goggles'), t('slingshot', bone='pelvis', at=(-.17, -.02, .06), rot=(0, 0, 160), k=.9), t('mohawk', k=.8, dye=(1.4, .8, 3.))], tint=[.72, .42, .22, 1], right=W('@sling'), hair=[], **Q))
unit('gb_rats', RIDER, ride(man('Male_Peasant', 'goblin', 'h_goblin', [t('helm_miner', dye=(1.1, .8, .5)), t('goggles')], tint=[.60, .30, .20, 1], right=W('@spear', .9), hair=[], **Q), 'b_rat', 1.55, (.92, -.09)), tall=2.3)
unit('gb_barrels', A(hit='Axe_Chop'), man('Male_Peasant', 'goblin', 'h_goblin', [t('barrel'), t('crown_junk', k=.9, dye=(.6, .6, .7))], tint=[.45, .40, .28, 1], right=W('+o_Hammer_mace', .95), hair=[], **Q))
unit('gb_rockets', A(hit='Stock_Bash', shoot='Crossbow_Shot'), man('Male_Peasant', 'goblin', 'h_goblin', [t('back_rockets', k=1.2), t('goggles'), t('cap_gun', dye=(1.3, .6, .4)), t('chest_strap')], tint=[.75, .28, .16, 1], right=W('+c_rocket'), scale=1.08, hair=[], **Q))
unit('gb_dreams', STAFF, man('Male_Noble', 'goblin', 'h_goblin', [t('hat_top', k=.95), t('gown', k=(.92, .8, .92), dye=(.26, .10, .36)), t('back_scrolls', k=.9), '~venom|spine_02|0,0,0|1.0'], hide=['Crown', 'Peasant', 'Pauldron', 'Gorget'], tint=[.42, .20, .62, 0], right=W('+s_dream'), scale=1.12, hair=[], **Q))
unit('gb_troll', A('Zombie_Idle', 'Walk', 'Zombie_Scratch'), man('Male_Peasant', 'troll', 'h_troll', [t('collar_iron', k=1.12), t('shackles', bone='lowerarm_l', at=(.17, 0, 0), k=1.5), t('shackles', bone='lowerarm_r', at=(-.17, 0, 0), k=1.5), t('loin', k=(1.1, 1.3, 1.1)), t('claws', bone='hand_l', k=1.6), t('claws', bone='hand_r', k=1.6, rot=(0, 180, 0)), t('vest'), t('warts', k=1.03), t('nose_warts', k=1.08)], tint=[.36, .30, .20, 1], skin=SKIN['troll'], eyes=EYES['goblin'], scale=1.78, **hair((.10, .13, .05), 'Long'), **NUDE), tall=3.5)
unit('gb_hut', BEAST, beast('b_hut', 4.4, trim=['~smoke|-.085,.92,-.09|.28']), tall=4.3)
unit('gb_beetle', BEAST, beast('b_beetle', 3.6, trim=['~smoke|.2,.92,-.7|.4', '~smoke|-.2,.92,-.7|.4', '~fire|.33,.35,-.12|.25', '~fire|-.33,.35,-.12|.25']), tall=3.7)
unit('gb_king', A('Idle', 'Walk', 'Attack', None, 'HitReact'), ride(man('Male_Noble', 'gobking', 'h_gobking', [t('crown_junk', k=1.1), 'furcape|0.35,0.06,0.12|0.75,0.6,0.2', t('chest_strap')], hide=['Crown', 'Peasant', 'Pauldron', 'Gorget'], tint=[.60, .14, .26, 0], right=W('+o_Hammer_mace', 1.25), scale=1.75, hair=[], **Q), 'b_throne', 4.0, (.50, -.02)), tall=4.2)

# =============== ДЕМОНИ: жар, роги, чорне залізо ===============
R = dict(skin=SKIN['fiend'], eyes=EYES['fire'])
unit('dm_imps', A('Zombie_Idle', 'Jog_Fwd', 'Zombie_Scratch'), man('Male_Peasant', 'imp', 'h_imp', [t('horns_imp', k=1.2), t('wings_imp', flap=1.6), t('tail_imp', dye=(.42, .06, .04)), t('loin', k=(.95, .7, .95)), t('claws', bone='hand_l', k=1.2), t('claws', bone='hand_r', k=1.2, rot=(0, 180, 0))], naked=True, bare=['Torso', 'Arms', 'Legs', 'Feet'], skin=SKIN['fiend'], eyes=EYES['goblin'], hair=[]))
unit('dm_sparks', A('Idle', 'Jog_Fwd', 'Axe_Chop', 'Torch_Throw'), man('Male_Peasant', 'imp', 'h_imp', [t('horns_up', k=.9), t('tail_imp', dye=(.42, .06, .04)), t('loin', dye=(.4, .25, .2)), t('chest_strap'), 'embers', '~fire|hand_l|0,0,0|.45'], naked=True, bare=['Torso', 'Arms', 'Legs', 'Feet'], right=W('@torch'), skin=SKIN['imp'], eyes=EYES['fire'], hair=[]))
unit('dm_horned', SHIELD, man('Male_Knight_Cloth', 'fiend', 'h_fiend', [t('horns_big'), t('plate_rib', dye=(.55, .25, .2)), t('pads_spike', dye=(1.2, .7, .6)), t('tail_imp', dye=(.42, .06, .04))], hide=['Horns', 'Pauldron'], tint=[.30, .10, .08, 1], right=W('!Axe'), left=SH('+sh_demon', 1.0), hair=[], **R), tall=2.2)
unit('dm_tormentors', A('Idle', 'Jog_Fwd', 'Axe_Chop'), man('Male_Peasant', 'fiend', 'h_fiend', [t('horns_ram'), t('wings_bat', k=1.05, flap=.75), t('tail_imp', dye=(.42, .06, .04)), t('loin', dye=(.35, .2, .2)), t('collar_iron', k=(1, .5, 1))], naked=True, bare=['Torso', 'Arms', 'Legs', 'Feet'], right=W('+whip'), lift=.55, hair=[], **R), tall=2.5)
unit('dm_eaters', A('Zombie_Idle', 'Walk', 'Zombie_Scratch'), man('Male_Peasant', 'ogre', 'h_troll', [t('maw'), t('horns_ram', k=1.15, dye=(.6, .5, .9)), t('loin', k=(1.05, .8, 1.05), dye=(.4, .3, .5)), t('claws', bone='hand_l', k=1.5), t('claws', bone='hand_r', k=1.5, rot=(0, 180, 0)), 'runes|0.35,0.6,1.0', '~venom|spine_02|0,0,0|1.0'], naked=True, bare=['Torso', 'Arms', 'Legs', 'Feet'], skin=[.24, .09, .30, .88], eyes=[.4, .7, 1., 2.6], scale=1.18, hair=[]), tall=2.4)
unit('dm_scribes', A('Idle', 'Walk', 'Spear_Thrust', 'Spell_Simple_Shoot'), man('Male_Wizard', 'fiend', 'h_fiend', [t('horns_ram'), t('back_scrolls', k=1.05), t('gown', dye=(.09, .015, .015)), t('ruff', dye=(.35, .03, .02)), t('beard_long', k=(.8, .8, 1), dye=(.15, .1, .1))], parts=['Wizard'], hide=['Legs', 'Feet'], tint=[.34, .06, .05, 0], right=W('+l_quill'), scale=1.08, hair=[], **R), tall=2.25)
unit('dm_minotaur', A('Idle', 'Walk', 'Axe_Cleave'), man('Male_Peasant', 'titan', None, [t('chest_strap'), t('pad_spike', bone='upperarm_r', rot=(0, 180, 0), k=1.55, dye=(1.3, .8, .7))], frame='bull', naked=True, bare=['Torso', 'Arms'], skin=SKIN['bull'], right=W('!Axe_Double', 1.35), scale=1.68), tall=3.6)
unit('dm_pain', STAFF, man('Female_Ranger', 'fiend', 'h_fiend_f', [t('horns_big', k=1.05), t('wings_bat', k=1.1, dye=(.8, .25, .5), flap=.5), t('gown_torn', dye=(.17, .01, .035)), t('ruff', dye=(.3, .01, .05)), t('pads_spike', k=.85), t('tail_imp', dye=(.42, .06, .04), k=1.1), '~fire|spine_01|0,-.3,0|1.0'], hide=['Hood', 'Pauldron', 'Legs'], tint=[.34, .04, .08, 0], right=W('+whip', 1.15), lift=.35, scale=1.55, **R, **hair(BLACK, 'Long')), tall=3.8)
unit('dm_arch', A('Idle', 'Walk', 'Axe_Cleave'), man('Male_Knight_Cloth', 'titan', 'h_fiend', [t('horns_big', k=1.7), t('wings_arch', k=.95, flap=.32), t('pads_skull', k=.95, dye=(.45, .24, .2)), t('plate_rib', dye=(.55, .22, .16)), t('tail_imp', dye=(.42, .06, .04), k=1.3), t('tabard', dye=(.35, .02, .02)), 'embers', '~fire|spine_02|0,-.2,0|1.8'], hide=['Horns', 'Pauldron', 'Arms'], bare=['Arms'], tint=[.22, .07, .06, 1], right=W('+h_Sword_fire', 1.15), scale=2.05, hair=[], **R), tall=4.6)
unit('dm_dragon', BREATH, beast('dragon', 4.5, ash=True, tint=[.62, .26, .20, 1], trim=['~fire|0,.4,.1|.55', '~smoke|0,.5,-.2|.5']), tall=4.4)

# =============== НЕЖИТЬ: кістка, сині вогні, дрантя ===============
def bones(tr, dye=(1, 1, 1), g=1., body='Male_Peasant', eyes=(.35, .8, 1.), folk='man', **k):
    k.setdefault('naked', True); return man(body, folk, None, [t('eyes', dye=eyes, glow=1.4)] + list(tr), frame='bones', frame_col=[*dye, g], **k)
unit('un_guards', SHIELD, bones(['rags|0.10,0.09,0.09|0.2,0.18,0.16', t('helm_dread', k=(1.03, .9, 1.03), at=(0, .02, 0), dye=(.9, .75, .6)), t('tabard', dye=(.16, .13, .12))], right=W('+o_Sword_rust'), left=SH('+sh_bone', 1.05), folk='gaunt'))
unit('un_archers', BOWS, bones(['quiver|0.14,0.10,0.08|0.5,0.55,0.5', t('loin', k=(.8, 1, .8), dye=(.5, .5, .55)), t('chest_strap', k=(.9, 1, .9), dye=(.5, .5, .5)), t('feathers_head', k=(.7, .6, .7), dye=(.35, .35, .45))], left=BOW, folk='gaunt'))
unit('un_mourners', STAFF, man('Female_Peasant', 'gaunt', 'h_pale_f', [t('gown_torn', dye=(.055, .055, .075)), 'shroud|0.16,0.20,0.26|0.6,0.8,0.9', t('crown_dark', k=.9, dye=(.6, .7, .8)), '~ghostly|spine_02|0,0,0|.9'], hide=['Legs', 'Feet'], tint=[.20, .20, .27, 1], skin=SKIN['pale'], eyes=EYES['cold'], right=W('@staff'), **hair(WHITE, 'Long')))
unit('un_ghosts', A('Zombie_Idle', 'Zombie_Idle', 'Zombie_Scratch'), man('Female_Peasant', 'gaunt', None, [t('gown_torn', dye=(.35, .72, .80), k=(1.05, 1.1, 1.05), ghost=.62), t('eyes', dye=(.7, 1., 1.), glow=1.6), 'shroud|0.30,0.62,0.70|0.6,0.95,1.0', '~ghostly|spine_02|0,0,0|1.1'], frame='bones', frame_col=[.42, .85, .95, 1.], naked=True, hide=['Legs', 'Feet', 'Pelvis'], lift=.45), tall=2.3)
unit('un_knights', RIDER, ride(man('Male_Peasant', 'man', None, [t('helm_dread'), t('eyes', dye=(.35, .8, 1.), glow=1.5), t('pads_spike', k=.9), 'cape|0.03,0.05,0.09|0.35,0.5,0.6'], frame='husk', frame_col=[.42, .48, .62, 1.], naked=True, right=W('+l_spear_dark'), left=SH('+sh_bone', .95)), 'b_bone_horse', 2.35, (.75, -.02)), tall=3.2)
unit('un_vampires', A(hit='Sword_Regular_A'), man('Male_Noble', 'gaunt', 'h_pale_m', [t('ruff', k=1.1, dye=(.34, .01, .015)), 'cape|0.02,0.015,0.02|0.5,0.02,0.03', '~shade|spine_01|0,-.3,0|.6'], hide=['Crown', 'Peasant', 'Pauldron', 'Gorget'], tint=[.13, .08, .10, 0], skin=SKIN['pale'], eyes=EYES['blood'], right=W('+o_Sword_duel'), scale=1.1, **hair(BLACK, 'SlickBack')), tall=2.25)
unit('un_headless', RIDER, ride(man('Male_Peasant', 'titan', 'none', [t('flame_neck', dye=(.10, .45, 1.), k=.8), t('pads_spike', k=1.0, dye=(.7, .7, .9)), 'rags|0.03,0.03,0.05|0.12,0.2,0.3', '~ghostly|neck_01|0,.1,0|.8'], frame='husk', frame_col=[.20, .21, .27, 1.], naked=True, right=W('+h_Sword_judge', 1.0), left=dict(W('+lantern', 1.5), rot=[0, 0, 0]), scale=1.28), 'b_bone_horse', 3.05, (.75, -.02), paint=[[.55, .58, .70, 1]]), tall=4.2)
unit('un_lich', STAFF, bones([t('crown_ice', k=1.15), t('gown', dye=(.05, .11, .20)), t('pads_skull', k=.95, dye=(.7, .85, 1.1)), 'cape|0.03,0.07,0.15|0.5,0.8,1.0|3', 'runes|0.4,0.85,1.0', '~frost|spine_02|0,0,0|1.6'], body='Male_Wizard', parts=['Wizard'], naked=False, hide=['Spine', 'Pelvis', 'Legs', 'Feet'], tint=[.20, .34, .58, 0], right=W('+s_ice', 1.12), scale=1.62, folk='gaunt'), tall=3.5)
unit('un_dragon', BREATH, beast('b_bone_dragon', 5.0, trim=['~ghostly|0,.4,0|.6']), tall=4.8)
unit('un_death', A('Idle', 'Walk', 'Scythe_Sweep'), bones([t('hat_death', k=1.1), t('gown_torn', dye=(.022, .020, .028), k=(1.1, 1, 1.1)), 'rags|0.02,0.018,0.025|0.1,0.1,0.13', t('watch', at=(.13, .02, .13), k=1.3), t('ruff', k=.95, dye=(.03, .03, .04)), '~shade|spine_01|0,-.7,0|.8'], body='Male_Wizard', parts=['Wizard'], naked=False, hide=['Spine', 'Pelvis', 'Legs', 'Feet'], tint=[.07, .06, .09, 0], right=W('+p_scythe', 1.1), eyes=(1., .55, .15), scale=2.1, folk='gaunt'), tall=4.4)

# =============== НЕБОЖИТЕЛІ: біле, золоте, пір'я ===============
S = dict(eyes=EYES['holy']); IV = (1.0, .97, .90)
unit('an_novices', A(hit='Axe_Chop'), man('Male_Peasant', 'angel', 'h_angel_m', [t('halo'), t('gown', k=(.95, .8, .95), dye=(.85, .80, .68)), t('tabard', dye=(.80, .55, .18))], hide=['Legs'], tint=[1.2, 1.12, 1.0, 1], right=W('+o_Hammer_sun', .9), **hair(GOLDH, 'Buzzed')))
unit('an_slingers', A(hit='Punch_Cross', shoot='Sling_Shot'), man('Female_Ranger', 'angel', 'h_angel_f', [t('halo'), t('ribbons', dye=(1., .8, .35)), t('pads_gold', k=.85)], hide=['Hood', 'Pauldron'], tint=[1.05, 1.0, .92, 0], right=W('@sling'), **hair(GOLDH, 'Bob')))
unit('an_wardens', SHIELD, man('Male_Peasant', 'angel', None, [t('helm_angel'), t('halo', at=(0, .06, 0)), 'cape|0.75,0.70,0.60|0.9,0.65,0.2|2'], frame='husk', frame_col=[1.55, 1.42, 1.2, 1.], naked=True, right=W('+l_spear_gold'), left=SH('+sh_sun', 1.05)), tall=2.3)
unit('an_heralds', A('Idle', 'Jog_Fwd', 'Axe_Chop'), man('Male_Ranger', 'angel', 'h_angel_m', [t('wings_white', flap=.9), t('halo'), t('tabard', dye=(.85, .62, .22))], hide=['Hood', 'Pauldron'], tint=[1.05, 1.0, .92, 0], right=W('+o_trumpet'), lift=.55, **hair((.75, .55, .30), 'SlickBack'), **S), tall=2.6)
unit('an_angels', A('Idle', 'Jog_Fwd', 'Sword_Regular_A'), man('Female_Ranger', 'angel', 'h_angel_f', [t('wings_white', k=1.18, flap=.7), t('halo'), t('plate_gold', k=(.9, 1, .95)), t('pads_gold', k=.9), t('gown', k=(1.02, .86, 1.04), dye=(.92, .88, .80))], hide=['Hood', 'Pauldron', 'Legs'], tint=[1.05, 1.0, .92, 0], right=W('+o_Sword_light'), lift=.6, scale=1.1, **hair(GOLDH, 'Long'), **S), tall=2.8)
unit('an_judges', A('Idle', 'Walk', 'Axe_Cleave'), man('Male_Noble', 'angel', 'h_angel_m', [t('blind', dye=(1., .85, .5)), t('halo_big', k=.62, at=(0, .1, -.02)), t('gown', dye=(.88, .84, .75)), t('pads_gold'), t('scales', bone='pelvis', at=(.20, .0, .10), k=.7), 'cape|0.78,0.72,0.60|0.85,0.6,0.2'], hide=['Feet', 'Legs', 'Crown', 'Peasant', 'Pauldron', 'Gorget'], tint=[1.05, .98, .86, 0], right=W('+h_Sword_judge'), scale=1.14, **hair(WHITE, 'SlickBack', 'Beard')), tall=2.4)
unit('an_seraph', A('Idle', 'Jog_Fwd', 'Staff_Swing', 'Spell_Simple_Shoot', None), man('Female_Peasant', 'angel', 'h_angel_f', [t('wings_fire', k=1.12, flap=.4), t('halo_big', k=.85), t('gown', dye=(1., .70, .32)), t('ribbons', dye=(1.4, .6, .15)), t('plate_gold', k=(.9, 1, .95)), t('crown_king', k=.95), '~holy|spine_02|0,0,0|1.6', 'embers'], hide=['Legs'], tint=[1.6, 1.2, .7, 1], right=W('+l_spear_gold', 1.05), lift=.7, scale=1.6, **hair((.95, .55, .18), 'Long'), **S), tall=4.0)
unit('an_lion', BEAST, beast('b_lion', 2.75, trim=['~holy|0,.5,.2|.55']), tall=2.7)
unit('an_archangel', A('Idle', 'Jog_Fwd', 'Axe_Cleave'), man('Male_Knight_Cloth', 'titan', 'h_angel_m', [t('wings_gold', k=1.0, flap=.32), t('halo_big', k=1.0), t('plate_gold', k=1.03), t('pads_gold', k=1.1), t('crown_king', k=1.05), t('tabard', dye=(.80, .10, .06)), 'cape|0.72,0.10,0.07|0.95,0.7,0.25|2', '~holy|spine_02|0,0,0|2.0'], hide=['Horns', 'Pauldron'], tint=[1.15, 1.05, .88, 0], right=W('+h_Sword_fire', 1.12), lift=.5, scale=2.0, **hair(GOLDH, 'Long'), **S), tall=5.0)
unit('an_dragon', BREATH, beast('dragon', 4.6, tint=[1.9, 1.30, .42, .15], trim=['+halo_big|0,.62,-.05|0,0,0|.62|1,.85,.5,1.2', '~holy|0,.5,0|.7']), tall=4.6)

# =============== ПОМІЧНИКИ Й ФІНАЛ ===============
unit('t_ninety', SHIELD, man('Male_Peasant', 'titan', None, [t('helm_dread', k=1.05, dye=(1.2, .8, .6)), t('eyes', dye=(1., .45, .1), glow=1.8), t('pads_spike', dye=(1., .7, .6)), 'rags|0.10,0.03,0.02|0.8,0.3,0.08|3', 'embers', '~fire|spine_02|0,0,0|1.4'], frame='husk', frame_col=[.36, .26, .24, 1.], naked=True, right=W('!Sword_Golden', 1.35), left=SH('+sh_bone', 1.2), scale=1.75), tall=3.6)
unit('dk_brood', BEAST, beast('b_spider_young', .85), tall=1.1)
unit('or_ghost', A('Zombie_Idle', 'Jog_Fwd', 'Axe_Chop'), man('Male_Peasant', 'orc', None, [t('feathers_head', dye=(.4, 1., .7)), t('loin', dye=(.4, 1., .7), ghost=.6), '~ghostly|spine_02|0,0,0|1.2'], fog=True, right=W('+o_Axe_orc'), hair=[]), tall=2.1)
LOOKS = L
