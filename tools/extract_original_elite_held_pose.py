from pathlib import Path
import json,re,math,hashlib,sys
src,out=map(Path,sys.argv[1:])
data=src.read_bytes()
assert hashlib.sha1(b'blob '+str(len(data)).encode()+b'\0'+data).hexdigest()=='3378cbd9ff3aff789b50177d1995505a6fb41fa2'
t=data.decode('utf8')
names=['knocked_elite','eating_elite_1','eating_elite_2','eating_elite_3','eating_elite_4'];wire=[37,297,298,299,300]
def parse(s):
 if s=='null':return []
 vals=[float(x.strip().rstrip('FfDd')) for x in s.split('{',1)[1][:-1].split(',') if x.strip()]
 assert len(vals)%4==0 and all(math.isfinite(x) for x in vals)
 assert all(vals[i]<=vals[i+4] for i in range(0,len(vals)-4,4))
 return vals
animations={}
for name in names:
 m=re.search(r'private static RigPoseClip '+name+r'\(\)\s*\{\s*return RigPoseClip\.of\((.*?)\);\s*\}',t,re.S);assert m,name
 keys=re.findall(r'part\((\w+),\s*(null|new float\[\]\{[^}]*\}),\s*(null|new float\[\]\{[^}]*\})\)',m.group(1),re.S)
 assert len(keys)==12 and m.group(1).count('part(')==12
 tracks={a:{'position':parse(p),'rotation':parse(q)} for a,p,q in keys}
 assert len(tracks)==12 and all(len(v['rotation'])==4 and len(v['position']) in (0,4) for v in tracks.values())
 animations[name.upper()]=tracks
 print(name,sum((len(v['position'])+len(v['rotation']))//4 for v in tracks.values()))
out.write_text(json.dumps({'source':'https://github.com/PlaIsMe/AnnoyingLib/tree/d9aadbfe012bc4f3387ffe63e817ea42ec28b598','license':'GPL-3.0-only','source_blob':'3378cbd9ff3aff789b50177d1995505a6fb41fa2','animation_codes':{i+1:n.upper() for i,n in enumerate(names)},'wire_codes':dict(zip(wire,(n.upper() for n in names))),'animations':animations},separators=(',',':'))+'\n',encoding='utf8',newline='\n')
