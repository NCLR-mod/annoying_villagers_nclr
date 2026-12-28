"""Visual fallbacks use Minecraft's installed models or exact models already
present in the user-provided original HMOD. No new weapon/equipment/egg art.
Item IDs, mechanics, recipes, names, spawn IDs, and rarity are unchanged.
"""
import json
from pathlib import Path

ROOT=Path(__file__).resolve().parents[1]
AS=ROOT/'assets/annoying_villagers_nclr'
NS='annoying_villagers_nclr:'
def vanilla(name): return 'minecraft:item/'+name
def original(name): return NS+'item/'+name

# Intentional visual approximations where no authorized exact source sprite
# exists. Explicitly distinguish lengths/materials using existing source art.
WEAPONS={
 'diamond_armblade':vanilla('diamond_sword'),
 'diamond_attractor_sword':original('dnax_hooked_sword'),
 'diamond_battleaxe':vanilla('diamond_axe'),
 'diamond_blaster_sword':original('hacker_sword'),
 'diamond_blaster_sword_ability':vanilla('prismarine_crystals'),
 'diamond_chipped_longsword':original('great_sword'),
 'diamond_claw':original('clow_sword'),
 'diamond_falchion':vanilla('diamond_sword'),
 'diamond_great_falchion':original('great_sword'),
 'diamond_greataxe':original('exterminator_battleaxe'),
 'diamond_greatsword':original('great_sword'),
 'diamond_halberd':original('diamond_spear'),
 'diamond_knife':vanilla('diamond_sword'),
 'diamond_knight_sword':original('paladin_sword'),
 'diamond_laevateinn':original('centranos_sword'),
 'diamond_longsword':original('great_sword'),
 'diamond_mace':vanilla('mace'),
 'diamond_moon_blade':original('blue_flame_sword'),
 'diamond_sabre':vanilla('diamond_sword'),
 'diamond_sickle':original('ender_slayer_scythe'),
 'diamond_warblade':original('great_sword'),
 'double_diamond_glaive':original('diamond_spear'),
 'elite_obsidian': 'annoying_villagers_nclr:block/obsidian',
 'elite_obsidian_big': 'annoying_villagers_nclr:block/obsidian',
 'elite_obsidian_body': 'annoying_villagers_nclr:block/shadow_obsidian',
 'elite_obsidian_long':original('shadow_obsidian_pillar'),
 'golden_longsword':vanilla('golden_sword'),
 'golden_mace':vanilla('mace'),
 'golden_moon_blade':original('yellow_legendary_sword'),
 'hooked_diamond_sword':original('dnax_hooked_sword'),
 'hooked_golden_sword':original('flanker_hooked_sword'),
 'hooked_iron_sword':vanilla('iron_sword'),
 'iron_cleaver':vanilla('iron_axe'),
 'iron_longsword':vanilla('iron_sword'),
 'iron_sickle':vanilla('iron_hoe'),
 'jade_sword':vanilla('diamond_sword'),
 'jessica_the_dark_shield':original('netherite_shield'),
 'knife':vanilla('iron_sword'),
 'red_diamond_sword':original('ruby_sword'),
 'ruby_greatsword':original('ruby_knight_sword'),
 'ruby_longsword':original('ruby_sword'),
 'shadow_obsidian_burst':'annoying_villagers_nclr:block/shadow_obsidian',
 'shadow_obsidian_straight':original('shadow_obsidian_pillar'),
 'twin_diamond_spear':original('diamond_spear'),
 'warden_axe':vanilla('netherite_axe'),
 'copper_alloy_ingot':vanilla('copper_ingot'),
 'copper_alloy_sword':vanilla('copper_sword'),
 'refined_gold_sword':vanilla('golden_sword'),
 'combat_stance_manual':vanilla('book'),
}
for part in ('helmet','chestplate','leggings','boots'):
 WEAPONS['copper_alloy_'+part]=vanilla('copper_'+part)
 if part!='helmet': WEAPONS['refined_iron_'+part]=vanilla('iron_'+part)

