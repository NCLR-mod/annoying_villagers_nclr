"""Generate verified original-item stats/recipes with independent 32px pixel art.
The source reference data records upstream public Java classes; no source textures
or models are imported. Existing user assets are not overwritten by default.
"""
import json, pathlib, math, hashlib
from PIL import Image, ImageDraw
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
# Independent pixel silhouettes and color ramp: no original upstream artwork.
def art(name,style):
    img=Image.new("RGBA",(32,32));d=ImageDraw.Draw(img)
    colors={"diamond":("#16394c","#1c8fa0","#48d8d4","#c4fff1"),"golden":("#533517","#ba7628","#e9bf49","#fff2a3"),"iron":("#333c47","#828d9d","#bac7d0","#f1f8fa"),"ruby":("#40122c","#9c254b","#ed506d","#ffb9b8"),"jade":("#143c29","#219754","#54d997","#d5ffb6"),"red":("#482345","#aa335b","#f76676","#ffe0c0"),"warden":("#152d32","#1c5662","#329e9c","#a3e3ce"),"shadow":("#211832","#533c73","#9160bc","#c2aaf2"),"elite":("#211832","#47354e","#705677","#b59cb6"),"jessica":("#211832","#563862","#a767c7","#eed6fb")}
    group=next((k for k in colors if name.startswith(k)),None)
    if name.startswith("hooked_"):group=name.split("_")[1]
    if name=="knife":group="iron"
    if name.startswith("double_") or name.startswith("twin_"):group="diamond"
    dark,mid,light,hi=colors.get(group,colors["diamond"])
    def poly(pts,col):d.polygon(pts,fill=col,outline=dark)
    def line(pts,col,w=1):d.line(pts,fill=col,width=w)
    def grip(a=(5,27),b=(13,19)):
        line([a,b],dark,5);line([a,b],"#76513a",3);line([(a[0]+1,a[1]),(b[0]+1,b[1])],"#b38b56",1)
        line([(a[0]-1,a[1]-1),(a[0]+2,a[1]+2)],mid,2)
    def blade(a=(11,20),tip=(28,3),wide=3):
        x,y=a;u,v=tip
        poly([(x-wide,y-2),(u-wide,v),(u+2,v-2),(u+2,v+4),(x+2,y+wide)],mid)
        poly([(x-1,y-1),(u,v),(x+1,y+2)],light);line([(x-2,y-2),(u,v)],hi)
    if name.startswith("elite_obsidian") or name.startswith("shadow_obsidian"):
        if "long" in name or "straight" in name:poly([(6,26),(5,18),(21,2),(27,6),(14,28)],mid);line([(7,21),(22,5)],light,2)
        elif "big" in name:poly([(1,10),(16,1),(30,9),(31,22),(18,31),(3,26)],mid);poly([(5,11),(16,4),(27,11),(16,19)],light);line([(2,12),(18,21),(18,30)],dark,2)
        elif "body" in name:poly([(3,12),(11,4),(21,4),(29,12),(25,26),(8,26)],mid);poly([(11,12),(17,9),(24,14),(20,22),(11,22)],light)
        elif "burst" in name:poly([(3,17),(9,12),(4,5),(14,10),(18,2),(22,12),(29,9),(25,18),(30,23),(19,21),(13,29),(11,21)],mid);line([(12,17),(19,14),(21,19)],hi,2)
        else:poly([(4,12),(15,4),(27,10),(29,20),(19,28),(7,24)],mid);poly([(8,13),(15,7),(23,12),(16,19)],light);line([(5,14),(16,20),(16,26)],dark,2)
    elif name.endswith("ability"):
        poly([(16,2),(27,9),(28,22),(16,29),(4,22),(4,9)],mid);poly([(16,7),(23,13),(23,19),(16,25),(9,19),(9,13)],light);d.ellipse((12,12,20,20),fill=hi,outline=dark)
    elif style=="SHIELD":
        poly([(4,4),(16,1),(28,4),(26,21),(16,30),(6,21)],dark);poly([(7,6),(16,4),(25,6),(23,20),(16,26),(9,20)],mid);poly([(16,7),(23,15),(16,22),(9,15)],light);line([(16,8),(16,21)],hi)
    elif "armblade" in name:
        poly([(2,23),(7,15),(15,18),(18,26),(10,30),(4,29)],mid);poly([(10,19),(20,9),(28,2),(31,4),(27,12),(17,25)],light);line([(12,19),(28,3)],hi,2);line([(4,23),(12,26)],hi,2)
    elif "claw" in name:
        poly([(4,24),(9,15),(18,17),(24,25),(17,29),(7,29)],mid);line([(7,25),(19,25)],hi,2)
        for off in (0,5,10):
            poly([(10+off,18),(14+off,8),(17+off,3),(20+off,5),(17+off,14),(13+off,21)],light);line([(13+off,17),(18+off,5)],hi)
    elif "axe" in name or "halberd" in name or "cleaver" in name:
        grip((4,28),(23,9));line([(6,26),(27,5)],mid,2)
        poly([(13,10),(18,3),(28,2),(30,10),(25,16),(17,15)],mid)
        poly([(18,4),(27,3),(29,9),(24,12),(19,11)],light);line([(18,4),(27,3),(29,9)],hi,1)
        if "great" in name or "battle" in name:poly([(11,10),(3,7),(4,16),(13,20),(18,15)],light)
        if "halberd" in name:poly([(26,8),(30,1),(30,7),(28,13)],light)
    elif "mace" in name:
        grip((5,27),(22,10));poly([(17,3),(24,1),(30,8),(29,15),(22,20),(14,14),(12,7)],mid);poly([(18,5),(24,3),(27,8),(23,13),(15,10)],light);line([(16,6),(24,3),(28,8)],hi,2)
    elif "moon_blade" in name:
        grip((7,27),(17,17));poly([(11,13),(12,5),(21,2),(28,5),(30,11),(25,19),(18,19),(23,14),(24,10),(20,7),(17,9),(17,17)],mid);line([(13,6),(21,3),(28,6)],hi,2);line([(18,18),(24,14)],light,2)
    elif "sickle" in name:
        grip((5,27),(18,14));poly([(12,12),(12,6),(19,2),(26,3),(30,8),(29,13),(25,17),(22,12),(25,9),(21,7),(17,9),(18,16)],mid);line([(13,6),(19,3),(26,4),(29,8)],hi,2);line([(12,13),(17,15)],light,2)
    elif "glaive" in name or "spear" in name:
        grip((4,28),(25,7));line([(7,25),(25,7)],light,2);poly([(18,9),(24,2),(30,1),(29,8),(22,13)],mid);line([(24,3),(29,2),(28,7)],hi,2)
        if "glaive" in name:
            poly([(1,30),(1,22),(6,16),(12,17),(9,22),(8,28)],light);line([(1,29),(2,23),(6,18)],hi)
        else:poly([(1,30),(2,24),(7,19),(12,23),(8,29)],light)
    elif "attractor" in name:
        grip();poly([(10,21),(9,13),(17,4),(21,4),(18,11),(20,14),(23,11),(25,4),(30,3),(30,10),(23,20),(16,24)],mid);line([(11,15),(17,7),(19,6)],hi,2);line([(23,16),(28,8)],light,2);d.ellipse((15,15,20,20),fill="#f8cc5c",outline=dark)
    elif "blaster" in name:
        grip();blade(wide=5);poly([(11,18),(9,13),(14,8),(19,9),(23,5),(28,5),(28,11),(19,19)],mid);poly([(15,12),(19,9),(23,13),(19,17)],dark);d.ellipse((17,11,21,15),fill=hi);line([(20,9),(28,4)],light,2)
    elif "hooked" in name:
        grip();poly([(11,18),(20,7),(28,3),(30,9),(25,14),(21,13),(24,8),(16,17),(15,22)],mid);line([(12,18),(22,7),(28,4),(29,8)],hi,2);line([(9,18),(15,24)],light,2)
    elif "knife" in name:
        grip((6,26),(12,20));blade((11,20),(23,8),wide=2);line([(9,18),(15,24)],mid,2)
    else:
        grip();w=5 if "great" in name or "warblade" in name else 3
        extra=int(hashlib.sha256(name.encode()).digest()[0]%3)
        if "falchion" in name or "sabre" in name or "warblade" in name or "laevateinn" in name:
            poly([(11,20),(18,10),(25,4),(30,2),(29,9),(20,18),(15,24)],mid);line([(12,19),(25,5),(29,3)],hi,2);line([(15,21),(25,12)],light,2)
        else:blade((11,20),(27+extra,4-extra),wide=w)
        line([(7,18),(15,26)],dark,4);line([(7,18),(15,26)],light,2)
        if "chipped" in name:d.polygon([(24,8),(29,7),(28,12),(25,12)],fill=(0,0,0,0))
    return img
if "--sprites-only" in __import__("sys").argv:
    for name,s in SPEC.items():
        sprite=AS/"textures/item/arsenal"/(name+".png")
        sprite.parent.mkdir(parents=True,exist_ok=True)
        art(name,s.get("style","SHIELD" if s.get("shield") else "")).save(sprite)
    print("Regenerated only the original arsenal sprites")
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
    style=s.get("style","SHIELD" if s.get("shield") else "")
    sprite=AS/"textures/item/arsenal"/(name+".png");sprite.parent.mkdir(parents=True,exist_ok=True);art(name,style).save(sprite)
    dump(AS/"models/item"/(name+".json"),{"parent":"minecraft:item/handheld" if is_weapon else "minecraft:item/generated","textures":{"layer0":NS+"item/arsenal/"+name}})
    dump(AS/"items"/(name+".json"),{"model":{"type":"minecraft:model","model":NS+"item/"+name}})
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
