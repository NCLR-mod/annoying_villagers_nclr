#!/usr/bin/env python3
"""Recolor the game's own pixel textures, retaining native UV/geometry/alpha.
Run with a legitimately installed Minecraft 26.3 client archive. No hand-drawn
weapons or creatures. Existing original mod skins not listed here are retained.
"""
import argparse, colorsys, io, json, zipfile
from pathlib import Path
from PIL import Image
R=Path(__file__).resolve().parents[1]; NS='annoying_villagers_nclr'
A=R/'assets'/NS; D=R/'data'/NS/'horizon'
def read(p):return json.loads(p.read_text())
def write(p,v):p.parent.mkdir(parents=True,exist_ok=True);p.write_text(json.dumps(v,ensure_ascii=False,indent=2)+'\n')
def paint(jar,src,out,transform):
 im=Image.open(io.BytesIO(jar.read('assets/minecraft/textures/'+src+'.png'))).convert('RGBA')
 im.putdata([(*transform(r,g,b),a) if a else (r,g,b,a) for r,g,b,a in im.getdata()])
 out.parent.mkdir(parents=True,exist_ok=True);im.save(out)
def palette(hue,sat,light=1.,region='all'):
 def recolor(r,g,b):
  h,s,v=colorsys.rgb_to_hsv(r/255,g/255,b/255)
  if region=='cloth' and (s<.13 or .025<h<.14 and r>g>b):return r,g,b
  if region in ('diamond','zombie_cloth') and not (.40<h<.78 and s>.18):return r,g,b
  return tuple(round(c*255) for c in colorsys.hsv_to_rgb(hue,min(1,sat*(.38+.62*s)),min(1,v*light)))
 return recolor
def human_palette(hue,sat,light=1.):
 def f(r,g,b):
  h,s,v=colorsys.rgb_to_hsv(r/255,g/255,b/255)
  if .02<h<.16 and r>g>b:return r,g,b # preserve original facial/skin UV pixels
  if s<.11:return r,g,b
  return palette(hue,sat,light)(r,g,b)
 return f
GOLEMS={
 'iron_golem_warrior':(.10,.18,1.02,13),
 'bedrock_axe_golem':(.59,.24,.95,17),
 'bedrock_enchanted_golem':(.54,.78,.98,15),
 'bedrock_squall_golem':(.64,.56,.77,14),
 'animation_mustard_golem':(.51,.36,.84,15),
 'animation_mustard_hotdog':(.035,.95,.94,12),
 'animation_mustard_blueberry':(.59,.88,.93,10),
 'animation_mustard_doug':(.77,.68,.45,9),
 'animation_mustard_netherite':(.80,.29,.40,18),
}
# True native models with their original UV layouts and customized palettes.
STOCK={
 'animation_mustard':('villager','villager/villager',.60,.80,.84,'cloth'),
 'animation_boop':('villager','villager/villager',.79,.84,.95,'cloth'),
 'animation_villager_king':('villager','villager/villager',.04,.85,1.08,'cloth'),
 'animation_red_zombie':('zombie','zombie/zombie',.98,.95,.90,'zombie_cloth'),
 'animation_trained_zombie':('zombie','zombie/zombie',.30,.60,.74,'zombie_cloth'),
 'bedrock_illager_mage':('evoker','illager/evoker',.78,.82,.86,'cloth'),
 'bedrock_illager_igniter':('vindicator','illager/vindicator',.04,.90,1.,'cloth'),
 'bedrock_illager_guard':('vindicator','illager/vindicator',.60,.68,.82,'cloth'),
 'animation_joe':('pufferfish','fish/pufferfish',.13,.95,1.,'all'),
}
HUMAN={
 'animation_notch':('wide/steve',.08,.73,.78),
 'animation_entity_303':('wide/steve',.00,.06,1.40),
 'animation_mrfudgemonkeyz':('wide/sunny',.09,.83,.86),
 'animation_grave':('wide/kai',.97,.84,.84),
 'animation_dinnerbone':('wide/noor',.60,.82,.81),
}
# Screenshot HIM tab: five floating tools and four ordinary vanilla material
# icons; keep silhouettes from native assets but select distinctive dark/purple
# or energized palette. Also replace the vanilla block-icon weapon fallback.
HIM={
 'null_sword':('diamond_sword',.78,.70,.68,'all'),
 'null_axe':('diamond_axe',.78,.70,.68,'all'),
 'null_pickaxe':('diamond_pickaxe',.78,.70,.68,'all'),
 'null_shovel':('diamond_shovel',.78,.70,.68,'all'),
 'null_hoe':('diamond_hoe',.78,.70,.68,'all'),
 'enchanted_ender_pearl':('ender_pearl',.77,.88,1.12,'all'),
 'demoniac_voltage_reaver_fragment':('amethyst_shard',.56,.86,1.05,'all'),
 'demoniac_voltage_reaver_blade':('iron_ingot',.73,.65,.72,'all'),
 'demoniac_voltage_reaver_hilt':('blaze_rod',.77,.77,.80,'all'),
}
def entity(jar,k,template,src,h,s,v,region,model=None,attack=None):
 path=D/'entity_type'/f'{k}.json';d=read(path)
 d['template']='minecraft:'+template
 if model and template in ('iron_golem','wandering_trader'):d['model']='minecraft:'+model
 else:d.pop('model',None)
 d['texture']=NS+':entity/recolored/'+k
 if attack is not None:d['attributes']['minecraft:attack_damage']=attack
 if template=='zombie':d['fire_immune']=True;d['allowed_in_peaceful']=True
 if template in ('evoker','vindicator'):d['allowed_in_peaceful']=True
 d['sounds']={'ambient':'none','hurt':NS+':blade_hit','death':'none','step':'none'}
 write(path,d)
 paint(jar,'entity/'+src,A/'textures/entity/recolored'/f'{k}.png',palette(h,s,v,region))
 # Remove the generated stand-in skin; original source skins remain intact.
 if k in STOCK and k not in {"animation_mustard","animation_boop","animation_villager_king","animation_red_zombie","animation_trained_zombie","bedrock_illager_mage","bedrock_illager_igniter","bedrock_illager_guard"}:
  old=A/'textures/item/npc_skin'/f'{k}.png'
  if old.exists():old.unlink()
