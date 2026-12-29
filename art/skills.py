"""Мальовані картинки вмінь: постать або річ із гри, власне тло, світло й золота рамка.
  python3 skills.py list [id…]  — що зняти: out/snaps.json, далі dev/shot.sh snaps → out/snaps/*.png
  python3 skills.py paint [id…] — намалювати з готових знімків; огляд у out/skills.jpg
Джерела: u: загін, h: герой, p: річ, w: зброя, t: вежа, horse — знімаються з моделей гри;
e:значок:барва — карбований рельєф, d:річ — намальована тут, r:знак:барва — рунний камінь (знімків не треба).
Кадр `md_` круглий: ободи ступенів медалей лежать окремо (ring1…3)."""
import sys, os, json, math, numpy as np, cv2
S, R = 384, 160
HERE = os.path.dirname(os.path.abspath(__file__)); OUT = os.path.join(HERE, '../game/assets/skills/'); TMP = os.path.join(HERE, '../out/'); SNAP = TMP + 'snaps/'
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
 # класи й гілки вмінь
 'cl_warrior': ('u:sellswords', 'Sword_Regular_A', .15, -25, 1.45, 1.2, 0, 'blood', 'slash embers'),
 'cl_scout': ('u:archers', 'OverhandThrow', .45, -35, 1.5, 1.05, 0, 'leaf', 'arrow1 motes'),
 'cl_guardian': ('u:dawnguard', 'Idle_Shield', .3, -20, 1.35, 1.25, 0, 'steel', 'dome'),
 'cl_mage': ('u:warlocks', 'Spell_Simple_Shoot', .5, -25, 1.5, 1.1, 0, 'rune', 'runes orbs'),
 'cl_general': ('u:knights', 'Idle_FoldArms', .3, -20, 1.5, 1.15, 0, 'gold', 'rays crown'),
 'br_0': ('w:!Sword_Golden', '', 0, 0, 0, 0, -40, 'blood', 'mirror embers'),
 'br_1': ('p:Banner_1', '', 0, 15, 0, 0, 0, 'gold', 'rays motes'),
 'br_2': ('d:book', '', 0, 0, 0, 0, 0, 'water', 'glow runes'),
 'hr_yaryna': ('h:yaryna', 'Idle', .3, -22, 1.6, .8, 0, 'fire', 'embers'),
 'hr_ustyna': ('h:ustyna', 'Idle', .3, -22, 1.6, .8, 0, 'leaf', 'motes'),
 'hr_zlata': ('h:zlata', 'Idle', .3, -22, 1.6, .8, 0, 'night', 'stars'),
 'hr_rohneda': ('h:rohneda', 'Idle', .3, -22, 1.6, .8, 0, 'storm', 'snow'),
 # будівлі застави
 'kp_barracks': ('u:halberds', 'Idle', .3, -20, 1.4, 1.5, 0, 'dusk', 'twins glow'),
 'kp_smith': ('p:Anvil_Log', '', 0, 30, 0, 0, 0, 'fire', 'glow sparks'),
 'kp_tower': ('t:3', '', 0, 28, 0, 0, 0, 'night', 'moon stars'),
 'kp_clinic': ('p:Cauldron', '', 0, 20, 0, 0, 0, 'leaf', 'bubbles heart'),
 'kp_stable': ('horse', 'Idle', .3, 40, 0, 0, 0, 'field', 'dust'),
 'kp_store': ('p:Bag', '', 0, 20, 0, 0, 0, 'gold', 'rays coins'),
 'kp_yard': ('p:Dummy', '', 0, -25, 0, 0, 0, 'dawn', 'glow'),
 # уміння загонів: одна картинка на кожну дію
 'ab_cleave': ('u:trolls', 'Attack', .35, -30, 2.2, 3.0, 0, 'dusk', 'slash'),
 'ab_strike': ('u:stags', 'Walk', .3, 40, 0, 0, 0, 'field', 'speed dust'),
 'ab_daze_near': ('w:!Hammer_Double', '', 0, 0, 0, 0, 145, 'dusk', 'dust impact'),
 'ab_execute': ('e:skull:.86 .80 .66', '', 0, 0, 0, 0, 0, 'blood', 'glow claws'),
 'ab_storm': ('e:bolt:1. .90 .45', '', 0, 0, 0, 0, 0, 'storm', 'glow bolt sparks'),
 'ab_renew': ('u:firebirds', 'Idle', .3, -35, 0, 0, 0, 'fire', 'phoenix embers'),
 'ab_coldwave': ('u:great_ice', 'Idle', .3, -20, 0, 0, 0, 'ice', 'rings snow'),
 'ab_line': ('u:light_spirits', 'Spell_Simple_Shoot', .5, 40, 1.35, 1.5, 0, 'gold', 'beam motes'),
 'ab_sweep': ('w:@scythe', '', 0, 0, 0, 0, -35, 'dusk', 'spin sparks'),
 'ab_daze': ('u:r_stones', 'Idle', .3, -25, 1.45, 1.2, 0, 'dusk', 'stars impact'),
 'ab_dash': ('u:foxes', 'Gallop', .3, 60, 0, 0, 0, 'field', 'speed dust'),
 'ab_mend': ('u:light_acolytes', 'Idle_Talking', .4, -20, 1.45, 1.15, 0, 'gold', 'glow heart'),
 'ab_spears': ('w:@spear', '', 0, 0, 1.05, 1.15, 0, 'steel', 'twins glint'),
 'ab_howl': ('u:wolves', 'Idle', .3, -50, 0, 0, 0, 'night', 'moon rings'),
 'ab_volley': ('u:free_archers', 'OverhandThrow', .45, -35, 1.4, 1.3, 0, 'dusk', 'fan rain'),
 'ab_wall': ('p:Shield_Wooden', '', 0, 12, 0, 0, 0, 'gold', 'twins rays'),
 'ab_ward': ('r:oak:.55 .9 .45', '', 0, 0, 0, 0, 0, 'leaf', 'dome motes'),
 'ab_flash': ('p:Lantern_Wall', '', 0, 30, 0, 0, 0, 'fire', 'rays glow sparks'),
 'ab_frenzy': ('u:drakes', 'Attack', .3, -35, 0, 0, 0, 'blood', 'claws embers'),
 'ab_sunder': ('w:!Dagger', '', 0, 0, 0, 0, 140, 'steel', 'slash impact'),
 'ab_barb': ('d:none', '', 0, 0, 0, 0, 0, 'blood', 'glow arrow1 drops'),
 'ab_shadow': ('u:blades', 'Sword_Regular_A', .2, -30, 1.4, 1.35, 0, 'night', 'twins slash'),
 'ab_hush': ('u:warlocks', 'Idle', .3, -15, 1.62, .75, 0, 'poison', 'runes chain'),
 'ab_provoke': ('u:black_knight', 'Idle', .3, -35, 0, 0, 0, 'blood', 'rings embers'),
 'ab_smite': ('u:dawnspears', 'OverhandThrow', .35, -35, 1.4, 1.5, 0, 'gold', 'rays glint'),
 'ab_brace': ('u:housecarls', 'Idle_Shield', .3, 0, 1.25, 1.25, 0, 'steel', 'dome'),
 'ab_triple': ('u:flamers', 'Spell_Simple_Shoot', .5, -30, 1.4, 1.4, 0, 'fire', 'orbs orbfire embers'),
 'ab_plague': ('u:old_ghouls', 'Attack', .35, -30, 0, 0, 0, 'poison', 'drops claws'),
 'ab_blink': ('e:portal:.62 .45 1.', '', 0, 0, 0, 0, 0, 'rune', 'glow rings motes'),
 'ab_madness': ('e:eye:.75 .50 1.', '', 0, 0, 0, 0, 0, 'night', 'glow runes'),
 'ab_warcry': ('u:ash_lords', 'Idle_Shield', .3, -20, 1.4, 1.3, 0, 'fire', 'rays rings'),
 'ab_march': ('u:penitents', 'Jog_Fwd', .3, 50, 1.0, 1.95, 0, 'dusk', 'twins dust'),
 # вміння восьми народів
 'ab_retreat': ('u:el_wardens', 'Jog_Fwd', .3, -60, 1.0, 2.0, 0, 'leaf', 'speed leaves'),
 'ab_home': ('u:el_dancers', 'Twin_Slash', .35, -25, 1.2, 1.7, 0, 'leaf', 'spin slash'),
 'ab_run': ('u:el_stagriders', 'Walk', .3, 55, 0, 0, 0, 'field', 'speed dust'),
 'ab_lance': ('u:el_moonbows', 'Bow_Shot', .42, 60, 1.35, 1.7, 0, 'night', 'moon beam'),
 'ab_owl': ('u:el_owls', 'Idle', .3, -15, 1.88, .95, 0, 'night', 'moon motes'),
 'ab_wellrun': ('u:el_unicorns', 'Walk', .3, 50, 0, 0, 0, 'leaf', 'glow heart motes'),
 'ab_root': ('u:el_oaks', 'Idle', .3, -15, 2.3, 1.9, 0, 'leaf', 'leaves glow'),
 'ab_silver': ('u:el_dragon', 'Idle', .3, 40, 3.5, 3.0, 0, 'ice', 'beam motes'),
 'ab_grove': ('u:el_mother', 'Idle', .3, -10, 3.1, 3.2, 0, 'leaf', 'rays leaves'),
 'ab_ambush': ('w:+o_Dagger_night', '', 0, 0, 0, 0, -130, 'night', 'mirror glint smoke'),
 'ab_venom': ('w:+needle_fan', '', 0, 0, 0, 0, 0, 'poison', 'glow drops'),
 'ab_web': ('u:dk_spiders', 'Idle', .3, -30, .9, 2.6, 0, 'night', 'web'),
 'ab_delay': ('d:glass', '', 0, 0, 0, 0, 0, 'night', 'web glow'),
 'ab_duel': ('w:+o_Sword_duel', '', 0, 0, 0, 0, -38, 'night', 'mirror glint'),
 'ab_veil': ('u:dk_hunters', 'Idle', .3, -20, 1.62, .85, 0, 'night', 'smoke eyes'),
 'ab_cocoon': ('u:dk_arachne', 'Idle', .3, -25, 2.05, 2.9, 0, 'poison', 'web'),
 'ab_embezzle': ('w:+crown_spider', '', 0, 20, 0, 0, 0, 'blood', 'glow stars'),
 'ab_brood': ('u:dk_brood', 'Idle', .3, -30, 0, 0, 0, 'poison', 'twins web'),
 'ab_murk': ('u:dk_dragon', 'Idle', .3, -35, 3.6, 3.0, 0, 'night', 'smoke eyes'),
 'ab_pierce': ('w:+o_Axe_pick', '', 0, 0, 0, 0, -35, 'dusk', 'impact sparks'),
 'ab_mug': ('w:+o_mug', '', 0, 20, 0, 0, 0, 'gold', 'bubbles glow'),
 'ab_ranks': ('w:+sh_tower', '', 0, 12, 0, 0, 0, 'steel', 'twins glint'),
 'ab_reload': ('w:+c_gun', '', 0, 0, 0, 0, 48, 'fire', 'smoke sparks'),
 'ab_rune': ('r:spark:.35 .85 1.', '', 0, 0, 0, 0, 0, 'fire', 'sparks glow'),
 'ab_topple': ('u:gn_rams', 'Idle', .3, 40, 1.65, 2.0, 0, 'field', 'dust impact'),
 'ab_steam': ('u:gn_golem', 'Idle', .3, -15, 2.5, 2.2, 0, 'dusk', 'smoke embers'),
 'ab_haven': ('u:gn_fort', 'Idle', .3, -20, 0, 0, 0, 'dawn', 'rays'),
 'ab_crown': ('u:gn_king', 'Idle', .3, -15, 2.95, 1.5, 0, 'gold', 'rays glint'),
 'ab_wrath': ('u:or_choppers', 'Axe_Chop', .3, -30, 1.4, 1.5, 0, 'blood', 'embers slash'),
 'ab_drum': ('w:+drum', '', 0, -25, 0, 0, 0, 'dusk', 'rings'),
 'ab_chase': ('u:or_wolves', 'Walk', .3, 50, 1.55, 2.4, 0, 'field', 'speed dust'),
 'ab_net': ('w:+net', '', 0, 20, 0, 0, 0, 'field', 'glow net'),
 'ab_headbutt': ('w:+helm_tusk', '', 0, -60, 0, 0, 0, 'blood', 'impact stars'),
 'ab_ancestor': ('w:+mask_skull', '', 0, 15, 0, 0, 0, 'leaf', 'glow runes smoke'),
 'ab_devour': ('u:or_ogre', 'Idle', .3, -15, 2.25, 1.7, 0, 'blood', 'glow drops'),
 'ab_crew': ('u:or_elephant', 'Idle', .3, -30, 0, 0, 0, 'field', 'rain dust'),
 'ab_overfly': ('u:or_serpent', 'Idle', .3, 45, 0, 0, 0, 'storm', 'bolt'),
 'ab_oath': ('u:or_khan', 'Idle', .3, -18, 3.3, 2.0, 0, 'blood', 'rays embers'),
 'ab_filch': ('w:+back_sack', '', 0, 160, 0, 0, 0, 'dusk', 'coins glint'),
 'ab_wild': ('w:+slingshot', '', 0, 90, 0, 0, 0, 'field', 'stars sparks'),
 'ab_weave': ('u:gb_rats', 'Walk', .3, 60, 0, 0, 0, 'dusk', 'speed dust'),
 'ab_barrel': ('w:+barrel', '', 0, 20, 0, 0, 62, 'fire', 'speed sparks'),
 'ab_salvo': ('w:+back_rockets', '', 0, 165, 0, 0, 14, 'fire', 'smoke sparks'),
 'ab_sleep': ('p:Potion_1', '', 0, 0, 0, 0, 14, 'night', 'moon bubbles stars tint'),
 'ab_mad': ('u:gb_troll', 'Idle', .3, -15, 2.25, 1.7, 0, 'blood', 'chain'),
 'ab_nest': ('u:gb_hut', 'Idle', .3, -20, 0, 0, 0, 'dusk', 'glow smoke'),
 'ab_jet': ('u:gb_beetle', 'Idle', .3, 25, 0, 0, 0, 'fire', 'orbfire embers'),
 'ab_scepter': ('w:+crown_junk', '', 0, 20, 0, 0, 0, 'gold', 'stars coins'),
 'ab_jump': ('u:dm_imps', 'Jog_Fwd', .3, -35, 1.2, 1.7, 0, 'fire', 'speed embers'),
 'ab_ignite': ('w:@torch', '', 0, 0, 0, 0, 0, 'fire', 'orbfire embers sparks'),
 'ab_cinder': ('w:+sh_demon', '', 0, 12, 0, 0, 0, 'fire', 'embers glow'),
 'ab_whip': ('u:dm_tormentors', 'Idle', .3, -20, 1.9, 1.9, 0, 'blood', 'spin claws'),
 'ab_eatspell': ('w:+maw', '', 0, 18, 0, 0, 0, 'rune', 'runes'),
 'ab_contract': ('w:+l_quill', '', 0, 0, 0, 0, -40, 'blood', 'runes drops'),
 'ab_maze': ('u:dm_minotaur', 'Idle', .3, -22, 2.85, 1.5, 0, 'dusk', 'rings'),
 'ab_mirror': ('u:dm_pain', 'Idle', .3, -20, 2.95, 1.7, 0, 'blood', 'mirror drops'),
 'ab_rift': ('u:dm_arch', 'Idle', .3, -12, 3.1, 2.9, 0, 'fire', 'phoenix embers'),
 'ab_hellfire': ('u:dm_dragon', 'Idle', .3, 40, 3.2, 2.9, 0, 'fire', 'orbfire embers'),
 'ab_rebuild': ('u:un_guards', 'Idle', .3, -20, 1.35, 1.4, 0, 'night', 'glow motes'),
 'ab_clear': ('u:un_archers', 'Bow_Shot', .42, 60, 1.35, 1.6, 0, 'dusk', 'beam'),
 'ab_wail': ('u:un_mourners', 'Idle', .3, -15, 1.65, .85, 0, 'ice', 'rings'),
 'ab_through': ('u:un_ghosts', 'Zombie_Idle', .3, -25, 1.5, 1.6, 0, 'ice', 'glow smoke'),
 'ab_dread': ('u:un_knights', 'Idle', .3, 35, 2.0, 2.2, 0, 'ice', 'snow smoke'),
 'ab_vamp': ('u:un_vampires', 'Idle', .3, -20, 1.8, .85, 0, 'blood', 'drops'),
 'ab_hunt': ('u:un_headless', 'Idle', .3, 30, 2.6, 2.6, 0, 'night', 'target moon'),
 'ab_winter': ('u:un_lich', 'Idle', .3, -15, 2.75, 1.4, 0, 'ice', 'snow runes'),
 'ab_clock': ('w:+watch', '', 0, 0, 0, 0, 0, 'night', 'clock glow'),
 'ab_alms': ('p:Coin_Pile', '', 0, 20, 0, 0, 0, 'gold', 'heart rays'),
 'ab_smiter': ('u:an_slingers', 'Sling_Shot', .35, -30, 1.45, 1.6, 0, 'gold', 'orbs rays'),
 'ab_aegis': ('w:+sh_sun', '', 0, 10, 0, 0, 0, 'gold', 'dome rays'),
 'ab_carry': ('w:+wings_white', '', 0, 0, 0, 0, 0, 'dawn', 'rays motes'),
 'ab_lift': ('u:an_angels', 'Idle', .3, -15, 2.3, 2.2, 0, 'dawn', 'rays glow'),
 'ab_verdict': ('w:+scales', '', 0, 12, 0, 0, 0, 'gold', 'rays'),
 'ab_blaze': ('u:an_seraph', 'Idle', .3, -8, 3.2, 3.6, 0, 'fire', 'rays embers'),
 'ab_beckon': ('u:an_lion', 'Idle', .3, 30, 0, 0, 0, 'dawn', 'rays rings'),
 'ab_raise': ('u:an_archangel', 'Idle', .3, -10, 4.0, 3.6, 0, 'dawn', 'rays motes'),
 'ab_dazzle': ('u:an_dragon', 'Idle', .3, 35, 3.4, 3.0, 0, 'gold', 'rays glint glow'),
 # дії супутників і помічників
 'ac_m_taras': ('u:m_taras', 'Punch_Cross', .4, -30, 1.45, 1.25, 0, 'fire', 'orbfire embers'),
 'ac_m_mriana': ('u:m_mriana', 'Spell_Simple_Shoot', .45, -20, 1.45, 1.25, 0, 'night', 'dome'),
 'ac_m_hnat': ('u:aurochs', 'Idle', .3, -35, 0, 0, 0, 'dawn', 'rays dust'),
 'ac_m_kvitka': ('u:m_kvitka', 'Spell_Simple_Shoot', .45, -20, 1.45, 1.25, 0, 'leaf', 'glow heart'),
 'ac_m_iskra': ('u:m_iskra', 'Spell_Simple_Shoot', .5, -25, 1.45, 1.25, 0, 'fire', 'orbs embers'),
 'ac_pj_ember': ('u:pet_jay', 'Attack', .35, -40, 0, 0, 0, 'fire', 'orbfire embers'),
 'ac_pj_blind': ('u:pet_jay', 'Idle', .3, 35, 0, 0, 0, 'gold', 'rays glint'),
 'ac_pj_rain': ('u:pet_jay', 'Walk', .3, 15, 0, 0, 0, 'blood', 'phoenix embers rain'),
 'ac_pw_bite': ('u:pet_pup', 'Attack', .35, -40, 0, 0, 0, 'blood', 'claws'),
 'ac_pw_howl': ('u:pet_pup', 'Idle', .3, 40, 0, 0, 0, 'night', 'moon rings'),
 'ac_pw_pack': ('u:pet_pup', 'Gallop', .3, -45, 0, 0, 0, 'dusk', 'twins dust'),
 'ac_pc_claw': ('u:pet_cat', 'Attack', .35, -40, 0, 0, 0, 'dusk', 'claws'),
 'ac_pc_shade': ('u:pet_cat', 'Gallop', .3, 60, 0, 0, 0, 'night', 'moon speed'),
 'ac_pc_lives': ('u:pet_cat', 'Idle', .3, -30, 0, 0, 0, 'gold', 'rays heart'),
 'ac_pg_wing': ('u:pet_chick', 'Idle', .3, -30, 0, 0, 0, 'steel', 'dome'),
 'ac_pg_dive': ('u:pet_chick', 'Attack', .35, -45, 0, 0, 24, 'storm', 'speed impact'),
 'ac_pg_roost': ('u:pet_chick', 'Walk', .3, 20, 0, 0, 0, 'dawn', 'rays heart'),
 # кнопки бою
 'bt_book': ('d:book', '', 0, 0, 0, 0, 0, 'rune', 'glow stars'),
 'bt_wait': ('d:glass', '', 0, 0, 0, 0, 0, 'dusk', 'glow motes'),
 'bt_guard': ('p:Shield_Wooden', '', 0, 0, 0, 0, 0, 'steel', 'glow glint'),
 # медалі
 'md_cross': ('w:!Sword_Golden', '', 0, 0, 0, 0, -40, 'blood', 'mirror'),
 'md_whole': ('p:Shield_Wooden', '', 0, 15, 0, 0, 0, 'steel', 'rays'),
 'md_patrol': ('e:star:1. .8 .35', '', 0, 0, 0, 0, 0, 'night', 'rays stars'),
 'md_word': ('p:Scroll_1', '', 0, 20, 0, 0, 25, 'rune', 'runes'),
 'md_arrow': ('w:@bow', '', 0, 0, 0, 0, -40, 'leaf', 'arrow1'),
 'md_heart': ('e:suit_hearts:.95 .16 .18', '', 0, 0, 0, 0, 0, 'gold', 'rays'),
 'md_hammer': ('w:!Hammer_Double', '', 0, 0, 0, 0, -35, 'fire', 'sparks'),
 'md_road': ('p:Pouch_Large', '', 0, 20, 0, 0, 0, 'dawn', 'rays'),
 'md_hunt': ('e:eye:.55 .95 .40', '', 0, 0, 0, 0, 0, 'leaf', 'target'),
 'md_hearth': ('p:Torch_Metal', '', 0, 0, 0, 0, -20, 'fire', 'orbfire embers'),
 # досягнення
 'ft_first': ('w:!Sword_Golden', '', 0, 0, 0, 0, 138, 'dusk', 'glow embers'),
 'ft_wins25': ('u:swords', 'Idle_Shield', .3, -20, 1.35, 1.35, 0, 'dawn', 'twins rays'),
 'ft_wins75': ('u:ash_walkers', 'Zombie_Idle', .3, 150, 1.35, 1.5, 0, 'blood', 'impact'),
 'ft_clean': ('u:militia', 'Idle_Talking', .4, -20, 1.4, 1.4, 0, 'gold', 'twins rays'),
 'ft_clean15': ('p:Bench', '', 0, 25, 0, 0, 0, 'gold', 'glow heart'),
 'ft_boss1': ('u:wyrm', 'Idle', .3, -45, 0, 0, 0, 'blood', 'target'),
 'ft_boss6': ('u:mire_lord', 'Idle', .3, -20, 0, 0, 0, 'poison', 'target'),
 'ft_hard5': ('e:fire:1. .45 .12', '', 0, 0, 0, 0, 0, 'blood', 'glow embers'),
 'ft_spell1': ('p:Scroll_1', '', 0, -20, 0, 0, -25, 'gold', 'runes'),
 'ft_spells8': ('d:book', '', 0, 0, 0, 0, 0, 'gold', 'rays stars'),
 'ft_abil30': ('u:hammers', 'Sword_Regular_B', .3, -25, 1.4, 1.4, 0, 'dawn', 'stars'),
 'ft_shots100': ('u:crossbows', 'Idle', .3, -30, 1.42, 1.2, 0, 'dusk', 'rain'),
 'ft_kill300': ('w:!Axe_Double', '', 0, 0, 0, 0, -40, 'fire', 'mirror embers'),
 'ft_land2': ('u:phantoms', 'Idle', .3, -25, 1.4, 1.5, 0, 'night', 'moon'),
 'ft_land3': ('u:huskies', 'Idle', .3, -40, 0, 0, 0, 'ice', 'snow'),
 'ft_land4': ('u:frogs', 'Idle', .3, -30, 0, 0, 0, 'leaf', 'motes'),
 'ft_land5': ('u:dancers', 'Sword_Regular_A', .15, -30, 1.4, 1.35, 0, 'fire', 'embers'),
 'ft_fin': ('p:Banner_2', '', 0, 15, 0, 0, 0, 'gold', 'rays embers'),
 'ft_chest10': ('p:Chest_Wood', '', 0, 28, 0, 0, 0, 'dawn', 'glow coins'),
 'ft_chest60': ('p:Coin_Pile_2', '', 0, 20, 0, 0, 0, 'gold', 'rays coins'),
 'ft_side1': ('e:suit_hearts:1. .62 .30', '', 0, 0, 0, 0, 0, 'dawn', 'glow'),
 'ft_side12': ('u:y_sisters', 'Idle_Talking', .4, -20, 1.45, 1.4, 0, 'leaf', 'twins heart'),
 'ft_mate1': ('u:m_kvitka', 'Idle', .3, -15, 1.45, 1.15, 0, 'dawn', 'rays'),
 'ft_mate5': ('u:m_hnat', 'Idle_FoldArms', .3, -20, 1.45, 1.35, 0, 'fire', 'twins embers'),
 'ft_keep1': ('p:Crate_Wooden', '', 0, 30, 0, 0, 0, 'dawn', 'sparks'),
 'ft_keep21': ('t:4', '', 0, 30, 0, 0, 0, 'dawn', 'rays'),
 'ft_guard1': ('u:oathguard', 'Idle_Shield', .3, -20, 1.45, 1.1, 0, 'steel', 'stars'),
 'ft_guard5': ('u:y_banner', 'Idle', .2, -15, 1.75, 2.0, 0, 'dusk', 'twins stars'),
 'ft_set1': ('u:knights', 'Idle', .3, -20, 1.5, .9, 0, 'steel', 'rays glint'),
 'ft_smith10': ('w:!Hammer_Small', '', 0, 0, 0, 0, 140, 'fire', 'impact sparks'),
 'ft_study10': ('e:eye:1. .78 .35', '', 0, 0, 0, 0, 0, 'rune', 'glow target'),
 'ft_level10': ('e:crown_a:1. .78 .30', '', 0, 0, 0, 0, 0, 'blood', 'rays'),
 'ft_level20': ('e:crown_b:1. .85 .42', '', 0, 0, 0, 0, 0, 'rune', 'rays stars'),
 # руни
 'ru_blood': ('r:blood:1. .25 .18', '', 0, 0, 0, 0, 0, 'blood', 'embers'),
 'ru_string': ('r:string:.65 .95 .40', '', 0, 0, 0, 0, 0, 'leaf', 'motes'),
 'ru_word': ('r:word:.65 .55 1.', '', 0, 0, 0, 0, 0, 'rune', 'motes'),
 'ru_paw': ('r:paw:1. .65 .30', '', 0, 0, 0, 0, 0, 'field', 'motes'),
 'ru_heart': ('r:heart:1. .45 .50', '', 0, 0, 0, 0, 0, 'dawn', 'motes'),
 'ru_oak': ('r:oak:.60 .85 .35', '', 0, 0, 0, 0, 0, 'leaf', 'glow'),
 'ru_spark': ('r:spark:1. .85 .35', '', 0, 0, 0, 0, 0, 'fire', 'sparks'),
 'ru_spring': ('r:spring:.35 .80 1.', '', 0, 0, 0, 0, 0, 'water', 'bubbles'),
 'ru_star': ('r:star:.80 .80 1.', '', 0, 0, 0, 0, 0, 'night', 'stars'),
 'ru_banner': ('r:banner:1. .78 .32', '', 0, 0, 0, 0, 0, 'gold', 'motes'),
 'ru_blade': ('r:blade:.75 .88 1.', '', 0, 0, 0, 0, 0, 'steel', 'glint'),
 'ru_stone': ('r:stone:.95 .75 .55', '', 0, 0, 0, 0, 0, 'dusk', 'motes'),
 'ru_gold': ('r:gold:1. .72 .20', '', 0, 0, 0, 0, 0, 'gold', 'sparks'),
 'ru_hands': ('r:hands:.55 1. .65', '', 0, 0, 0, 0, 0, 'leaf', 'glow motes'),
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
        P = np.array([c(-.3, -.52), c(-.36, -.86), c(-.16, -.68), c(0, -.93), c(.16, -.68), c(.36, -.86), c(.3, -.52)]); m = np.zeros((S, S), np.uint8); cv2.fillPoly(m, [np.round(P * 16).astype(np.int32)], 255, cv2.LINE_AA, 4); m = m.astype(np.float32) / 255; add(im, bl(m, 12), (1., .7, .25), .8); im[:] = im * (1 - m[..., None]) + np.array([1., .78, .28], np.float32) * (1.7 - .8 * ss(-.95, -.5, V))[..., None] * m[..., None]
    if e == 'web':
        for k in range(12): a = k * math.tau / 12 + .13; add(im, line([c(.70 + .05 * math.cos(a), -.70 + .05 * math.sin(a)), c(.70 + 2.2 * math.cos(a), -.70 + 2.2 * math.sin(a))], 2.4, .7), W, .55)
        for q in (.22, .42, .66, .94, 1.26): P = [c(.70 + (q - .06 * math.sin(t * 6 % math.pi)) * math.cos(t * math.tau + .13), -.70 + (q - .06 * abs(math.sin(t * 12 * math.pi))) * math.sin(t * math.tau + .13)) for t in np.linspace(0, 1, 97)]; add(im, line(P, 2.2, .7), W, .55); add(im, line(P, 7, 5), hi, .35)
    if e == 'net':
        for k in range(-7, 8):
            for s_ in (-1, 1): P = [c(k * .2 + s_ * t + .05 * math.sin(t * 5), t * .95) for t in np.linspace(-1, 1, 20)]; m = line(P, 4, .8) * .6; im[:] = im * (1 - m[..., None]) + np.array([.80, .68, .46], np.float32) * m[..., None]
    if e == 'smoke': d = fbm(r, 5, 3) * ss(-.25, .95, V + .35 * np.abs(U)); im[:] = im * (1 - .6 * d[..., None]) + (hi * .28 + .10) * .7 * d[..., None]
    if e == 'leaves':
        for _ in range(17):
            x, y, a, q = r.uniform(-.92, .92), r.uniform(-.92, .92), r.uniform(0, 6.28), r.uniform(.05, .10); u, v = (U - x) * math.cos(a) + (V - y) * math.sin(a), -(U - x) * math.sin(a) + (V - y) * math.cos(a); m = ss(1.05, .85, np.abs(u) / q + (v / (q * .45)) ** 2)[..., None] * ss(.35, .75, math.hypot(x, y)); im[:] = im * (1 - m) + np.array([(.30, .62, .16), (.55, .70, .20), (.16, .42, .12)][r.integers(3)], np.float32) * (.75 + .5 * (v > 0))[..., None] * m
    if e == 'eyes':
        for s_ in (-1, 1): d = np.hypot((U - .50 - s_ * .11) / 1.5, V + .55 - s_ * .0); add(im, np.exp(-(d / .030) ** 2), (1., .75, .3), 1.6); add(im, np.exp(-(d / .09) ** 2), hi, .7)
    if e == 'heart': al, c = relief('suit_hearts', (.95, .18, .20), .34, (.56, -.50)); add(im, bl(al, 12), (1., .35, .3), .9); im[:] = im * (1 - al[..., None]) + c * al[..., None]
    if e == 'dome': q = np.hypot(U, V - .1); add(im, ss(.62, .82, q) * ss(.86, .82, q), hi, .9); add(im, np.exp(-((q - .84) / .012) ** 2), W, .8)
    if e == 'beam': d = np.abs(V + .28 + U * .22) * ss(-.3, .1, U); m = np.exp(-(d / .05) ** 2) * ss(-.05, .15, U); add(im, bl(m, 8), hi, 1.5); add(im, m, W, 1.)
    if e == 'coins':
        for x, y in ((-.62, .55), (-.4, .74), (.55, .66), (.7, .45), (.12, .8), (-.75, .8)): m = ss(1.02, .95, np.hypot((U - x) / .15, (V - y) / .11))[..., None]; g = np.hypot((U - x) / .15, (V - y) / .11); im[:] = im * (1 - m) + (np.array([1., .74, .22], np.float32) * (.7 + .5 * ss(.6, .8, g) - .3 * ((V - y) / .11))[..., None]) * m
