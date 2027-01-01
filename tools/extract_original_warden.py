"""GPL-3.0-only source model/animation extraction from AnnoyingLib d9aadbfe... .
Exact source cuboids, pivots, texture coordinates and sampled linear tracks.
No texture bytes copied. Runtime resolves Minecraft's own vanilla atlas."""
from pathlib import Path
import hashlib,json,math,re,struct,sys
src,root=map(Path,sys.argv[1:])
hashes={'ModelAvWarden.java':'2d2c0633d7b2b5c56395e186a7db93c5bc050107','AvWardenPoseData1.java':'335b856b40e6cec57c6e8672fc4f2e7b4e53a1c8','AvWardenPoseData2.java':'330072d377d18610dabbcd009f0fc615b14daa7d','AvWardenPoseData3.java':'a88743744a85fa070d3c08c81edc504a4383f373','AvWardenLivingAnimations.java':'9dc3cf532ad589eba547319106e9dbbf9eba4752'}
def read(n):
 raw=(src/n).read_bytes();assert hashlib.sha1(b'blob '+str(len(raw)).encode()+b'\0'+raw).hexdigest()==hashes[n],n;return raw.decode('utf8')
def nums(s):
 a=[float(x.strip().rstrip('FfDd')) for x in s.split(',') if x.strip()]
 assert all(math.isfinite(x) for x in a);return a
def arr(v):return '['+','.join(f'{x:.8f}' for x in v)+']'
model=read('ModelAvWarden.java')
nodes=[];name_to_i={}
for m in re.finditer(r'PartDefinition (\w+) = (\w+)\.addOrReplaceChild\("([^"]+)", (CubeListBuilder\.create\(\).*?), PartPose\.(offset(?:AndRotation)?)\(([^)]+)\)\);',model,re.S):
 var,parent,name,cube,kind,pose=m.groups();assert var==name;assert parent=='partdefinition' or parent in name_to_i
 v=nums(pose);assert len(v)==(6 if kind=='offsetAndRotation' else 3)
 boxes=[]
 for box in re.finditer(r'\.texOffs\(([^)]+)\)\.addBox\(([^,]+,[^,]+,[^,]+,[^,]+,[^,]+,[^,]+), new CubeDeformation\(0\.0F\)\)',cube):
  u,vv=nums(box[1]);a=nums(box[2]);assert len(a)==6
  boxes.append({'uv':[u,vv],'from':a[:3],'size':a[3:]})
 assert cube.count('addBox(')==len(boxes)
 name_to_i[name]=len(nodes);nodes.append({'name':name,'parent':name_to_i.get(parent,-1),'offset':v[:3],'rotation_radians':v[3:] or [0.,0.,0.],'boxes':boxes})
assert len(nodes)==24 and sum(len(n['boxes']) for n in nodes)==21,(len(nodes),sum(len(n['boxes']) for n in nodes))
assert nodes[0]['name']=='Root' and nodes[0]['offset']==[0.,24.,0.]
animations=[]
def track(value):
 if value=='null':return []
 a=nums(value.split('{',1)[1][:-1]);assert len(a)%4==0 and all(a[i]<a[i+4] for i in range(0,len(a)-4,4));return a
for n in hashes:
 if 'PoseData' not in n:continue
 t=read(n)
 for m in re.finditer(r'private static SpecialPoseClip (atk_\d_\d)\(\) \{\s*return SpecialPoseClip\.of\(([\d.]+)F,(.*?)\);\s*\}',t,re.S):
  name,length,body=m.groups();a={}
  for k in re.finditer(r'bone\("([^"]+)",\s*(null|new float\[\]\{[^}]*\}),\s*(null|new float\[\]\{[^}]*\})\)',body,re.S):
   bone,p,r=k.groups();assert bone in name_to_i and bone not in a;a[bone]={'position':track(p),'rotation':track(r)}
  assert len(a)==20 and body.count('bone(')==20
  animations.append({'name':name,'ticks':int(float(length)),'loop':False,'tracks':a})
