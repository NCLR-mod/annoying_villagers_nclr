#!/usr/bin/env python3
"""Original animation ep20 / ep24 visual corrections, using existing repo UVs.
BV1Ab411s7nj p20 (31,135,362,368,373,409,415,420s) shows Grave's
black hair, tan face, diamond chest armour and black trousers. Episode 24
(347,357,362,392,398,416,421,447s) shows ordinary zombie soldiers wearing
turquoise shirts and dark blue trousers. No screenshot pixels or third-party
skins/audio are copied. The two remaining golem spawn items use portraits from
their existing native iron-golem atlases; no claim of new canonical golem colours.
"""
import io,json,subprocess
from pathlib import Path
from PIL import Image
ROOT=Path(__file__).resolve().parents[1]
A=ROOT/'assets/annoying_villagers_nclr'; TEX=A/'textures'; NS='annoying_villagers_nclr'
BASE='7f4b9f1d95366db375cf138d22bc2a9dc46671f9'
N=Image.Resampling.NEAREST
def old(p):
 return Image.open(io.BytesIO(subprocess.check_output(['git','show',BASE+':'+p.relative_to(ROOT).as_posix()],cwd=ROOT))).convert('RGBA')
def skin(n):return TEX/'item/npc_skin'/f'{n}.png'
def golem(n):return TEX/'entity/recolored'/f'{n}.png'
def tint(im,box,rgb):
 tex=im.crop(box); tex.putdata([tuple(min(255,round(v*(.72+.38*(r*.299+g*.587+b*.114)/255))) for v in rgb)+(a,) if a else (r,g,b,a) for r,g,b,a in tex.getdata()]);im.paste(tex,box[:2])
def tan(im):
 out=im.copy();out.putdata([(round(r*.76),round(g*.76),round(b*.75),a) if a and r>100 and r>g+15 and g>b+6 else (r,g,b,a) for r,g,b,a in im.getdata()]);return out
# Existing black-haired vanilla-format skin, with the original Grave's clothing
# regions and pixel patterns rather than a new hand-drawn character sheet.
grave=old(skin('animation_grave'))
head=old(skin('chris')).resize((64,64),N).crop((0,0,32,16))
grave.paste(tan(head),(0,0));grave.paste((0,0,0,0),(32,0,64,16))
tint(grave,(16,16,40,32),(45,51,49))
for u,v in [(0,16),(16,48)]:
 tint(grave,(u,v,u+16,v+16),(37,38,40))
for u,v in [(40,16),(32,48)]:
 tint(grave,(u,v,u+16,v+7),(43,46,45))
 # Real face skin is used as the bare upper arm material; lower gloves retain
 # the original dark cloth UV. No armour is baked into the skin.
 arm=tan(head.crop((9,13,15,16))).resize((16,5),N)
 grave.paste(arm,(u,v+7))
 tint(grave,(u,v+12,u+16,v+16),(43,45,47))
# Clear stale jacket/trouser overlays so the former maroon colour cannot leak.
for box in [(0,32,16,48),(16,32,40,48),(40,32,56,48),(0,48,16,64),(48,48,64,64)]:
 grave.paste((0,0,0,0),box)
grave.save(skin('animation_grave'))
zombie=old(skin('animation_trained_zombie'))
tint(zombie,(16,16,40,32),(31,159,157))
for u,v in [(40,16),(32,48)]:tint(zombie,(u,v,u+16,v+7),(29,153,153))
for u,v in [(0,16),(16,48)]:
 tint(zombie,(u,v,u+16,v+12),(63,55,145))
 tint(zombie,(u,v+12,u+16,v+16),(64,63,72))
zombie.save(skin('animation_trained_zombie'))
# Keep the corresponding native mob atlas material consistent, even though
# the humanoid renderer uses the 64x64 item/npc_skin sheet.
stock=old(golem('animation_trained_zombie'))
if stock.size==(64,64):
 tint(stock,(16,16,40,32),(31,159,157))
 for u,v in [(40,16),(32,48)]:tint(stock,(u,v,u+16,v+7),(29,153,153))
 for u,v in [(0,16),(16,48)]:
  tint(stock,(u,v,u+16,v+12),(63,55,145));tint(stock,(u,v+12,u+16,v+16),(64,63,72))
 stock.save(golem('animation_trained_zombie'))
def write(n,icon):
 egg=f'{n}_spawn_egg';icon.save(TEX/'item/spawn_egg'/f'{egg}.png')
 for p,j in [(A/'items'/f'{egg}.json',{'model':{'type':'minecraft:model','model':f'{NS}:item/{egg}'}}),(A/'models/item'/f'{egg}.json',{'parent':'minecraft:item/generated','textures':{'layer0':f'{NS}:item/spawn_egg/{egg}'}})]:
  p.write_text(json.dumps(j,indent=2)+'\n',encoding='utf8',newline='\n')
def human_portrait(im,body):
 icon=Image.new('RGBA',(16,16))
 icon.alpha_composite(im.crop((8,8,16,16)).resize((12,12),N),(2,1))
 icon.alpha_composite(body.resize((12,3),N),(2,13));return icon
diamond=old(TEX/'entity/equipment/humanoid/unlight_diamond.png').resize((64,32),N)
write('animation_grave',human_portrait(grave,diamond.crop((20,22,28,25))))
write('animation_trained_zombie',human_portrait(zombie,zombie.crop((20,20,28,23))))
for n in ['animation_mustard_doug','animation_mustard_netherite']:
 im=old(golem(n));icon=Image.new('RGBA',(16,16))
 icon.alpha_composite(im.crop((8,8,16,18)).resize((12,12),N),(2,1))
 # Genuine native torso pixels provide visual differentiation, not vanilla
 # shulker/iron-golem egg artwork.
 icon.alpha_composite(im.crop((26,38,44,43)).resize((12,3),N),(2,13))
 write(n,icon)
# All role texture body parts need visible opaque base UVs.
for im in [grave,zombie]:
 for box in [(8,8,16,16),(20,20,28,32),(44,20,48,32),(36,52,40,64),(4,20,8,32),(20,52,24,64)]:
  assert im.crop(box).getchannel('A').getextrema()==(255,255),box
print('2 original-reference character skins and 4 model-derived spawn portraits')

