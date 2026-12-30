#!/usr/bin/env python3
"""Extract original AnnoyingLib GPL-3.0 death clips, without executing Java."""
import hashlib,json,math,pathlib,re,sys
src,out=map(pathlib.Path,sys.argv[1:3])
data=src.read_bytes()
assert hashlib.sha1(b"blob "+str(len(data)).encode()+b"\0"+data).hexdigest()=="8c1e5b20b03b60b673a671b89ecaec3608663b1f"
s=data.decode("utf-8")
mapping={1:"DEATH",2:"LAYING_DEATH_DEAD"}
reg=dict(re.findall(r'clips\.put\(RigAnimationId\.(\w+),\s*(\w+)\(\)\);',s))
methods={m.group(1):m.group(2) for m in re.finditer(r'private static RigPoseClip (\w+)\(\)\s*\{\s*return RigPoseClip\.of\((.*?)\);\s*\}',s,re.S)}
poses={}
def parse(data):
    vals=[float(v.strip().rstrip('FfDd')) for v in data.split(',') if v.strip()]
    assert len(vals)%4==0 and all(math.isfinite(v) for v in vals)
    assert all(vals[i]<=vals[i+4] for i in range(0,len(vals)-4,4))
    return vals
for name in mapping.values():
    tracks={}
    for m in re.finditer(r'part\((\w+),\s*new float\[\]\s*\{([^}]*)\},\s*new float\[\]\s*\{([^}]*)\}\)',methods[reg[name]],re.S):
        anchor,pos,rot=m.groups();tracks[anchor]={"position":parse(pos),"rotation":parse(rot)}
    assert len(tracks)==12,(name,tracks.keys())
    poses[name]=tracks
out.write_text(json.dumps({"source":"https://github.com/PlaIsMe/AnnoyingLib/tree/d9aadbfe012bc4f3387ffe63e817ea42ec28b598/src/main/java/com/pla/annoyingvillagers/rig/pose/generated","license":"GPL-3.0-only","animation_codes":mapping,"animations":poses},separators=(',',':'))+'\n',newline='\n')
print("Extracted original death tracks",len(poses))