assert [x['name'] for x in animations]==['atk_1_1','atk_1_2','atk_2_1','atk_2_2','atk_2_3','atk_3_1','atk_3_2','atk_3_3','atk_4_1','atk_4_2']
assert [x['ticks'] for x in animations]==[50,53,53,50,53,47,47,53,50,50]
t=read('AvWardenLivingAnimations.java')
for name in ['IDLE','WALK','DIGGING','DEATH','CHASE']:
 m=re.search(r'public static final AnimationDefinition '+name+r' = AnimationDefinition.Builder.withLength\(([\d.]+)F\)(\.looping\(\))?(.*?)\.build\(\);',t,re.S);assert m
 length,loop,body=m.groups();a={}
 for k in re.finditer(r'\.addAnimation\("([^"]+)", new AnimationChannel\(AnimationChannel.Targets.(POSITION|ROTATION),\s*(.*?)\)\)',body,re.S):
  bone,channel,content=k.groups();assert bone in name_to_i
  values=[]
  for key in re.finditer(r'new Keyframe\(([\d.]+)F, KeyframeAnimations.(posVec|degreeVec)\(([^)]+)\), AnimationChannel.Interpolations.LINEAR\)',content):
   values.extend([float(key[1]),*nums(key[3])])
  assert len(values)>0 and content.count('new Keyframe(')==len(values)//4,(name,bone)
  a.setdefault(bone,{})[channel.lower()]=values
 assert len(a)==20 and body.count('addAnimation(')==40
 animations.append({'name':name.lower(),'ticks':int(float(length)*20),'loop':bool(loop),'tracks':a})
out={'license':'GPL-3.0-only','source':'https://github.com/PlaIsMe/AnnoyingLib/tree/d9aadbfe012bc4f3387ffe63e817ea42ec28b598','blobs':hashes,'nodes':nodes,'animations':animations}
(root/'tools/rig_warden_tracks.json').write_text(json.dumps(out,separators=(',',':'))+'\n',encoding='utf8',newline='\n')
# Indexed binary header: 8 bytes magic; 15 clip offsets, each clip 24 track offsets;
# each track = u16 position count, u16 rotation count, then exact linear f32 keys.
data=bytearray(b'AVWARD1\0'+bytes(len(animations)*4))
for i,a in enumerate(animations):
 off=len(data);struct.pack_into('<I',data,8+i*4,off);data+=bytes(len(nodes)*4)
 for n,tr in a['tracks'].items():
  at=len(data);struct.pack_into('<I',data,off+name_to_i[n]*4,at)
  p,q=tr['position'],tr['rotation'];data+=struct.pack('<HH',len(p)//4,len(q)//4)
  data+=struct.pack('<'+'f'*(len(p)+len(q)),*(p+q))
(root/'src/rig_warden_data.bin').write_bytes(data)
# Convert Java Y-down/-Z forward geometry to existing NCLR +Y/+Z (X same).
lines=['// Derived GPL-3.0-only model from pinned ModelAvWarden.java. Generated.', 'use super::{Bone,Cuboid};',f'pub(super) const BONES:[Bone;{len(nodes)}]=[']
for n in nodes:
 x,y,z=n['offset'];rx,ry,rz=n['rotation_radians']
 origin=[x,-y,-z] if n['parent']>=0 else [0.,0.,0.]
 children=[i for i,c in enumerate(nodes) if c['parent']==name_to_i[n['name']]]
 lines.append(f'Bone{{offset:{arr(origin)},rot:{arr([math.degrees(rx),-math.degrees(ry),-math.degrees(rz)])},children:&{children},cubes:&[')
 for c in n['boxes']:
  x,y,z=c['from'];w,h,d=c['size'];u,v=c['uv']
  lines.append(f'Cuboid{{lo:{arr([x,-y-h,-z-d])},hi:{arr([x+w,-y,-z])},uv:{arr([u,v])},size:{arr([w,h,d])}}},')
 lines.append(']},')
lines.append('];')
(root/'src/rig_warden_geometry.rs').write_text('\n'.join(lines)+'\n',encoding='utf8',newline='\n')
print('nodes',len(nodes),'cuboids',sum(len(n['boxes']) for n in nodes),'key counts',[(a['name'],sum((len(t['position'])+len(t['rotation']))//4 for t in a['tracks'].values())) for a in animations],len(data))
