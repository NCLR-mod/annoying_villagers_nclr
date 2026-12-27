#!/usr/bin/env python3
"""Verify 68 source-checked native weapon definitions, bonus exclusion and registration parity.
This deliberately does not claim identical gameplay from a registry name check."""
from pathlib import Path
import json,re,math
R=Path(__file__).resolve().parents[1]
D=R/'data/annoying_villagers_nclr/horizon';ns='annoying_villagers_nclr:'
S=json.loads((R/'tools/verified_source_weapon_stats.json').read_text())
I=json.loads((R/'tools/source_registry_ids.json').read_text())
for n,g in S.items():
 d=json.loads((D/'item'/f'{n}.json').read_text());c=d['components'];a={x['type']:x['amount'] for x in c['minecraft:attribute_modifiers'] if x.get('slot')=='mainhand'}
 assert c['minecraft:max_damage']==g['durability'],n
 assert math.isclose(a['minecraft:attack_damage'],g['damage'],abs_tol=1e-5),n
 assert math.isclose(a['minecraft:attack_speed'],g['attack_speed'],abs_tol=1e-5),n
 if g['enchantability']==0:assert c.get('!minecraft:enchantable')=={} and 'minecraft:enchantable' not in c,n
 else:assert c['minecraft:enchantable']['value']==g['enchantability'],n
 if not g['repair']:assert c.get('!minecraft:repairable')=={} and 'minecraft:repairable' not in c,n
 else:
  v=c['minecraft:repairable']['items'];assert (v if isinstance(v,list) else [v])==g['repair'],n
 if g['fire_resistant']:assert c['minecraft:damage_resistant']['types']=='#minecraft:is_fire',n
A=json.loads((R/'tools/verified_source_armor_stats.json').read_text())
for n,g in A.items():
 c=json.loads((D/'item'/f'{n}.json').read_text())['components'];slot={'Helmet':'head','Chestplate':'chest','Leggings':'legs','Boots':'feet'}[g['part']];a={x['type']:x['amount'] for x in c['minecraft:attribute_modifiers'] if x.get('slot')==slot}
 assert c['minecraft:max_damage']==g['durability'],n
 for typ,k in [('minecraft:armor','armor'),('minecraft:armor_toughness','toughness'),('minecraft:knockback_resistance','knockback_resistance')]:assert math.isclose(a[typ],g[k],abs_tol=1e-5),n
 if g['enchantability']==0:assert c.get('!minecraft:enchantable')=={},n
 else:assert c['minecraft:enchantable']['value']==g['enchantability'],n
 if not g['repair']:assert c.get('!minecraft:repairable')=={},n
 else:
  v=c['minecraft:repairable']['items'];assert (v if isinstance(v,list) else [v])==g['repair'],n
print(f'{len(A)} original armor specifications verified')
attack=set();armor=set()
for p in (D/'item').glob('*.json'):
 c=json.loads(p.read_text()).get('components',{});a=c.get('minecraft:attribute_modifiers',[])
 if not isinstance(a,list):continue
 if any(x.get('type')=='minecraft:attack_damage' and x.get('slot')=='mainhand' for x in a):attack.add(ns+p.stem)
 if any(x.get('type')=='minecraft:armor' for x in a):armor.add(ns+p.stem)
code=(R/'src/native_stats.rs').read_text()
for k,expected in [('ATTACK',attack),('ARMOR',armor)]:
 body=code.split(f'pub const {k}:')[1].split('];')[0]
 assert set(re.findall(r'"([^"]+)"',body))==expected,k
print(f'{len(S)} original weapon specifications verified; {len(attack)} explicit native attack and {len(armor)} armor bonus exclusions')
for k,ids in I.items():
 local={p.stem for p in (D/k).glob('*.json')};missing=sorted(set(ids)-local)
 print(f'{k}: {len(set(ids)&local)}/{len(ids)} direct source identifiers; {len(local)} local')
 if missing: print('  Non-identical IDs:',', '.join(missing))
 if k in ('item','mob_effect'):assert not missing
