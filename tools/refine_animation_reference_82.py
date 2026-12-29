#!/usr/bin/env python3
"""Episode 42 Dinnerbone / Entity303 and episode 46 Joe visual corrections.

Official author footage: BV1pJ41147eD (ep42 130,165,185,325,335,680,730s)
and BV1it4y1U7gV (ep46 95,150,155,180,245s). Use existing repo texture UV
materials; no screenshots or external skins/music included. The portrait
icons are crops/composites of the final material. Geometry is defined in Rust.
"""
import io,json,subprocess
from pathlib import Path
from PIL import Image
ROOT=Path(__file__).resolve().parents[1]
A=ROOT/'assets/annoying_villagers_nclr'; TEX=A/'textures'; NS='annoying_villagers_nclr'
BASE='3ea20b1fc780e36a0895666904381aede43f2fa3'
def old(p):
 return Image.open(io.BytesIO(subprocess.check_output(['git','show',BASE+':'+p.relative_to(ROOT).as_posix()],cwd=ROOT))).convert('RGBA')
def skin(n):return TEX/'item/npc_skin'/f'{n}.png'
def pigment(src,box,rgb):
 """Re-tint a genuine source pixel region, preserving its luminance and alpha."""
 tile=src.crop(box); tile.putdata([tuple(max(0,min(255,round(v*(.72+.34*(r*.299+g*.587+b*.114)/255)))) for v in rgb)+(a,) for r,g,b,a in tile.getdata()]);return tile

def pale_skin(tile):
 dst=tile.copy(); dst.putdata([(min(255,r+56),min(255,g+66),min(255,b+65),a) if r>85 and g>40 and r>g+15 and g>b+4 else (r,g,b,a) for r,g,b,a in tile.getdata()]);return dst
fudge=old(skin('animation_mrfudgemonkeyz'))
hood=old(skin('animation_entity_303'))
dinner=Image.new('RGBA',(64,64));
# Creator's human face from the existing UV atlas, with pale skin, purple-blue
# pupils and dark eyebrows. Hair/eye/lip materials are existing source pixels.
dinner.paste(pale_skin(fudge.crop((0,0,32,16))),(0,0))
for x in (9,13): dinner.paste(fudge.crop((10,8,12,9)),(x,11))
dinner.paste(pigment(fudge,(23,25,25,26),(163,23,37)),(11,14))
dinner.paste(fudge.crop((20,20,22,21)),(11,15))
# White formal coat and long sleeves from the original existing white cloth;
# bare hands from the actual human atlas, blue trousers and dark shoes.
for box in [(16,16,40,32),(40,16,56,29),(32,48,48,61)]:dinner.paste(hood.crop(box),box[:2])
for box in [(40,29,56,32),(32,61,48,64)]:dinner.paste(pale_skin(fudge.crop(box)),box[:2])
for u,v in [(0,16),(16,48)]:
 dinner.paste(pigment(fudge,(u,v,u+16,v+13),(39,41,126)),(u,v))
 dinner.paste(pigment(fudge,(u,v+13,u+16,v+16),(30,27,34)),(u,v+13))
# Front of the torso: black collar, turquoise tie, black waistband, three
# original cloth/material color swatches for the creator's chest badge.
dinner.paste(hood.crop((8,8,10,9)),(23,20))
dinner.paste(pigment(fudge,(20,20,22,28),(26,183,173)),(23,21))
dinner.paste(pigment(hood,(20,28,28,30),(23,22,30)),(20,30))
for x,color in [(25,(183,34,41)),(26,(230,192,49)),(27,(65,161,77))]:
 dinner.paste(pigment(fudge,(20,20,21,21),color),(x,22))
dinner.save(skin('animation_dinnerbone'))
# Red glow is the actual thin reference eye strip, also painted into the UV
# so the inventory portrait agrees with the geometry (no giant white eyes).
entity=hood.copy()
for x in (9,13):entity.paste(pigment(fudge,(20,20,22,21),(240,64,37)),(x,12))
entity.save(skin('animation_entity_303'))
# Portraits from final role materials, no hand-drawn eggs or screenshot pixels.
def write(n,icon):
 egg=f'{n}_spawn_egg';icon.save(TEX/'item/spawn_egg'/f'{egg}.png')
 (A/'items'/f'{egg}.json').write_text(json.dumps({'model':{'type':'minecraft:model','model':f'{NS}:item/{egg}'}},indent=2)+'\n',encoding='utf8',newline='\n')
 (A/'models/item'/f'{egg}.json').write_text(json.dumps({'parent':'minecraft:item/generated','textures':{'layer0':f'{NS}:item/spawn_egg/{egg}'}},indent=2)+'\n',encoding='utf8',newline='\n')
def portrait(im):
 icon=Image.new('RGBA',(16,16)); icon.alpha_composite(im.crop((8,8,16,16)).resize((12,12),Image.Resampling.NEAREST),(2,1));icon.alpha_composite(im.crop((20,20,28,23)).resize((12,3),Image.Resampling.NEAREST),(2,13));return icon
icon=portrait(dinner)
# Top hat silhouette from the black cloth texture; rotated face reflects the
# reference character's normal upside-down presentation.
icon.alpha_composite(hood.crop((8,8,16,11)).resize((10,3),Image.Resampling.NEAREST),(3,0))
icon.alpha_composite(hood.crop((8,8,16,9)).resize((14,1),Image.Resampling.NEAREST),(1,3))
write('animation_dinnerbone',icon.transpose(Image.Transpose.ROTATE_180))
icon=portrait(entity)
# Hood sides and top: exact white robe UV, not a recolored spawn egg.
cloth=hood.crop((20,20,28,23));icon.alpha_composite(cloth.resize((14,2),Image.Resampling.NEAREST),(1,0));icon.alpha_composite(cloth.resize((2,12),Image.Resampling.NEAREST),(1,2));icon.alpha_composite(cloth.resize((2,12),Image.Resampling.NEAREST),(13,2));write('animation_entity_303',icon)
fish=old(TEX/'entity/recolored/animation_joe.png');icon=Image.new('RGBA',(16,16))
# Exact front of native large pufferfish atlas (8,8..16,16); repeated UV
# material at the extremities supplies the same spines as the rendered mesh.
icon.alpha_composite(fish.crop((8,8,16,16)).resize((12,12),Image.Resampling.NEAREST),(2,2))
gold=fish.crop((8,1,10,3));cream=fish.crop((17,2,19,4))
for x in (2,7,12):icon.alpha_composite(gold,(x,0));icon.alpha_composite(cream,(x,14))
for y in (4,10):icon.alpha_composite(gold,(0,y));icon.alpha_composite(gold,(14,y))
# Match eye geometry: white material from actual white shirt, small dark pupil.
white=fudge.crop((20,20,23,22));dark=hood.crop((8,8,9,9))
for x,pupil in [(3,4),(10,11)]:icon.alpha_composite(white,(x,4));icon.alpha_composite(dark,(pupil,5))
write('animation_joe',icon)
print('3 matching character portraits; corrected Dinnerbone/Entity303 skin UVs')