def lit(h, col, k=1.):
    """Барва рельєфу з карти висот: світло згори ліворуч, відблиск, тінь по краях."""
    gy, gx = np.gradient(bl(h, 1.2)); d = np.clip(.88 - (gx * .8 + gy) * k, .16, 1.6); sp = np.clip(-(gx * .7 + gy) * k - .35, 0, 1) ** 2; return np.array(col, np.float32) * d[..., None] * (.82 + .3 * np.clip(-V, -1, 1))[..., None] + sp[..., None] * .9
def relief(name, col, size=.62, at=(0, 0)):
    q = cv2.imread(OUT + '../icons/' + name + '.png', -1); m = (q[..., 3] if q.ndim == 3 and q.shape[2] == 4 else q[..., 0]); n = int(S * size); m = cv2.resize(m, (n, n), interpolation=cv2.INTER_CUBIC).astype(np.float32) / 255
    al = np.zeros((S, S), np.float32); x, y = int(S / 2 + at[0] * S / 2 - n / 2), int(S / 2 + at[1] * S / 2 - n / 2); al[y:y + n, x:x + n] = np.clip(m, 0, 1); d = cv2.distanceTransform((al > .5).astype(np.uint8), cv2.DIST_L2, 5); w = 16 * size / .62; return al, lit(np.sin(np.clip(d / w, 0, 1) * math.pi / 2) * w, col, .75)
