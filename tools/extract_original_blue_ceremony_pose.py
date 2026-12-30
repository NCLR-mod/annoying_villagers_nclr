import pathlib,json,re,hashlib,math,sys
src,out=map(pathlib.Path,sys.argv[1:])
data=src.read_bytes()
assert hashlib.sha1(b"blob "+str(len(data)).encode()+b"\0"+data).hexdigest()=="4210e2d3d7d0b9aba2c45cc4f9495157b73de6b4"
t=data.decode("utf-8")
names=["blue_demon_trident_festival","blue_demon_state_transform","blue_demon_state_transform_end","blue_demon_die","blue_demon_die_start","blue_demon_die_tick"]
wire=[262,263,264,265,266,267]
def parse(s):
 vals=[float(x.strip().rstrip("FfDd")) for x in s.split(",") if x.strip()]
 assert len(vals)%4==0 and all(math.isfinite(x) for x in vals)
 assert all(vals[i]<=vals[i+4] for i in range(0,len(vals)-4,4))
 return vals
animations={}
for name in names:
 m=re.search(r'private static RigPoseClip '+name+r'\(\)\s*\{\s*return RigPoseClip\.of\((.*?)\);\s*\}',t,re.S)
 assert m,name
 tracks={}
 for f in re.finditer(r'part\((\w+),\s*new float\[\]\s*\{([^}]*)\},\s*new float\[\]\s*\{([^}]*)\}\)',m.group(1),re.S):
  a,pos,rot=f.groups();tracks[a]={"position":parse(pos),"rotation":parse(rot)}
 assert "BODY" in tracks and "LEFT_ARM" in tracks and "RIGHT_ARM" in tracks and len(tracks)>=7
 print(name,len(tracks),sum((len(v['position'])+len(v['rotation']))//4 for v in tracks.values()))
 animations[name.upper()]=tracks
out.write_text(json.dumps({"source":"https://github.com/PlaIsMe/AnnoyingLib/tree/d9aadbfe012bc4f3387ffe63e817ea42ec28b598","license":"GPL-3.0-only","animation_codes":{i+1:n.upper() for i,n in enumerate(names)},"wire_codes":dict(zip(wire,(n.upper() for n in names))),"animations":animations},separators=(",",":"))+"\n",encoding="utf-8",newline="\n")
