#!/usr/bin/env python3
"""Check local references, not Minecraft's built-in assets or actual game loading."""
from pathlib import Path
import json

ROOT = Path(__file__).resolve().parents[1]
NS = "annoying_villagers_nclr"
DATA = ROOT / "data" / NS
ASSETS = ROOT / "assets" / NS
errors = []
parsed = {}
for tree in (ROOT / "assets", ROOT / "data"):
    for path in sorted(tree.rglob("*.json")):
        try:
            parsed[path] = json.loads(path.read_text(encoding="utf-8"))
        except (ValueError, OSError) as exc:
            errors.append(f"{path.relative_to(ROOT)}: {exc}")

def require(path, source, description):
    if not path.is_file():
        errors.append(f"{source.relative_to(ROOT)}: missing {description} {path.relative_to(ROOT)}")

def local_id(value):
    return value.split(":", 1)[1] if isinstance(value, str) and value.startswith(NS + ":") else None

def file_for(value, directory, suffix, source, description):
    name = local_id(value)
    if name is not None:
        require(directory / (name + suffix), source, description)

items = DATA / "horizon/item"
entities = DATA / "horizon/entity_type"
blocks = DATA / "horizon/block"
# The actual NCLR V2.2.1 allowed template list from the private engine patch,
# with attribute keys generated using its official entity exporter against the
# Mojang Java 26.3 client (not a hand-maintained or upstream-only whitelist).
TEMPLATE_ATTRIBUTES = json.loads((ROOT / "tools/nclr_26_3_entity_templates.json").read_text())["template_attributes"]
for path, doc in parsed.items():
    if not isinstance(doc, dict):
        continue
    if path.is_relative_to(entities):
        template = doc.get("template")
        if template not in TEMPLATE_ATTRIBUTES:
            errors.append(f"{path.relative_to(ROOT)}: unsupported NCLR 26.3 template {template}")
        else:
            declared = doc.get("attributes", {})
            if not isinstance(declared, dict):
                errors.append(f"{path.relative_to(ROOT)}: attributes must be an object")
            else:
                for attr in sorted(set(declared) - set(TEMPLATE_ATTRIBUTES[template])):
                    errors.append(f"{path.relative_to(ROOT)}: attribute {attr} is not one of {template}'s")
        if ("height" in doc) != ("width" in doc):
            errors.append(f"{path.relative_to(ROOT)}: incomplete entity box")
    if path.is_relative_to(DATA / "horizon/creative_tab"):
        for item in doc.get("items", []):
            key = local_id(item)
            block = blocks / (key + ".json") if key is not None else None
            if block is not None and block in parsed and parsed[block].get("item",True):
                require(ASSETS / "items" / (key + ".json"), path, "block item display")
            else:
                file_for(item, items, ".json", path, "creative item")
    if path.is_relative_to(DATA / "recipe"):
        result = doc.get("result")
        if isinstance(result, dict):
            file_for(result.get("id"), items, ".json", path, "recipe result")
        ingredients = doc.get("ingredients", [])
        for value in (*ingredients, *doc.get("key", {}).values()):
            if isinstance(value, str):
                file_for(value, items, ".json", path, "recipe ingredient")
    if path.is_relative_to(DATA / "neoforge/biome_modifier"):
        for entry in doc.get("spawners", []):
            file_for(entry.get("type"), entities, ".json", path, "spawn type")
            if not 0 < entry.get("weight", 0) or not 1 <= entry.get("minCount", 0) <= entry.get("maxCount", 0):
                errors.append(f"{path.relative_to(ROOT)}: invalid spawn weight/group size")
    if path.is_relative_to(items):
        require(ASSETS / "items" / path.relative_to(items), path, "item display model")
        for component in doc.get("components", {}).values():
            if isinstance(component, dict) and component.get("id", "").startswith(NS + ":") and "spawn_egg" in path.stem:
                # Only the entity_data component of a spawn egg is an entity id.
                if component is doc.get("components", {}).get("minecraft:entity_data"):
                    file_for(component.get("id"), entities, ".json", path, "spawn egg entity")
    if path.is_relative_to(ASSETS / "models"):
        file_for(doc.get("parent"), ASSETS / "models", ".json", path, "parent model")
        for tex in doc.get("textures", {}).values():
            file_for(tex, ASSETS / "textures", ".png", path, "texture")
    if path.is_relative_to(ASSETS / "items"):
        def walk(value):
            if isinstance(value, dict):
                if value.get("type") == "minecraft:model":
                    file_for(value.get("model"), ASSETS / "models", ".json", path, "item model")
                for child in value.values():
                    walk(child)
            elif isinstance(value, list):
                for child in value:
                    walk(child)
        walk(doc)

# The Java signal uses the exact black (RGB 0), single-creeper firework.
# Keep the acquisition recipe aligned with the Rust component predicate.
signal_path = DATA / "recipe/black_creeper_signal.json"
signal = parsed.get(signal_path, {}).get("result", {})
explosions = signal.get("components", {}).get("minecraft:fireworks", {}).get("explosions", [])
if signal.get("id") != "minecraft:firework_rocket" or signal.get("count") != 1 or len(explosions) != 1 or explosions[0].get("shape") != "creeper" or explosions[0].get("colors") != [0]:
    errors.append(f"{signal_path.relative_to(ROOT)}: black creeper recipe does not match signal predicate")

if errors:
    print(f"{len(parsed)} valid JSON documents; {len(errors)} local reference errors:")
    for err in errors:
        print(err)
    raise SystemExit(1)
print(f"{len(parsed)} valid JSON documents; NCLR 26.3 entity template attributes plus local model, creative tab, recipe and spawn references OK")
