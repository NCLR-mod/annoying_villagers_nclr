#!/usr/bin/env python3
"""Serialize editable GPL-3.0 rig pose track JSON into indexed little-endian
binary for cheap bounded NCLR client sampling (no Java runtime)."""
import json,struct,pathlib,sys,math
src,out=map(pathlib.Path,sys.argv[1:3]);v=json.loads(src.read_text())
ANCHORS=['BODY','HEAD','RIGHT_ARM','RIGHT_HAND','RIGHT_TOOL','LEFT_ARM','LEFT_HAND','LEFT_TOOL','RIGHT_LEG','RIGHT_LOWER_LEG','LEFT_LEG','LEFT_LOWER_LEG']
b=bytearray(b'AVPOSE1\x00'+bytes(256*4));clips={};keys=0
for code_s,name in sorted(v['animation_codes'].items(),key=lambda p:int(p[0])):
 code=int(code_s);assert 1<=code<=255
 if name not in clips:
  clip_offset=len(b);clips[name]=clip_offset;b.extend(bytes(len(ANCHORS)*4));tracks=v['animations'][name]
  for anchor,track in tracks.items():
   if anchor not in ANCHORS:continue
   idx=ANCHORS.index(anchor);off=len(b);struct.pack_into('<I',b,clip_offset+idx*4,off)
   pos=track['position'];rot=track['rotation'];assert len(pos)%4==0 and len(rot)%4==0
   assert all(math.isfinite(x) for x in pos+rot)
   pn,rn=len(pos)//4,len(rot)//4;assert pn<65536 and rn<65536
   b.extend(struct.pack('<HH',pn,rn));b.extend(struct.pack('<'+'f'*(len(pos)+len(rot)),*(pos+rot)));keys+=pn+rn
 struct.pack_into('<I',b,8+4*code,clips[name])
out.write_bytes(b);print('animation codes',len(v['animation_codes']),'unique clips',len(clips),'source keyframes',keys,'binary bytes',len(b))