EGGS={
 'animation_mustard':vanilla('villager_spawn_egg'),
 'animation_mustard_golem':vanilla('iron_golem_spawn_egg'),
 'animation_mustard_hotdog':vanilla('magma_cube_spawn_egg'),
 'animation_mustard_blueberry':vanilla('allay_spawn_egg'),
 'animation_mustard_doug':vanilla('shulker_spawn_egg'),
 'animation_mustard_netherite':vanilla('iron_golem_spawn_egg'),
 'animation_joe':vanilla('pufferfish_spawn_egg'),
 'animation_notch':original('steve_spawn_egg'),
 'animation_red_zombie':vanilla('zombie_spawn_egg'),
 'animation_trained_zombie':vanilla('husk_spawn_egg'),
 'animation_boop':vanilla('villager_spawn_egg'),
 'animation_dinnerbone':vanilla('wandering_trader_spawn_egg'),
 'animation_villager_king':original('villager_scout_captain_spawn_egg'),
 'animation_entity_303':vanilla('enderman_spawn_egg'),
 'animation_mrfudgemonkeyz':vanilla('wandering_trader_spawn_egg'),
 'animation_grave':vanilla('zombie_villager_spawn_egg'),
 'bedrock_copper_scout':original('villager_scout_spawn_egg'),
 'bedrock_iron_scout':original('villager_scout_captain_spawn_egg'),
 'bedrock_green_archer':original('green_villager_knight_spawn_egg'),
 'bedrock_axe_golem':vanilla('iron_golem_spawn_egg'),
 'bedrock_enchanted_blue_knight':original('blue_villager_knight_spawn_egg'),
 'bedrock_enchanted_golem':vanilla('copper_golem_spawn_egg'),
 'bedrock_illager_mage':vanilla('evoker_spawn_egg'),
 'bedrock_illager_igniter':vanilla('blaze_spawn_egg'),
 'bedrock_illager_guard':vanilla('vindicator_spawn_egg'),
 'bedrock_squall_golem':vanilla('breeze_spawn_egg'),
}
VISUALS={**WEAPONS,**{n+'_spawn_egg':model for n,model in EGGS.items()}}

def write(p,d):
 p.parent.mkdir(parents=True,exist_ok=True)
 p.write_text(json.dumps(d,ensure_ascii=False,indent=2)+'\n')

def apply_visual(name):
 target=VISUALS[name]
 # Prefer a direct reference; NCLR has failed inherited cross-kind item→block
 # aliases in the inventory. Keep a simple local alias only for callers that
 # might still refer to the old model ID.
 write(AS/'items'/f'{name}.json',{'model':{'type':'minecraft:model','model':target}})
 write(AS/'models/item'/f'{name}.json',{'parent':target})

def main():
 for name in VISUALS:apply_visual(name)
 # These two exact items occupy the purple-black slots in the user's HIM tab.
 # Use the same directly-resolved block model as the working block icon.
 for name,block in [('obsidian_weapon','obsidian'),('shadow_obsidian_weapon','shadow_obsidian')]:
  target=NS+'block/'+block
  write(AS/'items'/f'{name}.json',{'model':{'type':'minecraft:model','model':target}})
  p=AS/'models/item'/f'{name}.json';d=json.loads(p.read_text())
  d['parent']='minecraft:block/cube_all';d['textures']={'all':NS+'block/'+block};write(p,d)
 # Remove the independently drawn item/egg PNGs only after the new model
 # references are in place. Original user-supplied artwork is never deleted.
 for name in VISUALS:
  for p in [AS/'textures/item/arsenal'/f'{name}.png',AS/'textures/item'/f'{name}.png']:
   if p.is_file():p.unlink()
 print(f'{len(VISUALS)} item/egg visual fallbacks; 2 HIM block-weapon fixes')

if __name__=='__main__':main()