def poly(P, w=0):
    m = np.zeros((S, S), np.uint8); p = [np.round((np.array(P, np.float32) * .5 + .5) * S * 16).astype(np.int32)]
    if w: cv2.polylines(m, p, False, 255, int(w), cv2.LINE_AA, 4)
    else: cv2.fillPoly(m, p, 255, cv2.LINE_AA, 4)
    return m.astype(np.float32) / 255
def over(o, m, c): o[0] = np.maximum(o[0], m); o[1] = o[1] * (1 - m[..., None]) + np.asarray(c, np.float32) * m[..., None]
def curve(f, a, b, n=30): return [f(t) for t in np.linspace(a, b, n)]
def drawn(k, r):
    o = [np.zeros((S, S), np.float32), np.zeros((S, S, 3), np.float32)]; f = fbm(r, 5, 6)
    if k == 'book':
        for s in (-1, 1):  # палітурка, стоси сторінок, рядки
            m = poly([(0, .50), (s * .74, .36), (s * .74, -.50), (0, -.36)]); over(o, m, lit(bl(m, 5) * 22, (.52, .13, .10), 1.) * (.8 + .4 * f)[..., None])
            for j in range(4): top = curve(lambda t: (s * .66 * t, -.40 - .13 * math.sin(t * 2.6) + .02 * j), 0, 1); low = curve(lambda t: (s * .66 * t, .44 - .035 * j - .13 * math.sin(t * 2.6)), 1, 0); over(o, poly(top + low), (np.array([.80, .70, .50], np.float32) + .045 * j) * (.78 + .22 * np.clip(np.abs(U) * 3, 0, 1) + .10 * f)[..., None])
            for j in range(6): y = -.27 + j * .10; m = poly(curve(lambda t: (s * .66 * t, y - .13 * math.sin(t * 2.6)), .16, .62 if j == 5 else .88), 4) * (.55 + .45 * (np.sin(U * 95 + j * 2) > -.4)); over(o, m * .85, (.28, .14, .10))
        for s in (-1, 1):
            for y in (-.47, .33): q = np.hypot(U - s * .70, V - y); over(o, ss(.075, .06, q), lit(np.clip(.075 - q, 0, 1) * 160, (.95, .70, .28), .6))
        m = poly([(-.03, -.38), (.03, -.38), (.05, .62), (0, .54), (-.05, .62)]); over(o, m, np.array([.85, .16, .10], np.float32) * (.7 + .4 * f)[..., None])
    if k == 'glass':
        g = lambda t: .07 + .34 * abs(math.sin(t * math.pi / 2)) ** .8; m = poly(curve(lambda t: (-g(t), t * .56), -1, 1, 60) + curve(lambda t: (g(t), t * .56), 1, -1, 60)); over(o, m, np.array([.24, .34, .42], np.float32) * (.55 + .5 * ss(.3, -.3, U))[..., None])
        a = m * ss(-.27, -.24, V + .05 * np.cos(U * 7)) * (V < 0); b = m * ss(.32, .35, V + .16 * np.exp(-(U / .16) ** 2)) * (V > 0)
        for q in (a, b, line([(S / 2, S * .5), (S / 2, S * .72)], 7, .8)): over(o, q, np.array([1., .72, .26], np.float32) * (.75 + .5 * f - .5 * np.clip(U, 0, 1))[..., None])
        add(o[1], poly(curve(lambda t: (-g(t) + .08, t * .5), -.95, -.35, 20), 7) + poly(curve(lambda t: (-g(t) + .08, t * .5), .35, .95, 20), 7), (1, 1, 1), .6)
        for s in (-1, 1): m = poly([(s * .48 - .04, -.6), (s * .48 + .04, -.6), (s * .48 + .04, .6), (s * .48 - .04, .6)]); over(o, m, lit(np.clip(.04 - np.abs(U - s * .48), 0, 1) * 190, (.88, .62, .26), .7))
        for y in (-.64, .64): m = poly([(-.60, y - .08), (.60, y - .08), (.60, y + .08), (-.60, y + .08)]); over(o, m, lit(np.clip(.08 - np.abs(V - y), 0, .035) * 260, (.60, .32, .16), .7) * (.75 + .5 * f)[..., None])
    return o[0], o[1]
