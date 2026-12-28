#!/usr/bin/env python3
"""Verify actual role skins, material references and Joe's fully opaque body UVs."""
import argparse, hashlib, re, zipfile
from pathlib import Path
from PIL import Image
R=Path(__file__).resolve().parents[1];A=R/'assets/annoying_villagers_nclr'
P=argparse.ArgumentParser();P.add_argument('--vanilla-jar',type=Path,required=True);args=P.parse_args()
assert hashlib.sha1(args.vanilla_jar.read_bytes()).hexdigest()=='e877b6a07acd633fb3bb475002175cec036e7b87'
role_ids='animation_mustard animation_boop animation_villager_king animation_red_zombie animation_trained_zombie bedrock_illager_mage bedrock_illager_igniter bedrock_illager_guard animation_entity_303 animation_notch animation_mrfudgemonkeyz'.split()
src=(R/'src/render.rs').read_text()
for name in role_ids:
 assert f'("{name}","{name}",None,false)' in src, name
 im=Image.open(A/'textures/item/npc_skin'/f'{name}.png').convert('RGBA')
 assert im.size==(64,64)
 for box in [(8,8,16,16),(20,20,28,32),(44,20,48,32),(36,52,40,64),(4,20,8,32),(20,52,24,64)]:
  assert im.crop(box).getchannel('A').getextrema()==(255,255),(name,box)
roles=(R/'src/character_visuals.rs').read_text()
with zipfile.ZipFile(args.vanilla_jar) as jar:
 names=set(jar.namelist())
 for tex in set(re.findall(r'"(block/[a-z0-9_]+)"',roles)):
  assert 'assets/minecraft/textures/'+tex+'.png' in names,tex
for tex in set(re.findall(r'"annoying_villagers_nclr:((?:entity|item)/[a-z0-9_/]+)"',roles)):
 assert (A/'textures'/f'{tex}.png').is_file(),tex
joe=Image.open(A/'textures/entity/recolored/animation_joe.png').convert('RGBA')
assert joe.size==(32,32)
for b in [(0,8,8,16),(8,0,16,8),(16,8,24,16),(8,8,16,16),(24,8,32,16)]:
 assert joe.crop(b).getchannel('A').getextrema()==(255,255),b
assert 'event.renderers.register(super::animation_cast::JOE' in src
# All nine requested iron golem-style creatures retain the native geometry.
import json
for name in 'iron_golem_warrior bedrock_axe_golem bedrock_enchanted_golem bedrock_squall_golem animation_mustard_golem animation_mustard_hotdog animation_mustard_blueberry animation_mustard_doug animation_mustard_netherite'.split():
 j=json.loads((R/'data/annoying_villagers_nclr/horizon/entity_type'/f'{name}.json').read_text())
 assert (j['template'],j['model'])==('minecraft:iron_golem','minecraft:iron_golem#main')
print('11 complete humanoid skin UVs; custom character material references and solid Joe UVs; 9 native iron golem models unchanged')
