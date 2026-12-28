#!/usr/bin/env python3
"""Build a clean versioned HMOD without mutating the original checkout."""
import argparse, pathlib, re, shutil, subprocess, tempfile, tomllib
ROOT=pathlib.Path(__file__).resolve().parents[1]
p=argparse.ArgumentParser()
p.add_argument('--version',default='0.7.0-preview.45')
p.add_argument('--output',type=pathlib.Path,default=ROOT/'dist')
p.add_argument('--sdk-dir',type=pathlib.Path,default=ROOT/'.horizon'/'sdk')
p.add_argument('--prepare-only',action='store_true')
args=p.parse_args()
if not re.fullmatch(r'[0-9]+\.[0-9]+\.[0-9]+(?:-[A-Za-z0-9.]+)?',args.version):raise SystemExit('Invalid version')
work=pathlib.Path(tempfile.mkdtemp(prefix='av-nclr-candidate-'))
for d in ('src','assets','data','tools'):
 shutil.copytree(ROOT/d,work/d)
for n in ('Cargo.toml','Cargo.lock','horizon-mod.toml','README.md','LICENSE','LICENSE.template','DEVELOPMENT.md','REFERENCE_COVERAGE.md','TEST_PLAN_NEXT.md','FINAL_COVERAGE.md','QUICK_TEST_ZH.md','ANIMATION_CAST_ZH.md','MUSTARD_SQUAD_ZH.md','COMBAT_GUARD_LOOT_ZH.md'):
 if (ROOT/n).is_file():shutil.copy2(ROOT/n,work/n)
cargo=work/'Cargo.toml';v=cargo.read_text();cargo.write_text(re.sub(r'(?m)^version = "[^"]+"',f'version = "{args.version}"',v,count=1))
lock=work/'Cargo.lock';v=lock.read_text();lock.write_text(re.sub(r'(name = "mod-annoying-villagers-nclr"\nversion = ")[^"]+"',r'\g<1>'+args.version+'"',v,count=1))
manifest=work/'horizon-mod.toml';v=manifest.read_text().split('[wasm]')[0].rstrip()+'\n';manifest.write_text(re.sub(r'(?m)^version = "[^"]+"',f'version = "{args.version}"',v,count=1))
assert tomllib.loads(cargo.read_text())['package']['version']==args.version
assert tomllib.loads(manifest.read_text())['version']==args.version
assert 'wasm' not in tomllib.loads(manifest.read_text())
print('Prepared:',work,flush=True)
if args.prepare_only:raise SystemExit(0)
if args.sdk_dir.is_dir():
 shutil.copytree(args.sdk_dir,work/'.horizon'/'sdk',symlinks=False)
cmd=['cargo','+1.99.1','horizon-mod']
subprocess.run(cmd+['build','--wasm'],cwd=work,check=True)
hmod=work/'target'/'horizon-mod'/'annoying_villagers_nclr.hmod'
subprocess.run(cmd+['check',str(hmod)],cwd=work,check=True)
subprocess.run(cmd+['fits',str(hmod),'--build','c666da0ce8ba97d5542e9d321d40f9df10455e29'],cwd=work,check=True)
args.output.mkdir(parents=True,exist_ok=True)
out=args.output/f'annoying_villagers_nclr-{args.version}.hmod'
if out.exists():raise SystemExit(f'Output exists; verified package remains at {hmod}')
shutil.copy2(hmod,out)
print('Verified package:',out)