def main(jar):
 for k,(h,s,v,damage) in GOLEMS.items():
  entity(jar,k,'iron_golem','iron_golem/iron_golem',h,s,v,'all','iron_golem#main',damage)
 for k,(t,src,h,s,v,r) in STOCK.items():
  # Pufferfish uses the stock baked model on the existing land-safe combat
  # brain, so an existing Joe neither suffocates on land nor becomes passive.
  template='wandering_trader' if t in ('villager','pufferfish') else t
  model={'villager':'villager#main','zombie':'zombie#main','evoker':'evoker#main','vindicator':'vindicator#main','pufferfish':'pufferfish_big#main'}[t]
  entity(jar,k,template,src,h,s,v,r,model)
 for k,(src,h,s,v) in HUMAN.items():
  paint(jar,'entity/player/'+src,A/'textures/item/npc_skin'/f'{k}.png',human_palette(h,s,v))
 for k,(src,h,s,v,r) in HIM.items():
  dst=A/'textures/item/recolored'/f'{k}.png'
  paint(jar,'item/'+src,dst,palette(h,s,v,r))
  mdl=A/'models/item'/f'{k}.json'
  d=read(mdl)
  if k.startswith('null_'):
   # Retain the original tool's geometry and map the recolored stock UV.
   d['textures']={key:NS+':item/recolored/'+k for key in d.get('textures',{})}
  else:d={'parent':'minecraft:item/generated','textures':{'layer0':NS+':item/recolored/'+k}}
  write(mdl,d)
 # Previous fix rendered hand-held obsidian weapons as cubes; instead reuse
 # the original mod's shadow obsidian blade shape and black-purple texture.
 for k in ['obsidian_weapon','shadow_obsidian_weapon']:
  write(A/'items'/f'{k}.json',{'model':{'type':'minecraft:model','model':NS+':item/'+k}})
  write(A/'models/item'/f'{k}.json',{'parent':NS+':item/shadow_obsidian_sword'})
 for loc,word,heavy in [('zh_cn','§b战神之刃§r','战神之刃·重击'),('en_us','§bBlade of the God of War§r','Blade of the God of War · Heavy Attack')]:
  p=A/'lang'/f'{loc}.json';d=read(p);d['item.'+NS+'.legendary_sword']=word;d['item.'+NS+'.heavy_attack_legendary_sword']=heavy;write(p,d)
 # Silence template identity for all living mod entities; preserve original
 # voice cues and combat clangs where present, not vanilla species sounds.
 for p in (D/'entity_type').glob('*.json'):
  d=read(p)
  if d['template']=='minecraft:snowball':continue
  old=d.get('sounds',{});hurt=old.get('hurt','')
  d['sounds']={'ambient':'none','hurt':hurt if hurt.startswith(NS+':') or hurt=='none' else NS+':blade_hit','death':'none','step':'none'}
  write(p,d)
 for p in (A/'textures/item/animation').glob('joe_*.png'):p.unlink()
 from animation_character_skins import main as remap_character_skins
 remap_character_skins(jar)
 print(f'{len(GOLEMS)} iron golem stock models; {len(STOCK)} stock creature models; {len(HUMAN)} native player textures; {len(HIM)} HIM icons recolored')
if __name__=='__main__':
 a=argparse.ArgumentParser();a.add_argument('client_jar',type=Path);args=a.parse_args()
 with zipfile.ZipFile(args.client_jar) as jar: main(jar)