# власні знаки рун: ламані в межах каменя
G = dict(blood=[[(0, -.4), (0, .4)], [(-.22, -.18), (0, .06), (.22, -.18)], [(-.22, .12), (0, .36), (.22, .12)]], string=[[(-.14, -.4), (.18, -.2), (.18, .2), (-.14, .4)], [(-.14, -.4), (-.14, .4)], [(-.3, 0), (.32, 0)]],
 word=[[(-.2, .4), (-.2, -.4), (.2, -.12), (-.2, .1)], [(.02, .12), (.22, .4)]], paw=[[(-.24, -.36), (-.12, -.02)], [(0, -.42), (0, -.06)], [(.24, -.36), (.12, -.02)], [(-.22, .14), (0, .4), (.22, .14), (0, .02), (-.22, .14)]],
 heart=[[(0, .4), (-.26, -.02), (-.14, -.34), (0, -.12), (.14, -.34), (.26, -.02), (0, .4)]], oak=[[(0, .42), (0, -.4)], [(-.24, -.1), (0, -.4), (.24, -.1)], [(-.24, .16), (0, -.12), (.24, .16)]],
 spark=[[(.14, -.42), (-.14, .02), (.14, .02), (-.14, .42)]], spring=[[(-.26, -.2), (-.09, -.34), (.09, -.2), (.26, -.34)], [(-.26, .07), (-.09, -.07), (.09, .07), (.26, -.07)], [(-.26, .34), (-.09, .2), (.09, .34), (.26, .2)]],
 star=[[(0, -.42), (0, .42)], [(-.27, -.22), (.27, .22)], [(.27, -.22), (-.27, .22)]], banner=[[(-.16, .42), (-.16, -.4), (.24, -.22), (-.16, -.02)]], blade=[[(0, -.42), (0, .42)], [(-.2, .14), (.2, .14)], [(-.12, -.26), (0, -.42), (.12, -.26)]],
 stone=[[(0, -.38), (.26, 0), (0, .38), (-.26, 0), (0, -.38)], [(-.1, 0), (.1, 0)]], gold=[[(-.2, -.38), (.2, -.12), (-.2, .12), (.2, .38)], [(-.2, .38), (-.2, -.38)]], hands=[[(-.24, -.38), (-.24, .1), (0, .38), (.24, .1), (.24, -.38)], [(0, -.2), (0, .12)]])
