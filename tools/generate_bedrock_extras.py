#!/usr/bin/env python3
"""Generate independent illustrative assets and registry content for Bedrock-inspired extras."""
from pathlib import Path
import json
from PIL import Image, ImageDraw
R=Path(__file__).resolve().parents[1]; NS='annoying_villagers_nclr'; D=R/'data'/NS; A=R/'assets'/NS
def load(p): return json.loads(p.read_text())
def write(p,v): p.parent.mkdir(parents=True,exist_ok=True);p.write_text(json.dumps(v,ensure_ascii=False,indent=2)+'\n')
def id(s): return NS+':'+s
def model(n):
 write(A/'items'/f'{n}.json',{'model':{'type':'minecraft:model','model':id('item/'+n)}})
 write(A/'models/item'/f'{n}.json',{'parent':'minecraft:item/generated','textures':{'layer0':id('item/'+n)}})
def png(n,im):
 p=A/'textures/item'/f'{n}.png';p.parent.mkdir(parents=True,exist_ok=True);im.save(p)
def lang(n,cn,en,entity=False):
 pref=('entity.' if entity else 'item.')+NS+'.'
 for loc,txt in [('zh_cn',cn),('en_us',en)]:
  p=A/'lang'/f'{loc}.json';x=load(p);x[pref+n]=txt;write(p,x)
def creative(n):
 p=D/'horizon/creative_tab/village_combat.json';x=load(p);a=x['items'];
 if id(n) not in a:a.append(id(n))
 write(p,x)
def item(n,doc,cn,en):
 write(D/'horizon/item'/f'{n}.json',doc);model(n);lang(n,cn,en);creative(n)
def recipe(n,pattern,key,count=1):
 write(D/'recipe'/f'{n}.json',{'type':'minecraft:crafting_shaped','pattern':pattern,'key':key,'result':{'id':id(n),'count':count}})
def mix(n,path,palette):
 im=Image.open(path).convert('RGBA')
 def f(p):
  r,g,b,a=p
  if not a:return (0,0,0,0)
  v=(r*3+g*6+b)//10
  t=v/255
  lo,hi=palette
  return (*[round(lo[i]+(hi[i]-lo[i])*t) for i in range(3)],a)
 im.putdata([f(p) for p in im.getdata()]);return im
copper=((60,29,23),(245,178,106));refined=((38,48,66),(224,242,252));gold=((87,52,16),(255,236,132));green=((23,50,28),(145,231,121))
n='copper_alloy_ingot'
item(n,{'template':'minecraft:stick','max_stack_size':64},'铜合金锭','Copper Alloy Ingot')
im=Image.new('RGBA',(32,32));d=ImageDraw.Draw(im);d.polygon([(4,20),(10,9),(23,7),(29,14),(25,23),(10,26)], fill='#60341f');d.polygon([(6,19),(12,10),(23,9),(27,14),(23,19),(10,22)],fill='#e1a369');d.polygon([(11,22),(23,19),(27,14),(24,22),(11,25)],fill='#a96336');d.line([(12,11),(22,10),(25,13)],fill='#ffe0a1',width=2);png(n,im)
recipe(n,['CG','GC'],{'C':'minecraft:copper_ingot','G':'minecraft:gold_ingot'},4)
for n,mat,dam,dur,pal,cn,en in [
 ('copper_alloy_sword',id('copper_alloy_ingot'),5.5,280,copper,'铜合金剑','Copper Alloy Sword'),
 ('refined_gold_sword','minecraft:gold_ingot',6.0,180,gold,'精炼金剑','Refined Gold Sword')]:
 doc=load(D/'horizon/item/scout_sabre.json');c=doc['components'];c['minecraft:max_damage']=dur;c['minecraft:attribute_modifiers'][0]['amount']=dam;c['minecraft:repairable']={'items':mat}
 item(n,doc,cn,en)
 # Draw original 32px silhouette, palette independent of external assets.
 im=Image.new('RGBA',(32,32));d=ImageDraw.Draw(im)
 lo,hi=pal;d.polygon([(6,24),(19,9),(27,4),(26,13),(12,27)],fill=lo);d.polygon([(9,23),(20,11),(25,7),(24,12),(13,24)],fill=hi);d.line([(9,24),(23,10)],fill=(240,231,202),width=1);d.polygon([(4,19),(14,29),(17,26),(7,16)],fill=lo);d.line([(6,20),(14,28)],fill=hi,width=2);d.line([(9,25),(3,30)],fill=(111,69,42),width=3);png(n,im)
 recipe(n,[' M ',' M ',' S '],{'M':mat,'S':'minecraft:stick'}) if n.startswith('copper') else recipe(n,[' G ','IGI',' S '],{'G':'minecraft:gold_ingot','I':'minecraft:iron_ingot','S':'minecraft:stick'})
