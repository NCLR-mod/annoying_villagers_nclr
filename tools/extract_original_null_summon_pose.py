#!/usr/bin/env python3
"""Extract the GPL-3.0 NULL_EXTRA_ULT source pose without executing Java."""
import hashlib,json,math,pathlib,re,sys
src,out=map(pathlib.Path,sys.argv[1:3])
data=src.read_bytes()
assert hashlib.sha1(b"blob "+str(len(data)).encode()+b"\0"+data).hexdigest()=="66927002d5766dc33e637989856ff610fadc50a3"
s=data.decode("utf-8")
method=re.search(r'private static RigPoseClip null_extra_ult\(\)\s*\{\s*return RigPoseClip\.of\((.*?)\);\s*\}',s,re.S).group(1)
def parse(data):
    vals=[float(x.strip().rstrip("FfDd")) for x in data.split(",") if x.strip()]
    assert len(vals)%4==0 and all(math.isfinite(v) for v in vals)
    assert all(vals[i]<=vals[i+4] for i in range(0,len(vals)-4,4))
    return vals
tracks={}
for m in re.finditer(r'part\((\w+),\s*new float\[\]\s*\{([^}]*)\},\s*new float\[\]\s*\{([^}]*)\}\)',method,re.S):
    anchor,pos,rot=m.groups();tracks[anchor]={"position":parse(pos),"rotation":parse(rot)}
assert set(tracks)=={"BODY","HEAD","RIGHT_ARM","RIGHT_HAND","RIGHT_TOOL","LEFT_ARM","LEFT_HAND","RIGHT_LEG","RIGHT_LOWER_LEG","LEFT_LEG","LEFT_LOWER_LEG"}
out.write_text(json.dumps({"source":"https://github.com/PlaIsMe/AnnoyingLib/tree/d9aadbfe012bc4f3387ffe63e817ea42ec28b598/src/main/java/com/pla/annoyingvillagers/rig/pose/generated","license":"GPL-3.0-only","animation_codes":{63:"NULL_EXTRA_ULT"},"animations":{"NULL_EXTRA_ULT":tracks}},separators=(",",":"))+"\n",newline="\n")