def runestone(k, col, r):
    sg = lambda c, e: math.copysign(abs(c) ** e, c); P = [(.60 * sg(math.cos(t), .8) + r.uniform(-.05, .05), .76 * sg(math.sin(t), .85) + r.uniform(-.05, .05)) for t in np.linspace(0, math.tau, 15)[:-1] + .2]; al = poly(P); cuts = lambda w: sum(poly([(x * 1.05, y * 1.15) for x, y in q], w) for q in G[k]).clip(0, 1)
    d = cv2.distanceTransform((al > .5).astype(np.uint8), cv2.DIST_L2, 5); f = fbm(r, 6, 6); cut = cuts(17); h = np.sin(np.clip(d / 26, 0, 1) * math.pi / 2) * 26 + f * 13 - bl(cut, 1.5) * 11
    c = lit(h, (.42, .41, .43), .55) * (.7 + .6 * f)[..., None]; col = np.array(col, np.float32); c = c * (1 - .5 * cut)[..., None]; add(c, bl(cut, 16), col, .55); add(c, bl(cut, 3), col, .75); add(c, cuts(9), col * .5 + .5, .7); return al, c
def source(i, r):
    """Готовий рельєф, малюнок або камінь; None — джерело знімають із гри."""
    k = D[i][0].split(':')
    if k[0] == 'e': return relief(k[1], tuple(map(float, k[2].split())))
    if k[0] == 'd': return drawn(k[1], r)
    if k[0] == 'r': return runestone(k[1], tuple(map(float, k[2].split())), r)
