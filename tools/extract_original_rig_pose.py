#!/usr/bin/env python3
"""Extract numeric source rig pose channels from the public GPL-3.0 Java
generated pose classes. Does not compile or execute upstream code."""
import json,re,sys,pathlib,math
ref,source,out=map(pathlib.Path,sys.argv[1:4])
mapping={int(code):name for code,name in re.findall(r'\bspec\((\d+),[^\n]*?//\s*([A-Z0-9_]+)',source.read_text())}
assert mapping
mapping[54] = "POINT_LEFT_HAND_TOWARD"  # NPC combat rod source animation
# Stable reaction wire IDs; these are not combat attack-window specs.
mapping.update({48:"HIT_BACKWARD",49:"HIT_LEFT",50:"HIT_RIGHT",
                51:"KNOCKDOWN_FORWARD",55:"KNOCKDOWN_BACKWARD",
                56:"KNOCKDOWN_LEFT",57:"KNOCKDOWN_RIGHT",
                58:"SUPER_KNOCK_BACK",59:"LANDING",
                60:"KNOCKDOWN_WAKEUP_LEFT",61:"KNOCKDOWN_WAKEUP_RIGHT"})
source_url="https://github.com/PlaIsMe/AnnoyingLib/tree/d9aadbfe012bc4f3387ffe63e817ea42ec28b598/src/main/java/com/pla/annoyingvillagers/rig/pose/generated"
# A partial source fetch can extend the already verified, same-commit tracks.
# The full mode remains reproducible from all original generated Java classes.
seed=None
if "--extend" in sys.argv[4:]:
 seed=json.loads(out.read_text())
 assert seed["source"]==source_url and seed["license"]=="GPL-3.0-only"
 assert all(mapping[int(k)]==name for k,name in seed["animation_codes"].items())
 assert set(seed["animations"])==set(seed["animation_codes"].values())
poses={}
for f in ref.glob('*.java'):
 s=f.read_text(encoding='utf-8')
 reg=dict(re.findall(r'clips\.put\(RigAnimationId\.(\w+),\s*(\w+)\(\)\);',s))
 methods={m.group(1):m.group(2) for m in re.finditer(r'private static RigPoseClip (\w+)\(\)\s*\{\s*return RigPoseClip\.of\((.*?)\);\s*\}',s,re.S)}
 for name,method in reg.items():
  if method not in methods: continue
  parts=methods[method]
  tracks={}
  for m in re.finditer(r'part\((\w+),\s*new float\[\]\s*\{([^}]*)\},\s*new float\[\]\s*\{([^}]*)\}\)',parts,re.S):
   anchor,pos,rot=m.groups()
   def parse(data):
    vals=[float(v.strip().rstrip('FfDd')) for v in data.split(',') if v.strip()]
    assert len(vals)%4==0 and all(math.isfinite(v) for v in vals),(f,name,anchor)
    assert all(vals[i]<=vals[i+4] for i in range(0,len(vals)-4,4)),(f,name,anchor)
    return vals
   tracks[anchor]={'position':parse(pos),'rotation':parse(rot)}
  if tracks:poses[name]=tracks
if seed:
 for name,tracks in seed["animations"].items():
  assert name not in poses or poses[name]==tracks,("existing source track differs",name)
  poses[name]=tracks
missing={k:v for k,v in mapping.items() if v not in poses}
print('parsed',len(poses),'animation names; normal code count',len(mapping),'missing',missing)
if missing: sys.exit(1)
out.write_text(json.dumps({'source':source_url,'license':'GPL-3.0-only','animation_codes':mapping,'animations':{name:poses[name] for name in sorted(set(mapping.values()))}},ensure_ascii=False,separators=(',',':'))+'\n',newline='\n')
print('source JSON bytes',out.stat().st_size,'tracks',sum(len(poses[n]) for n in set(mapping.values())))