parts={'helmet':('head',2,165,['MMM','M M']), 'chestplate':('chest',6,240,['M M','MMM','MMM']), 'leggings':('legs',5,225,['MMM','M M','M M']), 'boots':('feet',2,195,['M M','M M'])}
for material,pal,repair,cnmat,enmat in [('copper_alloy',copper,id('copper_alloy_ingot'),'铜合金','Copper Alloy'),('refined_iron',refined,'minecraft:iron_ingot','精炼铁','Refined Iron')]:
 write(A/'equipment'/f'{material}.json',{'layers':{k:[{'texture':id(material)}] for k in ['humanoid','humanoid_leggings']}})
 for k in ['humanoid','humanoid_leggings']:
  path=A/'textures/entity/equipment'/k/f'{material}.png';mix(material,A/'textures/entity/equipment'/k/'classic_golden.png',pal).save(path)
 for part,(slot,armor,dur,pattern) in parts.items():
  if material=='refined_iron' and part=='helmet':continue
  n=f'{material}_{part}';c={'minecraft:equippable':{'slot':slot,'asset_id':id(material)},'minecraft:max_damage':dur+(100 if material=='refined_iron' else 0),'minecraft:repairable':{'items':repair},'minecraft:attribute_modifiers':[{'type':'minecraft:armor','id':f'minecraft:armor.{slot}','amount':armor+(1 if material=='refined_iron' and part!='boots' else 0),'operation':'add_value','slot':slot}]}
  item(n,{'template':'minecraft:iron_'+part,'components':c},cnmat+{'helmet':'头盔','chestplate':'胸甲','leggings':'护腿','boots':'靴子'}[part],enmat+' '+part.title())
  png(n,mix(n,A/'textures/item'/f'emerald_{part}.png',pal))
  if material=='copper_alloy':recipe(n,pattern,{'M':repair})
  else:recipe(n,[' I ',' A ',' I '],{'I':repair,'A':'minecraft:iron_'+part})
# New distinct mobs; their original Java IDs and kits are untouched.
for n,base,cn,en,pal,attrs in [
 ('bedrock_copper_scout','villager_scout','铜甲侦察兵','Copper Scout',copper,{'minecraft:max_health':24}),
 ('bedrock_iron_scout','villager_scout','精铁侦察兵','Refined Iron Scout',refined,{'minecraft:max_health':26}),
 ('bedrock_green_archer','green_villager_knight','绿村骑弓兵','Green Knight Archer',green,{'minecraft:max_health':32,'minecraft:movement_speed':0.32}),
 ('bedrock_axe_golem','iron_golem_warrior','战斧铁傀儡','Axe Iron Golem',refined,{'minecraft:max_health':145,'minecraft:armor':12,'minecraft:armor_toughness':5,'minecraft:movement_speed':0.24})]:
 doc=load(D/'horizon/entity_type'/f'{base}.json');doc['attributes'].update(attrs)
 write(D/'horizon/entity_type'/f'{n}.json',doc);lang(n,cn,en,True)
 egg=n+'_spawn_egg';item(egg,{'template':'minecraft:villager_spawn_egg','components':{'minecraft:entity_data':{'id':id(n)}}},cn+'刷怪蛋',en+' Spawn Egg')
 im=Image.new('RGBA',(32,32));d=ImageDraw.Draw(im);lo,hi=pal;d.ellipse((7,3,25,29),fill=lo);d.ellipse((9,5,23,27),fill=hi);d.ellipse((11,8,15,12),fill=lo);d.ellipse((18,15,22,20),fill=lo);d.ellipse((12,21,16,25),fill=lo);png(egg,im)
