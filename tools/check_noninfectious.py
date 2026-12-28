#!/usr/bin/env python3
"""Regression checks for preview.50's entity template and original 3D hats."""
import json
import re
from pathlib import Path
R=Path(__file__).resolve().parents[1]
NS='annoying_villagers_nclr'
D=R/'data'/NS/'horizon/entity_type'
A=R/'assets'/NS
rows={p.stem:json.loads(p.read_text()) for p in D.glob('*.json')}
kinds=set(re.findall(r'"'+NS+r':([a-z0-9_]+)",', (R/'src/noninfectious.rs').read_text().split('pub fn migrated')[0]))
assert len(kinds)==31 and kinds=={k for k,v in rows.items() if v['template']=='minecraft:wandering_trader'}
assert not any(v['template']=='minecraft:villager' for v in rows.values())
for k in ('animation_mustard','animation_boop','animation_villager_king'):
 assert rows[k]['model']=='minecraft:villager#main'
assert rows['animation_joe']['model']=='minecraft:pufferfish_big#main'
for name in ('villager_scout','red_villager_knight','blue_villager_knight','green_villager_knight','purple_villager_knight'):
 parent='villager_scout_helmet_fix' if name=='villager_scout' else 'villager_knight_helmet_fix'
 for suffix in ('_helmet','_helmet_fix'):
  spec=json.loads((A/'models/item'/f'{name}{suffix}.json').read_text())
  assert spec['parent']==f'{NS}:custom/{parent}'
  tex=spec['textures']['0'].split(':')[1]
  assert (A/'textures'/f'{tex}.png').is_file()
 model=json.loads((A/'models/custom'/f'{parent}.json').read_text())
 assert len(model['elements'])>20
 assert model['display']['head']['scale'][0]==1.6
print('31 non-infectious templates; native stock models retained; 10 original guard helmet model references valid')
