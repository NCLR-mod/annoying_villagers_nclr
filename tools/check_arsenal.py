"""Verify every checked-in source-stat item and its registered assets."""
import pathlib,json
ROOT=pathlib.Path(__file__).resolve().parents[1]
S=json.loads((ROOT/"tools/arsenal_source_specs.json").read_text())["specs"]
A=ROOT/"assets/annoying_villagers_nclr"; D=ROOT/"data/annoying_villagers_nclr"
for name,s in S.items():
    d=json.loads((D/"horizon/item"/(name+".json")).read_text())
    c=d.get("components",{})
    if "damage" in s:
        assert c["minecraft:max_damage"]==s["durability"],name
        assert c["minecraft:enchantable"]["value"]==s["enchantability"],name
        assert c["minecraft:attribute_modifiers"][0]["amount"]==s["damage"],name
        assert c["minecraft:attribute_modifiers"][1]["amount"]==s["attack_speed"],name
    assert (A/"textures/item/arsenal"/(name+".png")).is_file(),name
    assert (A/"models/item"/(name+".json")).is_file(),name
    if s.get("recipe"):
        r=json.loads((D/"recipe"/(name+".json")).read_text())
        assert r["result"]["id"]=="annoying_villagers_nclr:"+name
print(f"{len(S)} source-stat weapons/materials and {sum(bool(s.get('recipe')) for s in S.values())} recipes verified")
