#!/usr/bin/env python3
"""Adapt actual Minecraft 26.3 skin/cloth UVs for the independent character rigs.
No third-party skin downloads or hand-drawn sprites; colour maps and UV transfers
are reproducible from the installed vanilla client and existing project assets.
"""
import argparse, hashlib, io, zipfile
from pathlib import Path
from PIL import Image, ImageOps
R=Path(__file__).resolve().parents[1]; A=R/'assets/annoying_villagers_nclr/textures/item/npc_skin'
def crop(img,rect,size=None):
 i=img.crop(rect)
 return i.resize(size,Image.Resampling.NEAREST) if size else i
def color(img,base):
 # Preserve pixel luminance and alpha of the original material.
 img=img.convert('RGBA')
 img.putdata([(*tuple(max(0,min(255,round(c*(.47+.76*(r*.299+g*.587+b*.114)/128)))) for c in base),a) if a else (r,g,b,a) for r,g,b,a in img.getdata()])
 return img
def recolor_region(img,box,rgb):
 img.paste(color(crop(img,box),rgb),box[:2])
def vanilla(jar,name):
 return Image.open(io.BytesIO(jar.read('assets/minecraft/textures/entity/'+name+'.png'))).convert('RGBA')
def old(name):
 return Image.open(A/(name+'.png')).convert('RGBA').resize((64,64),Image.Resampling.NEAREST)
def humanoid_head(img,src):
 # Native villager head uses 8x10 faces: adapt all four by nearest sampling.
 img.paste(crop(src,(0,0,32,8)),(0,0))
 for u in (0,8,16,24):img.paste(crop(src,(u,8,u+8,18),(8,8)),(u,8))
def new_humanoid(steve,head,cloth,pants,arms,hands):
 im=steve.copy()
 # Remove second-layer source hair/coats on figures with separate geometry.
 im.paste((0,0,0,0),(32,0,64,16))
 for box in [(0,32,16,48),(16,32,40,48),(40,32,56,48),(0,48,16,64),(48,48,64,64)]:
  im.paste((0,0,0,0),box)
 humanoid_head(im,head)
 for box in [(16,16,40,32)]:recolor_region(im,box,cloth)
 for box in [(0,16,16,32),(16,48,32,64)]:recolor_region(im,box,pants)
 for u,v in [(40,16),(32,48)]:
  # The vanilla upper-sleeve pixel pattern runs to the wrist. Existing visible
  # pixels stay opaque; hands retain the character's skin material.
  sample=color(crop(steve,(40,20,56,24)),arms)
  for i in range(2): im.paste(sample,(u,v+4+i*4))
  im.paste(crop(sample,(0,0,16,2)),(u,v+12))
  hand=crop(head,(0,8,8,10),(16,2))
  im.paste(color(hand,hands),(u,v+14))
  recolor_region(im,(u,v,u+16,v+4),arms)
 return im
def mirror_legacy(src):
 im=src.copy()
 # legacy mob textures often leave modern left limbs blank; preserve the
 # actual right-arm/leg patterns and mirror planar faces, not blank space.
 for u,v,x,y in [(0,16,16,48),(40,16,32,48)]:
  if im.crop((x,y,x+16,y+16)).getchannel('A').getbbox():continue
  im.paste(crop(src,(u,v,u+16,v+16)),(x,y))
 return im
def main(jar):
 s=vanilla(jar,'player/wide/steve')
 village=vanilla(jar,'villager/villager')
 evoker=vanilla(jar,'illager/evoker');illager=vanilla(jar,'illager/vindicator')
 # Dark formal coat + gold cuff, simple brown traveling robe, royal blue
 # armour/red tabard are from the on-screen silhouettes, separate meshes below.
 specs={
  'animation_mustard':(village,(13,29,32),(20,25,30),(15,30,32),(177,135,106)),
  'animation_boop':(village,(91,57,32),(78,53,39),(105,68,37),(178,138,111)),
  'animation_villager_king':(village,(172,24,23),(58,92,147),(69,106,160),(171,135,115)),
  'bedrock_illager_mage':(evoker,(70,40,87),(40,31,49),(75,43,96),(128,130,135)),
  'bedrock_illager_igniter':(illager,(123,48,27),(45,38,32),(157,69,28),(128,130,135)),
  'bedrock_illager_guard':(illager,(50,77,109),(45,64,95),(64,91,132),(128,130,135)),
 }
 for key,(h,c,p,a,hand) in specs.items():
  im=new_humanoid(s,h,c,p,a,hand)
  if key=='animation_villager_king':
   # Existing project's blue-eyed villager face is already in 64x64 skin UV.
   im.paste(crop(old('villager_scout'),(0,0,32,16)),(0,0))
  im.save(A/(key+'.png'))
 for key in ('animation_red_zombie','animation_trained_zombie'):
  src=Image.open(R/'assets/annoying_villagers_nclr/textures/entity/recolored'/f'{key}.png').convert('RGBA')
  im=mirror_legacy(src)
  # Red commander keeps a red shirt but has separate dark combat trousers;
  # both zombies retain original zombie face and exposed hands.
  if key=='animation_red_zombie':
   for box in [(0,16,16,32),(16,48,32,64)]:recolor_region(im,box,(43,53,64))
  im.save(A/(key+'.png'))
 # Entity303 is a black figure in a white hood and cloak, not a white-shirted Steve.
 im=new_humanoid(s,village,(199,203,207),(175,180,187),(212,216,220),(14,14,18))
 im.paste(color(crop(s,(0,0,32,16)),(8,8,12)),(0,0))
 im.save(A/'animation_entity_303.png')
 # The classic bald/bearded game creator: head surface sourced from original
 # villager skin-side, use beard geometry for the strong silhouette.
 im=new_humanoid(s,village,(105,68,43),(103,106,109),(133,94,60),(202,162,135))
 side=crop(village,(16,8,24,16))
 for u,v in [(8,0),(16,0),(0,8),(8,8),(16,8),(24,8)]:im.paste(color(side,(205,165,140)),(u,v))
 # Eyes from the stock villager face, eyebrows not hair.
 im.paste(crop(s,(8,9,9,10)),(10,11))
 im.paste(crop(s,(8,9,9,10)),(13,11))
 im.save(A/'animation_notch.png')
 # Creator's pig-shirt avatar (studio promotional reference). Pig motif from
 # the actual vanilla pig face UV; no drawing of a new pig sprite.
 im=s.copy()
 for box in [(16,16,40,32)]:recolor_region(im,box,(220,223,225))
 for u,v in [(40,16),(32,48)]:
  recolor_region(im,(u,v,u+16,v+8),(220,223,225))
 for box in [(0,16,16,32),(16,48,32,64)]:recolor_region(im,box,(65,58,153))
 im.paste(crop(s,(9,10,15,12)),(9,14)) # remove Steve-specific stubble
 im.paste(crop(s,(8,9,10,10)),(11,14))
 pig=vanilla(jar,'pig/pig_temperate')
 im.paste(crop(pig,(8,8,16,16),(6,6)),(21,23))
 im.save(A/'animation_mrfudgemonkeyz.png')
 print('11 character skins rebuilt from native UV/palette sources')
if __name__=='__main__':
 p=argparse.ArgumentParser();p.add_argument('--vanilla-jar',type=Path,required=True);a=p.parse_args()
 assert hashlib.sha1(a.vanilla_jar.read_bytes()).hexdigest()=='e877b6a07acd633fb3bb475002175cec036e7b87'
 with zipfile.ZipFile(a.vanilla_jar) as jar:main(jar)