RIM = [None, (.72, .40, .22), (.74, .79, .86), (1., .74, .26)]
def rim(n):
    """Обід медалі: бронза, срібло, золото; що вищий ступінь, то багатше карбування."""
    w = ss(.99, .975, rad) * ss(.775, .79, rad); h = np.sin(np.clip((rad - .78) / .20, 0, 1) * math.pi) * 14 + (ss(.84, .855, rad) * ss(.935, .92, rad)) * (np.abs(np.sin(ang * (12 + 6 * n))) * 9); c = lit(h, RIM[n], .8)
    if n > 1:
        for k in range(8 if n == 3 else 4): a = k * math.tau / (8 if n == 3 else 4); q = np.hypot(U - .885 * math.cos(a), V - .885 * math.sin(a)); m = ss(.075, .06, q)[..., None]; c = c * (1 - m) + lit(np.clip(.075 - q, 0, 1) * 170, (.85, .10, .10) if k % 2 == 0 else (.95, .85, .6), .7) * m
    o = np.dstack([np.clip(c[..., ::-1], 0, 1), w]); cv2.imwrite(OUT + f'ring{n}.png', (np.clip(cv2.resize(o, (R, R), interpolation=cv2.INTER_AREA), 0, 1) * 255).astype(np.uint8))
def frame(im):
    q = np.maximum(np.abs(U), np.abs(V)); k = .16; dx, dy = np.maximum(np.abs(U) - (1 - k), 0), np.maximum(np.abs(V) - (1 - k), 0); d = np.where((dx > 0) & (dy > 0), 1 - k + np.hypot(dx, dy), q); im *= (1 - .75 * ss(.62, .95, rad * .8 + d * .25))[..., None]; w = .085; t = (d - (1 - w)) / w; band = (t > 0)
    h = np.sin(np.clip(t, 0, 1) * math.pi); gy, gx = np.gradient(bl(h * band, 1.)); lit = np.clip(.55 - (gx * .6 + gy) * 9, .1, 1.7); gold = np.array([.93, .68, .28], np.float32) * lit[..., None] * (.85 + .15 * np.sin(ang * 40))[..., None]; m = ss(-.12, 0, t)[..., None]; im = im * (1 - m * (t > 0)[..., None]) + gold * m * (t > 0)[..., None]; im *= (1 - .7 * np.exp(-((t + .08) / .16) ** 2) * (t < 0))[..., None]; a = ss(1.0, .985, d); return im, a
