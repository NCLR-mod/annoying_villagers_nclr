#!/usr/bin/env python3
"""Regenerate encounter data; use native_creature_visuals.py for textures."""
from pathlib import Path
import json
from native_item_visuals import apply_visual
R=Path(__file__).resolve().parents[1]; NS='annoying_villagers_nclr'; D=R/'data'/NS/'horizon'; A=R/'assets'/NS
def load(p):return json.loads(p.read_text())
def save(p,v):p.parent.mkdir(parents=True,exist_ok=True);p.write_text(json.dumps(v,ensure_ascii=False,indent=2)+'\n')
def name(i):return NS+':'+i
def texture(i,img):
 p=A/'textures/item'/f'{i}.png';p.parent.mkdir(parents=True,exist_ok=True);img.save(p)
# Role, Chinese name, English name, HP, speed, armor, dark/accent/skin
roles=[
 ('animation_mustard','芥末','Mustard',120,.32,6,'#243b79','#4c7ebd','#c69970'),
 ('animation_mustard_golem','芥末的改良铁傀儡','Mustard’s Construct',200,.29,12,'#5b6771','#a0e3ef','#bbb9a4'),
 ('animation_mustard_hotdog','热狗·烈焰傀儡','Hot Dog · Flame Golem',165,.32,9,'#822f1a','#ed6d37','#c2a380'),
 ('animation_mustard_blueberry','蓝莓·蓝色附魔傀儡','Blueberry · Enchanted Golem',150,.34,8,'#254987','#5bb9ee','#a9c9dd'),
 ('animation_mustard_doug','道格·黑曜石护卫傀儡','Doug · Obsidian Guard',235,.25,16,'#39304c','#8d75bd','#9386a7'),
 ('animation_mustard_netherite','芥末·下界合金傀儡','Mustard · Netherite Golem',260,.24,18,'#302a32','#b4a2a9','#75616e'),
 ('animation_joe','河豚乔','Joe the Pufferfish',220,.31,4,'#98732a','#e4b935','#eee4b4'),
 ('animation_notch','Notch（创世神）','Notch (Creator)',320,.32,8,'#503929','#a07c4c','#d9b48b'),
 ('animation_red_zombie','红衣僵尸','Red Shirt Zombie',90,.34,5,'#761b25','#ce394a','#729b47'),
 ('animation_trained_zombie','训练僵尸','Trained Zombie',32,.31,2,'#315340','#688b4a','#73954d'),
 ('animation_boop','Boop（村民王子）','Boop (Villager Prince)',64,.34,3,'#573473','#9b65b7','#c99b79'),
 ('animation_dinnerbone','Dinnerbone（创世神）','Dinnerbone (Creator)',160,.30,4,'#2b344d','#5087ad','#d7b198'),
 ('animation_villager_king','村民国王','Villager King',140,.28,8,'#842e37','#ddb652','#c89873'),
 ('animation_entity_303','实体303','Entity 303',250,.34,7,'#e0dfe4','#f2f0f4','#292b33'),
 ('animation_mrfudgemonkeyz','作者 MrFudgeMonkeyz','MrFudgeMonkeyz',80,.35,3,'#65412a','#ab7546','#e2ba84'),
 ('animation_grave','格雷夫','Grave',100,.35,6,'#343648','#b64453','#b18d71'),
]
tab=load(D/'creative_tab/village_combat.json')
langs={loc:load(A/'lang'/f'{loc}.json') for loc in ['zh_cn','en_us']}
for i,cn,en,hp,speed,armor,dark,accent,skin in roles:
 # Use supported non-infectious humanoid base, custom movement and renderers; never emulate
 # unsupported pufferfish or iron golem engine class by asserting a fake template.
 base='iron_golem_warrior' if i.startswith('animation_mustard_') else 'villager_scout'
 doc=load(D/'entity_type'/f'{base}.json')
 doc['attributes'].update({'minecraft:max_health':hp,'minecraft:movement_speed':speed,'minecraft:armor':armor,'minecraft:follow_range':40,'minecraft:knockback_resistance':.7 if hp>=140 else .2})
 if i=='animation_joe':doc.update(width=.8,height=.8,shadow_radius=.38)
 save(D/'entity_type'/f'{i}.json',doc)
 e=i+'_spawn_egg'
 save(D/'item'/f'{e}.json',{'template':'minecraft:villager_spawn_egg','components':{'minecraft:entity_data':{'id':name(i)}}})
 apply_visual(e)
 if name(e) not in tab['items']:tab['items'].append(name(e))
 for loc,word in [('zh_cn',cn),('en_us',en)]:
  langs[loc]['entity.'+NS+'.'+i]=word
  langs[loc]['item.'+NS+'.'+e]=word+('刷怪蛋' if loc=='zh_cn' else ' Spawn Egg')
for loc,v in langs.items():save(A/'lang'/f'{loc}.json',v)
save(D/'creative_tab/village_combat.json',tab)
print("Run native_creature_visuals.py with the installed 26.3 client archive to restore stock textures/models.")
