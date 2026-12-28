"""Вигляд загонів восьми рас: з чого складається кожна постать."""
import json, os
_U = json.load(open(os.path.join(os.path.dirname(os.path.abspath(__file__)), '../rust/data/units.json')))['units']
def _as(i):
    u = _U[i]; return dict(looks=u['looks'][:1], anim={k: u[k] for k in ('idle', 'walk', 'hit', 'shoot', 'react') if k in u})
_T = dict(el_wardens='archers', el_leafmaids='healers', el_dancers='dancers', el_stagriders='cavalry', el_moonbows='archers', el_owls='molfars', el_unicorns='stags', el_oaks='treants', el_dragon='t_glass', el_mother='t_heart',
 dk_knives='blades', dk_needles='crossbows', dk_spiders='dune_spiders', dk_whisper='molfars', dk_duel='blades', dk_hunters='archers', dk_arachne='dune_spiders', dk_priestess='molfars', dk_queen='dune_spiders', dk_dragon='t_night',
 gn_miners='hammers', gn_brewers='healers', gn_shields='swords', gn_guns='crossbows', gn_smiths='runists', gn_rams='cavalry', gn_golem='iron_golems', gn_mole='iron_golems', gn_fort='siege_bows', gn_king='knights',
 or_choppers='axemen', or_drums='hammers', or_wolves='cavalry', or_nets='lancers', or_fangs='knights', or_shamans='molfars', or_ogre='trolls', or_elephant='aurochs_riders', or_serpent='red_dragon', or_khan='black_knight',
 gb_thieves='brigands', gb_slings='slingers', gb_rats='cavalry', gb_barrels='hammers', gb_rockets='crossbows', gb_dreams='molfars', gb_troll='trolls', gb_hut='iron_golems', gb_beetle='bronze_guards', gb_king='troll_chief',
 dm_imps='ghouls', dm_sparks='slingers', dm_horned='knights', dm_tormentors='drakes', dm_eaters='old_ghouls', dm_scribes='warlocks', dm_minotaur='trolls', dm_pain='molfars', dm_arch='great_fire', dm_dragon='red_dragon',
 un_guards='marsh_dead', un_archers='archers', un_mourners='whisperers', un_ghosts='phantoms', un_knights='cavalry', un_vampires='blades', un_headless='cavalry', un_lich='warlocks', un_dragon='bone_dragon', un_death='reapers',
 an_novices='hammers', an_slingers='slingers', an_wardens='knights', an_heralds='wind_spirits', an_angels='wind_spirits', an_judges='swords', an_seraph='t_phoenix', an_lion='elder_wolves', an_archangel='t_storm', an_dragon='t_glass',
 t_ninety='knights', dk_brood='dune_spiders', or_ghost='phantoms')
LOOKS = {k: _as(v) for k, v in _T.items()}
