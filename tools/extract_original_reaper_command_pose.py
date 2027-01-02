import pathlib,json,re,hashlib,math,sys
src,out=map(pathlib.Path,sys.argv[1:])
data=src.read_bytes()
assert hashlib.sha1(b"blob "+str(len(data)).encode()+b"\0"+data).hexdigest()=="8c1e5b20b03b60b673a671b89ecaec3608663b1f"
t=data.decode("utf-8")
names=["point_left_hand_toward","point_left_hand_up","point_left_hand_middle"]
wire=[318,319,320]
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
 assert "LEFT_ARM" in tracks and "LEFT_HAND" in tracks
 print(name,len(tracks),sum((len(v['position'])+len(v['rotation']))//4 for v in tracks.values()))
 animations[name.upper()]=tracks
out.write_text(json.dumps({"source":"https://github.com/PlaIsMe/AnnoyingLib/tree/d9aadbfe012bc4f3387ffe63e817ea42ec28b598","license":"GPL-3.0-only","animation_codes":{i+1:n.upper() for i,n in enumerate(names)},"wire_codes":dict(zip(wire,(n.upper() for n in names))),"animations":animations},separators=(",",":"))+"\n",encoding="utf-8",newline="\n")