# More public Bedrock author-described variants. All values and sprites are
# independent NCLR adaptations, not extracted proprietary Bedrock resources.
more=[
 ('bedrock_enchanted_blue_knight','blue_villager_knight','附魔蓝村骑','Enchanted Blue Knight',((23,47,89),(109,207,255)),{'minecraft:max_health':68,'minecraft:movement_speed':0.35,'minecraft:follow_range':32}),
 ('bedrock_enchanted_golem','iron_golem_warrior','附魔铁傀儡','Enchanted Iron Golem',((28,66,85),(156,231,255)),{'minecraft:max_health':132,'minecraft:movement_speed':0.28,'minecraft:armor':10,'minecraft:armor_toughness':4}),
 ('bedrock_illager_mage','villager_scout','灾厄魔术师','Illager Mage',((54,30,78),(172,102,210)),{'minecraft:max_health':36,'minecraft:movement_speed':0.30,'minecraft:follow_range':32}),
 ('bedrock_illager_igniter','villager_scout','灾厄纵火者','Illager Igniter',((83,37,24),(236,137,62)),{'minecraft:max_health':42,'minecraft:movement_speed':0.31,'minecraft:follow_range':32}),
 ('bedrock_illager_guard','villager_scout','灾厄护航者','Illager Guard',((38,45,56),(157,174,182)),{'minecraft:max_health':55,'minecraft:movement_speed':0.29,'minecraft:armor':3,'minecraft:follow_range':32}),
 ('bedrock_squall_golem','iron_golem_warrior','暴风傀儡','Squall Golem',((42,50,86),(171,193,245)),{'minecraft:max_health':145,'minecraft:movement_speed':0.32,'minecraft:armor':10,'minecraft:armor_toughness':3,'minecraft:knockback_resistance':0.6})
]
for n,base,cn,en,pal,attrs in more:
 doc=load(D/'horizon/entity_type'/f'{base}.json');doc['attributes'].update(attrs)
 write(D/'horizon/entity_type'/f'{n}.json',doc);lang(n,cn,en,True)
 egg=n+'_spawn_egg';item(egg,{'template':'minecraft:villager_spawn_egg','components':{'minecraft:entity_data':{'id':id(n)}}},cn+'刷怪蛋',en+' Spawn Egg')
 im=Image.new('RGBA',(32,32));d=ImageDraw.Draw(im);lo,hi=pal;d.ellipse((7,3,25,29),fill=lo);d.ellipse((9,5,23,27),fill=hi);d.ellipse((11,8,15,12),fill=lo);d.ellipse((18,15,22,20),fill=lo);d.ellipse((12,21,16,25),fill=lo);png(egg,im)
 if 'illager_' not in n:continue
 # 64x64 independently designed illager humanoid texture: head, body,
 # sleeve and boots are drawn on standard Minecraft UV regions.
 im=Image.new('RGBA',(64,64));d=ImageDraw.Draw(im)
 skin=(139,140,151,255);shade=(106,108,119,255);lo=(*lo,255);hi=(*hi,255);dark=(36,34,44,255)
 d.rectangle((0,0,31,15),fill=skin);d.rectangle((8,0,15,7),fill=shade)
 d.rectangle((8,8,15,15),fill=skin);d.line((9,10,14,10),fill=dark,width=1)
 d.point((10,11),fill=(193,231,219,255));d.point((13,11),fill=(193,231,219,255));d.rectangle((11,11,12,13),fill=shade);d.line((10,14,13,14),fill=dark)
 d.rectangle((16,16,39,31),fill=lo);d.rectangle((20,20,27,31),fill=hi);d.line((23,20,23,31),fill=lo,width=2);d.rectangle((20,27,27,28),fill=dark);d.point((24,27),fill=(229,208,122,255))
 for x0,y0,x1,y1 in [(40,16,55,31),(32,48,47,63)]:
  d.rectangle((x0,y0,x1,y1),fill=lo);d.rectangle((x0,y0+5,x1,y0+9),fill=hi);d.rectangle((x0,y1-3,x1,y1),fill=skin)
 for x0,y0,x1,y1 in [(0,16,15,31),(16,48,31,63)]:
  d.rectangle((x0,y0,x1,y1),fill=dark);d.rectangle((x0,y0+3,x1,y0+8),fill=lo)
 # Hood or headband distinct to each role, confined to overlay UV.
 d.rectangle((40,0,47,7),fill=lo);d.rectangle((40,8,47,9),fill=hi);d.rectangle((40,10,40,14),fill=lo);d.rectangle((47,10,47,14),fill=lo)
 im.save(A/'textures/item/npc_skin'/f'{n}.png')
