#!/usr/bin/env python3
"""Extract the GPL-3.0 original utility poses at AnnoyingLib d9aadbfe.
Independent of attack wire IDs and locomotion. Original source timing and
playback masks are retained separately in rig_pose.rs."""
import json, math, pathlib, re, sys
ref,base,out=map(pathlib.Path,sys.argv[1:4])
names=["EAT_OFFHAND","EAT_MAINHAND","SHIELD_OFFHAND","SHIELD_MAINHAND",
       "BLOCK_SHIELD_OFFHAND","BLOCK_SHIELD_MAINHAND","AEGIS_HEROBRINE_GUARD",
       "BOW_AIM_DOWN","BOW_AIM_MID","BOW_AIM_UP","BOW_ATTACK_DOWN","BOW_ATTACK_MID","BOW_ATTACK_UP"]
lengths=[1.25,1.25,2.4,2.4,0.05,0.05,2.5,0.7,0.7,0.7,0.1,0.1,0.1]
loop={4,5,6}
mapping={i+1:n for i,n in enumerate(names)}
poses={}
files=[ref/"RigBowPoseData.java",ref/"RigShieldPoseData.java",base/"RigLivingPoseData.java",base/"RigAegisHerobrinePoseData1.java"]
for f in files:
 s=f.read_text(encoding="utf-8")
 reg=dict(re.findall(r'clips\.put\(RigAnimationId\.(\w+),\s*(\w+)\(\)\);',s))
 methods={m.group(1):m.group(2) for m in re.finditer(r'private static RigPoseClip (\w+)\(\)\s*\{\s*return RigPoseClip\.of\((.*?)\);\s*\}',s,re.S)}
 for name,method in reg.items():
  if name not in names:continue
  tracks={}
  for m in re.finditer(r'part\((\w+),\s*new float\[\]\s*\{([^}]*)\},\s*new float\[\]\s*\{([^}]*)\}\)',methods[method],re.S):
   anchor,pos,rot=m.groups()
   def parse(data):
    v=[float(x.strip().rstrip('FfDd')) for x in data.split(',') if x.strip()]
    assert len(v)%4==0 and all(math.isfinite(x) for x in v)
    assert all(v[i]<=v[i+4] for i in range(0,len(v)-4,4))
    return v
   tracks[anchor]={"position":parse(pos),"rotation":parse(rot)}
  assert tracks and name not in poses
  poses[name]=tracks
assert set(poses)==set(names),set(names)-set(poses)
metadata={n:{"seconds":lengths[i],"looping":i in loop,"mask":"left" if i==0 else "right" if i==1 else "full" if i==6 else "upper"} for i,n in enumerate(names)}
for name in names:
 end=max((v[i] for t in poses[name].values() for v in t.values() for i in range(0,len(v),4)),default=0)
 assert end<=metadata[name]["seconds"]+0.002,(name,end,metadata[name])
out.write_text(json.dumps({"source":"https://github.com/PlaIsMe/AnnoyingLib/tree/d9aadbfe012bc4f3387ffe63e817ea42ec28b598/src/main/java/com/pla/annoyingvillagers","license":"GPL-3.0-only","animation_codes":mapping,"animations":poses,"metadata":metadata},separators=(",",":"))+"\n",newline="\n")
print("Utility clips:",len(names),metadata)

