#!/usr/bin/env python3
"""Extract the client-only GPL-3.0 base locomotion clips from the fixed
AnnoyingLib d9aadbfe commit. Combat wire IDs/pose data remain independent."""
import json, math, pathlib, re, sys
ref,out=map(pathlib.Path,sys.argv[1:3])
names=["IDLE","WALK","RUN","RUN_HOLDING_WEAPON",
       "SPEAR_IDLE","SPEAR_WALK","SPEAR_RUN",
       "GREATSWORD_IDLE","GREATSWORD_WALK","GREATSWORD_RUN",
       "TACHI_IDLE","TACHI_WALK","TACHI_RUN",
       "LEGENDARY_SWORD_IDLE","LEGENDARY_SWORD_WALK","LEGENDARY_SWORD_RUN",
       "AEGIS_HEROBRINE_IDLE","NULL_IDLE","NULL_WALK","NULL_RUN",
       "ELITE_HOLD_WEAPON","ELITE_RUN_WEAPON","REAPER_HEROBRINE_IDLE","HEROBRINE_RUN",
       "CARRY","MOUNT","SNEAK"]
mapping={i+1:n for i,n in enumerate(names)}
poses={};metadata={}
for f in ref.glob("Rig*PoseData*.java"):
 s=f.read_text(encoding="utf-8")
 reg=dict(re.findall(r'clips\.put\(RigAnimationId\.(\w+),\s*(\w+)\(\)\);',s))
 methods={m.group(1):m.group(2) for m in re.finditer(r'private static RigPoseClip (\w+)\(\)\s*\{\s*return RigPoseClip\.of\((.*?)\);\s*\}',s,re.S)}
 for name,method in reg.items():
  if name not in names:continue
  tracks={}
  for m in re.finditer(r'part\((\w+),\s*new float\[\]\s*\{([^}]*)\},\s*new float\[\]\s*\{([^}]*)\}\)',methods[method],re.S):
   anchor,pos,rot=m.groups()
   def parse(data):
    v=[float(x.strip().rstrip('FfDd')) for x in data.split(',') if x.strip()];assert len(v)%4==0 and all(math.isfinite(x) for x in v)
    assert all(v[i]<=v[i+4] for i in range(0,len(v)-4,4))
    return v
   tracks[anchor]={"position":parse(pos),"rotation":parse(rot)}
  assert tracks and name not in poses
  poses[name]=tracks
for f in ref.glob("*Animations*.java"):
 s=f.read_text(encoding="utf-8")
 for name,sec,loop in re.findall(r'public static final AnimationDefinition (\w+)\s*=\s*AnimationDefinition.Builder.withLength\((\d+(?:\.\d+)?)F\)(\.looping\(\))?',s):
  if name in names:
   assert name not in metadata;metadata[name]={"seconds":float(sec),"looping":bool(loop)}
assert set(poses)==set(names)==set(metadata),(set(names)-set(poses),set(names)-set(metadata))
for name in names:
 end=max((v[i] for t in poses[name].values() for v in t.values() for i in range(0,len(v),4)),default=0)
 assert end<=metadata[name]["seconds"]+0.002,(name,end,metadata[name])
out.write_text(json.dumps({"source":"https://github.com/PlaIsMe/AnnoyingLib/tree/d9aadbfe012bc4f3387ffe63e817ea42ec28b598/src/main/java/com/pla/annoyingvillagers","license":"GPL-3.0-only","animation_codes":mapping,"animations":poses,"metadata":metadata},separators=(",",":"))+"\n",newline="\n")
print("Locomotion clips:",len(names),"metadata",[(name,metadata[name]["seconds"],metadata[name]["looping"]) for name in names])
