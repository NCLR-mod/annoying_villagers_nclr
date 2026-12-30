#!/usr/bin/env python3
"""Extract six GPL-3.0 Null source clips at the pinned AnnoyingLib commit."""
import hashlib,json,math,pathlib,re,sys
a,b,out=map(pathlib.Path,sys.argv[1:4])
def source(p,expected):
    data=p.read_bytes()
    assert hashlib.sha1(b"blob "+str(len(data)).encode()+b"\0"+data).hexdigest()==expected
    return data.decode("utf-8")
def parse(data):
    vals=[float(x.strip().rstrip("FfDd")) for x in data.split(",") if x.strip()]
    assert len(vals)%4==0 and all(math.isfinite(v) for v in vals)
    assert all(vals[i]<=vals[i+4] for i in range(0,len(vals)-4,4))
    return vals
s1=source(a,"9fdbc8cb9218f8e3282744a9388c523f904459ed")
s2=source(b,"66927002d5766dc33e637989856ff610fadc50a3")
names=["null_attack1","null_attack2","null_attack3","null_attack4","null_dash_attack","null_jump_attack"]
animations={}
for i,name in enumerate(names):
    method=re.search(r'private static RigPoseClip '+name+r'\(\)\s*\{\s*return RigPoseClip\.of\((.*?)\);\s*\}',s1 if i<4 else s2,re.S).group(1)
    tracks={}
    for m in re.finditer(r'part\((\w+),\s*new float\[\]\s*\{([^}]*)\},\s*new float\[\]\s*\{([^}]*)\}\)',method,re.S):
        anchor,pos,rot=m.groups();tracks[anchor]={"position":parse(pos),"rotation":parse(rot)}
    assert "BODY" in tracks and "LEFT_ARM" in tracks and "RIGHT_ARM" in tracks and len(tracks)>=7
    animations[name.upper()]=tracks
out.write_text(json.dumps({"source":"https://github.com/PlaIsMe/AnnoyingLib/tree/d9aadbfe012bc4f3387ffe63e817ea42ec28b598","license":"GPL-3.0-only","animation_codes":{i+1:n.upper() for i,n in enumerate(names)},"wire_codes":{i+256:n.upper() for i,n in enumerate(names)},"animations":animations},separators=(",",":"))+"\n",newline="\n")
