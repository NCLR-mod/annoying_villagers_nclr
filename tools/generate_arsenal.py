"""Generate verified source item stats/recipes, using original/vanilla visuals.
Existing user artwork is not overwritten.
"""
import json, pathlib
ROOT=pathlib.Path(__file__).resolve().parents[1]
NS="annoying_villagers_nclr:"
DATA=ROOT/"data/annoying_villagers_nclr"
AS=ROOT/"assets/annoying_villagers_nclr"
SPEC=json.loads((ROOT/"tools/arsenal_source_specs.json").read_text())["specs"]
def dump(p,d):p.parent.mkdir(parents=True,exist_ok=True);p.write_text(json.dumps(d,indent=2,ensure_ascii=False)+"\n")
def norm(pattern,key):
    grid=[[key[c] if c!=" " else None for c in r] for r in pattern]
    while grid and not any(grid[0]):grid.pop(0)
    while grid and not any(grid[-1]):grid.pop()
    while grid and not any(r[0] for r in grid):grid=[r[1:] for r in grid]
    while grid and not any(r[-1] for r in grid):grid=[r[:-1] for r in grid]
    return tuple(tuple(r) for r in grid)
def sig(recipe):
    if recipe.get("type")!="minecraft:crafting_shaped":return None
    try:
        key={k:(v if isinstance(v,str) else v.get("item",v.get("tag"))) for k,v in recipe["key"].items()}
        if not all(isinstance(v,str) for v in key.values()):return None
        grid=norm(recipe["pattern"],key)
        return min(str(grid),str(tuple(tuple(reversed(r)) for r in grid)))
    except (KeyError,TypeError):return None
# Native or previously authorized models only, never independent sprites.
from native_item_visuals import apply_visual
if "--sprites-only" in __import__("sys").argv:
    for name in SPEC: apply_visual(name)
    print("Updated only original/vanilla model references")
    raise SystemExit(0)
langs={k:json.loads((AS/"lang"/(k+".json")).read_text()) for k in ("zh_cn","en_us")}
tab=json.loads((DATA/"horizon/creative_tab/village_combat.json").read_text())
existing={sig(json.loads(p.read_text())):p.stem for p in (DATA/"recipe").glob("*.json")}
written=0;recipe_count=0
for name,s in SPEC.items():
    p=DATA/"horizon/item"/(name+".json")
    if p.exists():raise RuntimeError(f"Refusing to replace existing item {name}")
    is_weapon="damage" in s
    if is_weapon:
        template="minecraft:golden_sword" if name.startswith(("golden_","hooked_golden")) else "minecraft:iron_sword" if name.startswith(("iron_","hooked_iron")) or name=="knife" else "minecraft:diamond_sword"
        comp={"minecraft:max_damage":s["durability"],"minecraft:enchantable":{"value":s["enchantability"]},"minecraft:attribute_modifiers":[{"type":"minecraft:attack_damage","id":"minecraft:base_attack_damage","amount":s["damage"],"operation":"add_value","slot":"mainhand"},{"type":"minecraft:attack_speed","id":"minecraft:base_attack_speed","amount":s["attack_speed"],"operation":"add_value","slot":"mainhand"}]}
        if s["repair"]:comp["minecraft:repairable"]={"items":s["repair"][0] if len(s["repair"])==1 else s["repair"]}
        else:comp["!minecraft:repairable"]={}
        d={"template":template,"max_stack_size":1,"components":comp}
    elif s.get("shield"):
        d={"template":"minecraft:shield","max_stack_size":1,"components":{"minecraft:max_damage":s["durability"]}}
    else:
        comp={}
        if s.get("fire_resistant"):comp["minecraft:damage_resistant"]={"types":"#minecraft:is_fire"}
        d={"template":"minecraft:stick","max_stack_size":s["max_stack"],"rarity":s["rarity"]}
        if comp:d["components"]=comp
    dump(p,d)
    apply_visual(name)
    langs["zh_cn"]["item."+NS.replace(":",".")+name]=s["zh"]
    langs["en_us"]["item."+NS.replace(":",".")+name]=s["en"]
    tab["items"].append(NS+name);written+=1
    recipe=s.get("recipe")
    if recipe:
        key={k:v["item"].replace("annoyingvillagers:",NS) for k,v in recipe["key"].items()}
        pattern=[r for r in recipe["pattern"] if r.strip()]
        d={"type":recipe["type"],"pattern":pattern,"key":key,"result":{"id":NS+name,"count":recipe["result"].get("count",1)}}
        # Upstream has identical knife and sabre recipes. Make the sabre
        # distinct with an additional flint guard, so both are obtainable.
        signature=sig(d)
        if signature in existing:
            if name=="diamond_sabre":d["pattern"]=["FD "," P "];d["key"]["F"]="minecraft:flint"
            else:
                print("recipe collision",name,existing[signature]);continue
        new=sig(d)
        if new in existing:raise RuntimeError((name,existing[new]))
        existing[new]=name;dump(DATA/"recipe"/(name+".json"),d);recipe_count+=1
for k,v in langs.items():dump(AS/"lang"/(k+".json"),v)
dump(DATA/"horizon/creative_tab/village_combat.json",tab)
print(f"Generated {written} source-stat items, {recipe_count} recipes and original pixel sprites")
