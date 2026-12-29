#!/usr/bin/env python3
"""Visual reference correction from MrFudgeMonkeyz's animation (official Bilibili repost).
Source frames: BV1Ab411s7nj p6 5/14/20s (royal crown and blue robe), p9 31/84/95s
(king), p7 104/150s and p11 153/160/173s (red-shirt zombie), p21 5/15/69s
(purple-robed Boop, pig-shirt creator), p30 41/54/97/597/713/726s (dark-robed
Mustard, metallic golems, bald/bearded Notch). The source mod has no actual
models for these added animation roles. Adapt existing authorized native UVs;
no screenshot pixels, downloaded skins or hand-drawn egg images are embedded.
Run from repo; read exact preview.80 texture baseline for reproducibility.
"""
import io,json,subprocess
from pathlib import Path
from PIL import Image
ROOT=Path(__file__).resolve().parents[1]; A=ROOT/'assets/annoying_villagers_nclr'; TEX=A/'textures'; NS='annoying_villagers_nclr'
BASE='ca157e419d7b1951d1e35f54790e8bcc69100bc3'
def prior(path):
 return Image.open(io.BytesIO(subprocess.check_output(['git','show',BASE+':'+path.relative_to(ROOT).as_posix()],cwd=ROOT))).convert('RGBA')
def recolor(im,box,rgb):
 tex=im.crop(box); tex.putdata([tuple(min(255,round(c*(.65+.45*(r*.299+g*.587+b*.114)/255))) for c in rgb)+(a,) if a else (r,g,b,a) for r,g,b,a in tex.getdata()]);im.paste(tex,box[:2]);return im
def skin(name):return TEX/'item/npc_skin'/f'{name}.png'
def golem(name):return TEX/'entity/recolored'/f'{name}.png'
# Boop's robe is purple in episode 21, not brown. Recolor genuine cloth UVs
# (head, hands and nose materials stay original).
boop=prior(skin('animation_boop'))
for box,rgb in [((16,16,40,32),(82,43,105)),((0,16,16,32),(66,36,86)),((16,48,32,64),(66,36,86)),((40,16,56,30),(87,47,111)),((32,48,48,62),(87,47,111))]:recolor(boop,box,rgb)
boop.save(skin('animation_boop'))
# Red-shirt zombie's purple trousers and yellow boot cuffs in episodes 7/11.
red=prior(skin('animation_red_zombie'))
for u,v in [(0,16),(16,48)]:
 recolor(red,(u,v,u+16,v+16),(62,39,121));recolor(red,(u,v+12,u+16,v+16),(204,167,24))
red.save(skin('animation_red_zombie'))
# Bright metal shades are retained from the native vanilla iron-golem model.
# Use native UV pixels, not a whole alternate incompatible Java rig atlas.
for name,rgb in [('animation_mustard_golem',(196,207,218)),('animation_mustard_hotdog',(192,82,76)),('animation_mustard_blueberry',(135,184,239))]:
 im=prior(golem('iron_golem_warrior'));recolor(im,(0,0,128,128),rgb);im.save(golem(name))
# Spawn items in the original mod are head portraits. Compose their own
# final native-skinned head and robe/metal/crest material, not a drawn egg.
# Only the characters with inspected visual references are changed here.
roles=['animation_mustard','animation_boop','animation_villager_king','animation_notch','animation_mrfudgemonkeyz','animation_red_zombie','animation_mustard_golem','animation_mustard_hotdog','animation_mustard_blueberry']
cloth_colors={'animation_mustard','animation_boop','animation_villager_king'}
for name in roles:
 native=name.startswith('animation_mustard_')
 im=Image.open(golem(name) if native else skin(name)).convert('RGBA')
 icon=Image.new('RGBA',(16,16),(0,0,0,0));
 face=im.crop((8,8,16,18 if native else 16)).resize((12,12),Image.Resampling.NEAREST)
 icon.alpha_composite(face,(2,2))
 if not native:
  # Add two rows of the actual shirt front; a model portrait rather than a recolored vanilla egg.
  c=im.crop((20,20,28,23)).resize((12,3),Image.Resampling.NEAREST);icon.alpha_composite(c,(2,13))
 if name=='animation_notch':
  # The beard is separately posed geometry in the game: sample the same
  # dark cloth texture and existing white shirt pixels for the portrait.
  beard=Image.open(skin('animation_mustard')).convert('RGBA').crop((20,20,28,24)).resize((9,5),Image.Resampling.NEAREST);icon.alpha_composite(beard,(4,9))
  mouth=Image.open(skin('animation_mrfudgemonkeyz')).convert('RGBA').crop((20,20,24,21));icon.alpha_composite(mouth,(6,10))
 if name in cloth_colors:
  n=Image.open(TEX/'entity/recolored'/f'{name}.png').convert('RGBA').crop((26,2,28,6)).resize((3,5),Image.Resampling.NEAREST)
  icon.alpha_composite(n,(7,8))
 if name=='animation_villager_king':
  # Crop real gold/emerald armor UV material to identify the animation's crown.
  gold=Image.open(TEX/'entity/equipment/humanoid/classic_golden.png').convert('RGBA').crop((8,8,16,11)).resize((12,3),Image.Resampling.NEAREST);icon.alpha_composite(gold,(2,0))
  emerald=Image.open(TEX/'entity/equipment/humanoid/emerald.png').convert('RGBA').crop((8,8,10,10));icon.alpha_composite(emerald,(7,1))
 egg=f'{name}_spawn_egg';icon.save(TEX/'item/spawn_egg'/f'{egg}.png')
 (A/'items'/f'{egg}.json').write_text(json.dumps({'model':{'type':'minecraft:model','model':f'{NS}:item/{egg}'}},indent=2)+'\n',encoding='utf8',newline='\n')
 (A/'models/item'/f'{egg}.json').write_text(json.dumps({'parent':'minecraft:item/generated','textures':{'layer0':f'{NS}:item/spawn_egg/{egg}'}},indent=2)+'\n',encoding='utf8',newline='\n')
print('Reference-matched costume/material corrections and',len(roles),'distinct portraits from actual UV textures.')