def paint(i):
    src, _, _, _, _, _, _, bg, fxs = D[i]; r = np.random.default_rng(sum(map(ord, i)) * 7); hi = np.array(C[bg][1], np.float32); f = fxs.split(); im = ground(bg, r)
    for e in f: fx(im, e, hi, r, True)
    got = source(i, r)
    if got: al, c = got
    else:
        q = cv2.imread(SNAP + i + '.png', -1).astype(np.float32) / 255; q = cv2.resize(q, (S, S), interpolation=cv2.INTER_AREA); al = q[..., 3]; c = q[..., 2::-1] / np.maximum(al, .02)[..., None]
        # мазки: гладкі площини, чіткі межі, яскравіші кольори
        c = np.clip(c, 0, 1); c = cv2.edgePreservingFilter((c * 255).astype(np.uint8), flags=1, sigma_s=9, sigma_r=.22).astype(np.float32) / 255; l = c.mean(-1, keepdims=True); c = np.clip(l + (c - l) * 1.35, 0, 1); p = np.percentile(l[al > .5], 95) if (al > .5).any() else 1; c = np.clip(c / max(p, .42) * .92, 0, 1.15); c = c + (c - bl(c, 6)) * .45; c = np.clip(c, 0, 1.2)
    if 'tint' in f: g = c.mean(-1, keepdims=True); c = g * (hi * 1.1 + .12) + g ** 4 * .5
    n = bl(al, 7); gy, gx = np.gradient(n); rim = np.clip((gy * .8 - gx * .6) * 26, 0, 1) * al; c = c * (1 - .28 * ss(.0, 1., V * .6 + .3))[..., None] + hi * rim[..., None] * .9
    def put(im, al, c, k=1.): im *= (1 - .65 * np.clip(bl(np.roll(al, (10, 8), (0, 1)), 9), 0, 1) * k)[..., None]; add(im, np.clip(bl(al, 14) - al, 0, 1), hi, .55 * k); a = al[..., None] * 1.; im[:] = im * (1 - a) + c * a
    if 'twins' in f:
        for s, k in ((-1, .55), (1, .55)):
            M = np.float32([[.86, 0, S * (.07 + s * .27)], [0, .86, S * .09]]); a2, c2 = cv2.warpAffine(al, M, (S, S)), cv2.warpAffine(c, M, (S, S)); put(im, a2, c2 * k + np.array(C[bg][0], np.float32) * .35 + hi * .06, .5)
    if 'mirror' in f: put(im, al[:, ::-1], c[:, ::-1] * .85, .7)
    put(im, al, c)
    for e in f: fx(im, e, hi, r, False)
    im = np.clip(im, 0, None); im = im / (1 + np.maximum(im - .8, 0) * .6); im = np.clip((im - .5) * 1.10 + .5, 0, 1); im, a = frame(im) if i[:3] != 'md_' else (im * (1 - .8 * ss(.55, .80, rad))[..., None], ss(.86, .84, rad)); o = np.dstack([np.clip(im[..., ::-1], 0, 1), a]); o = cv2.resize(o, (R, R), interpolation=cv2.INTER_AREA); cv2.imwrite(OUT + i + '.png', (np.clip(o, 0, 1) * 255).astype(np.uint8))
if __name__ == '__main__':
    os.makedirs(OUT, exist_ok=True)
    os.makedirs(SNAP, exist_ok=True)
    if sys.argv[1] == 'list': l = [[k, *D[k][:7]] for k in sys.argv[2:] or D if D[k][0][:2] not in ('e:', 'd:', 'r:')]; json.dump(l, open(TMP + 'snaps.json', 'w')); print(len(l))
    elif sys.argv[1] == 'rings': [rim(n) for n in (1, 2, 3)]
    else:
        w = sys.argv[2:] or list(D)
        for i in w: paint(i)
        n = 12; o = np.full(((len(w) + n - 1) // n * 166, n * 166, 3), 28, np.uint8)
        for k, i in enumerate(w): q = cv2.imread(OUT + i + '.png', -1); a = q[..., 3:] / 255.; y, x = k // n * 166, k % n * 166; o[y:y + R, x:x + R] = (q[..., :3] * a + 28 * (1 - a)).astype(np.uint8)
        cv2.imwrite(TMP + 'skills.jpg', o)
